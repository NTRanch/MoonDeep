//! MoonDeep — the game shell (Slint, the estate pin).
//!
//! A thin presentation layer over [`logic::Game`]: the shell
//! renders state, forwards touches, runs the animation clock,
//! and owns the screen flow — studio ident → title menu → the
//! moonwell scene, with options, save slots, the Ledger, and
//! the Body & Tracks wheel beside it. Every game rule lives in
//! the state machine, exactly once. All motion is code-driven
//! property animation fed by the tick timer below: breathing,
//! sway, the pendulum, the trance grade. There is no video
//! anywhere in this app (D-1397); the ident is a placeholder
//! card in the slot the real clip will occupy.
//!
//! Saves are the state machine itself as JSON, one file per
//! slot in the app data directory; options persist the same
//! way.
//!
//! The consent / age gate ([`gate`]) precedes all of it: on a
//! fresh install or profile it is the first screen, before the
//! ident, and no game state exists behind it. An attested
//! player passes straight through on later launches.
//!
//! Audio: the cue contract is wired end to end (see
//! [`audio`]) — core events drain to a sink at the player's
//! levels after every verb. Since festival phase 1 (gap
//! G1) the bound sink is the real playback backend (see
//! [`audio_playback`]): the 29 landed samples play on device.
//! `MOONDEEP_SILENT` in the environment binds the silent
//! sink instead — the explicit headless/test posture —
//! and a device that cannot be opened degrades to the
//! same silence rather than failing the game.
//!
//! Art: the admitted anchors of record — Solenne's bust
//! (round-4 aus2, admitted 2026-11-27) and Umbra's adopted
//! seat keeper with its included second frame (round-5) —
//! candidate-class generated art, labelled as such in the
//! build record; plus the prototype's background and pendulum
//! plates, carried over.

// deny, not forbid: Slint's generated component code carries
// #[allow(unsafe_code)] on its vtable statics, which a crate-level
// forbid would overrule (E0453). Our own code holds the same line
// under deny; the one exception is the Android FFI entry, allowed
// at item level below.
#![deny(unsafe_code)]

pub mod audio;
pub mod audio_playback;
pub mod contest;
pub mod descent;
pub mod gate;
pub mod level;
pub mod logic;
pub mod playback;
pub mod settings;
pub mod repertoire;
pub mod soak;
pub mod stage;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use audio::{Cue, Levels, SilentSink, Sink};
use audio_playback::PlaybackSink;
use logic::{Game, Member, MemberStatus, Speaker, Track};
use settings::Settings;
use slint::{ModelRc, Timer, TimerMode, VecModel};

slint::include_modules!();

/// Screen indices, matching the .slint `screen` property.
const SCREEN_IDENT: i32 = 0;
const SCREEN_TITLE: i32 = 1;
const SCREEN_SLOTS: i32 = 2;
const SCREEN_OPTIONS: i32 = 3;
const SCREEN_SCENE: i32 = 4;
/// The consent / age gate: shown before the ident whenever no
/// valid attestation is on record (see [`gate`]).
const SCREEN_GATE: i32 = 5;
/// The contest stage (battle-presentation tranche 1): the
/// staged turn performed on the presentation layer.
const SCREEN_CONTEST: i32 = 6;
/// The Repertoire battle + hub deck screen (alt structure SPEC S1/S3).
const SCREEN_REPERTOIRE: i32 = 7;

/// Slots mode: the panel is loading a night (Continue).
const SLOTS_LOAD: i32 = 0;
/// Slots mode: the panel is writing the current night (Save).
const SLOTS_SAVE: i32 = 1;

/// Save slots on offer.
const SLOT_COUNT: i32 = 3;
/// The slot autosave writes.
const AUTOSAVE_SLOT: i32 = 1;

/// Shared touch bookkeeping: whether a press is being held right
/// now, and how the last hold ended (so the click a long hold
/// produces on release can be told apart from a tap).
#[derive(Default)]
struct Touch {
    holding: bool,
    press_started: Option<Instant>,
    last_hold: Option<(Instant, Duration)>,
}

/// Everything the shell keeps between the state machine and the
/// glass: the game, the options, the persistence root, and the
/// small change of the screen flow.
struct Shell {
    game: Mutex<Game>,
    settings: Mutex<Settings>,
    sink: Mutex<Box<dyn Sink + Send>>,
    data_dir: PathBuf,
    slots_mode: Mutex<i32>,
    slots_from: Mutex<i32>,
    full_line: Mutex<String>,
    reveal: Mutex<usize>,
    ident_ticks: Mutex<u32>,
    subspace_day: Mutex<u32>,
    stage: Mutex<Option<StageSession>>,
    rep: Mutex<Option<RepSession>>,
}

/// One Repertoire session (screen 7): the alt campaign plus the
/// live battle, if one is running (alt structure SPEC S7).
struct RepSession {
    camp: repertoire::AltCampaign,
    battle: Option<repertoire::Battle>,
    resolved: bool,
}

impl RepSession {
    fn start_battle(&mut self) {
        let idx = self.camp.chain_pos.min(2);
        let def = repertoire::ENCOUNTERS[idx];
        let deck = self.camp.deck_ids();
        let seed = 0x8E90u64.wrapping_add(idx as u64 * 0x1000 + self.camp.marks as u64);
        self.battle = Some(repertoire::Battle::new(def, &deck, seed, &self.camp.carry_statuses())
            .with_passives(&self.camp.passives_equipped));
        self.resolved = false;
    }
}

/// One contest-stage session (screen 6): the staged turn's
/// run and scripts, built once from the harness, performed
/// one script at a time by the stage player on the shell's
/// animation clock (battle-presentation spec §10 T1-3/T1-4).
struct StageSession {
    run: stage::harness::TurnRun,
    scripts: Vec<stage::PresentationScript>,
    player: stage::StagePlayer,
    next: usize,
    clock0: u32,
}

impl StageSession {
    fn new(reduced_motion: bool) -> StageSession {
        let ctx = stage::StageCtx::from_library(
            &[contest::Girl::Solenne, contest::Girl::Wrenna],
            reduced_motion,
        );
        let (run, scripts) = stage::harness::run_staged(&ctx, stage::harness::STAGED_TURN_SEED);
        let player = stage::StagePlayer::new(ctx, 0);
        StageSession {
            run,
            scripts,
            player,
            next: 0,
            clock0: 0,
        }
    }

    /// The "play next" label for the pending action.
    fn next_label(&self) -> String {
        match self.run.actions.get(self.next) {
            Some(a) => match a.kind {
                stage::ActionKind::Pressure => "Play next: Umbra's move".to_string(),
                _ => format!(
                    "Play next: {}",
                    a.technique.unwrap_or("—")
                ),
            },
            None => "The staged turn is complete".to_string(),
        }
    }
}

/// The Effect layer's glyphs for one figure, as the stage
/// screen's text label: standing primes by name, then the
/// active glyph.
fn glyph_label(frame: &stage::StageFrame, girl: contest::Girl) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (prime, g) in &frame.standing_primes {
        if *g == girl {
            parts.push(format!("◆ {}", prime.name()));
        }
    }
    for (subject, glyph, count) in &frame.glyphs {
        let mine = match subject {
            stage::Subject::Actor | stage::Subject::Target => true,
            stage::Subject::PrimeGirl(f) => f.girl() == girl,
            _ => false,
        };
        if mine && !matches!(glyph, stage::Glyph::Prime(_)) {
            parts.push(format!("✦ ×{count}"));
        }
    }
    parts.join("  ")
}

impl Shell {
    fn slot_path(&self, slot: i32) -> PathBuf {
        self.data_dir.join(format!("slot{slot}.json"))
    }

    fn settings_path(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }

    fn read_slot(&self, slot: i32) -> Option<Game> {
        let text = std::fs::read_to_string(self.slot_path(slot)).ok()?;
        serde_json::from_str(&text).ok()
    }

    fn write_slot(&self, slot: i32) {
        if let Ok(game) = self.game.lock() {
            if let Ok(text) = serde_json::to_string_pretty(&*game) {
                let _ = std::fs::write(self.slot_path(slot), text);
            }
        }
    }

    /// Autosave honors the options toggle and always lands in the
    /// autosave slot.
    fn autosave(&self) {
        let on = self.settings.lock().map(|s| s.autosave).unwrap_or(false);
        if on {
            self.write_slot(AUTOSAVE_SLOT);
        }
    }
}

/// The cue levels from the stored volumes (0–100 in the
/// panel, gains here). SFX rides the master until the panel
/// grows a slider of its own.
fn levels(shell: &Shell) -> Levels {
    let (master, bgm, voice) = shell
        .settings
        .lock()
        .map(|s| (s.master, s.bgm, s.voice))
        .unwrap_or((80, 70, 80));
    Levels {
        master: master as f32 / 100.0,
        bgm: bgm as f32 / 100.0,
        sfx: master as f32 / 100.0,
        voice: voice as f32 / 100.0,
    }
}

/// Drain the core's events into the audio sink as cues. The
/// shell calls this after every verb that can move the state
/// machine; the sink decides what (if anything) is heard.
fn pump(shell: &Shell) {
    let events = shell
        .game
        .lock()
        .map(|mut g| g.take_events())
        .unwrap_or_default();
    if events.is_empty() {
        return;
    }
    let lv = levels(shell);
    if let Ok(mut sink) = shell.sink.lock() {
        for event in &events {
            sink.emit(Cue::from(event), lv);
        }
    }
}

/// The scene-enter cue: fired by the screen flow, not the
/// core (entering a room is the shell's own event).
fn scene_enter(shell: &Shell) {
    if let Ok(mut sink) = shell.sink.lock() {
        sink.emit(Cue::SceneEnter, levels(shell));
    }
}

/// Push the game state into the window. The UI is a pure function
/// of this snapshot plus the options; it keeps no rules of its own.
fn refresh(ui: &AppWindow, shell: &Shell) {
    let Ok(game) = shell.game.lock() else { return };
    let adult = shell.settings.lock().map(|s| s.adult).unwrap_or(true);
    ui.set_faith(game.faith());
    ui.set_faith_max(game.faith_max());
    ui.set_lust(game.lust());
    ui.set_temptation(game.temptation());
    ui.set_vow_label(game.vow().label().into());
    ui.set_can_reswear(game.vow() == logic::Vow::Broken);
    ui.set_reswear_cost(logic::RESWEAR_COST);
    ui.set_share(game.share_umbra());
    ui.set_umbra_base(game.umbra_presence());
    ui.set_vetoed_count(game.vetoed_count() as i32);
    ui.set_day(game.day() as i32);
    match game.pending() {
        // The contracts mechanic is the adult register: with it
        // off in Options, Umbra makes no proposals at all.
        Some(clause) if adult => {
            ui.set_has_proposal(true);
            ui.set_proposal_label(game.pending_label().unwrap_or_default().into());
            ui.set_proposal_text(clause.text().into());
            ui.set_proposal_cost(clause.veto_cost);
            ui.set_proposal_from(
                match clause.proposer {
                    logic::Proposer::Umbra => "A PROPOSAL FROM UMBRA",
                    logic::Proposer::Solenne => "A PROPOSAL FROM SOLENNE",
                    logic::Proposer::World => "A PROPOSAL FROM THE WORLD",
                }
                .into(),
            );
            ui.set_proposal_who(
                match clause.proposer {
                    logic::Proposer::Umbra => "umbra",
                    logic::Proposer::Solenne => "solenne",
                    logic::Proposer::World => "world",
                }
                .into(),
            );
            let mut detail = match clause.track {
                Some(t) => format!(
                    "Signing writes {} marks on the {} path.",
                    clause.value(),
                    t.name()
                ),
                None => "Signing writes no marks.".to_string(),
            };
            let over = game.pending_overage();
            if over > 0 {
                detail += &format!(
                    " Above the envelope: {over} {} paid in the open.",
                    game.denomination()
                );
            }
            if clause.self_play && game.vow().holds() {
                detail += " Her own hands are sworn off: the vow suspends this clause.";
            }
            ui.set_proposal_detail(detail.into());
        }
        _ => ui.set_has_proposal(false),
    }
    let denom = game.denomination();
    let rows: Vec<LedgerRow> = game
        .ledger()
        .iter()
        .enumerate()
        .map(|(i, c)| LedgerRow {
            label: game.ledger_label(i).unwrap_or_default().into(),
            text: c.text().into(),
            struck: c.status == logic::ClauseStatus::Struck,
            suspended: c.status == logic::ClauseStatus::Suspended,
            cost: match game.strike_cost(i) {
                Some(cost) if c.status != logic::ClauseStatus::Struck => {
                    format!("{cost} {denom}").into()
                }
                _ => "".into(),
            },
        })
        .collect();
    ui.set_ledger(ModelRc::new(VecModel::from(rows)));
    let tracks: Vec<TrackRow> = Track::ALL
        .iter()
        .map(|t| {
            let s = game.track(*t);
            TrackRow {
                name: t.name().into(),
                tier: s.tier(),
                marks: s.marks,
                need: s.need,
                investment: s.investment,
                desire: t.desire_line().into(),
                boon: t.boon().into(),
                cost: t.cost().into(),
                act: t.act_name().into(),
                installed: s.installed(),
            }
        })
        .collect();
    ui.set_tracks(ModelRc::new(VecModel::from(tracks)));
    let log_lines: Vec<slint::SharedString> = game
        .log()
        .iter()
        .rev()
        .take(5)
        .map(|l| l.as_str().into())
        .collect();
    ui.set_log_lines(ModelRc::new(VecModel::from(log_lines)));

    // ---- the campaign: the chapter and the party ----
    let chapter = game.chapter();
    ui.set_chapter_label(format!("Chapter {} — {}", chapter.number(), chapter.name()).into());
    ui.set_chapter_intro(chapter.intro_line().into());
    let objectives: Vec<slint::SharedString> = game
        .chapter_objectives()
        .iter()
        .map(|(text, done)| format!("{} {text}", if *done { "✓" } else { "·" }).into())
        .collect();
    ui.set_objectives(ModelRc::new(VecModel::from(objectives)));
    ui.set_can_advance(game.can_advance());
    match game.pending_join() {
        Some(member) => {
            ui.set_join_pending(true);
            ui.set_join_title(
                format!(
                    "{} — {} — waits at the chapter's turning",
                    member.name(),
                    member.role()
                )
                .into(),
            );
            ui.set_join_text(member.join_line().into());
        }
        None => {
            ui.set_join_pending(false);
            ui.set_join_title("".into());
            ui.set_join_text("".into());
        }
    }
    let party: Vec<MemberRow> = Member::ALL
        .iter()
        .map(|m| {
            let s = game.member(*m);
            let (status, detail) = match s.status {
                MemberStatus::Present => (
                    "at her post".to_string(),
                    format!(
                        "{} · her lesson, when she is sworn: {}",
                        m.post(),
                        m.lesson_name()
                    ),
                ),
                MemberStatus::Active => (
                    "fielded".to_string(),
                    format!(
                        "{} · neglect {} rest(s) · equity {} share(s){}",
                        m.lesson_name(),
                        s.neglect,
                        s.equity,
                        if s.dreamed {
                            ""
                        } else {
                            " · her first-night dream has not come"
                        }
                    ),
                ),
                MemberStatus::Benched => (
                    if s.announced {
                        "benched — recompense announced".to_string()
                    } else {
                        "benched".to_string()
                    },
                    format!(
                        "{} · neglect {} rest(s) · equity {} share(s) · the bench accrues",
                        m.lesson_name(),
                        s.neglect,
                        s.equity
                    ),
                ),
            };
            MemberRow {
                name: m.name().into(),
                role: m.role().into(),
                status: status.into(),
                lesson: m.lesson_name().into(),
                detail: detail.into(),
                erosion: s.erosion,
                joined: s.status != MemberStatus::Present,
                active: s.status == MemberStatus::Active,
                can_act: s.status == MemberStatus::Active
                    && s.dreamed
                    && s.last_act_day != game.day(),
                attended: s.last_attend_day == game.day(),
                act_label: m.verb_name().into(),
            }
        })
        .collect();
    ui.set_party(ModelRc::new(VecModel::from(party)));
    match game.ending() {
        Some(ending) => {
            ui.set_campaign_complete(true);
            ui.set_can_conclude(false);
            ui.set_ending_label(
                format!(
                    "Filed by the chronicle: {}. The nights continue.",
                    ending.name()
                )
                .into(),
            );
        }
        None => {
            ui.set_campaign_complete(false);
            match game.ending_available() {
                Some(ending) => {
                    ui.set_can_conclude(true);
                    ui.set_ending_label(
                        format!(
                            "Depth offers an ending: {}. {}",
                            ending.name(),
                            ending.line()
                        )
                        .into(),
                    );
                }
                None => {
                    ui.set_can_conclude(false);
                    ui.set_ending_label("".into());
                }
            }
        }
    }
}

/// Refresh the save-slot panel and the title's Continue gate.
fn scan_slots(ui: &AppWindow, shell: &Shell) {
    let mut any = false;
    let rows: Vec<SlotRow> = (1..=SLOT_COUNT)
        .map(|slot| match shell.read_slot(slot) {
            Some(game) => {
                any = true;
                SlotRow {
                    title: format!("Slot {slot} — Day {}", game.day()).into(),
                    detail: format!(
                        "{} chapter · {} clause(s) in force · Umbra {}% · Faith ◆{}/{}",
                        game.chapter().name(),
                        game.live_clause_count(),
                        game.share_umbra(),
                        game.faith(),
                        game.faith_max()
                    )
                    .into(),
                    exists: true,
                }
            }
            None => SlotRow {
                title: format!("Slot {slot} — Empty").into(),
                detail: "No night recorded.".into(),
                exists: false,
            },
        })
        .collect();
    ui.set_slots(ModelRc::new(VecModel::from(rows)));
    ui.set_has_save(any);
}

/// Set the dialogue line, honoring the text-speed option: the
/// typewriter in the tick reveals it; Fast lands it whole.
fn set_line(ui: &AppWindow, shell: &Shell, speaker: Speaker, text: &str) {
    ui.set_speaker(
        match speaker {
            Speaker::Solenne => "Solenne",
            Speaker::Umbra => "Umbra",
        }
        .into(),
    );
    if let Ok(mut full) = shell.full_line.lock() {
        *full = text.to_string();
    }
    let whole = shell
        .settings
        .lock()
        .map(|s| s.chars_per_tick() == usize::MAX)
        .unwrap_or(false);
    let shown = if whole { text.chars().count() } else { 0 };
    if let Ok(mut reveal) = shell.reveal.lock() {
        *reveal = shown;
    }
    ui.set_line(text.chars().take(shown).collect::<String>().into());
}

/// Bind the session's sink. Default: the real playback
/// backend over the default output device (which degrades
/// to counted silence when no device can be opened).
/// `MOONDEEP_SILENT` binds [`SilentSink`] instead — the
/// explicit silent posture for headless runs and tests,
/// where the cue log is the evidence and no sound may be
/// made at all.
fn bind_sink() -> Box<dyn Sink + Send> {
    if std::env::var_os("MOONDEEP_SILENT").is_some() {
        Box::new(SilentSink::new())
    } else {
        Box::new(PlaybackSink::open())
    }
}

/// Run the shell until the window closes. `data_dir` roots the
/// save slots and the options file.
pub fn run(data_dir: PathBuf) -> Result<(), slint::PlatformError> {
    let _ = std::fs::create_dir_all(&data_dir);
    // The gate decision is made before anything else exists:
    // no valid attestation on record, the gate is the first
    // screen — restored saves included (architecture doc).
    let gate_needed = gate::gate_required(&data_dir);
    let settings = Settings::load(&data_dir.join("settings.json"));
    let shell = Arc::new(Shell {
        game: Mutex::new(Game::new()),
        settings: Mutex::new(settings),
        sink: Mutex::new(bind_sink()),
        data_dir,
        slots_mode: Mutex::new(SLOTS_LOAD),
        slots_from: Mutex::new(SCREEN_TITLE),
        full_line: Mutex::new(String::new()),
        reveal: Mutex::new(0),
        ident_ticks: Mutex::new(0),
        subspace_day: Mutex::new(0),
        stage: Mutex::new(None),
        rep: Mutex::new(None),
    });
    let touch = Arc::new(Mutex::new(Touch::default()));
    let started = Instant::now();

    let ui = AppWindow::new()?;
    // G-L1: the moonwell chamber level-record loads before the
    // first frame (DESIGN section 8(d)). On success the level
    // path engages for the scene that carries the record and
    // screen 4 stages the composed scene; on refusal the level
    // path stays off — the static bg.jpg route is untouched —
    // and the refusal is surfaced by name on screen 4, never
    // silently dropped (DESIGN section 8(c)).
    match level::shipped_plan() {
        Ok(plan) => {
            ui.set_level_active(true);
            for f in &plan.figures {
                if f.id == "moondeep:solenne" {
                    ui.set_level_solenne_x(f.anchor_x as f32);
                }
                if f.id == "moondeep:umbra" {
                    ui.set_level_umbra_x(f.anchor_x as f32);
                }
            }
            ui.set_level_status(format!("level {}", plan.record_id).into());
        }
        Err(r) => {
            ui.set_level_active(false);
            ui.set_level_status(format!("level refused: {r}").into());
        }
    }
    ui.set_gate_heading(gate::GATE_HEADING.into());
    ui.set_gate_body(gate::gate_body().into());
    ui.set_gate_confirm_label(gate::GATE_CONFIRM_LABEL.into());
    ui.set_gate_decline_label(gate::GATE_DECLINE_LABEL.into());
    ui.set_screen(if gate_needed {
        SCREEN_GATE
    } else {
        SCREEN_IDENT
    });
    if let Ok(s) = shell.settings.lock() {
        ui.set_master_vol(s.master as f32);
        ui.set_bgm_vol(s.bgm as f32);
        ui.set_voice_vol(s.voice as f32);
        ui.set_text_speed(s.text_speed);
        ui.set_opt_autosave(s.autosave);
        ui.set_opt_adult(s.adult);
        ui.set_opt_reduced_motion(s.reduced_motion);
        ui.global::<MotionSettings>()
            .set_reduced_motion(s.reduced_motion);
    }
    refresh(&ui, &shell);
    scan_slots(&ui, &shell);

    // ---- the animation clock: ident timing, breathing, sway,
    // blink, pendulum, trance, and the dialogue typewriter. One
    // 50 ms tick drives every living motion. ----
    let timer = Timer::default();
    {
        let weak = ui.as_weak();
        let shell = Arc::clone(&shell);
        let touch = Arc::clone(&touch);
        timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
            let Some(ui) = weak.upgrade() else { return };
            let t = started.elapsed().as_secs_f32();
            // The ident plays for ~2.4 s, or until tapped.
            if ui.get_screen() == SCREEN_IDENT {
                let ticks = shell
                    .ident_ticks
                    .lock()
                    .map(|mut n| {
                        *n += 1;
                        *n
                    })
                    .unwrap_or(0);
                if ticks >= 48 {
                    ui.set_screen(SCREEN_TITLE);
                }
            }
            let holding = touch.lock().map(|tc| tc.holding).unwrap_or(false);
            // Trance: rises while held (~2.5 s to full), ebbs after.
            let trance = if holding {
                (ui.get_trance() + 0.02).min(1.0)
            } else {
                (ui.get_trance() - 0.03).max(0.0)
            };
            ui.set_trance(trance);
            // Subspace: the first tick a hold completes each
            // day, the core hears of it — the vow prices the
            // entry (logic::Game::enter_subspace).
            if trance >= 0.99 {
                let day = shell.game.lock().map(|g| g.day()).unwrap_or(0);
                let fresh = shell
                    .subspace_day
                    .lock()
                    .map(|mut d| {
                        if *d != day {
                            *d = day;
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if fresh {
                    if let Ok(mut g) = shell.game.lock() {
                        g.enter_subspace();
                    }
                    pump(&shell);
                }
            }
            // Breathing: a slow swell; sway: a gentle rock.
            ui.set_breath((t * std::f32::consts::TAU / 4.2).sin() * 0.5 + 0.5);
            ui.set_sway_deg((t * std::f32::consts::TAU / 7.0).sin() * 0.55);
            // The pendulum wakes with the trance and swings wider.
            ui.set_pendulum_deg((t * std::f32::consts::TAU / 1.6).sin() * 16.0 * trance);
            // Blink: shut for ~150 ms every ~3.4 s.
            ui.set_blinking((t % 3.4) / 3.4 < 0.045);
            // Typewriter: reveal the current line at the set speed.
            if let (Ok(full), Ok(mut reveal)) = (shell.full_line.lock(), shell.reveal.lock()) {
                let total = full.chars().count();
                if *reveal < total {
                    let step = shell
                        .settings
                        .lock()
                        .map(|s| s.chars_per_tick())
                        .unwrap_or(3);
                    *reveal = (*reveal + step).min(total);
                    ui.set_line(full.chars().take(*reveal).collect::<String>().into());
                }
            }
            // The contest stage (screen 6): the same clock
            // performs the current script, one frame per tick.
            if ui.get_screen() == SCREEN_CONTEST {
                if let Ok(mut slot) = shell.stage.lock() {
                    if let Some(session) = slot.as_mut() {
                        if session.player.performing() {
                            session.player.advance();
                        }
                        if let Some(frame) = session.player.current() {
                            // Master-px roots → screen px at
                            // the stage's figure scale.
                            let k = 0.22f32;
                            for (girl, state) in &frame.figures {
                                let body_rot = state
                                    .layer(playback::LayerKind::Body)
                                    .map(|t| t.rotation_deg)
                                    .unwrap_or(0.0);
                                match girl {
                                    contest::Girl::Solenne => {
                                        ui.set_stage_sol_dx(state.root[0] * k);
                                        ui.set_stage_sol_dy(state.root[1] * k);
                                        ui.set_stage_sol_rot(body_rot);
                                        ui.set_stage_sol_glyph(
                                            glyph_label(&frame, *girl).into(),
                                        );
                                    }
                                    contest::Girl::Wrenna => {
                                        ui.set_stage_wren_dx(state.root[0] * k);
                                        ui.set_stage_wren_dy(state.root[1] * k);
                                        ui.set_stage_wren_rot(body_rot);
                                        ui.set_stage_wren_glyph(
                                            glyph_label(&frame, *girl).into(),
                                        );
                                    }
                                    _ => {}
                                }
                            }
                            ui.set_stage_umbra_rot(frame.umbra_rot);
                            let umbra_glyph = frame
                                .glyphs
                                .iter()
                                .find(|(s, _, _)| {
                                    matches!(s, stage::Subject::Umbra | stage::Subject::Stage)
                                })
                                .map(|(_, g, _)| match g {
                                    stage::Glyph::Telegraph => "◆ telegraphed",
                                    stage::Glyph::Fixation => "◆ fixation",
                                    _ => "◆",
                                })
                                .unwrap_or("");
                            ui.set_stage_umbra_glyph(umbra_glyph.into());
                            if let Some(citation) = &frame.citation {
                                ui.set_stage_citation(citation.clone().into());
                            }
                            ui.set_stage_phase(
                                frame
                                    .phase
                                    .map(|p| p.name())
                                    .unwrap_or("—")
                                    .into(),
                            );
                            ui.set_stage_busy(session.player.input_locked());
                        }
                    }
                }
            }
        });
    }

    // ---- screen flow ----

    // The gate's two exits: attest (persist, proceed to the
    // ident) or decline (leave cleanly — no content was ever
    // reached, and nothing is written).
    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_gate_confirm(move || {
            let Some(ui) = weak.upgrade() else { return };
            gate::confirm(&shell.data_dir);
            ui.set_screen(SCREEN_IDENT);
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_gate_decline(move || {
            let Some(ui) = weak.upgrade() else { return };
            let _ = ui.hide();
            let _ = slint::quit_event_loop();
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_ident_skip(move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_screen() == SCREEN_IDENT {
                ui.set_screen(SCREEN_TITLE);
            }
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_new_game(move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut game) = shell.game.lock() {
                *game = Game::new();
            }
            refresh(&ui, &shell);
            pump(&shell);
            scene_enter(&shell);
            set_line(
                &ui,
                &shell,
                Speaker::Solenne,
                "The moonwell, again. She is already here — I can feel the ink drying.",
            );
            shell.autosave();
            scan_slots(&ui, &shell);
            ui.set_screen(SCREEN_SCENE);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_open_slots(move |mode| {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut m) = shell.slots_mode.lock() {
                *m = mode;
            }
            if let Ok(mut f) = shell.slots_from.lock() {
                *f = ui.get_screen();
            }
            ui.set_slots_mode(mode);
            ui.set_slot_status("".into());
            scan_slots(&ui, &shell);
            ui.set_screen(SCREEN_SLOTS);
        });
    }

    {
        let weak = ui.as_weak();
        let shell = Arc::clone(&shell);
        ui.on_slots_back(move || {
            let Some(ui) = weak.upgrade() else { return };
            let from = shell.slots_from.lock().map(|f| *f).unwrap_or(SCREEN_TITLE);
            ui.set_screen(from);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_pick_slot(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let slot = index + 1;
            let mode = shell.slots_mode.lock().map(|m| *m).unwrap_or(SLOTS_LOAD);
            if mode == SLOTS_SAVE {
                shell.write_slot(slot);
                scan_slots(&ui, &shell);
                let summary = shell
                    .read_slot(slot)
                    .map(|g| {
                        format!(
                            "Saved — Day {} · {} clause(s) in force.",
                            g.day(),
                            g.live_clause_count()
                        )
                    })
                    .unwrap_or_else(|| "Save failed.".to_string());
                ui.set_slot_status(summary.into());
            } else if let Some(loaded) = shell.read_slot(slot) {
                let day = loaded.day();
                if let Ok(mut game) = shell.game.lock() {
                    *game = loaded;
                }
                refresh(&ui, &shell);
                pump(&shell);
                scene_enter(&shell);
                set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!("Day {day} — the night resumes where the ink dried."),
                );
                ui.set_screen(SCREEN_SCENE);
            } else {
                ui.set_slot_status("That slot is empty.".into());
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_open_options(move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.set_screen(SCREEN_OPTIONS);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_options_back(move || {
            let Some(ui) = weak.upgrade() else { return };
            // Harvest the panel: the options take effect as it
            // closes, and persist beside the slots.
            if let Ok(mut s) = shell.settings.lock() {
                s.master = ui.get_master_vol().round() as i32;
                s.bgm = ui.get_bgm_vol().round() as i32;
                s.voice = ui.get_voice_vol().round() as i32;
                s.text_speed = ui.get_text_speed();
                s.autosave = ui.get_opt_autosave();
                s.adult = ui.get_opt_adult();
                s.reduced_motion = ui.get_opt_reduced_motion();
                s.save(&shell.settings_path());
            }
            ui.global::<MotionSettings>()
                .set_reduced_motion(ui.get_opt_reduced_motion());
            if !ui.get_opt_adult() {
                ui.set_card_open(false);
            }
            refresh(&ui, &shell);
            ui.set_screen(SCREEN_TITLE);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_title_return(move || {
            let Some(ui) = weak.upgrade() else { return };
            scan_slots(&ui, &shell);
            ui.set_screen(SCREEN_TITLE);
        });
    }

    // ---- the contest stage (screen 6) ----

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_stage_open(move || {
            let Some(ui) = weak.upgrade() else { return };
            let reduced = shell
                .settings
                .lock()
                .map(|s| s.reduced_motion)
                .unwrap_or(false);
            let session = StageSession::new(reduced);
            ui.set_stage_next_label(session.next_label().into());
            ui.set_stage_status(
                "The staged turn: Vow of the Guard · Tend · Oath's Answer · Umbra's move.".into(),
            );
            ui.set_stage_citation("".into());
            if let Ok(mut slot) = shell.stage.lock() {
                *slot = Some(session);
            }
            ui.set_screen(SCREEN_CONTEST);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_stage_next(move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut slot) = shell.stage.lock() {
                if let Some(session) = slot.as_mut() {
                    // Input lock (§3.4b): a performing script
                    // accepts only the skip control.
                    if session.player.input_locked() {
                        return;
                    }
                    if let (Some(action), Some(script)) = (
                        session.run.actions.get(session.next).cloned(),
                        session.scripts.get(session.next).cloned(),
                    ) {
                        session.player = stage::StagePlayer::new(
                            session.player.ctx().clone(),
                            session.clock0,
                        );
                        session.clock0 += script.total_frames();
                        session.player.start(action, script);
                        session.next += 1;
                        ui.set_stage_next_label(session.next_label().into());
                        ui.set_stage_busy(true);
                    }
                }
            }
        });
    }

    {
        let shell = Arc::clone(&shell);
        ui.on_stage_skip(move || {
            if let Ok(mut slot) = shell.stage.lock() {
                if let Some(session) = slot.as_mut() {
                    session.player.skip();
                }
            }
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_stage_back(move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut slot) = shell.stage.lock() {
                *slot = None;
            }
            ui.set_screen(SCREEN_TITLE);
        });
    }


    // ---- the Repertoire (screen 7, alt structure SPEC §8) ----

    fn rep_refresh(ui: &AppWindow, shell: &Shell) {
        let Ok(slot) = shell.rep.lock() else { return };
        let Some(sess) = slot.as_ref() else { return };
        let camp = &sess.camp;
        if ui.get_rep_view() == 1 {
            // Hub deck screen: deck, collection, live legality.
            let deck_refs = camp.deck_ids();
            let total = repertoire::validate_deck(&deck_refs, &camp.collection_refs(), camp.capacity);
            let mut lines = vec![
                format!("Deck ({} cards) — Capacity total {} / {}", deck_refs.len(),
                    deck_refs.iter().map(|id| repertoire::card_by_id(id).map(|c| c.price).unwrap_or(0)).sum::<u32>(), camp.capacity),
                match &total { Ok(_) => "Legality: LEGAL".to_string(), Err(e) => format!("Legality: REFUSED — {}", e.name()) },
                format!("Marks {} · Boon {} · Bane {} · Transformed {} · Outcome unlocked {}",
                    camp.marks, camp.boon_available, camp.bane_imposed, camp.transformed, camp.outcome_unlocked),
                format!("Passives owned [{}] · equipped [{}] · keepsake budget {} (F-8: equipped passives bite in battle; unequipped are inert)",
                    camp.passives_owned.join(", "), camp.passives_equipped.join(", "), camp.keepsake_budget),
                "— In deck —".to_string(),
            ];
            for id in &camp.deck { lines.push(format!("  {id}")); }
            lines.push("— Collection (owned) —".to_string());
            for (id, n) in &camp.collection { lines.push(format!("  {id} x{n}")); }
            ui.set_rep_lines(ModelRc::new(VecModel::from(
                lines.iter().map(|l| l.as_str().into()).collect::<Vec<slint::SharedString>>())));
            ui.set_rep_status("Repertoire — the hub. The deck is authored here; encounters are where it is read.".into());
            return;
        }
        let Some(b) = sess.battle.as_ref() else { return };
        let intent = b.intent();
        let registers: Vec<String> = b.statuses.iter()
            .filter_map(|s| s.register().map(|r| format!("{} [{}]", s.id(), r))).collect();
        ui.set_rep_status(format!(
            "{} · Turn {} · Resolve {} · Need {} · Breath {} · {} charges {} / {} · Flourish {} · Momentum {}\nUmbra intent (face-up): {} — Need +{}{} · Phase {}\nFinal pressure (telegraphed from turn 1): {}\nSolenne carries: {}",
            b.def.id, b.turn, b.resolve.max(0), b.need, b.breath,
            repertoire::CHARGE_FAMILY, b.charges, repertoire::CHARGE_CAP, b.flourish, b.momentum,
            intent.name, intent.need, if intent.raw { " RAW (skips Ward)" } else { "" }, b.phase,
            if b.def.final_pressure > 0 { format!("on the winning Resolution, Need rises to at least {}", b.def.final_pressure) } else { "none".to_string() },
            if registers.is_empty() { "no status".to_string() } else { registers.join(", ") }).into());
        let hand: Vec<slint::SharedString> = b.hand.iter().enumerate().map(|(i, id)| {
            let d = repertoire::card_by_id(id).unwrap();
            format!("{} · {} Breath\n{:?}", d.name, b.effective_cost(i), d.category).into()
        }).collect();
        ui.set_rep_hand(ModelRc::new(VecModel::from(hand)));
    }

    fn rep_after_verb(ui: &AppWindow, shell: &Arc<Shell>) {
        // Terminal battles write marks at Resolution only (SPEC 3.3),
        // persist, and route the outcome by Resolution class (S5).
        let mut outcome: Option<String> = None;
        if let Ok(mut slot) = shell.rep.lock() {
            if let Some(sess) = slot.as_mut() {
                let terminal = sess.battle.as_ref().map(|b| b.state).unwrap_or(repertoire::BattleState::Ongoing);
                if terminal != repertoire::BattleState::Ongoing && !sess.resolved {
                    sess.resolved = true;
                    let need = sess.battle.as_ref().map(|b| b.need).unwrap_or(0);
                    let reward = sess.battle.as_ref().and_then(|b| b.def.reward_card);
                    let crossed = sess.camp.apply_resolution(terminal, need, reward);
                    let class = repertoire::resolution_class(terminal, need);
                    if let Some((base, scene, loss)) = repertoire::outcome_route(class) {
                        outcome = Some(format!(
                            "Resolution {:?} — outcome routed: {base} + {scene}{} · thresholds crossed: {}",
                            class, if loss { " · LOSS REGISTER (§7.2c)" } else { "" },
                            if crossed.is_empty() { "none".to_string() } else { crossed.join(", ") }));
                    }
                    let _ = sess.camp.save(&shell.data_dir.join("alt_campaign.json"));
                }
            }
        }
        if let Some(line) = outcome {
            ui.set_rep_citation(line.into());
            if let Ok(mut sink) = shell.sink.lock() {
                repertoire::fire_cue(&mut **sink, Cue::Sign);
            }
        }
        rep_refresh(ui, shell);
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_open(move || {
            let Some(ui) = weak.upgrade() else { return };
            // Corrupt alt state re-prompts with a fresh campaign (S7).
            let camp = repertoire::AltCampaign::load(&shell.data_dir.join("alt_campaign.json"))
                .unwrap_or_else(repertoire::AltCampaign::fresh);
            let mut sess = RepSession { camp, battle: None, resolved: false };
            sess.start_battle();
            if let Ok(mut slot) = shell.rep.lock() { *slot = Some(sess); }
            ui.set_rep_view(0);
            ui.set_rep_citation("".into());
            rep_refresh(&ui, &shell);
            ui.set_screen(SCREEN_REPERTOIRE);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_play(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let mut citation: Option<String> = None;
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() {
                    if let Some(b) = sess.battle.as_mut() {
                        match b.play(index as usize, false) {
                            Ok(a) => citation = Some(a.citation),
                            Err(e) => citation = Some(format!("Refused: {}", e.name())),
                        }
                    }
                }
            }
            if let Ok(mut sink) = shell.sink.lock() {
                repertoire::fire_cue(&mut **sink, Cue::Sign);
            }
            if let Some(c) = citation { ui.set_rep_citation(c.into()); }
            rep_after_verb(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_end(move || {
            let Some(ui) = weak.upgrade() else { return };
            let mut citation: Option<String> = None;
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() {
                    if let Some(b) = sess.battle.as_mut() {
                        match b.end_turn() {
                            Ok(a) => citation = Some(a.citation),
                            Err(e) => citation = Some(format!("Refused: {}", e.name())),
                        }
                    }
                }
            }
            if let Ok(mut sink) = shell.sink.lock() {
                repertoire::fire_cue(&mut **sink, Cue::DayTurn);
            }
            if let Some(c) = citation { ui.set_rep_citation(c.into()); }
            rep_after_verb(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_set_view(move |view| {
            let Some(ui) = weak.upgrade() else { return };
            ui.set_rep_view(view);
            rep_refresh(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_equip(move || {
            let Some(ui) = weak.upgrade() else { return };
            // Hub choice (F-8): toggle the slice passive's equip
            // through the keepsake budget; refusal is by name.
            let mut note: Option<String> = None;
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() {
                    let id = repertoire::PASSIVE_BOON_ID;
                    if sess.camp.passives_equipped.iter().any(|p| p == id) {
                        sess.camp.unequip_passive(id);
                        note = Some(format!("Passive {id} unequipped — inert until re-equipped."));
                    } else {
                        match sess.camp.equip_passive(id) {
                            Ok(()) => note = Some(format!("Passive {id} equipped (keepsake) — it bites in the next battle.")),
                            Err(e) => note = Some(format!("Equip refused: {e}")),
                        }
                    }
                    let _ = sess.camp.save(&shell.data_dir.join("alt_campaign.json"));
                }
            }
            if let Some(n) = note { ui.set_rep_citation(n.into()); }
            rep_refresh(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_add(move |_| {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() {
                    // Add the first owned card not already at owned count in deck.
                    let spare = sess.camp.collection.iter().find(|(id, n)| {
                        sess.camp.deck.iter().filter(|d| *d == id).count() < *n as usize
                    }).map(|(id, _)| id.clone());
                    if let Some(id) = spare { sess.camp.deck.push(id); }
                    let _ = sess.camp.save(&shell.data_dir.join("alt_campaign.json"));
                }
            }
            rep_refresh(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_remove(move |_| {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() {
                    sess.camp.deck.pop();
                    let _ = sess.camp.save(&shell.data_dir.join("alt_campaign.json"));
                }
            }
            rep_refresh(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rep_next(move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(mut slot) = shell.rep.lock() {
                if let Some(sess) = slot.as_mut() { sess.start_battle(); }
            }
            ui.set_rep_view(0);
            ui.set_rep_citation("".into());
            rep_refresh(&ui, &shell);
        });
    }

    // ---- scene input ----

    {
        let touch = Arc::clone(&touch);
        ui.on_hold_changed(move |pressed| {
            if let Ok(mut tc) = touch.lock() {
                tc.holding = pressed;
                if pressed {
                    tc.press_started = Some(Instant::now());
                } else if let Some(since) = tc.press_started.take() {
                    tc.last_hold = Some((Instant::now(), since.elapsed()));
                }
            }
        });
    }

    {
        let shell = Arc::clone(&shell);
        let touch = Arc::clone(&touch);
        let weak = ui.as_weak();
        ui.on_tapped(move || {
            let Some(ui) = weak.upgrade() else { return };
            // A press-and-hold is a trance, not a tap: swallow the
            // click a long hold produces when the finger lifts. The
            // trance level is the ordering-proof witness — the click
            // can be dispatched before the held-change callback that
            // records the hold, but it cannot precede the deepening.
            if ui.get_trance() > 0.15 {
                return;
            }
            if let Ok(mut tc) = touch.lock() {
                if let Some((ended, held_for)) = tc.last_hold {
                    if ended.elapsed() < Duration::from_millis(400)
                        && held_for > Duration::from_millis(600)
                    {
                        tc.last_hold = None;
                        return;
                    }
                }
            }
            let Ok(mut g) = shell.game.lock() else { return };
            let (speaker, line) = g.tap();
            drop(g);
            set_line(&ui, &shell, speaker, line);
            refresh(&ui, &shell);
            pump(&shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_rest(move || {
            let Some(ui) = weak.upgrade() else { return };
            let (day, scene) = if let Ok(mut g) = shell.game.lock() {
                g.rest();
                (g.day(), g.take_scene_line())
            } else {
                return;
            };
            match scene {
                // The night had its own event — a dream, a
                // telegraphed recompense, a collection. It
                // speaks instead of the stock line.
                Some(line) => set_line(&ui, &shell, Speaker::Solenne, &line),
                None => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!(
                        "Day {day}. I rested at the well's edge — she let me. That worries me more."
                    ),
                ),
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_sign(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| g.sign());
            match result {
                Ok(Ok(label)) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!("Signed. {label} is law now — her law, written in my hand."),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            ui.set_card_open(false);
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_veto(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| g.veto());
            match result {
                Ok(Ok(())) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    "No. — The word costs me, and buys me. She withdraws… to ask again.",
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            ui.set_card_open(false);
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_strike(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| g.strike(index as usize));
            match result {
                Ok(Ok(())) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    "Struck. The ink lifts like it was never sworn — read the numbers now.",
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    // ---- the Body & Tracks wheel verbs ----

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_practice(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(track) = Track::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.practice(track));
            match result {
                Ok(Ok(vented)) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!(
                        "{} — the {} path breathes out. {vented} of pressure, gone the only way it goes.",
                        track.act_name(),
                        track.name()
                    ),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_invest(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(track) = Track::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.invest(track));
            match result {
                Ok(Ok(())) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!(
                        "Invested in the {} path. Lust spent is marks written — the ledger remembers what the act was.",
                        track.name()
                    ),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_purify(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(track) = Track::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.purify(track));
            match result {
                Ok(Ok(burned)) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!(
                        "Purified: {burned} marks burned off the {} ledger. The need stays — purification is not relief.",
                        track.name()
                    ),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_reswear(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| g.reswear());
            match result {
                Ok(Ok(())) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    "Sworn again. The church charged double, and she paid it gladly.",
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    // ---- the campaign verbs ----

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_accept_join(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| {
                let member = g.accept_join()?;
                Ok::<_, logic::GameError>((member, g.take_scene_line()))
            });
            match result {
                Ok(Ok((member, scene))) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &scene.unwrap_or_else(|| {
                        format!(
                            "{} is sworn. The party is larger, and so is the ledger.",
                            member.name()
                        )
                    }),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_advance_chapter(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| {
                let chapter = g.advance_chapter()?;
                Ok::<_, logic::GameError>((chapter, g.take_scene_line()))
            });
            match result {
                Ok(Ok((chapter, scene))) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &scene.unwrap_or_else(|| chapter.intro_line().to_string()),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_member_act(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(member) = Member::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.member_act(member));
            match result {
                Ok(Ok(line)) => set_line(&ui, &shell, Speaker::Solenne, &line),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_attend(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(member) = Member::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.attend(member));
            match result {
                Ok(Ok(())) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &format!(
                        "{} is attended to — her share, in the open, where she can see it entered.",
                        member.name()
                    ),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_swap_member(move |index| {
            let Some(ui) = weak.upgrade() else { return };
            let Some(member) = Member::ALL.get(index as usize).copied() else {
                return;
            };
            let result = shell.game.lock().map(|mut g| g.swap_member(member));
            match result {
                Ok(Ok(())) => {
                    let status = shell
                        .game
                        .lock()
                        .map(|g| g.member(member).status)
                        .unwrap_or(MemberStatus::Present);
                    set_line(
                        &ui,
                        &shell,
                        Speaker::Solenne,
                        &match status {
                            MemberStatus::Active => format!("{} is fielded. The roster is decided for this cycle.", member.name()),
                            MemberStatus::Benched => format!("{} takes the bench. What the bench accrues, it accrues in the open.", member.name()),
                            MemberStatus::Present => "The roster stands.".to_string(),
                        },
                    );
                }
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    {
        let shell = Arc::clone(&shell);
        let weak = ui.as_weak();
        ui.on_conclude_ending(move || {
            let Some(ui) = weak.upgrade() else { return };
            let result = shell.game.lock().map(|mut g| {
                let ending = g.conclude_ending()?;
                Ok::<_, logic::GameError>((ending, g.take_scene_line()))
            });
            match result {
                Ok(Ok((ending, scene))) => set_line(
                    &ui,
                    &shell,
                    Speaker::Solenne,
                    &scene.unwrap_or_else(|| ending.line().to_string()),
                ),
                Ok(Err(e)) => set_line(&ui, &shell, Speaker::Solenne, &format!("{e}")),
                Err(_) => return,
            }
            refresh(&ui, &shell);
            pump(&shell);
            shell.autosave();
            scan_slots(&ui, &shell);
        });
    }

    let result = ui.run();
    drop(timer);
    result
}

/// Android entry point (NativeActivity). The activity loads this
/// library and calls `android_main`; Slint's backend owns the
/// window from there. Save slots and options live in the app's
/// private data path.
///
/// The item-level allow is the crate's one unsafe surface: the FFI
/// entry point itself. In edition 2024 the `unsafe_code` lint also
/// covers the `#[unsafe(no_mangle)]` attribute that exports it.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/moondeep"));
    slint::android::init(app).expect("slint android backend init");
    let _ = run(data_dir);
}
