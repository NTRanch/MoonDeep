//! The battle presentation layer (battle-presentation spec
//! `moondeep-battle-presentation/1`, tranche 1).
//!
//! The card deck is the decision layer and stays it: cards are
//! chosen, priced, and resolved by [`crate::contest`] exactly
//! as before. This module is a *renderer of outcomes*: at the
//! moment a contest verb resolves, its output is wrapped into
//! a [`ResolvedAction`], and [`script_for`] — a pure function —
//! turns that record into a [`PresentationScript`]: an ordered
//! list of [`StageCue`]s in the six-phase grammar (Anticipation
//! → Travel → Contact → Reaction → Recovery → Settle).
//!
//! One-way causality is structural, not promised: nothing here
//! takes `&mut Contest`, the presentation layer holds no RNG
//! at all (so it can consume zero draws from the contest's
//! SplitMix64 stream), and scripts are pure functions of
//! (action, context) — same inputs, byte-identical script.
//!
//! Spectacle exclusion (spec §7 / S1–S7) is by construction:
//! there is no particle, flash, shake, speed-ramp, glyph-burst,
//! grade-shift, or stinger type anywhere in this module.
//! Impact is carried by the Effect layer (glyphs local to a
//! figure), figure-local transforms, and hitstop — never by a
//! full-frame flash (OE-1b). Phase floors in [`Params`] are
//! law for any retune, including the Kotama grammar fills
//! (spec §6.1 slots K-BG-01…09 — filled by the 2026-12-01
//! fold-in addendum; the values below are the fold-in's
//! values of record).

use std::fmt;

use crate::contest::{
    ChainEvent, ChainTier, ContestState, Family, Girl, OpposingMove, Prime,
};
use crate::playback::{self, FrameState, LayerKind};

/// The clip key rate every duration in this module counts in
/// (spec §5: frames at the 24 fps clip rate).
pub const CLIP_FPS: f32 = 24.0;

/// The §6.2 parameter table of record (estate-derived values
/// in force). Floors and caps are law for any retune from any
/// source, Kotama fills included (spec §6.1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Params {
    /// P-ANT: Anticipation duration, all classes.
    pub anticipation: u32,
    /// P-ESC: Anticipation of a Detonate per-primer pass.
    pub anticipation_compressed: u32,
    /// Travel duration (default staging; §5.1).
    pub travel: u32,
    /// P-CON: Contact frames at the moment of effect.
    pub contact: u32,
    /// P-HIT: hitstop at Contact; +`hitstop_per_tier` per
    /// Detonate tier above I; `hitstop_fixation` for
    /// fixation-class Pressure.
    pub hitstop: u32,
    /// P-HIT escalation per tier above I.
    pub hitstop_per_tier: u32,
    /// P-TEL: fixation-class Pressure hitstop.
    pub hitstop_fixation: u32,
    /// Reaction duration (default); `reaction_fixation` for
    /// fixation-class Pressure (P-TEL).
    pub reaction: u32,
    /// P-TEL: fixation-class Pressure Reaction duration.
    pub reaction_fixation: u32,
    /// P-REC: Recovery duration.
    pub recovery: u32,
    /// P-SET: Settle / readability hold. The floor is law:
    /// never below [`SETTLE_FLOOR`] under any retune.
    pub settle: u32,
    /// P-PUNCH: peak root offset toward target at Travel, px.
    /// Scale punch is 1.00 — none (spec §6.2).
    pub punch_px: f32,
    /// Resolution (Won): Settle extension (spec §5.2).
    pub resolution_settle_bonus: u32,
}

/// The values of record: §6.2's estate-derived table as
/// retuned by the Kotama grammar fold-in (spec addendum,
/// 2026-12-01; `GRAMMAR-FOLDIN-RECORD.md`). Kotama's phase
/// medians, measured at its 30 fps sample rate, convert to
/// this module's 24 fps clock at x0.8: anticipation 30f ->
/// 24f, recovery 38f -> 30f, enemy Hit reaction 54f -> 43f,
/// boss Hit split 40/40/23f -> 82f (the fixation-class
/// Reaction). The compressed pass keeps the in-force 1:2
/// ratio to P-ANT (3f of 6f -> 12f of 24f). Constants the
/// grammar carries no datum for (P-CON under its 1-4f cap,
/// P-HIT, P-PUNCH, P-SET, Travel) keep their §6.2 values;
/// every divergence is recorded in the addendum, not hidden
/// here.
pub const PARAMS: Params = Params {
    anticipation: 24,
    anticipation_compressed: 12,
    travel: 4,
    contact: 2,
    hitstop: 3,
    hitstop_per_tier: 2,
    hitstop_fixation: 5,
    reaction: 43,
    reaction_fixation: 82,
    recovery: 30,
    settle: 12,
    punch_px: 24.0,
    resolution_settle_bonus: 12,
};

/// P-SET's floor — law (spec §6.2): no script's Settle may be
/// shorter, and skip never shortens it either (§3.5).
pub const SETTLE_FLOOR: u32 = 12;
/// P-ANT's floor — law (spec §7.3): no retune takes
/// Anticipation below it.
pub const ANTICIPATION_FLOOR: u32 = 2;
/// P-REC's floor — law (spec §7.3).
pub const RECOVERY_FLOOR: u32 = 4;

/// The six phases, in grammar order (spec §5.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Intent reads before motion.
    Anticipation,
    /// The action crosses to its target.
    Travel,
    /// The moment of effect (incl. hitstop holds).
    Contact,
    /// The target answers.
    Reaction,
    /// The actor returns to stance.
    Recovery,
    /// The readability hold; carries the Ledger citation.
    Settle,
}

impl Phase {
    /// All six, in order.
    pub const ALL: [Phase; 6] = [
        Phase::Anticipation,
        Phase::Travel,
        Phase::Contact,
        Phase::Reaction,
        Phase::Recovery,
        Phase::Settle,
    ];

    /// The phase's name, as records cite it.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Anticipation => "Anticipation",
            Phase::Travel => "Travel",
            Phase::Contact => "Contact",
            Phase::Reaction => "Reaction",
            Phase::Recovery => "Recovery",
            Phase::Settle => "Settle",
        }
    }
}

/// Who a cue addresses (spec §3.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Subject {
    /// The action's actor.
    Actor,
    /// The action's target (vent target / pressure target).
    Target,
    /// A consumed primer's girl, in a Detonate pass.
    PrimeGirl(Family),
    /// Umbra (static plate + pendulum/Effect cues).
    Umbra,
    /// The whole stage.
    Stage,
}

/// An Effect-layer glyph (spec §5: impact is carried here,
/// never by a screen flash). Glyph pulses are single swells
/// (in–hold–out) — the type has no oscillation to express.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    /// A standing prime, written on a primer's figure.
    Prime(Prime),
    /// The moment-of-effect marker on a figure.
    Impact,
    /// Umbra's telegraphed clause glyph (§5.4).
    Telegraph,
    /// A fixation-class clause glyph (P-TEL's heavy class).
    Fixation,
    /// Primes clearing (Resolution, Won).
    Clear,
}

/// A plate-transform channel cue: peak deltas on one layer,
/// evaluated under a single-swell envelope over the cue
/// (spec §3.3 `ChannelCue`, §7.1 default staging).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChannelCue {
    /// The plate layer the cue drives.
    pub layer: LayerKind,
    /// Peak lateral offset, master px.
    pub dx: f32,
    /// Peak vertical offset, master px.
    pub dy: f32,
    /// Peak rotation, degrees.
    pub rot: f32,
}

/// An Effect-layer cue (spec §3.3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EffectCue {
    /// Which glyph.
    pub glyph: Glyph,
    /// How many (Detonate: the tier numeral, P-ESC).
    pub count: u32,
    /// The glyph persists as standing board state after the
    /// cue (a prime, §5.2) until consumed or expired.
    pub persist: bool,
}

/// A reference to an admitted clip (spec §3.3 `ClipRef`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ClipRef {
    /// Whose clip.
    pub girl: Girl,
    /// The clip key in the admitted library.
    pub clip: &'static str,
    /// Frame offset into the clip at this cue's start, so a
    /// clip spanning several cues performs continuously.
    pub at_frame: u32,
}

/// One cue of a presentation script (spec §3.3).
#[derive(Clone, PartialEq, Debug)]
pub struct StageCue {
    /// The grammar phase this cue belongs to.
    pub phase: Phase,
    /// Duration in frames at the 24 fps clip rate. Zero only
    /// under reduced motion (§7.4: Travel/Recovery snap).
    pub frames: u32,
    /// Who the cue addresses.
    pub subject: Subject,
    /// An admitted clip performing this cue, if any.
    pub clip: Option<ClipRef>,
    /// Plate-transform cues (default staging / Umbra).
    pub channels: Vec<ChannelCue>,
    /// An Effect-layer glyph cue, if any.
    pub effect: Option<EffectCue>,
    /// True on the Settle cue: the Ledger citation shows.
    pub citation: bool,
    /// A named hold (hitstop): subject figures hold their
    /// contact pose while ambient life continues (§5.1).
    pub hold: bool,
    /// Trance-register staging weight, 0–1 (Resolution Lost:
    /// the fixation taking a girl is staged on her figure via
    /// the CH_REGISTER_TRANCE register's plate read — face
    /// weights driven toward the trance register).
    pub trance: f32,
    /// A girl subtly marked by this cue (the telegraph's
    /// target marker, §5.4).
    pub mark: Option<Girl>,
}

/// The action classes (spec §4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionKind {
    /// A primer writes its prime.
    Prime,
    /// A plain technique: honest work, no chain.
    Act,
    /// A detonator consumes standing primes.
    Detonate,
    /// A combined card (specified §5.2; NOT built in
    /// tranche 1 — [`script_for`] refuses it by name).
    Fusion,
    /// Umbra executes the telegraphed move (`end_turn`).
    Pressure,
    /// The contest ended with this action.
    Resolution,
}

/// A resolved action, wrapped at the moment of the verb call
/// (spec §3.2). Owned; the presentation layer consumes this
/// and never reaches into `Contest` internals.
#[derive(Clone, Debug)]
pub struct ResolvedAction {
    /// Monotone within the contest.
    pub seq: u32,
    /// The contest turn the verb resolved on.
    pub turn: u32,
    /// The action's class.
    pub kind: ActionKind,
    /// The acting girl; `None` for Umbra's move.
    pub actor: Option<Girl>,
    /// The card's name, as resolved.
    pub technique: Option<&'static str>,
    /// The combined card's name (Fusion only).
    pub combined: Option<&'static str>,
    /// The chain citation, for play verbs.
    pub event: Option<ChainEvent>,
    /// The executed move, for `end_turn`.
    pub opposing: Option<OpposingMove>,
    /// The girl whose Need moved most.
    pub vent_target: Option<Girl>,
    /// Her signed Need movement, as applied (negative =
    /// vented relief, positive = pressure taken).
    pub need_delta: i32,
    /// The contest state after the verb.
    pub state_after: ContestState,
    /// Primes standing after the verb.
    pub primes_after: Vec<(Prime, Girl)>,
    /// The telegraph standing after the verb, when it changed
    /// with this action (contest opening / `end_turn`): the
    /// announcement is staged on this action's script (§5.4).
    pub telegraph: Option<OpposingMove>,
    /// True when the telegraph was drawn before this action's
    /// script existed (the contest opening): the announcement
    /// then leads the first script instead of riding its end.
    pub telegraph_lead: bool,
}

/// The stage context a script is built against (spec §3.3
/// `StageCtx`).
#[derive(Clone, Debug)]
pub struct StageCtx {
    /// The fielded girls, in contest order.
    pub fielded: Vec<Girl>,
    /// Admitted clips, as (girl, clip key) — read from the
    /// production library's admitted set, never assumed.
    pub admitted: Vec<(Girl, &'static str)>,
    /// Girls with an admitted plate/clip set (degradation
    /// ladder step 3 is everyone else, §7.2).
    pub plated: Vec<Girl>,
    /// The S8 reduced-motion flag (§7.4).
    pub reduced_motion: bool,
    /// The parameter table in force.
    pub params: Params,
}

impl StageCtx {
    /// Build the context from the production library: clip
    /// availability is the admitted set itself (§9 G8's
    /// discipline, read at runtime).
    pub fn from_library(fielded: &[Girl], reduced_motion: bool) -> StageCtx {
        let admitted: Vec<(Girl, &'static str)> = playback::ADMITTED_CLIPS
            .iter()
            .filter_map(|a| {
                GIRLS
                    .iter()
                    .find(|g| g.name().to_lowercase() == a.girl)
                    .map(|g| (*g, a.clip))
            })
            .collect();
        let plated: Vec<Girl> = GIRLS
            .iter()
            .copied()
            .filter(|g| admitted.iter().any(|(ag, _)| ag == g))
            .collect();
        StageCtx {
            fielded: fielded.to_vec(),
            admitted,
            plated,
            reduced_motion,
            params: PARAMS,
        }
    }

    /// Whether (girl, clip) is in the admitted set.
    pub fn clip_admitted(&self, girl: Girl, clip: &str) -> bool {
        self.admitted.iter().any(|(g, c)| *g == girl && *c == clip)
    }

    /// Whether the girl has an admitted plate/clip set
    /// (ladder steps 1–2) or stands at step 3 (static plate).
    pub fn ladder_step(&self, girl: Girl) -> u32 {
        if self.plated.contains(&girl) {
            2
        } else {
            3
        }
    }
}

/// The technique clip a card performs, where one exists in
/// the admitted library. At the pin exactly one technique
/// clip exists (spec §1.3); every other card takes the
/// default-staging path (§7.1) — the common path, not an
/// error state.
pub fn technique_clip(technique: &str) -> Option<&'static str> {
    match technique {
        "Vow of the Guard" => Some("vow_of_the_guard"),
        _ => None,
    }
}

/// A presentation script: an ordered cue list plus the
/// Ledger citation its Settle cue shows (spec §3.3).
#[derive(Clone, PartialEq, Debug)]
pub struct PresentationScript {
    /// The action this script stages.
    pub seq: u32,
    /// The action's class.
    pub kind: ActionKind,
    /// The cues, in performance order.
    pub cues: Vec<StageCue>,
    /// Consumed primer families, in play order (Detonate) —
    /// the order [`validate_script`] checks passes against.
    pub primer_order: Vec<Family>,
    /// Reduced-motion collapse was applied at build (§7.4).
    pub reduced: bool,
    /// The Ledger citation line for the Settle cue.
    pub citation: String,
}

impl PresentationScript {
    /// Total duration in frames.
    pub fn total_frames(&self) -> u32 {
        self.cues.iter().map(|c| c.frames).sum()
    }

    /// The frame index at which the final Settle cue starts
    /// (skip lands here, §3.5: the citation then shows for
    /// its full settle duration).
    pub fn settle_start(&self) -> u32 {
        // The citation Settle's own first frame — a telegraph
        // announcement cue may trail it (§5.4), so this is
        // found by walking the cue table, not by subtracting
        // from the end.
        let mut start = 0;
        let mut result = self.total_frames();
        for c in &self.cues {
            if c.phase == Phase::Settle && c.citation {
                result = start;
            }
            start += c.frames;
        }
        result
    }

    /// A canonical text form — the script table the
    /// determinism gate (G1) compares byte-for-byte.
    pub fn table(&self) -> String {
        let mut out = format!(
            "script seq={} kind={:?} reduced={}\n",
            self.seq, self.kind, self.reduced
        );
        for cue in &self.cues {
            out.push_str(&format!(
                "{:?} f={} subj={:?} clip={:?} ch={} eff={:?} cit={} hold={} trance={:.2} mark={:?}\n",
                cue.phase,
                cue.frames,
                cue.subject,
                cue.clip.map(|c| (c.girl, c.clip, c.at_frame)),
                cue.channels.len(),
                cue.effect.map(|e| (e.glyph, e.count, e.persist)),
                cue.citation,
                cue.hold,
                cue.trance,
                cue.mark,
            ));
        }
        out.push_str(&format!("citation: {}\n", self.citation));
        out
    }
}

/// Why a script refused validation, or a class is unbuilt
/// (spec §9 G3: refusals are by name).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StageError {
    /// The script has no cues.
    EmptyScript,
    /// A grammar phase never appears.
    MissingPhase(Phase),
    /// The final cue is not the citation Settle.
    NoSettleCitation,
    /// Settle is under the P-SET floor (law).
    SettleTooShort {
        /// Frames found.
        frames: u32,
        /// The floor.
        floor: u32,
    },
    /// Anticipation or Recovery under its §7.3 floor.
    PhaseBelowFloor {
        /// The phase.
        phase: Phase,
        /// Frames found.
        frames: u32,
        /// The floor.
        floor: u32,
    },
    /// A Detonate pass is out of play order.
    PrimerOutOfOrder,
    /// An alt status with no register mapping (G-ALT6).
    UnregisteredStatus {
        /// The unregistered status id.
        status: String,
    },
    /// A cue cites a clip outside the admitted set.
    NonAdmittedClip {
        /// Whose.
        girl: Girl,
        /// The clip key.
        clip: &'static str,
    },
    /// A zero-frame cue outside the reduced-motion collapse.
    ZeroFrameCue(Phase),
    /// Fusion is specified (§5.2) but not built in tranche 1.
    FusionNotBuilt,
    /// A hold cue exceeds the P-HIT cap (≤8f, §6.2).
    HoldTooLong {
        /// Frames found.
        frames: u32,
        /// The cap.
        cap: u32,
    },
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StageError::EmptyScript => write!(f, "the script has no cues"),
            StageError::MissingPhase(p) => write!(f, "the script never reaches {}", p.name()),
            StageError::NoSettleCitation => {
                write!(f, "the final cue is not the citation Settle")
            }
            StageError::SettleTooShort { frames, floor } => {
                write!(f, "Settle is {frames}f; the P-SET floor is {floor}f (law)")
            }
            StageError::PhaseBelowFloor {
                phase,
                frames,
                floor,
            } => write!(
                f,
                "{} is {frames}f; its floor is {floor}f (law)",
                phase.name()
            ),
            StageError::PrimerOutOfOrder => {
                write!(f, "a Detonate per-primer pass is out of play order")
            }
            StageError::NonAdmittedClip { girl, clip } => write!(
                f,
                "the script cites {}/{clip}, which is not in the admitted set",
                girl.name()
            ),
            StageError::UnregisteredStatus { status } => write!(
                f,
                "status {status} has no register on the figure (G-ALT6 legibility law)"
            ),
            StageError::ZeroFrameCue(p) => write!(
                f,
                "a {} cue has zero frames outside the reduced-motion collapse",
                p.name()
            ),
            StageError::FusionNotBuilt => {
                write!(f, "Fusion is specified (spec §5.2) but not built in tranche 1")
            }
            StageError::HoldTooLong { frames, cap } => {
                write!(f, "a hold runs {frames}f; the P-HIT cap is {cap}f (law)")
            }
        }
    }
}

impl std::error::Error for StageError {}

/// Every contest girl (the contest roster is closed).
pub const GIRLS: [Girl; 6] = [
    Girl::Solenne,
    Girl::Wrenna,
    Girl::Petra,
    Girl::Sable,
    Girl::Tamsin,
    Girl::Vesper,
];

/// §7.4's collapse, applied at build: Travel and Recovery
/// snap to 0f, Anticipation to its 2f floor; Contact,
/// hitstop, and the Settle citation hold unchanged. Glyph
/// swells become static holds (the envelope, §7.4 — the
/// player reads `reduced` off the script).
fn collapse(frames: u32, phase: Phase, reduced: bool, _params: &Params) -> u32 {
    if !reduced {
        return frames;
    }
    match phase {
        Phase::Travel | Phase::Recovery => 0,
        Phase::Anticipation => ANTICIPATION_FLOOR,
        _ => frames,
    }
}

/// A cue with the common defaults; builders set what differs.
fn cue(phase: Phase, frames: u32, subject: Subject) -> StageCue {
    StageCue {
        phase,
        frames,
        subject,
        clip: None,
        channels: Vec::new(),
        effect: None,
        citation: false,
        hold: false,
        trance: 0.0,
        mark: None,
    }
}

/// Default staging channel cues for one phase (§7.1): arm
/// channels for Travel/Contact, head/hips for Anticipation/
/// Reaction, hair follow-through on Recovery — over the
/// girl's admitted `idle_breath` performance.
fn default_channels(phase: Phase, params: &Params, toward: f32) -> Vec<ChannelCue> {
    use crate::playback::LayerKind::*;
    match phase {
        Phase::Anticipation => vec![
            ChannelCue { layer: Head, dx: 0.0, dy: 2.0, rot: -1.5 },
            ChannelCue { layer: Body, dx: 0.0, dy: 1.5, rot: 0.4 },
        ],
        Phase::Travel => vec![
            ChannelCue { layer: UArmR, dx: 0.0, dy: 0.0, rot: -14.0 },
            ChannelCue { layer: FarmR, dx: 0.0, dy: 0.0, rot: -10.0 },
            ChannelCue { layer: Body, dx: params.punch_px * toward, dy: 0.0, rot: 0.0 },
        ],
        Phase::Contact => vec![
            ChannelCue { layer: UArmR, dx: 0.0, dy: 0.0, rot: -18.0 },
            ChannelCue { layer: FarmR, dx: 0.0, dy: 0.0, rot: -12.0 },
        ],
        Phase::Reaction => vec![
            ChannelCue { layer: Head, dx: 0.0, dy: 3.0, rot: 2.0 },
            ChannelCue { layer: Body, dx: -6.0 * toward, dy: 2.0, rot: -0.6 },
        ],
        Phase::Recovery => vec![
            ChannelCue { layer: HairFront, dx: 0.0, dy: 0.0, rot: 2.5 },
            ChannelCue { layer: HairBack, dx: 0.0, dy: 0.0, rot: 2.0 },
            ChannelCue { layer: UArmR, dx: 0.0, dy: 0.0, rot: 4.0 },
        ],
        Phase::Settle => Vec::new(),
    }
}

/// The reaction family is picked by the sign of `need_delta`,
/// stated in the script (spec §5.1): a vent reads as relief,
/// pressure taken reads as a flinch. Encoded as the Reaction
/// cue's head/body cue set — relief drops the shoulders
/// (positive dy, unwind), a flinch recoils (negative dx
/// against the actor, head turn).
fn reaction_channels(need_delta: i32, toward: f32) -> Vec<ChannelCue> {
    use crate::playback::LayerKind::*;
    if need_delta < 0 {
        // Relief: shoulders drop, breath releases.
        vec![
            ChannelCue { layer: Body, dx: 0.0, dy: 4.0, rot: 0.3 },
            ChannelCue { layer: Head, dx: 0.0, dy: 3.0, rot: -1.0 },
            ChannelCue { layer: UArmL, dx: 0.0, dy: 0.0, rot: 5.0 },
            ChannelCue { layer: UArmR, dx: 0.0, dy: 0.0, rot: 5.0 },
        ]
    } else if need_delta > 0 {
        // Flinch: recoil away, head turns.
        vec![
            ChannelCue { layer: Body, dx: -8.0 * toward, dy: 1.0, rot: -1.2 },
            ChannelCue { layer: Head, dx: 0.0, dy: 1.0, rot: 4.0 },
        ]
    } else {
        default_channels(Phase::Reaction, &PARAMS, toward)
    }
}

/// Stage direction on the plate stage: +1 when the actor
/// stands left of her target (offsets read toward +x).
/// Positions are contest order: fielded girls stand in
/// order, Umbra opposite. Pure and stated — the punch's
/// direction is part of the script's determinism.
fn toward(ctx: &StageCtx, actor: Option<Girl>, target: Option<Girl>) -> f32 {
    let pos = |g: Girl| ctx.fielded.iter().position(|f| *f == g).unwrap_or(0) as f32;
    match (actor, target) {
        (Some(a), Some(t)) if a != t => {
            if pos(t) >= pos(a) {
                1.0
            } else {
                -1.0
            }
        }
        _ => 1.0,
    }
}

/// Build the Ledger citation line for an action (spec §5.1:
/// card name, chain citation from the ChainEvent, Need
/// movement). The Settle cue shows exactly this string.
pub fn citation_for(action: &ResolvedAction) -> String {
    let need = if action.need_delta == 0 {
        "Need unmoved".to_string()
    } else if action.need_delta < 0 {
        format!("Need {} on {}", action.need_delta, action.vent_target.map(|g| g.name()).unwrap_or("—"))
    } else {
        format!("Need +{} on {}", action.need_delta, action.vent_target.map(|g| g.name()).unwrap_or("—"))
    };
    match action.kind {
        ActionKind::Prime | ActionKind::Act => {
            let ev = action.event.as_ref();
            let spent = ev.map(|e| e.breath_spent).unwrap_or(0);
            format!(
                "{} — {} · {spent} Breath · {need}",
                action.actor.map(|g| g.name()).unwrap_or("—"),
                action.technique.unwrap_or("—")
            )
        }
        ActionKind::Detonate => {
            let ev = action.event.as_ref();
            let primers = ev
                .map(|e| {
                    e.primers
                        .iter()
                        .map(|f| f.prime().name())
                        .collect::<Vec<_>>()
                        .join(" + ")
                })
                .unwrap_or_default();
            let tier = ev
                .and_then(|e| e.tier)
                .map(|t| t.numeral())
                .unwrap_or("—");
            format!(
                "{} — {} · chain {tier} · {primers} consumed · {need}",
                action.actor.map(|g| g.name()).unwrap_or("—"),
                action.technique.unwrap_or("—")
            )
        }
        ActionKind::Fusion => format!(
            "{} · {need}",
            action.combined.unwrap_or("—")
        ),
        ActionKind::Pressure => {
            let mv = action.opposing.as_ref();
            format!(
                "Umbra — {} · {need}",
                mv.map(|m| m.name.as_str()).unwrap_or("—")
            )
        }
        ActionKind::Resolution => match action.state_after {
            ContestState::Won => "The objective stands complete · the table holds".to_string(),
            ContestState::Lost => format!(
                "The fixation takes {} · {need}",
                action.vent_target.map(|g| g.name()).unwrap_or("—")
            ),
            ContestState::Ongoing => "The contest continues".to_string(),
        },
    }
}

/// The script builder (spec §3.3): a pure function of
/// (action, context). Same inputs, byte-identical script.
pub fn script_for(action: &ResolvedAction, ctx: &StageCtx) -> Result<PresentationScript, StageError> {
    if action.kind == ActionKind::Fusion {
        return Err(StageError::FusionNotBuilt);
    }
    let p = &ctx.params;
    let red = ctx.reduced_motion;
    let mut cues: Vec<StageCue> = Vec::new();
    let actor = action.actor;
    let target = action.vent_target;
    let dir = toward(ctx, actor, target);

    // The actor's technique clip, where one is admitted for
    // her: it performs Anticipation→Contact continuously
    // (ladder step 1); otherwise the default staging carries
    // those phases (step 2/3, §7.1).
    let clip_ref = actor.and_then(|g| {
        action
            .technique
            .and_then(technique_clip)
            .filter(|c| ctx.clip_admitted(g, c))
            .map(|c| ClipRef { girl: g, clip: c, at_frame: 0 })
    });

    let actor_phases = |cues: &mut Vec<StageCue>, with_glyph: Option<EffectCue>, hitstop: u32| {
        // Anticipation
        let mut a = cue(Phase::Anticipation, collapse(p.anticipation, Phase::Anticipation, red, p), Subject::Actor);
        if let Some(cr) = clip_ref {
            a.clip = Some(cr);
        } else {
            a.channels = default_channels(Phase::Anticipation, p, dir);
        }
        cues.push(a);
        // Travel
        let mut t = cue(Phase::Travel, collapse(p.travel, Phase::Travel, red, p), Subject::Actor);
        if let Some(mut cr) = clip_ref {
            cr.at_frame = p.anticipation;
            t.clip = Some(cr);
        } else {
            t.channels = default_channels(Phase::Travel, p, dir);
        }
        cues.push(t);
        // Contact (+ glyph)
        let mut c = cue(Phase::Contact, p.contact, Subject::Actor);
        if let Some(mut cr) = clip_ref {
            cr.at_frame = p.anticipation + p.travel;
            c.clip = Some(cr);
        } else {
            c.channels = default_channels(Phase::Contact, p, dir);
        }
        c.effect = with_glyph;
        cues.push(c);
        // Hitstop: both figures hold the contact pose.
        let mut h = cue(Phase::Contact, hitstop, Subject::Actor);
        h.hold = true;
        cues.push(h);
        // Reaction (on the target; the actor when she is her
        // own vent target or none is named)
        let mut r = cue(Phase::Reaction, p.reaction, if target.is_some() && target != actor { Subject::Target } else { Subject::Actor });
        r.channels = reaction_channels(action.need_delta, dir);
        cues.push(r);
        // Recovery
        let mut rec = cue(Phase::Recovery, collapse(p.recovery, Phase::Recovery, red, p), Subject::Actor);
        rec.channels = default_channels(Phase::Recovery, p, dir);
        cues.push(rec);
    };

    let mut primer_order: Vec<Family> = Vec::new();
    match action.kind {
        ActionKind::Prime => {
            let glyph = actor.map(|g| EffectCue {
                glyph: Glyph::Prime(g.family().prime()),
                count: 1,
                persist: true,
            });
            actor_phases(&mut cues, glyph, p.hitstop);
        }
        ActionKind::Act => {
            actor_phases(&mut cues, None, p.hitstop);
        }
        ActionKind::Detonate => {
            let ev = action.event.as_ref();
            let tier = ev.and_then(|e| e.tier);
            primer_order = ev.map(|e| e.primers.clone()).unwrap_or_default();
            // Tier III (the Full Table): every fielded
            // figure's prime fires in girl order first (§5.2).
            if tier == Some(ChainTier::III) {
                let mut s = cue(Phase::Anticipation, p.anticipation_compressed, Subject::Stage);
                s.effect = Some(EffectCue { glyph: Glyph::Impact, count: 3, persist: false });
                cues.push(s);
            }
            // One compressed pass per consumed primer's girl,
            // in play order (P-ESC): she re-performs her
            // prime's gesture.
            for fam in &primer_order {
                let mut a = cue(
                    Phase::Anticipation,
                    collapse(p.anticipation_compressed, Phase::Anticipation, red, p),
                    Subject::PrimeGirl(*fam),
                );
                a.channels = default_channels(Phase::Anticipation, p, dir);
                cues.push(a);
                let mut c = cue(Phase::Contact, p.contact, Subject::PrimeGirl(*fam));
                c.channels = default_channels(Phase::Contact, p, dir);
                c.effect = Some(EffectCue {
                    glyph: Glyph::Prime(fam.prime()),
                    count: 1,
                    persist: false,
                });
                cues.push(c);
            }
            // The detonator's full six phases; Contact scales
            // with tier (hitstop +2f per tier above I, glyph
            // count = tier numeral).
            let tier_n: u32 = match tier {
                Some(ChainTier::I) => 1,
                Some(ChainTier::II) => 2,
                Some(ChainTier::III) => 3,
                None => 1,
            };
            let hitstop = p.hitstop + p.hitstop_per_tier * tier_n.saturating_sub(1);
            let glyph = Some(EffectCue { glyph: Glyph::Impact, count: tier_n, persist: false });
            actor_phases(&mut cues, glyph, hitstop.min(8));
        }
        ActionKind::Pressure => {
            let mv = action.opposing.as_ref();
            let fixation = mv.map(|m| m.fixation_class).unwrap_or(false);
            // Anticipation is Umbra's: the pendulum gathers.
            let mut a = cue(Phase::Anticipation, collapse(p.anticipation, Phase::Anticipation, red, p), Subject::Umbra);
            a.channels = vec![ChannelCue { layer: LayerKind::Body, dx: 0.0, dy: 0.0, rot: 6.0 }];
            cues.push(a);
            // Travel: the clause crosses (Umbra's glyph).
            let mut t = cue(Phase::Travel, collapse(p.travel, Phase::Travel, red, p), Subject::Umbra);
            t.channels = vec![ChannelCue { layer: LayerKind::Body, dx: 0.0, dy: 0.0, rot: 10.0 }];
            cues.push(t);
            // Contact: the glyph arrives on the target.
            let mut c = cue(Phase::Contact, p.contact, Subject::Target);
            c.effect = Some(EffectCue {
                glyph: if fixation { Glyph::Fixation } else { Glyph::Impact },
                count: 1,
                persist: false,
            });
            cues.push(c);
            let mut h = cue(
                Phase::Contact,
                if fixation { p.hitstop_fixation } else { p.hitstop },
                Subject::Target,
            );
            h.hold = true;
            cues.push(h);
            // Reaction is the target girl's — the centre of
            // the script (§5.2).
            let mut r = cue(
                Phase::Reaction,
                if fixation { p.reaction_fixation } else { p.reaction },
                Subject::Target,
            );
            r.channels = reaction_channels(action.need_delta, dir);
            cues.push(r);
            // Recovery is shared.
            let mut rec = cue(Phase::Recovery, collapse(p.recovery, Phase::Recovery, red, p), Subject::Stage);
            rec.channels = default_channels(Phase::Recovery, p, dir);
            cues.push(rec);
        }
        ActionKind::Resolution => {
            // Anticipation/Travel/Contact in their minimal
            // stage form: the table itself settles the matter.
            let mut a = cue(Phase::Anticipation, collapse(p.anticipation, Phase::Anticipation, red, p), Subject::Stage);
            a.channels = default_channels(Phase::Anticipation, p, dir);
            cues.push(a);
            let t = cue(Phase::Travel, collapse(p.travel, Phase::Travel, red, p), Subject::Stage);
            cues.push(t);
            let mut c = cue(Phase::Contact, p.contact, Subject::Target);
            if action.state_after == ContestState::Lost {
                c.trance = 1.0;
                c.effect = Some(EffectCue { glyph: Glyph::Fixation, count: 1, persist: true });
            } else {
                c.effect = Some(EffectCue { glyph: Glyph::Clear, count: 0, persist: false });
            }
            cues.push(c);
            let mut h = cue(Phase::Contact, p.hitstop, Subject::Target);
            h.hold = true;
            if action.state_after == ContestState::Lost {
                h.trance = 1.0;
            }
            cues.push(h);
            let mut r = cue(Phase::Reaction, p.reaction, Subject::Target);
            r.channels = reaction_channels(action.need_delta, dir);
            if action.state_after == ContestState::Lost {
                r.trance = 1.0;
            }
            cues.push(r);
            let mut rec = cue(Phase::Recovery, collapse(p.recovery, Phase::Recovery, red, p), Subject::Stage);
            rec.channels = default_channels(Phase::Recovery, p, dir);
            cues.push(rec);
        }
        ActionKind::Fusion => unreachable!("refused above"),
    }

    // Settle — the readability hold, citation showing. Won
    // resolutions extend it (§5.2); the floor is law.
    let settle_frames = if action.kind == ActionKind::Resolution && action.state_after == ContestState::Won {
        p.settle + p.resolution_settle_bonus
    } else {
        p.settle
    };
    let mut s = cue(Phase::Settle, settle_frames.max(SETTLE_FLOOR), Subject::Stage);
    s.citation = true;
    cues.push(s);

    // §5.4: the telegraph announcement rides the end of the
    // script whose action drew it — Umbra's glyph on stage,
    // the target girl subtly marked (a held marker, never a
    // flash). The contest opening's telegraph leads the
    // first script instead (it was drawn before any script
    // existed to carry it).
    if let Some(mv) = &action.telegraph {
        let target_girl = ctx.fielded.get(mv.target).copied();
        let mut t = cue(Phase::Settle, 6, Subject::Stage);
        t.effect = Some(EffectCue {
            glyph: if mv.fixation_class { Glyph::Fixation } else { Glyph::Telegraph },
            count: 1,
            persist: false,
        });
        t.mark = target_girl;
        if action.telegraph_lead {
            cues.insert(0, t);
        } else {
            cues.push(t);
        }
    }

    let script = PresentationScript {
        seq: action.seq,
        kind: action.kind,
        cues,
        primer_order,
        reduced: red,
        citation: citation_for(action),
    };
    validate_script(&script, ctx)?;
    Ok(script)
}

/// Validate a script against the grammar (spec §9 G3).
/// Refusals are by name; the planted fixtures in the tests
/// are the gate's controls.
pub fn validate_script(script: &PresentationScript, ctx: &StageCtx) -> Result<(), StageError> {
    if script.cues.is_empty() {
        return Err(StageError::EmptyScript);
    }
    // All six phases present.
    for phase in Phase::ALL {
        if !script.cues.iter().any(|c| c.phase == phase) {
            return Err(StageError::MissingPhase(phase));
        }
    }
    // The final cue is the citation Settle, at or above the
    // P-SET floor (law — reduced motion never shortens it).
    let settle = script
        .cues
        .iter()
        .rev()
        .find(|c| c.phase == Phase::Settle && c.citation)
        .ok_or(StageError::NoSettleCitation)?;
    if settle.frames < SETTLE_FLOOR {
        return Err(StageError::SettleTooShort {
            frames: settle.frames,
            floor: SETTLE_FLOOR,
        });
    }
    // §7.3 floors for Anticipation / Recovery (a zero frame
    // count is lawful only as the reduced-motion collapse,
    // and only for Travel/Recovery).
    for c in &script.cues {
        match c.phase {
            Phase::Anticipation if c.frames < ANTICIPATION_FLOOR => {
                return Err(StageError::PhaseBelowFloor {
                    phase: c.phase,
                    frames: c.frames,
                    floor: ANTICIPATION_FLOOR,
                });
            }
            Phase::Recovery if c.frames > 0 && c.frames < RECOVERY_FLOOR => {
                return Err(StageError::PhaseBelowFloor {
                    phase: c.phase,
                    frames: c.frames,
                    floor: RECOVERY_FLOOR,
                });
            }
            Phase::Travel | Phase::Recovery if c.frames == 0 && !script.reduced => {
                return Err(StageError::ZeroFrameCue(c.phase));
            }
            Phase::Contact | Phase::Settle if c.frames == 0 => {
                return Err(StageError::ZeroFrameCue(c.phase));
            }
            _ => {}
        }
        // Admission discipline (G8): a script may cite only
        // admitted clips.
        if let Some(cr) = c.clip {
            if !ctx.clip_admitted(cr.girl, cr.clip) {
                return Err(StageError::NonAdmittedClip {
                    girl: cr.girl,
                    clip: cr.clip,
                });
            }
        }
    }
    // Detonate passes stand in play order, ahead of the
    // actor's own Travel (the detonator answers the primes,
    // she does not precede them).
    let pass_order: Vec<Family> = script
        .cues
        .iter()
        .filter_map(|c| match c.subject {
            Subject::PrimeGirl(f) if c.phase == Phase::Anticipation => Some(f),
            _ => None,
        })
        .collect();
    if pass_order != script.primer_order {
        return Err(StageError::PrimerOutOfOrder);
    }
    if !pass_order.is_empty() {
        let first_pass = script
            .cues
            .iter()
            .position(|c| matches!(c.subject, Subject::PrimeGirl(_)))
            .unwrap_or(usize::MAX);
        let actor_travel = script
            .cues
            .iter()
            .position(|c| c.phase == Phase::Travel && c.subject == Subject::Actor)
            .unwrap_or(usize::MAX);
        if first_pass > actor_travel {
            return Err(StageError::PrimerOutOfOrder);
        }
    }
    Ok(())
}

/// The P-HIT cap: no hold cue may exceed it (§6.2, ≤8f).
pub const HOLD_CAP: u32 = 8;

/// Gate G4's hold check: every named hold in the script is
/// within the P-HIT cap. A planted over-long hold fails here.
pub fn hold_cap_check(script: &PresentationScript) -> Result<(), StageError> {
    for c in &script.cues {
        if c.hold && c.frames > HOLD_CAP {
            return Err(StageError::HoldTooLong {
                frames: c.frames,
                cap: HOLD_CAP,
            });
        }
    }
    Ok(())
}

/// One evaluated stage frame: every fielded girl's performed
/// frame, Umbra's pendulum angle, the glyphs standing and
/// active, and the citation when the Settle cue shows it.
/// Evaluation is a pure function of (script, frame, clock) —
/// the determinism the gates compare.
#[derive(Clone, Debug)]
pub struct StageFrame {
    /// The frame's index within the script.
    pub frame: u32,
    /// The active cue's phase, if any.
    pub phase: Option<Phase>,
    /// Per-girl performed frames, in fielded order.
    pub figures: Vec<(Girl, FrameState)>,
    /// Umbra's pendulum rotation, degrees.
    pub umbra_rot: f32,
    /// Glyphs on stage this frame: standing primes first,
    /// then the active cue's glyph.
    pub glyphs: Vec<(Subject, Glyph, u32)>,
    /// Girls carrying a held marker this frame (§5.4).
    pub marks: Vec<Girl>,
    /// Primes standing as board state this frame.
    pub standing_primes: Vec<(Prime, Girl)>,
    /// The Ledger citation, while the Settle cue shows it.
    pub citation: Option<String>,
    /// The performance has run past the script's end.
    pub done: bool,
}

/// The single-swell envelope (in–hold–out, §7.3): glyph and
/// channel peaks swell in, hold, and release — never an
/// oscillation, never a second polarity cycle.
fn swell(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    (u * std::f32::consts::PI).sin().max(0.0)
}

/// The girl a subject names, for an action.
fn subject_girl(subject: Subject, action: &ResolvedAction) -> Option<Girl> {
    match subject {
        Subject::Actor => action.actor,
        Subject::Target => action.vent_target,
        Subject::PrimeGirl(f) => Some(f.girl()),
        Subject::Umbra | Subject::Stage => None,
    }
}

/// A neutral frame for a girl with no admitted plate/clip
/// set (ladder step 3: her figure is the static plate; the
/// channel cues still move her, §7.2).
fn neutral_frame() -> FrameState {
    FrameState {
        root: [0.0, 0.0],
        layers: Vec::new(),
        face: Default::default(),
    }
}

/// Apply one cue's contribution to a girl's frame at
/// envelope position `u` (0–1 through the cue).
fn apply_cue(
    state: &mut FrameState,
    cue: &StageCue,
    u: f32,
    girl: Girl,
    ctx: &StageCtx,
) {
    if let Some(cr) = cue.clip {
        if cr.girl == girl {
            let t = (cr.at_frame as f32 + u * cue.frames as f32) / CLIP_FPS;
            if let Some(performed) = playback::library().perform(&girl.name().to_lowercase(), cr.clip, t) {
                *state = performed;
            }
        }
    }
    let e = swell(u);
    for ch in &cue.channels {
        state.root[0] += ch.dx * e;
        state.root[1] += ch.dy * e;
        if let Some((_, t)) = state.layers.iter_mut().find(|(k, _)| *k == ch.layer) {
            t.dx += ch.dx * e;
            t.dy += ch.dy * e;
            t.rotation_deg += ch.rot * e;
        }
    }
    if cue.trance > 0.0 {
        // The trance register's plate read: face weights
        // driven toward brow-sad / eye-close in proportion.
        let w = cue.trance * e.max(0.35);
        state.face.brow_sad = (state.face.brow_sad + w * 0.8).min(1.0);
        state.face.eye_close = (state.face.eye_close + w * 0.45).min(1.0);
        state.face.brow_relax = (state.face.brow_relax - w * 0.5).max(0.0);
    }
    let _ = ctx;
}

/// Evaluate one frame of a script. Pure: the same (ctx,
/// action, script, standing primes, frame, clock origin)
/// always yields the same frame — G1/G4 compare these.
pub fn eval_frame(
    ctx: &StageCtx,
    action: &ResolvedAction,
    script: &PresentationScript,
    standing: &[(Prime, Girl)],
    frame: u32,
    clock0: u32,
) -> StageFrame {
    let total = script.total_frames();
    let done = frame >= total;
    let pose_frame = if total == 0 { 0 } else { frame.min(total - 1) };
    let clock = clock0 + pose_frame;
    let t = clock as f32 / CLIP_FPS;

    // Locate the active cue and the local frame within it.
    let mut start = 0u32;
    let mut active: Option<(&StageCue, u32, usize)> = None;
    for (i, c) in script.cues.iter().enumerate() {
        if pose_frame >= start && pose_frame < start + c.frames {
            active = Some((c, pose_frame - start, i));
            break;
        }
        start += c.frames;
    }

    let mut figures: Vec<(Girl, FrameState)> = Vec::new();
    for girl in &ctx.fielded {
        // Ambient life is the base, always (§3.6): the
        // admitted idle_breath on the shared clock. A girl
        // without an admitted set stands as the static plate.
        let mut state = playback::library()
            .perform(&girl.name().to_lowercase(), "idle_breath", t)
            .unwrap_or_else(neutral_frame);
        if let Some((cue, local, idx)) = active {
            let u = if cue.frames == 0 {
                1.0
            } else {
                local as f32 / cue.frames as f32
            };
            if subject_girl(cue.subject, action) == Some(*girl)
                || cue.subject == Subject::Stage
            {
                if cue.hold && idx > 0 {
                    // Hitstop: the action freezes at the
                    // previous cue's end pose; ambient life
                    // (already the base) continues (§5.1).
                    let prev = &script.cues[idx - 1];
                    if subject_girl(prev.subject, action) == Some(*girl)
                        || prev.subject == Subject::Stage
                    {
                        apply_cue(&mut state, prev, 1.0, *girl, ctx);
                    }
                } else if !cue.hold {
                    apply_cue(&mut state, cue, u, *girl, ctx);
                }
            }
        }
        figures.push((*girl, state));
    }

    // Umbra: static plate, pendulum vocabulary (§5.2). The
    // ambient swing rides the same clock as the scene
    // screen's pendulum; her cues add their swell on top.
    let mut umbra_rot = 16.0 * (t * std::f32::consts::TAU / 1.6).sin() * 0.25;
    let mut glyphs: Vec<(Subject, Glyph, u32)> = standing
        .iter()
        .map(|(pr, g)| (Subject::PrimeGirl(g.family()), Glyph::Prime(*pr), 1))
        .collect();
    let mut marks: Vec<Girl> = Vec::new();
    let mut citation = None;
    let mut phase = None;
    if let Some((cue, local, _)) = active {
        phase = Some(cue.phase);
        let u = if cue.frames == 0 {
            1.0
        } else {
            local as f32 / cue.frames as f32
        };
        if cue.subject == Subject::Umbra {
            for ch in &cue.channels {
                umbra_rot += ch.rot * swell(u);
            }
        }
        if let Some(eff) = cue.effect {
            glyphs.push((cue.subject, eff.glyph, eff.count));
        }
        if let Some(g) = cue.mark {
            marks.push(g);
        }
        if cue.citation {
            citation = Some(script.citation.clone());
        }
    }
    if done {
        // The end state keeps the citation: a performance
        // that has run out stands on its Settle (§3.5).
        citation = Some(script.citation.clone());
        phase = Some(Phase::Settle);
    }

    StageFrame {
        frame,
        phase,
        figures,
        umbra_rot,
        glyphs,
        marks,
        standing_primes: standing.to_vec(),
        citation,
        done,
    }
}

/// A hash of a stage frame's performed figures — the stream
/// G1/G4 compare (per-girl `FrameState::hash()` folded in
/// fielded order, plus Umbra's angle).
pub fn stage_frame_hash(frame: &StageFrame) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for (_, state) in &frame.figures {
        mix(state.hash());
    }
    mix(frame.umbra_rot.to_bits() as u64);
    h
}

/// The performance wiring (spec §3.4/§3.5, T1-3): a player
/// performs one script at a time on the shared clock, locks
/// decision input while a script runs, and skips by landing
/// on the Settle — never mid-cue, never truncating the
/// citation.
pub struct StagePlayer {
    ctx: StageCtx,
    action: Option<ResolvedAction>,
    script: Option<PresentationScript>,
    /// Standing primes as board state (the current action's
    /// `primes_after`, applied when its script starts).
    standing: Vec<(Prime, Girl)>,
    frame: u32,
    clock0: u32,
}

impl StagePlayer {
    /// A player on a context; `clock0` is the shared clock's
    /// frame at the first performance.
    pub fn new(ctx: StageCtx, clock0: u32) -> StagePlayer {
        StagePlayer {
            ctx,
            action: None,
            script: None,
            standing: Vec::new(),
            frame: 0,
            clock0,
        }
    }

    /// The context in force.
    pub fn ctx(&self) -> &StageCtx {
        &self.ctx
    }

    /// Begin performing a script for its action. Board state
    /// (standing primes) updates with the action — primes
    /// are state the stage shows (§5.2).
    pub fn start(&mut self, action: ResolvedAction, script: PresentationScript) {
        self.standing = action.primes_after.clone();
        self.action = Some(action);
        self.script = Some(script);
        self.frame = 0;
    }

    /// Decision input is locked while a script performs
    /// (§3.4b) — the skip control is the only input.
    pub fn input_locked(&self) -> bool {
        match &self.script {
            Some(s) => self.frame < s.total_frames(),
            None => false,
        }
    }

    /// Whether a script is mid-performance.
    pub fn performing(&self) -> bool {
        self.input_locked()
    }

    /// Skip (§3.5): land on the Settle cue's first frame.
    /// Every remaining action cue is evaluated at its end
    /// value by the landing itself — the stage state at the
    /// landing is the recovery-complete state — and the
    /// citation then shows for its full settle duration.
    pub fn skip(&mut self) {
        if let Some(s) = &self.script {
            self.frame = self.frame.max(s.settle_start());
        }
    }

    /// The current frame, evaluated purely.
    pub fn current(&self) -> Option<StageFrame> {
        let (action, script) = (self.action.as_ref()?, self.script.as_ref()?);
        Some(eval_frame(
            &self.ctx,
            action,
            script,
            &self.standing,
            self.frame,
            self.clock0,
        ))
    }

    /// Advance one frame and return the new current frame.
    pub fn advance(&mut self) -> Option<StageFrame> {
        if self.script.is_some() {
            self.frame += 1;
        }
        self.current()
    }

    /// Frames of citation exposure from the current position
    /// to the script's end — G4's skip control measures this
    /// (on skip it must equal the full Settle duration).
    pub fn citation_frames_remaining(&self) -> u32 {
        let Some(s) = &self.script else { return 0 };
        let total = s.total_frames();
        let mut count = 0;
        let mut f = self.frame;
        while f < total {
            let fr = eval_frame(&self.ctx, self.action.as_ref().unwrap(), s, &self.standing, f, self.clock0);
            if fr.citation.is_some() {
                count += 1;
            }
            f += 1;
        }
        count
    }
}

/// The staged-turn harness (spec §10 T1-2): the soak-pattern
/// contest — fielded [Solenne, Wrenna], `gift_breath =
/// false`, a recorded fixed seed — whose four verbs are each
/// wrapped into a [`ResolvedAction`] at the moment of the
/// call and staged. The same verb sequence runs unstaged for
/// gate G2's comparison.
pub mod harness {
    use super::*;
    use crate::contest::{Contest, Role, SLICE_TECHNIQUES, Technique};

    /// The harness's recorded fixed seed (T1-2).
    pub const STAGED_TURN_SEED: u64 = 20261201;
    /// The harness contest's objective quota: above the
    /// staged turn's three plays, so the turn completes
    /// with the contest still Ongoing.
    pub const STAGED_TURN_QUOTA: u32 = 6;

    /// A contest's full state hash — resolution, RNG stream
    /// position, primes, needs, telegraph — from its
    /// serialized form. Any presentation-side draw from the
    /// contest's stream would move this hash (G2).
    pub fn contest_hash(contest: &Contest) -> u64 {
        let bytes = serde_json::to_vec(contest).unwrap_or_default();
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    fn technique(name: &str) -> Technique {
        SLICE_TECHNIQUES
            .iter()
            .find(|t| t.name == name)
            .copied()
            .unwrap_or_else(|| panic!("slice technique {name} exists"))
    }

    fn needs(contest: &Contest) -> Vec<(Girl, i32)> {
        contest
            .combatants()
            .iter()
            .map(|c| (c.girl, c.need))
            .collect()
    }

    /// The girl whose Need moved most, and her signed
    /// movement — computed by diffing `combatants()` across
    /// the verb, never by reaching into the contest (§3.2).
    fn movement(before: &[(Girl, i32)], after: &[(Girl, i32)]) -> (Option<Girl>, i32) {
        let mut best: (Option<Girl>, i32) = (None, 0);
        for (girl, need) in after {
            let was = before.iter().find(|(g, _)| g == girl).map(|(_, n)| *n).unwrap_or(0);
            let delta = need - was;
            if delta.abs() > best.1.abs() {
                best = (Some(*girl), delta);
            }
        }
        best
    }

    fn wrap_play(
        contest: &mut Contest,
        name: &str,
        seq: u32,
        telegraph: Option<OpposingMove>,
        telegraph_lead: bool,
    ) -> ResolvedAction {
        let tech = technique(name);
        let before = needs(contest);
        let turn = contest.turn();
        let event = contest.play(&tech).expect("the staged turn's plays resolve");
        let after = needs(contest);
        let (vent_target, need_delta) = movement(&before, &after);
        let kind = match tech.role {
            Role::Primer => ActionKind::Prime,
            Role::Plain => ActionKind::Act,
            Role::Detonator => {
                if event.tier.is_some() {
                    ActionKind::Detonate
                } else {
                    ActionKind::Act
                }
            }
        };
        ResolvedAction {
            seq,
            turn,
            kind,
            actor: Some(tech.family.girl()),
            technique: Some(tech.name),
            combined: None,
            event: Some(event),
            opposing: None,
            vent_target,
            need_delta,
            state_after: contest.state(),
            primes_after: contest.live_primes(),
            telegraph,
            telegraph_lead,
        }
    }

    fn wrap_end_turn(contest: &mut Contest, seq: u32) -> ResolvedAction {
        let before = needs(contest);
        let turn = contest.turn();
        let executed = contest.end_turn().expect("the staged turn ends");
        let after = needs(contest);
        let (vent_target, need_delta) = movement(&before, &after);
        ResolvedAction {
            seq,
            turn,
            kind: ActionKind::Pressure,
            actor: None,
            technique: None,
            combined: None,
            event: None,
            opposing: Some(executed),
            vent_target,
            need_delta,
            state_after: contest.state(),
            primes_after: contest.live_primes(),
            telegraph: Some(contest.telegraph().clone()),
            telegraph_lead: false,
        }
    }

    fn resolution_action(contest: &Contest, seq: u32) -> ResolvedAction {
        let capped = contest
            .combatants()
            .iter()
            .find(|c| c.need >= crate::contest::NEED_CAP)
            .map(|c| c.girl);
        ResolvedAction {
            seq,
            turn: contest.turn(),
            kind: ActionKind::Resolution,
            actor: None,
            technique: None,
            combined: None,
            event: None,
            opposing: None,
            vent_target: capped,
            need_delta: 0,
            state_after: contest.state(),
            primes_after: contest.live_primes(),
            telegraph: None,
            telegraph_lead: false,
        }
    }

    /// One run of the staged turn: the actions in order, the
    /// contest hash after each verb, and the contest itself.
    pub struct TurnRun {
        /// The wrapped actions, in order.
        pub actions: Vec<ResolvedAction>,
        /// The contest state hash after each verb (G2).
        pub hashes: Vec<u64>,
        /// The contest at the turn's end.
        pub contest: Contest,
    }

    /// Drive the four verbs (T1-2's order) on a fresh
    /// harness contest, wrapping each as it resolves.
    pub fn drive_turn(seed: u64) -> TurnRun {
        let fielded = [Girl::Solenne, Girl::Wrenna];
        let mut contest = Contest::new(&fielded, false, STAGED_TURN_QUOTA, seed);
        let opening = contest.telegraph().clone();
        let mut actions = Vec::new();
        let mut hashes = Vec::new();
        // 1. Solenne — Vow of the Guard (Prime; her admitted
        //    technique clip performs, ladder step 1). The
        //    opening telegraph leads this script (§5.4).
        actions.push(wrap_play(&mut contest, "Vow of the Guard", 1, Some(opening), true));
        hashes.push(contest_hash(&contest));
        // 2. Wrenna — Tend (Prime; no technique clip: default
        //    staging, ladder step 2, deliberately exercised).
        actions.push(wrap_play(&mut contest, "Tend", 2, None, false));
        hashes.push(contest_hash(&contest));
        // 3. Solenne — Oath's Answer (Detonate: Mercy's prime
        //    stands from another girl; Held also stands and
        //    is consumed. The ChainEvent is the citation of
        //    record — its tier is whatever the contest's
        //    chain grammar computes.)
        actions.push(wrap_play(&mut contest, "Oath's Answer", 3, None, false));
        hashes.push(contest_hash(&contest));
        // 4. end_turn — Umbra executes the telegraphed move
        //    (Pressure; Umbra at ladder step 4).
        actions.push(wrap_end_turn(&mut contest, 4));
        hashes.push(contest_hash(&contest));
        // A terminal state stages its Resolution (§4).
        if contest.state() != ContestState::Ongoing {
            actions.push(resolution_action(&contest, 5));
        }
        TurnRun {
            actions,
            hashes,
            contest,
        }
    }

    /// The staged run: actions + their scripts, built and
    /// validated against `ctx`.
    pub fn run_staged(ctx: &StageCtx, seed: u64) -> (TurnRun, Vec<PresentationScript>) {
        let run = drive_turn(seed);
        let scripts = run
            .actions
            .iter()
            .map(|a| script_for(a, ctx).expect("harness scripts build and validate"))
            .collect();
        (run, scripts)
    }

    /// The unstaged run (the soak path): the same verbs, no
    /// presentation at all — G2's comparison baseline.
    pub fn run_unstaged(seed: u64) -> (Vec<u64>, Contest) {
        let run = drive_turn(seed);
        (run.hashes, run.contest)
    }
}

#[cfg(test)]
mod tests {
    use super::harness::*;
    use super::*;

    fn ctx() -> StageCtx {
        StageCtx::from_library(&[Girl::Solenne, Girl::Wrenna], false)
    }

    fn ctx_reduced() -> StageCtx {
        StageCtx::from_library(&[Girl::Solenne, Girl::Wrenna], true)
    }

    /// Perform every script of a run on one shared clock and
    /// collect the frame-hash stream.
    fn frame_stream(c: &StageCtx, run: &TurnRun, scripts: &[PresentationScript]) -> Vec<u64> {
        let mut out = Vec::new();
        let mut clock0 = 0u32;
        for (action, script) in run.actions.iter().zip(scripts) {
            let mut player = StagePlayer::new(c.clone(), clock0);
            player.start(action.clone(), script.clone());
            for f in 0..script.total_frames() {
                let fr = eval_frame(c, action, script, &action.primes_after, f, clock0);
                out.push(stage_frame_hash(&fr));
            }
            clock0 += script.total_frames();
            let _ = &mut player;
        }
        out
    }

    // ---------- G1: determinism ----------

    #[test]
    fn g1_same_seed_identical_scripts_and_frame_streams() {
        let c = ctx();
        let (run_a, scripts_a) = run_staged(&c, STAGED_TURN_SEED);
        let (run_b, scripts_b) = run_staged(&c, STAGED_TURN_SEED);
        let tables_a: Vec<String> = scripts_a.iter().map(|s| s.table()).collect();
        let tables_b: Vec<String> = scripts_b.iter().map(|s| s.table()).collect();
        assert_eq!(tables_a, tables_b, "script tables are byte-identical");
        assert_eq!(
            frame_stream(&c, &run_a, &scripts_a),
            frame_stream(&c, &run_b, &scripts_b),
            "frame-hash streams are identical"
        );
        // Control: a mutated seed must produce a different
        // run — the harness can tell difference from
        // sameness (the contest hash carries the RNG stream
        // state, so a different seed cannot collide).
        let (run_c, _scripts_c) = run_staged(&c, STAGED_TURN_SEED + 1);
        assert_ne!(
            run_a.hashes, run_c.hashes,
            "control: a different seed runs a different contest"
        );
    }

    // ---------- G2: one-way causality ----------

    #[test]
    fn g2_staged_play_equals_soak_play_by_state_hash() {
        let c = ctx();
        let (run, _scripts) = run_staged(&c, STAGED_TURN_SEED);
        let (soak_hashes, _) = run_unstaged(STAGED_TURN_SEED);
        assert_eq!(
            run.hashes, soak_hashes,
            "presentation consumed nothing and changed nothing"
        );
        // Control: a probe that takes one extra draw-
        // consuming verb desynchronises the comparison —
        // the gate can tell.
        let mut probe = drive_turn(STAGED_TURN_SEED).contest;
        let _ = probe.end_turn();
        assert_ne!(
            contest_hash(&probe),
            *run.hashes.last().unwrap(),
            "control: an extra verb moves the state hash"
        );
    }

    // ---------- G3: grammar completeness + planted refusals ----------

    #[test]
    fn g3_every_staged_script_validates() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        assert_eq!(scripts.len(), 4, "the staged turn stages four scripts");
        for s in &scripts {
            validate_script(s, &c).expect("staged scripts validate");
            hold_cap_check(s).expect("holds within the P-HIT cap");
        }
    }

    #[test]
    fn g3_planted_missing_phase_refuses_by_name() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        let mut broken = scripts[0].clone();
        broken.cues.retain(|q| q.phase != Phase::Travel);
        assert_eq!(
            validate_script(&broken, &c),
            Err(StageError::MissingPhase(Phase::Travel))
        );
    }

    #[test]
    fn g3_planted_short_settle_refuses_by_name() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        let mut broken = scripts[0].clone();
        for q in broken.cues.iter_mut().rev() {
            if q.phase == Phase::Settle && q.citation {
                q.frames = 6;
                break;
            }
        }
        assert!(matches!(
            validate_script(&broken, &c),
            Err(StageError::SettleTooShort { .. })
        ));
    }

    #[test]
    fn g3_planted_out_of_order_primer_pass_refuses_by_name() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        let detonate = scripts
            .iter()
            .find(|s| s.kind == ActionKind::Detonate)
            .expect("the turn detonates")
            .clone();
        let mut broken = detonate.clone();
        broken.primer_order.reverse();
        assert_eq!(
            validate_script(&broken, &c),
            Err(StageError::PrimerOutOfOrder)
        );
    }

    #[test]
    fn g3_planted_non_admitted_clip_refuses_by_name() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        let mut broken = scripts[0].clone();
        broken.cues[0].clip = Some(ClipRef {
            girl: Girl::Solenne,
            clip: "greeting_wave", // admitted for Wrenna, not Solenne
            at_frame: 0,
        });
        assert!(matches!(
            validate_script(&broken, &c),
            Err(StageError::NonAdmittedClip { .. })
        ));
    }

    // ---------- G4: no-freeze + skip equivalence ----------

    #[test]
    fn g4_no_freeze_outside_named_holds_and_skip_lands_identical() {
        let c = ctx();
        let (run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        for (action, script) in run.actions.iter().zip(&scripts) {
            // Hold frame ranges (hitstop) from the cue table.
            let mut hold_frames: Vec<bool> = vec![false; script.total_frames() as usize];
            let mut start = 0usize;
            for q in &script.cues {
                if q.hold {
                    for f in start..start + q.frames as usize {
                        hold_frames[f] = true;
                    }
                }
                start += q.frames as usize;
            }
            let hashes: Vec<u64> = (0..script.total_frames())
                .map(|f| {
                    stage_frame_hash(&eval_frame(
                        &c,
                        action,
                        script,
                        &action.primes_after,
                        f,
                        0,
                    ))
                })
                .collect();
            for w in 1..hashes.len() {
                if !hold_frames[w] {
                    assert_ne!(
                        hashes[w - 1],
                        hashes[w],
                        "frame {w} of script {} froze outside a named hold",
                        script.seq
                    );
                }
            }
            // Unskipped end state.
            let mut player = StagePlayer::new(c.clone(), 0);
            player.start(action.clone(), script.clone());
            while player.input_locked() {
                player.advance();
            }
            let end_unskipped = stage_frame_hash(&player.current().unwrap());
            // Skipped: citation shows for its full settle
            // duration, and the end state is identical.
            let mut skipper = StagePlayer::new(c.clone(), 0);
            skipper.start(action.clone(), script.clone());
            skipper.skip();
            let settle = script
                .cues
                .iter()
                .rev()
                .find(|q| q.phase == Phase::Settle && q.citation)
                .map(|q| q.frames)
                .unwrap_or(0);
            assert_eq!(
                skipper.citation_frames_remaining(),
                settle,
                "skip never truncates the Settle citation"
            );
            while skipper.input_locked() {
                skipper.advance();
            }
            let end_skipped = stage_frame_hash(&skipper.current().unwrap());
            assert_eq!(end_unskipped, end_skipped, "skip lands on the identical end state");
            // Control: a divergent skip (straight to the
            // final frame) truncates the citation and fails
            // the same measurement.
            let mut divergent = StagePlayer::new(c.clone(), 0);
            divergent.start(action.clone(), script.clone());
            divergent.frame = script.total_frames() - 1;
            assert_ne!(divergent.citation_frames_remaining(), settle);
        }
    }

    #[test]
    fn g4_planted_overlong_hold_fails_the_cap_check() {
        let c = ctx();
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        let mut broken = scripts[0].clone();
        for q in broken.cues.iter_mut() {
            if q.hold {
                q.frames = 30;
            }
        }
        assert!(matches!(
            hold_cap_check(&broken),
            Err(StageError::HoldTooLong { .. })
        ));
    }

    // ---------- G6: reduced-motion collapse ----------

    #[test]
    fn g6_reduced_motion_collapses_travel_and_recovery_only() {
        let c = ctx_reduced();
        let (run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        for s in &scripts {
            for q in &s.cues {
                match q.phase {
                    Phase::Travel | Phase::Recovery => {
                        assert_eq!(q.frames, 0, "reduced motion snaps {} ", q.phase.name())
                    }
                    Phase::Settle if q.citation => {
                        assert!(q.frames >= SETTLE_FLOOR, "the citation hold never collapses")
                    }
                    _ => {}
                }
            }
        }
        // The citation still shows in the performed stream.
        let action = &run.actions[0];
        let script = &scripts[0];
        let last = eval_frame(&c, action, script, &action.primes_after, script.total_frames() - 1, 0);
        assert!(last.citation.is_some(), "the outcome stays readable");
        // Control: the same action unreduced shows the §5
        // durations (the pair are each other's control).
        let plain = ctx();
        let (_r2, scripts2) = run_staged(&plain, STAGED_TURN_SEED);
        let travel: Vec<u32> = scripts2[0]
            .cues
            .iter()
            .filter(|q| q.phase == Phase::Travel)
            .map(|q| q.frames)
            .collect();
        assert_eq!(travel, vec![PARAMS.travel]);
    }

    // ---------- G8: admission discipline ----------

    #[test]
    fn g8_context_reads_the_admitted_set_and_nothing_else() {
        let c = ctx();
        assert_eq!(c.admitted.len(), playback::ADMITTED_CLIPS.len());
        // 12 since the interaction tranche: its record
        // re-derived the canon pin over the 12-clip admitted
        // set (superseding the 8-clip pin this test was
        // written against). G-L1 merge reconciliation.
        assert_eq!(playback::library().clips().len(), 12);
        // The one technique clip performs (ladder step 1);
        // Tend takes default staging (step 2) — no cue of
        // Wrenna's script cites a clip.
        let (_run, scripts) = run_staged(&c, STAGED_TURN_SEED);
        assert!(
            scripts[0].cues.iter().any(|q| q.clip.is_some()),
            "Vow of the Guard performs its admitted clip"
        );
        assert!(
            scripts[1].cues.iter().all(|q| q.clip.is_none()),
            "Tend stages by default — the common path"
        );
        assert_eq!(c.ladder_step(Girl::Wrenna), 2);
        assert_eq!(c.ladder_step(Girl::Petra), 3, "no admitted set: static plate step");
    }

    // ---------- scope: Fusion specified, not built ----------

    #[test]
    fn fusion_is_refused_by_name_in_tranche_1() {
        let c = ctx();
        let action = ResolvedAction {
            seq: 9,
            turn: 1,
            kind: ActionKind::Fusion,
            actor: Some(Girl::Solenne),
            technique: None,
            combined: Some("Guarded Mercy"),
            event: None,
            opposing: None,
            vent_target: None,
            need_delta: 0,
            state_after: ContestState::Ongoing,
            primes_after: Vec::new(),
            telegraph: None,
            telegraph_lead: false,
        };
        assert_eq!(script_for(&action, &c), Err(StageError::FusionNotBuilt));
    }

    // ---------- escalation law (§5.3) ----------

    #[test]
    fn equal_class_tier_and_delta_stage_identically() {
        let c = ctx();
        let (run, _s) = run_staged(&c, STAGED_TURN_SEED);
        let detonate = run
            .actions
            .iter()
            .find(|a| a.kind == ActionKind::Detonate)
            .expect("the turn detonates")
            .clone();
        let a = script_for(&detonate, &c).unwrap();
        let mut again = detonate.clone();
        again.seq = 99;
        again.turn = 7;
        let b = script_for(&again, &c).unwrap();
        // Scripts differ only in the seq they carry.
        assert_eq!(a.cues.len(), b.cues.len());
        for (x, y) in a.cues.iter().zip(&b.cues) {
            assert_eq!(x.phase, y.phase);
            assert_eq!(x.frames, y.frames);
            assert_eq!(x.subject, y.subject);
        }
    }
}

// ------------------------------------------------------------------
// Repertoire (alt structure) additions — SPEC §6/§9: additive only.
// No settled constant above is retuned by anything below.
// ------------------------------------------------------------------

/// Defended-chain parameters (Kotama determinations §2.3/§6.2,
/// converted x0.8 from boss-1101 Blocked 29/28/24/43f @30):
/// Blocked-Start 23f, Blocked-Loop 22f per answered beat,
/// Blocked-Hit 19f, Blocked-End recovery 34f.
pub const DEFENDED_START: u32 = 23;
pub const DEFENDED_LOOP: u32 = 22;
pub const DEFENDED_HIT: u32 = 19;
pub const DEFENDED_RECOVERY: u32 = 34;
/// Status-register transitions run at 12f (K-IA-03 default).
pub const STATUS_REGISTER_TRANSITION: u32 = 12;

/// The status-register overlay table (SPEC §3.1/§3.3): every
/// carried alt status owns a named register on its girl's figure.
/// An id absent here is unregistered — legibility is enforced,
/// not hoped for (G-ALT6).
pub fn status_register(status_id: &str) -> Option<&'static str> {
    match status_id {
        "softened" => Some("register_softened"),
        "exposed" => Some("register_exposed"),
        "exposed_boosted" => Some("register_exposed_boosted"),
        "momentum" => Some("register_momentum"),
        "ward" => Some("register_ward"),
        "compulsion_bane" => Some("register_compulsion"),
        "enchant_locked" => Some("register_enchant_locked"),
        "enchant_charge_gate" => Some("register_enchant_charge_gate"),
        _ => None,
    }
}

/// One status's overlay on a girl's figure.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StatusOverlay {
    /// The status id the overlay carries.
    pub status_id: String,
    /// Its register channel on the figure.
    pub register: &'static str,
    /// Register transition, frames (12f).
    pub transition_frames: u32,
}

/// Build the overlays for the statuses a girl currently carries.
/// An unregistered status refuses by name.
pub fn status_overlays(status_ids: &[&str]) -> Result<Vec<StatusOverlay>, StageError> {
    let mut out = Vec::new();
    for id in status_ids {
        match status_register(id) {
            Some(register) => out.push(StatusOverlay {
                status_id: id.to_string(),
                register,
                transition_frames: STATUS_REGISTER_TRANSITION,
            }),
            None => return Err(StageError::UnregisteredStatus { status: id.to_string() }),
        }
    }
    Ok(out)
}

/// The §6.1 cue-mapping registry (alt structure SPEC §6.1,
/// review F-11/F-12/F-13): every cue id the Repertoire engine can
/// emit names the motion/register mapping by which the event is
/// read. An id absent here is unmapped — G-ALT6's census fails
/// it by name. All mappings reuse the existing vocabulary
/// (Effect-layer glyphs, register channels, the Defended chain,
/// phase staging); no new constants, no new clips.
pub fn cue_mapping(cue_id: &str) -> Option<&'static str> {
    match cue_id {
        "flourish_ready" => Some("acting girl's Effect glyph swells once and holds"),
        "flourish_proc" => Some("Contact carries the tier-glyph treatment; held glyph clears in Recovery"),
        "softened_register" => Some("Umbra's register dulled; pendulum amplitude visibly reduced"),
        "momentum_gain" => Some("stack count shown as glyph count on the acting figure"),
        "momentum_decay" => Some("excess glyphs fade during her Anticipation"),
        "exposed_register" => Some("Umbra's register channel brightens one step (two for boosted)"),
        "ward_gain" => Some("glyph ring on the warded girl, count = Ward in 5-point bands"),
        "ward_absorb" => Some("ring glyphs consumed at Contact as Ward absorbs"),
        "ward_wipe" => Some("the ring clears in her Anticipation at turn start — never silently"),
        "resistance_proc" => Some("Defended-chain micro-beat (Blocked-Start/Hit compressed) on the girl"),
        "draw_fresh" => Some("five card glyphs arrive at the hand position"),
        "discard_hand" => Some("hand glyphs leave downward to the discard position"),
        "breath_refill" => Some("the Breath glyphs re-light in order"),
        "reshuffle" => Some("discard glyphs visibly return to the deck position before the draw"),
        "curse_injection" => Some("an Umbra-side glyph travels to the party's discard and lands as a card glyph"),
        "curse_erasure" => Some("the card's glyph dissolves in place — visibly removed, never confusable with injection"),
        "exhaust" => Some("the played card's glyph exits upward off the stage"),
        "variant_fork" => Some("the card's two forms show as a forked glyph; the chosen branch lights, the other clears"),
        "charge_gain" => Some("family glyph count rises on the girl"),
        "charge_spend" => Some("family glyphs clear at the play that spends them"),
        "charge_tax" => Some("one family glyph on the taxed girl is visibly taken by Umbra's figure at her turn start"),
        "enchant_marker" => Some("a lock glyph rides the affected card's figure-side marker while the enchantment stands"),
        "phase_break" => Some("Umbra's phase-break staging: re-telegraphed move table on her figure"),
        "endure_pip" => Some("one turn pip lights on the stage edge per survived turn"),
        "raw_through_ward" => Some("the Raw pressure passes the Ward ring untouched — the ring does not consume"),
        "mark_write" => Some("during the Resolution Settle, the girl's track register travels by the write's size"),
        "threshold_shift" => Some("a named register shift at the crossing (boon kindles / bane takes hold) before the citation"),
        "boon_availability" => Some("the boon card enters the collection view with its family glyph lit (hub)"),
        "transformation_event" => Some("hub beat: the basic's card glyph is replaced by the kink form's glyph on her figure, in her track register"),
        _ => None,
    }
}

/// Validate an alt-structure script: all six phases present in
/// order and the Settle citation at or above the 12f floor.
pub fn validate_alt_script(script: &PresentationScript) -> Result<(), StageError> {
    if script.cues.is_empty() { return Err(StageError::EmptyScript); }
    let mut seen: Vec<Phase> = Vec::new();
    for c in &script.cues {
        if seen.last() != Some(&c.phase) { seen.push(c.phase); }
    }
    // Defended scripts replace Travel/Contact with the Blocked
    // sequence (Contact-class cues); the six-phase order is checked
    // on the phases present, which must be a subsequence of ALL.
    let mut idx = 0;
    for p in &seen {
        match Phase::ALL[idx..].iter().position(|x| x == p) {
            Some(off) => idx += off + 1,
            None => return Err(StageError::MissingPhase(*p)),
        }
    }
    if !seen.contains(&Phase::Anticipation) || !seen.contains(&Phase::Settle) {
        return Err(StageError::MissingPhase(Phase::Settle));
    }
    let settle: u32 = script.cues.iter().filter(|c| c.phase == Phase::Settle).map(|c| c.frames).sum();
    if settle < PARAMS.settle { return Err(StageError::SettleTooShort { frames: settle, floor: PARAMS.settle }); }
    if !script.cues.iter().any(|c| c.citation) { return Err(StageError::NoSettleCitation); }
    Ok(())
}
