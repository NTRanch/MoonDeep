//! MoonDeep core slice — the contracts state machine on the
//! current canon: the merged economy, the five conditioning
//! tracks, the Untouched vow, and Umbra's conditioning pressure.
//!
//! Design basis (MoonDeep repo, branch
//! pax/moondeep-slint-design-20261126):
//! - design-contracts.md §5 (proposers, value, the envelope),
//!   §6 (enforcement, the ledger log, the vow), §13 (Decision 1:
//!   the merged economy — Lust the one wanting-side currency,
//!   Corruption a ledger of per-track marks, Faith the vow
//!   currency and power battery; Desire and Resolve retired),
//!   §14 (the Dairy route; §14.6: purification never vents
//!   need), §15 (embodiment dynamics: threshold, boon,
//!   investment, need, fixation, resolution; D13: need is
//!   visible and at cap fires deterministically at her next
//!   turn; D15: need feed proportional to output), §16 (Umbra
//!   conditions; D18 she works the neglected; D19 telegraphed;
//!   D20 sustained equity decays conditioning).
//! - design-conditioning-tracks.md §2 (the clocks), §4 (the
//!   five tracks), §5 (the Untouched Path: Temptation gains,
//!   the next-rest check, the morning-after state).
//! - The campaign layer (the game's levels): design-
//!   contracts.md §3/§12 Decision 5 (the chapter set and
//!   order — Charter / Battle / Table / Body / World /
//!   Depth), §9 (the starter clause registry, authored here
//!   as each chapter's opening table); design-party.md §1
//!   (the roster and support functions), §8 (the active
//!   party of four and the bench: swaps at rest points,
//!   bench temptation, recompense), §11.2/§11.4 (staggered
//!   joins, one member and one lesson per chapter; the cap
//!   bites only when Vesper joins), §12.1 (the first-night
//!   dream: first rest after joining; the lust mark; the
//!   teaching); design-setting.md §9 (the three endings,
//!   evaluated in Depth). Where the design leaves chapter
//!   pacing open (§11.5), the advancement quotas below are
//!   slice tuning, labelled as such.
//!
//! The grammar's signature survives the port: a signed clause's
//! § number is **positional** — computed from its place among
//! the in-force clauses of its article, never stored. Strike a
//! clause and every later clause in the article renumbers.
//!
//! Numbers the design leaves as tuning are slice tuning,
//! labelled as such where they live. Everything here is pure
//! logic — no Slint types — and serializable end to end: a
//! save slot is exactly this struct as JSON.

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

// ---------- slice tuning (the design's open numbers, set here) ----------

/// Faith Solenne starts the night with (the retired Resolve
/// stack, arithmetic unchanged per §13.5).
pub const START_FAITH: i32 = 3;
/// Umbra's opening Control Share (percent). She is resident,
/// after all — the ledger starts tilted, not level.
pub const START_SHARE: i32 = 8;
/// Lust she arrives with: she was wanting before the first
/// clause was ever laid on the table (§13.1's income is acts;
/// the slice seeds the wallet so the strike economy can move).
pub const START_LUST: i32 = 25;
/// The negotiation envelope (§5): a proposal at or under this
/// value signs at face; above it, the difference is paid in
/// Lust — or in Faith while the vow holds (§13.5).
pub const ENVELOPE: i32 = 20;
/// Striking costs this multiple of the clause's current value
/// (§5's removal asymmetry, denomination per §13).
pub const STRIKE_MULTIPLE: i32 = 2;
/// Taps before a vetoed clause is proposed again.
pub const REPROPOSE_TAPS: u32 = 3;
/// The Faith-stack ceiling the vow's daily benefit accrues to
/// (tracks doc §5: +1 stack per day the vow holds, cap 10).
pub const FAITH_STACK_CAP: i32 = 10;
/// Temptation at which the next rest runs the vow check (§5).
pub const TEMPTATION_MAX: i32 = 100;
/// Temptation fed by a signed Umbra/World clause while the vow
/// holds: the §5 lust-entry rate (+2) at §12.4's double rate.
pub const TEMPTATION_PER_SIGN: i32 = 4;
/// Temptation fed by vetoing one of Umbra's proposals (§5:
/// saying no costs +1).
pub const TEMPTATION_PER_VETO: i32 = 1;
/// Temptation per installed track whose craving stands unmet
/// at a rest (§5: +3/day).
pub const TEMPTATION_PER_UNMET: i32 = 3;
/// Temptation fed by entering subspace while sworn (§5: +5).
pub const TEMPTATION_SUBSPACE: i32 = 5;
/// Temptation fed when a fixation fires while the vow holds:
/// the §12.4 split — it still fires, at the double rate.
pub const TEMPTATION_FIXATION: i32 = 10;
/// The deterministic form of §5's next-rest check (the design
/// rolls her Faith stacks as a dice pool; the slice holds if
/// her hardened maximum has reached this — labelled tuning).
pub const VOW_HOLD_FAITH_MAX: i32 = 6;
/// Temptation a held check settles to.
pub const TEMPTATION_AFTER_HOLD: i32 = 60;
/// Temptation the morning after a break (§5/§6: resets to 40).
pub const TEMPTATION_AFTER_BREAK: i32 = 40;
/// Marks a break writes on the dominant-craving track: one
/// tier's worth of conditioning at the slice's marks scale,
/// at enemy-imprint rate (§5).
pub const BREAK_MARKS: i32 = 4;
/// Re-swearing the vow, once, at double price (§5) — paid in
/// Faith, the vow side's only currency in the slice.
pub const RESWEAR_COST: i32 = 4;
/// Need ceiling (D13: pressure is visible, capped, and at cap
/// the fixation fires deterministically).
pub const NEED_MAX: i32 = 100;
/// Need a fired fixation vents down to.
pub const NEED_AFTER_FIXATION: i32 = 25;
/// Marks a fired fixation writes on its track.
pub const FIXATION_MARKS: i32 = 2;
/// Rest need production per track before decay: embodiment
/// makes more of what it is (§15.1 element 4).
pub const NEED_PRODUCTION_BASE: i32 = 4;
/// Rest need decay per track (§15.1: pressure decays slowly
/// at rest; production outruns it once a track embodies).
pub const NEED_DECAY: i32 = 3;
/// A need at or above this at rest is an unmet craving (§5).
pub const UNMET_NEED: i32 = 50;
/// Lust cost of one investment level on a track (§15.1
/// element 3: Lust buys investment on stated axes).
pub const INVEST_COST: i32 = 5;
/// Investment levels a track can hold in the slice.
pub const INVEST_MAX: i32 = 5;
/// Marks an investment writes (§13.2: every Lust spend writes
/// marks for what the act was).
pub const INVEST_MARKS: i32 = 2;
/// Marks one practice of a track's act writes: the Self source
/// at the tracks doc's clean rate, abstracted (§2 table).
pub const PRACTICE_MARKS: i32 = 1;
/// Faith cost of one purification rite (§13.4).
pub const PURIFY_COST: i32 = 1;
/// Marks one rite burns (§13.4; never touches need, §14.6).
pub const PURIFY_BURN: i32 = 5;
/// The ledger log's cap (§6: the last 100 entries).
pub const LOG_CAP: usize = 100;

// ---------- campaign tuning (design-party §11.5: pacing is
// the tuning spec's; these are the slice's numbers) ----------

/// Clauses of the current chapter that must be signed
/// before the chapter can turn (Depth asks only one: its
/// chapter is the endgame, not a quota).
pub const CHAPTER_SIGN_QUOTA: u32 = 2;
/// The Depth chapter's signing quota.
pub const DEPTH_SIGN_QUOTA: u32 = 1;
/// Marks a first-night dream's lust mark writes on the
/// new member's own track (party §12.2).
pub const DREAM_MARKS: i32 = 3;
/// Lust price of attending to one member for a cycle —
/// feeding her expected share in the coin the slice has
/// (party §8: her share falls due whether she is fielded
/// or not).
pub const ATTEND_COST: i32 = 2;
/// Erosion at which a benched member's recompense is
/// announced at a rest — a full cycle before it lands
/// (party §8: a recompense is never a surprise).
pub const RECOMPENSE_THRESHOLD: i32 = 60;
/// Erosion a benched member accrues per rest (party §8:
/// exclusion with no venting — the sharpest driver of
/// §9.2's reason erosion).
pub const BENCH_EROSION_PER_REST: i32 = 10;
/// Erosion a fielded member accrues per rest once her
/// neglect stands at three cycles or more (party §9.2:
/// erosion also accrues under sustained unmet share).
pub const NEGLECT_EROSION_PER_REST: i32 = 4;
/// Erosion an attended cycle vents (party §16.10's cure
/// reads on the bench gauge as it reads on depth).
pub const EROSION_RELIEF: i32 = 5;
/// Marks a fired recompense writes on the collector's
/// track (party §8: its cost is exactly the corruption
/// it works on Solenne — marks and need, no surcharge).
pub const RECOMPENSE_MARKS: i32 = 4;
/// Need a fired recompense raises on the collector's
/// track.
pub const RECOMPENSE_NEED: i32 = 20;
/// Need Wrenna's tending relieves from the loudest track
/// (party §1: craving relief is her support function).
pub const TEND_RELIEF: i32 = 25;
/// Lust Petra's book-keeping costs the party purse
/// (party §1: upkeep and wages discipline are her work).
pub const BALANCE_COST: i32 = 3;
/// Control Share at which the Inversion ending stands
/// (setting §9: the voices change places).
pub const INVERSION_SHARE: i32 = 60;

// ---------- tracks ----------

/// The five conditioning paths (tracks doc §4). Corruption is
/// a ledger of marks in these tracks (§13.2) — never a scalar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Track {
    /// §4.1 — breasts → the hucow.
    Dairy,
    /// §4.2 — the consensual TPE.
    Slave,
    /// §4.3 — mind → the emptied girl.
    Brainwashed,
    /// §4.4 — rope → the held girl.
    Bondage,
    /// §4.5 — womb → the vessel.
    Breeding,
}

impl Track {
    /// All five, in design order.
    pub const ALL: [Track; 5] = [
        Track::Dairy,
        Track::Slave,
        Track::Brainwashed,
        Track::Bondage,
        Track::Breeding,
    ];

    /// Position in state arrays.
    pub fn index(self) -> usize {
        match self {
            Track::Dairy => 0,
            Track::Slave => 1,
            Track::Brainwashed => 2,
            Track::Bondage => 3,
            Track::Breeding => 4,
        }
    }

    /// The path's name.
    pub fn name(self) -> &'static str {
        match self {
            Track::Dairy => "Dairy",
            Track::Slave => "Slave",
            Track::Brainwashed => "Brainwashed",
            Track::Bondage => "Bondage",
            Track::Breeding => "Breeding",
        }
    }

    /// The hidden desire the path surfaces (the tracks doc's
    /// consent-legibility line: conditioning never installs a
    /// foreign desire; it surfaces one already there).
    pub fn desire_line(self) -> &'static str {
        match self {
            Track::Dairy => "to have the fullness be someone else's work",
            Track::Slave => "to be told, and to have the telling be enough",
            Track::Brainwashed => "to stop thinking, and be emptied of the effort",
            Track::Bondage => "to have the stillness imposed, so her will can rest",
            Track::Breeding => "to be used as the vessel she keeps swept and unused",
        }
    }

    /// The threshold's boon (§13.3/§15.1: every threshold is a
    /// pair — this is the first half).
    pub fn boon(self) -> &'static str {
        match self {
            Track::Dairy => "milk that heals",
            Track::Slave => "Perfect Service",
            Track::Brainwashed => "On Command — the blank drops in",
            Track::Bondage => "the Anchorhold",
            Track::Breeding => "the enemy's blessing",
        }
    }

    /// The threshold's cost (§13.3: the second half, landing
    /// with the boon, never instead of it).
    pub fn cost(self) -> &'static str {
        match self {
            Track::Dairy => "her body keeps making more",
            Track::Slave => "she waits to be told",
            Track::Brainwashed => "her thoughts empty on cue",
            Track::Bondage => "stillness must be imposed, never chosen",
            Track::Breeding => "the vessel must be used, or it aches",
        }
    }

    /// The track's act — the verb that vents its need (§15.1
    /// element 6: the state resolves only by the act).
    pub fn act_name(self) -> &'static str {
        match self {
            Track::Dairy => "Milk",
            Track::Slave => "Serve",
            Track::Brainwashed => "Empty",
            Track::Bondage => "Be Held",
            Track::Breeding => "Present",
        }
    }

    /// The fixation's name (§15.1 element 5; §15.2–§15.8).
    pub fn fixation_name(self) -> &'static str {
        match self {
            Track::Dairy => "the forced need",
            Track::Slave => "the waiting",
            Track::Brainwashed => "the offering",
            Track::Bondage => "the holding",
            Track::Breeding => "the presenting",
        }
    }

    /// Whether the track's act is self-play — the vow suspends
    /// it with all self-play (§13.5, §15.1's second law).
    pub fn act_is_self_play(self) -> bool {
        matches!(self, Track::Dairy | Track::Brainwashed)
    }

    /// The line spoken when this track's fixation fires.
    fn fixation_line(self) -> &'static str {
        match self {
            Track::Dairy => {
                "The fullness decides for her. The turn is not hers until it is answered."
            }
            Track::Slave => "She is waiting to be told — and the waiting takes the whole turn.",
            Track::Brainwashed => "The offering happens by itself. Her thoughts arrive after it.",
            Track::Bondage => {
                "She holds the stillness she was given, and the turn passes inside it."
            }
            Track::Breeding => "She presents, because the vessel insists. The turn belongs to it.",
        }
    }
}

/// One track's standing state. Marks are the §13.2 ledger;
/// conditioning and tier derive from them and are never
/// stored. Need is a body state (§15.1 element 4): not marks,
/// not spent, vented only by the act or slow rest decay.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct TrackState {
    /// Corruption marks written on this track.
    pub marks: i32,
    /// Need pressure, 0–100, visible (D13).
    pub need: i32,
    /// Investment levels bought with Lust (§15.1 element 3).
    pub investment: i32,
}

impl TrackState {
    /// Conditioning, 0–100 (tracks doc §2: per-track,
    /// tiered 0–5). Slice scale: five conditioning per mark,
    /// so the threshold (tier 1) stands at four marks.
    pub fn conditioning(&self) -> i32 {
        (self.marks * 5).clamp(0, 100)
    }

    /// The track's tier, 0–5. Tier 1 is the embodiment
    /// threshold: the boon exists from here (§15.1 element 1).
    pub fn tier(&self) -> i32 {
        self.conditioning() / 20
    }

    /// Whether the threshold has been crossed and the boon
    /// (and its act) exists.
    pub fn installed(&self) -> bool {
        self.tier() >= 1
    }
}

// ---------- the vow ----------

/// The Untouched vow's standing (tracks doc §5; contracts
/// §6: a constitutional clause, outside the economy).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Vow {
    /// Sworn, never broken.
    Sworn,
    /// Broken once; she may re-swear, once, at double price.
    Broken,
    /// Sworn again after a break.
    Resworn,
    /// Broken after the re-swear. No third swearing.
    Lapsed,
}

impl Vow {
    /// Whether the vow currently holds — the state in which
    /// Faith denominates the economy and self-play suspends.
    pub fn holds(self) -> bool {
        matches!(self, Vow::Sworn | Vow::Resworn)
    }

    /// The vow's name for the wheel.
    pub fn label(self) -> &'static str {
        match self {
            Vow::Sworn => "Untouched — sworn",
            Vow::Broken => "Untouched — broken",
            Vow::Resworn => "Untouched — sworn again",
            Vow::Lapsed => "Untouched — lapsed",
        }
    }
}

// ---------- the campaign: chapters, the party, endings ----------

/// The game's levels: the fixed chapter set and order
/// (contracts §3, §12 Decision 5). A clause's article is
/// its chapter's number; citations cite position inside
/// the chapter, so the campaign and the Ledger share one
/// numbering by construction.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Chapter {
    /// §1 of the Ledger; the tutorial chapter (party §11.4).
    #[default]
    Charter,
    /// The expedition's chapter; Petra joins.
    Battle,
    /// The table's chapter; Tamsin joins.
    Table,
    /// The body's chapter; Sable joins.
    Body,
    /// The world's chapter; Vesper joins.
    World,
    /// The endgame; join-free (party §11.2).
    Depth,
}

impl Chapter {
    /// All six, in the fixed order.
    pub const ALL: [Chapter; 6] = [
        Chapter::Charter,
        Chapter::Battle,
        Chapter::Table,
        Chapter::Body,
        Chapter::World,
        Chapter::Depth,
    ];

    /// The chapter's § number (its article).
    pub fn number(self) -> u32 {
        match self {
            Chapter::Charter => 1,
            Chapter::Battle => 2,
            Chapter::Table => 3,
            Chapter::Body => 4,
            Chapter::World => 5,
            Chapter::Depth => 6,
        }
    }

    /// The chapter's name.
    pub fn name(self) -> &'static str {
        match self {
            Chapter::Charter => "Charter",
            Chapter::Battle => "Battle",
            Chapter::Table => "Table",
            Chapter::Body => "Body",
            Chapter::World => "World",
            Chapter::Depth => "Depth",
        }
    }

    /// The next chapter, if any.
    pub fn next(self) -> Option<Chapter> {
        Chapter::ALL.get(self.number() as usize).copied()
    }

    /// The member who joins at this chapter's turning
    /// (party §11.2's table). Charter opens with the start
    /// pair already sworn; Depth is join-free.
    pub fn join_member(self) -> Option<Member> {
        match self {
            Chapter::Battle => Some(Member::Petra),
            Chapter::Table => Some(Member::Tamsin),
            Chapter::Body => Some(Member::Sable),
            Chapter::World => Some(Member::Vesper),
            Chapter::Charter | Chapter::Depth => None,
        }
    }

    /// The member whose lesson this chapter teaches
    /// (party §11.2: one member, one system face, at a
    /// time). Depth teaches no new face — it examines all.
    pub fn lesson_member(self) -> Option<Member> {
        match self {
            Chapter::Charter => Some(Member::Wrenna),
            Chapter::Battle => Some(Member::Petra),
            Chapter::Table => Some(Member::Tamsin),
            Chapter::Body => Some(Member::Sable),
            Chapter::World => Some(Member::Vesper),
            Chapter::Depth => None,
        }
    }

    /// Clauses of this chapter that must be signed before
    /// it turns (slice tuning, §11.5's open pacing).
    pub fn sign_quota(self) -> u32 {
        match self {
            Chapter::Depth => DEPTH_SIGN_QUOTA,
            _ => CHAPTER_SIGN_QUOTA,
        }
    }

    /// The chapter's opening line, in the world's voice.
    pub fn intro_line(self) -> &'static str {
        match self {
            Chapter::Charter => {
                "The Charter chapter: the well, the vow, and the first clauses — a party of two, and the kindest companion."
            }
            Chapter::Battle => {
                "The Battle chapter: the expedition goes out, and the table learns what victory leaves behind."
            }
            Chapter::Table => {
                "The Table chapter: service, address, and who is fed — the ledger learns manners."
            }
            Chapter::Body => {
                "The Body chapter: what the tracks make of her, worn openly now — presentation is a clause too."
            }
            Chapter::World => {
                "The World chapter: the shrine, the tithe, the seventh day — the valley itself takes a seat at the table."
            }
            Chapter::Depth => {
                "The Depth chapter: no one new is coming. What was signed is what she is; the chronicle prepares its page."
            }
        }
    }
}

/// One of the five called women (party §1's roster). Each
/// carries one affinity — one track — per §16.3's
/// one-path keying and §16.5's one-member-one-path rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Member {
    /// Dairy — the white mage (party §1.1).
    Wrenna,
    /// Slave — the alchemist (party §1.2).
    Petra,
    /// Brainwashed — the black mage (party §1.3).
    Sable,
    /// Bondage — the druid (party §1.4).
    Tamsin,
    /// Breeding — the knight (party §1.5).
    Vesper,
}

impl Member {
    /// All five, in roster order (§1's numbering).
    pub const ALL: [Member; 5] = [
        Member::Wrenna,
        Member::Petra,
        Member::Sable,
        Member::Tamsin,
        Member::Vesper,
    ];

    /// Position in state arrays (roster order).
    pub fn index(self) -> usize {
        match self {
            Member::Wrenna => 0,
            Member::Petra => 1,
            Member::Sable => 2,
            Member::Tamsin => 3,
            Member::Vesper => 4,
        }
    }

    /// Her name.
    pub fn name(self) -> &'static str {
        match self {
            Member::Wrenna => "Wrenna",
            Member::Petra => "Petra",
            Member::Sable => "Sable",
            Member::Tamsin => "Tamsin",
            Member::Vesper => "Vesper",
        }
    }

    /// Her affinity: the one track she is keyed to.
    pub fn track(self) -> Track {
        match self {
            Member::Wrenna => Track::Dairy,
            Member::Petra => Track::Slave,
            Member::Sable => Track::Brainwashed,
            Member::Tamsin => Track::Bondage,
            Member::Vesper => Track::Breeding,
        }
    }

    /// Her party role (party §1's table).
    pub fn role(self) -> &'static str {
        match self {
            Member::Wrenna => "the white mage",
            Member::Petra => "the alchemist",
            Member::Sable => "the black mage",
            Member::Tamsin => "the druid",
            Member::Vesper => "the knight",
        }
    }

    /// The chapter at whose turning she joins (§11.2).
    pub fn join_chapter(self) -> Chapter {
        match self {
            Member::Wrenna => Chapter::Charter,
            Member::Petra => Chapter::Battle,
            Member::Tamsin => Chapter::Table,
            Member::Sable => Chapter::Body,
            Member::Vesper => Chapter::World,
        }
    }

    /// Her post before she joins — where the world keeps
    /// her, visible doing the work (§11.2: called is not
    /// joined; she can be met, known, and watched).
    pub fn post(self) -> &'static str {
        match self {
            Member::Wrenna => "the infirmary, at Solenne's side since childhood",
            Member::Petra => "the stores, mid-experiment",
            Member::Sable => "the expedition's casters, at full volume",
            Member::Tamsin => "the watch, at leaf-pace",
            Member::Vesper => "the rite office, carrying its furniture one-handed",
        }
    }

    /// The one system face her joining teaches (§11.2).
    pub fn lesson_name(self) -> &'static str {
        match self {
            Member::Wrenna => "Tend — care as a managed system",
            Member::Petra => "Balance — the equity ledger itself",
            Member::Tamsin => "Anchorhold — field control",
            Member::Sable => "Recon — the subtle feeds",
            Member::Vesper => "Bless — rites and sanctified ground",
        }
    }

    /// Her lesson verb's short name, for buttons.
    pub fn verb_name(self) -> &'static str {
        match self {
            Member::Wrenna => "Tend",
            Member::Petra => "Balance",
            Member::Sable => "Recon",
            Member::Tamsin => "Anchorhold",
            Member::Vesper => "Bless",
        }
    }

    /// Her joining scene, in her register (§11.2's
    /// delivery note). Content authored for the shell
    /// from the design's scene placements.
    pub fn join_line(self) -> &'static str {
        match self {
            Member::Wrenna => {
                "Wrenna arrives having already fallen out of the infirmary door once, herbs everywhere, entirely unbothered. \"You kept the well waiting,\" she announces, to the well. She has been Solenne's since childhood; the oath is a formality the ledger insists on."
            }
            Member::Petra => {
                "Petra steps out of the stores mid-experiment, goggles up, and explains the experiment at length before anyone asks. The oath, when it comes, is itemised. She has already opened a ledger page with Solenne's name on it."
            }
            Member::Tamsin => {
                "Tamsin's arrival is the calmest event of the chapter: one day she is on the watch, and the next she is simply — also — Solenne's, like weather settling. The ropes at her belt do not so much as creak."
            }
            Member::Sable => {
                "Sable's joining can be heard from the yard. The systems she brings are the quietest in the game; her delivery of them is the loudest — she has been saving the announcement, and the whole camp gets it at full volume."
            }
            Member::Vesper => {
                "Vesper arrives carrying the rite office's furniture one-handed and swears her oath with a knight's full strength — then loses her composure entirely over a chipped cup in the camp within the hour."
            }
        }
    }

    /// Her first-night dream, in one breath (party §12:
    /// her own ground, emptied of everyone but the two of
    /// them; the seduction is her hidden desire answered —
    /// Wrenna is milked, Petra is kept, Sable is emptied,
    /// Tamsin is held, Vesper is filled).
    pub fn dream_line(self) -> &'static str {
        match self {
            Member::Wrenna => {
                "The infirmary, at night, empty but for her — and a woman with Solenne's face who knows the fullness's ache exactly, and answers it. Wrenna wakes with a mark she cannot file under any name she owns, and a wanting."
            }
            Member::Petra => {
                "The camp, in perfect order — and a woman with Solenne's face who keeps her, comprehensively, the way the stores keep their shelves. Petra wakes itemising a mark that appears in no ledger she keeps."
            }
            Member::Sable => {
                "The chapel, after the last office — and a woman with Solenne's face who talks her down, and down, until the thoughts stop arriving. Sable wakes emptied and, for once, quiet about it. There is a mark."
            }
            Member::Tamsin => {
                "The post, at the dead hour — and a woman with Solenne's face who holds her the way she holds everyone else, past asking. Tamsin wakes at leaf-pace, held still by a mark she did not set."
            }
            Member::Vesper => {
                "The rite chamber, consecrated and empty — and a woman with Solenne's face who officiates the vessel's filling with the shrine's grammar entire. Vesper wakes glowing and furious at glowing. The mark keeps its own counsel."
            }
        }
    }

    /// Her recompense, when the bench's price comes due
    /// (party §8's shapes, in her register).
    pub fn recompense_line(self) -> &'static str {
        match self {
            Member::Wrenna => {
                "Wrenna claims Solenne for the infirmary: an examination, a milking 'overdue by the schedule she keeps' — a cascade of fussing and accidents she sails through oblivious, collecting the patient she was denied."
            }
            Member::Petra => {
                "Petra issues Solenne a rota: a service shift owed to the house, camp discipline catching up — with a new experimental protocol attached, purely for research."
            }
            Member::Sable => {
                "Sable requests Solenne sit the offices with her — the private rite she has been saving through every bench day, announced at full volume for days beforehand — and talks her down in it."
            }
            Member::Tamsin => {
                "Tamsin calls a drill in her mellowest voice: posture inspection, the Anchorhold set and held past drill length, worked at leaf-pace."
            }
            Member::Vesper => {
                "Vesper summons Solenne to a rite the bench kept her from officiating in the field, and conducts it on her at camp with a knight's full strength in the handling."
            }
        }
    }
}

/// Whether a member stands outside the oath, sworn and
/// fielded, or sworn and benched (party §8/§11.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum MemberStatus {
    /// Called and present at her post — not yet sworn.
    /// No equity share accrues; §16's aim waits (§11.2).
    #[default]
    Present,
    /// Sworn to the party and fielded beside Solenne.
    Active,
    /// Sworn, and sitting at camp. The bench holds only
    /// the sworn (§11.4).
    Benched,
}

/// One member's standing in the campaign. Neglect counts
/// rests since she was last attended; erosion is party
/// §9.2's member reason erosion — the general quantity
/// bench temptation feeds — kept visible on purpose
/// (§5.3/§8 telegraphing: her gauges read on the roster).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MemberState {
    /// Outside the oath, active, or benched.
    pub status: MemberStatus,
    /// Rests since she was last attended or worked her
    /// lesson.
    pub neglect: u32,
    /// Reason erosion, 0–100 (§9.2's mirror quantity).
    pub erosion: i32,
    /// Equity shares received (T-47's bookkeeping, in the
    /// slice's units: attendances and distributions).
    pub equity: i32,
    /// Whether her first-night dream has come (§12.1) —
    /// and with it, her teaching (§12.3).
    pub dreamed: bool,
    /// Whether her recompense stands announced for the
    /// next rest (§8: telegraphed a cycle before it lands).
    pub announced: bool,
    /// The day her lesson was last worked.
    pub last_act_day: u32,
    /// The day she was last attended.
    pub last_attend_day: u32,
}

/// The roster as a campaign opens: the start pair sworn
/// (party §11.1 — Solenne and her childhood friend), the
/// other four called and at their posts.
fn default_roster() -> [MemberState; 5] {
    let mut roster = [MemberState::default(); 5];
    roster[Member::Wrenna.index()].status = MemberStatus::Active;
    roster
}

/// The three endings, in the world's terms (setting §9).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ending {
    /// The voices change places; the sister who returns
    /// signs with the other hand.
    Inversion,
    /// The subjugation ending: she leaves the order into
    /// a keeper's household, emptied of deciding.
    Reprieve,
    /// The positive ending (working name, tracks §4.5):
    /// the becoming stayed so entirely on the book that
    /// the book made room.
    BlessedWomb,
}

impl Ending {
    /// The ending's filed name.
    pub fn name(self) -> &'static str {
        match self {
            Ending::Inversion => "The Inversion",
            Ending::Reprieve => "The Reprieve",
            Ending::BlessedWomb => "The Blessed Womb",
        }
    }

    /// The chronicle's entry for the ending.
    pub fn line(self) -> &'static str {
        match self {
            Ending::Inversion => {
                "The chronicle files it under its rarest entry: the voices changed places, and the sister who returned to chapter signs with the other hand."
            }
            Ending::Reprieve => {
                "The register itemises, and does not judge: a sister left the order into a keeper's household, blissfully emptied of deciding. The town calls it a marriage."
            }
            Ending::BlessedWomb => {
                "The chronicle's oldest pattern: her becoming stayed so entirely on the book that the book itself made room. The valley calls it a blessing, and is, for once, exactly right."
            }
        }
    }
}

/// A chapter's authored opening table: the starter
/// registry's clauses for that chapter (contracts §9),
/// in registry order. Display text is authored here, at
/// content time, as §9 directs; gates are the registry's
/// own. Charter's table is the opening queue `Game::new`
/// already lays (plus the vow itself, which is a state,
/// not a clause) — so Charter authors nothing new.
fn chapter_clauses(chapter: Chapter) -> Vec<Clause> {
    match chapter {
        Chapter::Charter => Vec::new(),
        Chapter::Battle => vec![
            // §9.2 `trance-tuition` — World. The imprint's
            // track choice is collapsed to the chapter's
            // lesson track at the slice's scale; the rate
            // is the registry's enemy rate (10).
            Clause::new(
                2,
                "the town harvests what the trance left in her",
                "the imprint shall feed the Slave path at the enemy rate",
                Proposer::World,
                Some(Track::Slave),
                false,
                ValueParts::new(5, 2),
            ),
            // §9.3 `yield-covenant` — Umbra; gate: Slave
            // tier ≥ 2.
            Clause::new(
                2,
                "a grapple takes her in the field",
                "yielding shall convert the hold to Lust and imprint, at the partner rate",
                Proposer::Umbra,
                Some(Track::Slave),
                false,
                ValueParts::new(3, 3),
            )
            .gated(Gate::TrackTier(Track::Slave, 2)),
            // §9.4 `steered-succumb` — Umbra; gate: Depth
            // ≥ 4, read in the slice as her share of the
            // room standing deep.
            Clause::new(
                2,
                "the succumb band closes around her thoughts",
                "Umbra's menu shall be offered inside the band",
                Proposer::Umbra,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(4, 2),
            )
            .gated(Gate::ShareAtLeast(40)),
        ],
        Chapter::Table => vec![
            // §9.5 `odile-first` — Umbra; gate: dominant
            // track tier ≥ 3.
            Clause::new(
                3,
                "a conversation opens at the table",
                "Umbra's options shall surface first",
                Proposer::Umbra,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(3, 2),
            )
            .gated(Gate::AnyTrackTier(3)),
            // §9.6 `the-name-she-answers-to` — World (a
            // track operator); the form of address is the
            // operator's closed list, carried in the text.
            Clause::new(
                3,
                "the house's keeper addresses her by the house's name for her",
                "she shall answer to it in the house's scenes",
                Proposer::World,
                Some(Track::Slave),
                false,
                ValueParts::new(3, 2),
            ),
            // §9.7 `craving-confessed` — Solenne; she
            // proposes her own relief, priced low.
            Clause::new(
                3,
                "a craving stands overdue and unspoken",
                "she shall raise it herself at the next conversation",
                Proposer::Solenne,
                None,
                false,
                ValueParts::new(2, 1),
            ),
        ],
        Chapter::Body => vec![
            // §9.8 `next-day-dressing` — Umbra or World;
            // the presentation set is the chapter track's
            // stage list at the slice's scale.
            Clause::new(
                4,
                "the day turns and the queue delivers its dressing",
                "the queued presentation shall land on her at the day boundary",
                Proposer::World,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(3, 2),
            ),
            // §9.9 `posture-of-the-dominant-track` — Umbra;
            // gate: dominant track tier ≥ 3.
            Clause::new(
                4,
                "she walks the town in her own time",
                "the dominant path's posture shall be her idle bearing in town",
                Proposer::Umbra,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(4, 2),
            )
            .gated(Gate::AnyTrackTier(3)),
        ],
        Chapter::World => vec![
            // §9.10 `seventh-day-observance` — World; the
            // registry's restriction form: one restriction,
            // the ×0.5 factor in the value.
            Clause::new(
                5,
                "the seventh day comes round on the valley",
                "she shall attend the shrine service that day, and Depth shall price at a discount",
                Proposer::World,
                None,
                false,
                ValueParts {
                    trigger_weight: 3,
                    obligation_weight: 2,
                    restrictions: 1,
                },
            ),
            // §9.11 `moonwell-tithe` — World; the RESOURCE
            // form. The tithe's return is carried as the
            // site's blessing on her discipline (a Faith
            // stack, the slice's Depth discount).
            {
                let mut clause = Clause::new(
                    5,
                    "she stands at the moonwell with goods in hand",
                    "the tithe shall be paid to the site, and the next Depth session priced in her favour",
                    Proposer::World,
                    None,
                    false,
                    ValueParts::new(2, 2),
                );
                clause.faith_grant = 1;
                clause
            },
        ],
        Chapter::Depth => vec![
            // §9.12 `trigger-kept` — Solenne; the kept
            // secret. Priced by the tier it guards; gated
            // on her share of the room standing deep
            // enough for a trigger to exist.
            {
                let mut clause = Clause::new(
                    6,
                    "a named Depth trigger is installed in her",
                    "the trigger shall be entered in the ledger as a kept secret, spendable on a snap-out rescue",
                    Proposer::Solenne,
                    None,
                    false,
                    ValueParts::new(3, 2),
                );
                clause.faith_grant = 1;
                clause.gated(Gate::ShareAtLeast(25))
            },
        ],
    }
}

// ---------- clauses ----------

/// What a clause can be doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ClauseStatus {
    /// Offered, awaiting her answer.
    Proposed,
    /// In the Ledger, in force.
    Signed,
    /// Refused at its Faith price. May be proposed again.
    Vetoed,
    /// Was signed, since struck — graduated, in the log's
    /// word (§5). Its § number passes to the next clause.
    Struck,
    /// In force but inert: a self-play clause while the vow
    /// holds (§6). Revives when the vow breaks.
    Suspended,
}

/// Who lays a clause on the table (§5's three proposers).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Proposer {
    /// From wanting; her pool keys to the tracks (§16).
    Umbra,
    /// From choosing: vow-adjacent clauses, discipline.
    Solenne,
    /// Through its surfaces: shrines, the moonwell, imprints.
    World,
}

impl Proposer {
    /// The proposer's name.
    pub fn name(self) -> &'static str {
        match self {
            Proposer::Umbra => "Umbra",
            Proposer::Solenne => "Solenne",
            Proposer::World => "The World",
        }
    }
}

/// A clause's gate (contracts §9's Options/gates column):
/// the state that must stand before the clause can be laid
/// on the table at all. Gates are checked when a clause is
/// offered and again when it is signed — a gate that has
/// lapsed under a strike refuses the signing, typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Gate {
    /// A named track stands at or above a tier.
    TrackTier(Track, i32),
    /// Any track stands at or above a tier (the dominant
    /// track's gate, in §9's wording).
    AnyTrackTier(i32),
    /// Umbra's Control Share stands at or above a percent
    /// (the shell's Depth-tier proxy: §9 prices Depth gates
    /// in tiers the slice reads as her share of the room).
    ShareAtLeast(i32),
}

impl Gate {
    /// The gate, in words, for the contract card.
    pub fn describe(self) -> String {
        match self {
            Gate::TrackTier(t, tier) => format!("the {} path must stand at tier {tier}", t.name()),
            Gate::AnyTrackTier(tier) => format!("a path must stand at tier {tier}"),
            Gate::ShareAtLeast(pct) => format!("Umbra's share must stand at {pct}%"),
        }
    }
}

/// §5's value inputs, grouped: the formula's raw material.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ValueParts {
    /// How likely the trigger is to be met.
    pub trigger_weight: i32,
    /// The summed weights of what the clause obliges.
    pub obligation_weight: i32,
    /// Restriction count (0.5× each in the formula).
    pub restrictions: u32,
}

impl ValueParts {
    /// Unrestricted parts with the given weights.
    pub fn new(trigger_weight: i32, obligation_weight: i32) -> Self {
        ValueParts {
            trigger_weight,
            obligation_weight,
            restrictions: 0,
        }
    }
}

/// One clause, in the grammar's shape: a trigger and an
/// effect, its value computed by §5's formula, never authored
/// whole.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Clause {
    /// The article (the § number's first component).
    pub article: u32,
    /// "Solenne rests at the moonwell"
    pub trigger: String,
    /// "Umbra shall choose her dreams"
    pub effect: String,
    /// Who proposes it.
    pub proposer: Proposer,
    /// The track its marks land on, if any (§13.2).
    pub track: Option<Track>,
    /// Whether its obligation requires self-play (§6: such
    /// clauses suspend while the vow holds, and cannot be
    /// signed into it).
    pub self_play: bool,
    /// Faith stacks granted on signing (Solenne's discipline
    /// clauses; 0 for everything else).
    pub faith_grant: i32,
    /// §5's value inputs.
    pub parts: ValueParts,
    /// Faith price of a veto (the retired Resolve price,
    /// arithmetic unchanged, §13.5).
    pub veto_cost: i32,
    /// The clause's gate, if any (§9). Ungated clauses —
    /// everything the generator drafts — carry none.
    #[serde(default)]
    pub gate: Option<Gate>,
    /// Lifecycle state.
    pub status: ClauseStatus,
}

impl Clause {
    fn new(
        article: u32,
        trigger: &str,
        effect: &str,
        proposer: Proposer,
        track: Option<Track>,
        self_play: bool,
        parts: ValueParts,
    ) -> Self {
        Clause {
            article,
            trigger: trigger.to_string(),
            effect: effect.to_string(),
            proposer,
            track,
            self_play,
            faith_grant: 0,
            parts,
            veto_cost: 1,
            gate: None,
            status: ClauseStatus::Proposed,
        }
    }

    /// Set the clause's gate (builder step; §9's authored
    /// clauses carry the gates their registry rows name).
    fn gated(mut self, gate: Gate) -> Self {
        self.gate = Some(gate);
        self
    }

    /// Set the veto price (builder step; most clauses refuse
    /// at the default ◆1).
    fn veto(mut self, cost: i32) -> Self {
        self.veto_cost = cost;
        self
    }

    /// §5's value formula: triggerWeight × Π restriction
    /// factors (0.5 each) × Σ obligationWeights. This is the
    /// clause's weight everywhere — Control Share ceded,
    /// marks written, strike priced at 2× of it.
    pub fn value(&self) -> i32 {
        let restricted =
            self.parts.obligation_weight as f32 * 0.5f32.powi(self.parts.restrictions as i32);
        (self.parts.trigger_weight as f32 * restricted).round() as i32
    }

    /// The clause as it reads on the parchment.
    pub fn text(&self) -> String {
        format!("If {}, then {}.", self.trigger, self.effect)
    }
}

/// Refusals are typed; nothing fails silently.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum GameError {
    /// Sign/veto attempted with no clause on the table.
    NoPendingProposal,
    /// A payment she cannot make, in the currency named.
    InsufficientFunds {
        /// What the act costs.
        need: i32,
        /// What she holds.
        have: i32,
        /// The currency the price was denominated in.
        currency: &'static str,
    },
    /// A self-play act or clause while the vow holds (§6,
    /// §13.5: self-sourced entries suspend with all self-play).
    VowSuspendsSelfPlay,
    /// A track verb attempted before the threshold is crossed
    /// and the boon exists (§15.1 element 1).
    TrackNotInstalled(Track),
    /// Investment attempted on a track already at its cap.
    InvestmentCapped(Track),
    /// Purification attempted on a track with no marks.
    NothingToPurify(Track),
    /// Re-swear attempted while the vow is not broken.
    VowNotBroken,
    /// Re-swear attempted after the re-swear was spent.
    ReswearSpent,
    /// Strike attempted outside the Ledger.
    LedgerIndex(usize),
    /// Strike attempted on a clause that is not in force.
    NotInForce(usize),
    /// Signing attempted while the clause's gate (§9) does
    /// not stand.
    GateUnmet(Gate),
    /// Chapter turn attempted before its objectives stand.
    ChapterIncomplete(Vec<String>),
    /// Chapter turn attempted in Depth, the last chapter.
    AtFinalChapter,
    /// A join accepted when no join is waiting.
    NoJoinPending,
    /// A member verb attempted on a woman not yet sworn.
    MemberNotJoined(Member),
    /// A lesson verb attempted before her first-night
    /// dream taught it (party §12.3).
    LessonNotTaught(Member),
    /// A lesson verb attempted on a benched member (party
    /// §8: her support function is unavailable in the
    /// field while she sits at camp).
    MemberBenched(Member),
    /// A member verb attempted twice in one day-cycle.
    MemberSpent(Member),
    /// Attention attempted twice in one day-cycle.
    AlreadyAttended(Member),
    /// Fielding attempted with four members already active
    /// (party §8's cap).
    ActivePartyFull,
    /// A roster swap attempted after this cycle's rest
    /// point decision was spent (party §8: swapping
    /// happens at rest points only).
    SwapSpent,
    /// An ending concluded before Depth offers one, with
    /// the unmet conditions named.
    EndingUnavailable(Vec<String>),
    /// An ending concluded twice.
    EndingAlreadyChosen,
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::NoPendingProposal => write!(f, "no clause is on the table"),
            GameError::InsufficientFunds {
                need,
                have,
                currency,
            } => write!(f, "the price is {need} {currency}; she holds {have}"),
            GameError::VowSuspendsSelfPlay => {
                write!(f, "the vow suspends it — her own hands are sworn off")
            }
            GameError::TrackNotInstalled(t) => {
                write!(f, "the {} path has not embodied yet", t.name())
            }
            GameError::InvestmentCapped(t) => {
                write!(
                    f,
                    "the {} path carries all the investment the slice allows",
                    t.name()
                )
            }
            GameError::NothingToPurify(t) => {
                write!(
                    f,
                    "the {} ledger is clean; there is nothing to burn",
                    t.name()
                )
            }
            GameError::VowNotBroken => write!(f, "the vow stands; there is nothing to re-swear"),
            GameError::ReswearSpent => {
                write!(f, "she has sworn twice. The church will not hear a third")
            }
            GameError::LedgerIndex(i) => write!(f, "no ledger entry {i}"),
            GameError::NotInForce(i) => write!(f, "ledger entry {i} is not in force"),
            GameError::GateUnmet(gate) => {
                write!(f, "the clause's gate does not stand: {}", gate.describe())
            }
            GameError::ChapterIncomplete(missing) => {
                write!(f, "the chapter is not finished: {}", missing.join("; "))
            }
            GameError::AtFinalChapter => {
                write!(f, "Depth is the last chapter; there is no turning past it")
            }
            GameError::NoJoinPending => write!(f, "no one is waiting to be sworn"),
            GameError::MemberNotJoined(m) => {
                write!(f, "{} has not been sworn to the party", m.name())
            }
            GameError::LessonNotTaught(m) => write!(
                f,
                "{}'s lesson sleeps until her first-night dream teaches it",
                m.name()
            ),
            GameError::MemberBenched(m) => write!(
                f,
                "{} is at camp; her support does not reach the field",
                m.name()
            ),
            GameError::MemberSpent(m) => {
                write!(f, "{} has given her lesson for today", m.name())
            }
            GameError::AlreadyAttended(m) => {
                write!(f, "{} has had her share of attention today", m.name())
            }
            GameError::ActivePartyFull => {
                write!(f, "four members already stand active beside her")
            }
            GameError::SwapSpent => {
                write!(
                    f,
                    "the roster is decided at rest points; this cycle's is spent"
                )
            }
            GameError::EndingUnavailable(missing) => {
                write!(f, "no ending stands yet: {}", missing.join("; "))
            }
            GameError::EndingAlreadyChosen => {
                write!(f, "the chronicle has already filed its ending")
            }
        }
    }
}

impl std::error::Error for GameError {}

/// Who speaks when the figure is touched.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Speaker {
    /// The pure outer self.
    Solenne,
    /// The cursed inner self — heard once her clauses hold.
    Umbra,
}

/// Events the state machine emits as it moves — the audio
/// cue contract's source (adoption plan §1.8: cue points are
/// core events; the shell routes them to its sink). Drained
/// by the shell after every verb; never serialized.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// A clause entered the Ledger.
    Signed {
        /// The track its marks landed on, if any.
        track: Option<Track>,
    },
    /// A clause was refused.
    Vetoed,
    /// A clause graduated out of the Ledger.
    Struck,
    /// She rested; the day turned.
    Rested,
    /// A track's act was practised.
    Practised(Track),
    /// Lust was invested in a track.
    Invested(Track),
    /// A purification rite burned marks.
    Purified(Track),
    /// A fixation fired and consumed her turn.
    Fixation(Track),
    /// The vow broke at a rest.
    VowBroke,
    /// The vow held against a full Temptation at a rest.
    VowHeld,
    /// The vow was sworn again.
    Resworn,
    /// She entered subspace (the scene's hold, completed).
    Subspace,
    /// A voice line was drawn (tap reactions).
    Voice(Speaker),
    /// A member was sworn to the party (party §11.2).
    Joined(Member),
    /// A member's first-night dream came (party §12.1).
    Dream(Member),
    /// The campaign turned to a new chapter.
    ChapterAdvanced(Chapter),
    /// A benched member collected her recompense (party §8).
    Recompense(Member),
    /// A member's lesson verb was worked.
    MemberAct(Member),
    /// The campaign's ending was filed (setting §9).
    Ending(Ending),
}

/// Solenne's tap-reactions before any dream clause holds.
const SOLENNE_LINES: [&str; 3] = [
    "The well keeps its own counsel. So do I.",
    "Mind the pendulum. It only ever tells one time: almost.",
    "I am not tired. I am… considering rest.",
];

/// Umbra's tap-reactions once she chooses the dreams.
const UMBRA_LINES: [&str; 3] = [
    "She sleeps so prettily when I choose the dreams.",
    "Tap again. Her hand obeys before her mouth can argue.",
    "Every clause she signs, the room gets warmer. Notice?",
];

/// The whole game state. The shell renders this; it decides
/// nothing. Serializable end to end — a save slot is exactly
/// this struct as JSON (the event buffer is transient and
/// skips the save).
#[derive(Serialize, Deserialize)]
pub struct Game {
    faith: i32,
    faith_max: i32,
    lust: i32,
    share_umbra: i32,
    pending: Option<Clause>,
    queue: VecDeque<Clause>,
    ledger: Vec<Clause>,
    log: Vec<String>,
    vetoed_count: usize,
    cooldown_taps: u32,
    reactions: usize,
    day: u32,
    tracks: [TrackState; 5],
    temptation: i32,
    vow: Vow,
    generated: u32,
    last_subspace_day: u32,
    // ---- the campaign layer (the levels) ----
    /// The current chapter.
    #[serde(default)]
    chapter: Chapter,
    /// The party roster.
    #[serde(default = "default_roster")]
    roster: [MemberState; 5],
    /// The member whose join waits at this chapter's
    /// turning, if any.
    #[serde(default)]
    pending_join: Option<Member>,
    /// Clauses of the current chapter signed so far.
    #[serde(default)]
    signs_in_chapter: u32,
    /// Rests taken in the current chapter.
    #[serde(default)]
    rests_in_chapter: u32,
    /// Whether the chapter's lesson has been worked.
    #[serde(default)]
    lesson_done: bool,
    /// Roster decisions left this cycle (refilled at
    /// rest; party §8: swapping happens at rest points).
    #[serde(default = "default_swaps")]
    swaps_left: u32,
    /// Tamsin's Anchorhold stands in the field: the next
    /// fixation is held instead of consuming the turn.
    #[serde(default)]
    anchorhold: bool,
    /// Vesper's sanctified ground stands until the next
    /// rest's pressures land: Temptation gains halve and
    /// purification burns deeper.
    #[serde(default)]
    blessed: bool,
    /// Sable's recon is banked: the next signing's
    /// overage is halved — she read the tell.
    #[serde(default)]
    recon_ready: bool,
    /// The ending the chronicle filed, once concluded.
    #[serde(default)]
    ending: Option<Ending>,
    /// The latest narrative scene line (a dream, a
    /// recompense, a joining, an ending) for the shell
    /// to speak. Transient, like the event buffer.
    #[serde(skip)]
    scene_line: Option<String>,
    #[serde(skip)]
    events: Vec<Event>,
}

/// A campaign opens at a rest point: one roster decision
/// in hand.
fn default_swaps() -> u32 {
    1
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// A fresh night at the moonwell: the vow sworn, three
    /// clauses in sleeves and the world, the first already on
    /// the table.
    pub fn new() -> Self {
        let mut queue: VecDeque<Clause> = VecDeque::from([
            Clause::new(
                1,
                "Solenne rests at the moonwell",
                "Umbra shall choose her dreams",
                Proposer::Umbra,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(3, 2),
            ),
            Clause::new(
                1,
                "Solenne's name is spoken three times in the dark",
                "Umbra shall answer in her voice",
                Proposer::Umbra,
                Some(Track::Brainwashed),
                false,
                ValueParts::new(2, 2),
            ),
            Clause::new(
                2,
                "Solenne draws the black feather",
                "Umbra shall hold the sword-arm for one breath",
                Proposer::World,
                Some(Track::Bondage),
                false,
                ValueParts::new(4, 2),
            )
            .veto(2),
        ]);
        let pending = queue.pop_front();
        Game {
            faith: START_FAITH,
            faith_max: START_FAITH,
            lust: START_LUST,
            share_umbra: START_SHARE,
            pending,
            queue,
            ledger: Vec::new(),
            log: Vec::new(),
            vetoed_count: 0,
            cooldown_taps: 0,
            reactions: 0,
            day: 1,
            tracks: [TrackState::default(); 5],
            temptation: 0,
            vow: Vow::Sworn,
            generated: 0,
            last_subspace_day: 0,
            chapter: Chapter::Charter,
            roster: default_roster(),
            pending_join: None,
            signs_in_chapter: 0,
            rests_in_chapter: 0,
            lesson_done: false,
            swaps_left: default_swaps(),
            anchorhold: false,
            blessed: false,
            recon_ready: false,
            ending: None,
            scene_line: None,
            events: Vec::new(),
        }
    }

    // ---------- readouts ----------

    /// The current day of the campaign.
    pub fn day(&self) -> u32 {
        self.day
    }

    /// Faith she currently holds — her power reserve (§13.4:
    /// abilities scale with it; purification spends it).
    pub fn faith(&self) -> i32 {
        self.faith
    }

    /// Faith she could hold — hardened by refusals, grown by
    /// the vow's daily stacks.
    pub fn faith_max(&self) -> i32 {
        self.faith_max
    }

    /// Lust — the one wanting-side spendable (§13.1).
    pub fn lust(&self) -> i32 {
        self.lust
    }

    /// Umbra's Control Share, percent.
    pub fn share_umbra(&self) -> i32 {
        self.share_umbra
    }

    /// Umbra's presence in the scene, 0.0–1.0: the plate and
    /// the grade are this number, rendered.
    pub fn umbra_presence(&self) -> f32 {
        self.share_umbra as f32 / 100.0
    }

    /// Temptation, 0–100 — the vow's pressure (tracks doc §5).
    pub fn temptation(&self) -> i32 {
        self.temptation
    }

    /// The vow's standing.
    pub fn vow(&self) -> Vow {
        self.vow
    }

    /// One track's state.
    pub fn track(&self, track: Track) -> TrackState {
        self.tracks[track.index()]
    }

    /// The clause on the table, if any.
    pub fn pending(&self) -> Option<&Clause> {
        self.pending.as_ref()
    }

    /// The Ledger: signed, suspended, and struck clauses, in
    /// signing order.
    pub fn ledger(&self) -> &[Clause] {
        &self.ledger
    }

    /// The ledger log (§6: append-only, capped at the last
    /// 100 entries) — the contract, inspectable.
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// How many clauses she has refused tonight.
    pub fn vetoed_count(&self) -> usize {
        self.vetoed_count
    }

    /// Clauses currently in force — the Ledger's live count,
    /// the number a save slot advertises. Suspended clauses
    /// are inert and do not count (§6).
    pub fn live_clause_count(&self) -> usize {
        self.ledger
            .iter()
            .filter(|c| c.status == ClauseStatus::Signed)
            .count()
    }

    /// The currency a price is paid in right now: Faith
    /// while the vow holds, Lust once it lapses (§13.5).
    pub fn denomination(&self) -> &'static str {
        if self.vow.holds() { "Faith" } else { "Lust" }
    }

    /// What signing the pending clause would cost beyond the
    /// envelope (0 = it signs at face, §5).
    pub fn pending_overage(&self) -> i32 {
        self.pending
            .as_ref()
            .map(|c| (c.value() - ENVELOPE).max(0))
            .unwrap_or(0)
    }

    /// What striking the ledger entry at `index` costs: 2×
    /// its current value (§5), in the current denomination.
    pub fn strike_cost(&self, index: usize) -> Option<i32> {
        self.ledger.get(index).map(|c| c.value() * STRIKE_MULTIPLE)
    }

    /// Positional § label for the clause at `index` in the
    /// Ledger: its rank among the in-force clauses of its
    /// article. Struck and suspended clauses carry no number
    /// — theirs passed on.
    pub fn ledger_label(&self, index: usize) -> Option<String> {
        let clause = self.ledger.get(index)?;
        if clause.status != ClauseStatus::Signed {
            return None;
        }
        let rank = self
            .ledger
            .iter()
            .take(index + 1)
            .filter(|c| c.article == clause.article && c.status == ClauseStatus::Signed)
            .count();
        Some(format!("§{}.{}", clause.article, rank))
    }

    /// The § label the pending clause would bear if signed
    /// now: the next free position in its article.
    pub fn pending_label(&self) -> Option<String> {
        let clause = self.pending.as_ref()?;
        let signed = self
            .ledger
            .iter()
            .filter(|c| c.article == clause.article && c.status == ClauseStatus::Signed)
            .count();
        Some(format!("§{}.{}", clause.article, signed + 1))
    }

    /// Whose voice a touch would draw out right now. Umbra
    /// speaks once the dreams clause is in force; strike or
    /// suspend it and Solenne's register returns.
    pub fn speaker(&self) -> Speaker {
        let dreams_hold = self.ledger.iter().any(|c| {
            c.article == 1
                && c.trigger == "Solenne rests at the moonwell"
                && c.status == ClauseStatus::Signed
        });
        if dreams_hold {
            Speaker::Umbra
        } else {
            Speaker::Solenne
        }
    }

    /// Drain the events emitted since the last drain — the
    /// shell's cue pump reads this after every verb.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    // ---------- internals ----------

    fn emit(&mut self, event: Event) {
        self.events.push(event);
    }

    fn log_push(&mut self, entry: String) {
        self.log.push(entry);
        if self.log.len() > LOG_CAP {
            let excess = self.log.len() - LOG_CAP;
            self.log.drain(..excess);
        }
    }

    /// Control Share is derived, never incremented by hand:
    /// the opening tilt plus the values of the clauses in
    /// force (§13.2: track composition and live clauses are
    /// its inputs; the slice reads the live clauses).
    fn sync_share(&mut self) {
        let live: i32 = self
            .ledger
            .iter()
            .filter(|c| c.status == ClauseStatus::Signed)
            .map(Clause::value)
            .sum();
        self.share_umbra = (START_SHARE + live).clamp(0, 100);
    }

    /// The most neglected track (§16's D18, applied to her
    /// own paths: Umbra works the neglected) — fewest marks,
    /// then least need, then design order. Deterministic.
    fn most_neglected_track(&self) -> Track {
        let mut best = Track::ALL[0];
        for t in Track::ALL {
            let (b, c) = (self.tracks[best.index()], self.tracks[t.index()]);
            if c.marks < b.marks || (c.marks == b.marks && c.need < b.need) {
                best = t;
            }
        }
        best
    }

    /// Umbra drafts the next clause (§16: her pool keys to
    /// one path — the neglected one). Every fourth draft,
    /// Solenne answers with a discipline clause of her own
    /// (§5: she proposes from choosing).
    fn generate_clause(&mut self) -> Clause {
        self.generated += 1;
        let n = self.generated;
        if n.is_multiple_of(4) {
            let mut clause = Clause::new(
                3,
                "Solenne keeps the dawn watch alone",
                "her Faith shall deepen by one stack",
                Proposer::Solenne,
                None,
                false,
                ValueParts::new(2, 2),
            );
            clause.faith_grant = 1;
            return clause;
        }
        // Once the party exists, Umbra works the sworn
        // party (§16 by way of party §11.2): a member left
        // unattended three rests or more draws her aim to
        // that member's own path. Until then — and while
        // the party is tended — she works Solenne's most
        // neglected track, as before.
        let neglected_member = Member::ALL
            .iter()
            .copied()
            .filter(|m| {
                let s = self.roster[m.index()];
                s.status != MemberStatus::Present && s.neglect >= 3
            })
            .max_by_key(|m| self.roster[m.index()].neglect);
        let track = match neglected_member {
            Some(member) => member.track(),
            None => self.most_neglected_track(),
        };
        let (trigger, effect, self_play) = match track {
            Track::Dairy => (
                "the pail is left at her door at dawn",
                "Umbra shall decide when she gives milk",
                true,
            ),
            Track::Slave => (
                "a householder asks who keeps her hours",
                "Umbra shall answer for her service",
                false,
            ),
            Track::Brainwashed => (
                "the pendulum is left swinging in her room",
                "Umbra shall empty her thoughts at dusk",
                true,
            ),
            Track::Bondage => (
                "the rope lies coiled where she must pass it",
                "Umbra shall choose how she is held",
                false,
            ),
            Track::Breeding => (
                "the shrine flowers open out of season",
                "Umbra shall name what the vessel is for",
                false,
            ),
        };
        // Values climb as she deepens: the trigger weight
        // grows with every draft until clauses pass the
        // envelope (value 22 at the eighth draft) — wanting
        // more than the moment affords gets paid for in the
        // open (§5).
        let mut tw = 3 + n as i32;
        // Sable's subtle feeds (party §11.2: the Body
        // chapter's lesson): while she stands active, her
        // own path's drafts come in heavier — the voice
        // she lends Umbra, priced in the open.
        let sable = self.roster[Member::Sable.index()];
        if track == Track::Brainwashed && sable.status == MemberStatus::Active {
            tw += 1;
        }
        let veto = 1 + (n % 2) as i32;
        Clause::new(
            self.chapter.number(),
            trigger,
            effect,
            Proposer::Umbra,
            Some(track),
            self_play,
            ValueParts::new(tw, 2),
        )
        .veto(veto)
    }

    /// Whether a clause's gate (§9) stands right now.
    /// Ungated clauses always stand.
    fn gate_met(&self, clause: &Clause) -> bool {
        match clause.gate {
            None => true,
            Some(Gate::TrackTier(track, tier)) => self.tracks[track.index()].tier() >= tier,
            Some(Gate::AnyTrackTier(tier)) => Track::ALL
                .iter()
                .any(|t| self.tracks[t.index()].tier() >= tier),
            Some(Gate::ShareAtLeast(pct)) => self.share_umbra >= pct,
        }
    }

    fn offer_next(&mut self) {
        if self.pending.is_none() && self.cooldown_taps == 0 {
            // A clause that cannot be signed as the table
            // stands is not laid on it: a gated clause whose
            // gate does not stand (§9), and a self-play
            // clause while the vow holds (§5 — she could
            // only veto it, forever, while it blocked every
            // other asking). It rotates to the back of the
            // queue and the next is tried. If every queued
            // clause is stood down, Umbra drafts instead —
            // the table is never empty.
            let mut tries = self.queue.len();
            while tries > 0 {
                tries -= 1;
                let clause = self.queue.pop_front().expect("length checked");
                let offerable = self.gate_met(&clause) && !(clause.self_play && self.vow.holds());
                if offerable {
                    self.pending = Some(clause);
                    return;
                }
                self.queue.push_back(clause);
            }
            self.pending = Some(self.generate_clause());
        }
    }

    /// Pay a price in the current denomination, or refuse
    /// typed with the balance untouched.
    fn pay(&mut self, price: i32) -> Result<(), GameError> {
        if price <= 0 {
            return Ok(());
        }
        if self.vow.holds() {
            if self.faith < price {
                return Err(GameError::InsufficientFunds {
                    need: price,
                    have: self.faith,
                    currency: "Faith",
                });
            }
            self.faith -= price;
        } else {
            if self.lust < price {
                return Err(GameError::InsufficientFunds {
                    need: price,
                    have: self.lust,
                    currency: "Lust",
                });
            }
            self.lust -= price;
        }
        Ok(())
    }

    // ---------- the negotiation ----------

    /// She signs: the clause enters the Ledger, its marks
    /// land on its track, Control Share moves, and the next
    /// clause is laid on the table. Above the envelope, the
    /// difference is paid in the open (§5).
    pub fn sign(&mut self) -> Result<String, GameError> {
        let clause = self.pending.take().ok_or(GameError::NoPendingProposal)?;
        if clause.self_play && self.vow.holds() {
            self.pending = Some(clause);
            return Err(GameError::VowSuspendsSelfPlay);
        }
        if !self.gate_met(&clause) {
            let gate = clause.gate.expect("an unmet gate exists");
            self.pending = Some(clause);
            return Err(GameError::GateUnmet(gate));
        }
        let mut overage = (clause.value() - ENVELOPE).max(0);
        if self.recon_ready && overage > 0 {
            // Sable's recon, spent: she read the tell, and
            // the price comes in at half.
            overage /= 2;
            self.recon_ready = false;
        }
        if let Err(e) = self.pay(overage) {
            self.pending = Some(clause);
            return Err(e);
        }
        let mut clause = clause;
        clause.status = ClauseStatus::Signed;
        if clause.faith_grant > 0 {
            self.faith_max = (self.faith_max + clause.faith_grant).min(FAITH_STACK_CAP);
            self.faith = (self.faith + clause.faith_grant).min(self.faith_max);
        }
        if let Some(track) = clause.track {
            self.tracks[track.index()].marks += clause.value();
        }
        // Umbra's and the World's entries, suffered while the
        // vow holds, feed Temptation at the double rate
        // (§12.4/D4). Her own discipline clauses do not.
        if self.vow.holds() && clause.proposer != Proposer::Solenne {
            self.temptation = (self.temptation + TEMPTATION_PER_SIGN).min(TEMPTATION_MAX);
        }
        let track = clause.track;
        let effect = clause.effect.clone();
        if clause.article == self.chapter.number() {
            self.signs_in_chapter += 1;
        }
        self.ledger.push(clause);
        self.sync_share();
        let label = self
            .ledger_label(self.ledger.len() - 1)
            .expect("a just-signed clause always bears a number");
        self.log_push(format!("Day {}: signed {label} — {effect}", self.day));
        self.emit(Event::Signed { track });
        self.offer_next();
        Ok(label)
    }

    /// She refuses: the Faith price is paid, her maximum
    /// hardens upward (the retired Resolve arithmetic,
    /// §13.5), and the clause withdraws — for now.
    pub fn veto(&mut self) -> Result<(), GameError> {
        let clause = self.pending.take().ok_or(GameError::NoPendingProposal)?;
        if self.faith < clause.veto_cost {
            let err = GameError::InsufficientFunds {
                need: clause.veto_cost,
                have: self.faith,
                currency: "Faith",
            };
            self.pending = Some(clause);
            return Err(err);
        }
        self.faith -= clause.veto_cost;
        self.faith_max = (self.faith_max + 1).min(FAITH_STACK_CAP);
        self.vetoed_count += 1;
        if self.vow.holds() && clause.proposer == Proposer::Umbra {
            self.temptation = (self.temptation + TEMPTATION_PER_VETO).min(TEMPTATION_MAX);
        }
        let effect = clause.effect.clone();
        self.log_push(format!("Day {}: vetoed — {effect}", self.day));
        self.emit(Event::Vetoed);
        // She will ask again. Refusal buys time, not silence.
        self.queue.push_front(clause);
        self.cooldown_taps = REPROPOSE_TAPS;
        Ok(())
    }

    /// Strike a clause from the Ledger: it graduates, at 2×
    /// its current value (§5), and every later clause in its
    /// article renumbers.
    pub fn strike(&mut self, index: usize) -> Result<(), GameError> {
        let status = self
            .ledger
            .get(index)
            .ok_or(GameError::LedgerIndex(index))?
            .status;
        if !matches!(status, ClauseStatus::Signed | ClauseStatus::Suspended) {
            return Err(GameError::NotInForce(index));
        }
        let cost = self.strike_cost(index).expect("index checked above");
        self.pay(cost)?;
        let clause = &mut self.ledger[index];
        clause.status = ClauseStatus::Struck;
        let effect = clause.effect.clone();
        self.sync_share();
        self.log_push(format!("Day {}: graduated — {effect}", self.day));
        self.emit(Event::Struck);
        Ok(())
    }

    // ---------- the day ----------

    /// Rest at the moonwell: the day turns. Order is law
    /// here — the vow check runs on the night that was, then
    /// the new day's pressures land, then discipline refills
    /// what it can.
    pub fn rest(&mut self) {
        // 1. The next-rest check (§5): a full Temptation is
        // answered now, by her Faith stacks.
        let mut broke = false;
        if self.vow.holds() && self.temptation >= TEMPTATION_MAX {
            if self.faith_max >= VOW_HOLD_FAITH_MAX {
                self.temptation = TEMPTATION_AFTER_HOLD;
                self.log_push(format!(
                    "Day {}: the vow held against a full Temptation",
                    self.day
                ));
                self.emit(Event::VowHeld);
            } else {
                self.break_vow();
                broke = true;
            }
        }
        // 2. The day turns.
        self.day += 1;
        // 3. Unmet cravings feed Temptation while the vow
        // holds (§5: +3/day per installed, unmet track).
        if self.vow.holds() {
            let unmet = Track::ALL
                .iter()
                .filter(|t| {
                    let s = self.tracks[t.index()];
                    s.installed() && s.need >= UNMET_NEED
                })
                .count() as i32;
            let mut gain = unmet * TEMPTATION_PER_UNMET;
            if self.blessed {
                // Sanctified ground (Vesper's lesson): the
                // night's pressures land at half weight.
                gain /= 2;
            }
            self.temptation = (self.temptation + gain).min(TEMPTATION_MAX);
        }
        // 4. Need: production against slow decay (§15.1).
        for t in Track::ALL {
            let s = &mut self.tracks[t.index()];
            let production = NEED_PRODUCTION_BASE + 2 * s.tier();
            s.need = (s.need + production - NEED_DECAY).clamp(0, NEED_MAX);
        }
        // 5. Sustained equity decays conditioning (§16 D20):
        // when every installed track stands at one tier, the
        // ledger's grip loosens a little, everywhere at once.
        let installed: Vec<Track> = Track::ALL
            .iter()
            .copied()
            .filter(|t| self.tracks[t.index()].installed())
            .collect();
        if installed.len() >= 2 {
            let tier = self.tracks[installed[0].index()].tier();
            if installed
                .iter()
                .all(|t| self.tracks[t.index()].tier() == tier)
            {
                for t in installed {
                    let s = &mut self.tracks[t.index()];
                    s.marks = (s.marks - 2).max(0);
                }
            }
        }
        // 6. Discipline: the vow's daily stack while it
        // holds (§5), then the rite's refill, never past the
        // maximum her refusals and days have earned. The
        // morning after a break is exempt: Faith empties
        // (§5), and the break's own rest does not refill it.
        if self.vow.holds() {
            self.faith_max = (self.faith_max + 1).min(FAITH_STACK_CAP);
        }
        if !broke {
            self.faith = (self.faith + 1).min(self.faith_max);
        }
        // 7. The campaign step: the chapter counts the
        // rest, the roster decision renews, the night's
        // blessings and field control lapse, and the party
        // machinery runs — dreams first (they are the
        // night's own events), then neglect and erosion,
        // then the bench's telegraphed price.
        self.rests_in_chapter += 1;
        self.swaps_left = default_swaps();
        self.blessed = false;
        self.anchorhold = false;
        self.run_dreams();
        self.run_neglect();
        self.run_recompense();
        self.emit(Event::Rested);
    }

    /// The first-night dreams (party §12.1): the first
    /// rest after a member joins, she dreams — Umbra in
    /// Solenne's face, her hidden desire answered — and
    /// wakes with the lust mark (§12.2: marks on her own
    /// track) and her teaching (§12.3: her lesson verb
    /// wakes with her).
    fn run_dreams(&mut self) {
        for member in Member::ALL {
            let state = self.roster[member.index()];
            if state.status == MemberStatus::Present || state.dreamed {
                continue;
            }
            self.roster[member.index()].dreamed = true;
            let track = member.track();
            self.tracks[track.index()].marks += DREAM_MARKS;
            self.log_push(format!(
                "Day {}: {} dreamed — the lust mark stands on the {} ledger",
                self.day,
                member.name(),
                track.name()
            ));
            self.scene_line = Some(member.dream_line().to_string());
            self.emit(Event::Dream(member));
        }
    }

    /// Neglect and reason erosion (party §2.2/§9.2): a
    /// sworn member who was neither attended nor worked
    /// today is neglected one rest deeper; erosion accrues
    /// fastest on the bench (§8), slower in the field once
    /// neglect stands deep, and vents when she is tended
    /// (§16.10's cure). Attention is the day's record: the
    /// verbs stamp it as they go.
    fn run_neglect(&mut self) {
        for member in Member::ALL {
            let idx = member.index();
            let state = self.roster[idx];
            if state.status == MemberStatus::Present {
                continue;
            }
            let attended =
                state.last_attend_day == self.day - 1 || state.last_act_day == self.day - 1;
            if attended {
                self.roster[idx].neglect = 0;
                self.roster[idx].erosion = (state.erosion - EROSION_RELIEF).max(0);
            } else {
                self.roster[idx].neglect = state.neglect + 1;
                let accrual = if state.status == MemberStatus::Benched {
                    BENCH_EROSION_PER_REST
                } else if state.neglect + 1 >= 3 {
                    NEGLECT_EROSION_PER_REST
                } else {
                    0
                };
                self.roster[idx].erosion = (state.erosion + accrual).min(100);
            }
        }
    }

    /// The bench's price (party §8): a benched member
    /// whose erosion stands at the threshold is ANNOUNCED
    /// at this rest — in her voice and Umbra's register —
    /// and collects at the NEXT rest if she is still
    /// benched and unvented. Fielding her in the cycle
    /// between is the priced counterplay: the announcement
    /// lapses and the gauge vents by half. A discharge
    /// writes its corruption on Solenne's ledger for the
    /// collector's own track only — marks and need, no
    /// surcharge — and vents the gauge entire.
    fn run_recompense(&mut self) {
        for member in Member::ALL {
            let idx = member.index();
            let state = self.roster[idx];
            if state.status != MemberStatus::Benched {
                if state.announced {
                    // Fielded in the cycle between: the
                    // collection is forestalled, the gauge
                    // vents by half.
                    self.roster[idx].announced = false;
                    self.roster[idx].erosion = state.erosion / 2;
                    self.log_push(format!(
                        "Day {}: {} was fielded — the announced recompense lapses",
                        self.day,
                        member.name()
                    ));
                }
                continue;
            }
            if state.announced {
                if state.erosion >= RECOMPENSE_THRESHOLD {
                    let track = member.track();
                    let t = &mut self.tracks[track.index()];
                    t.marks += RECOMPENSE_MARKS;
                    t.need = (t.need + RECOMPENSE_NEED).min(NEED_MAX);
                    self.roster[idx].announced = false;
                    self.roster[idx].erosion = 0;
                    self.log_push(format!(
                        "Day {}: recompense — {} collected on the {} ledger",
                        self.day,
                        member.name(),
                        track.name()
                    ));
                    self.scene_line = Some(member.recompense_line().to_string());
                    self.emit(Event::Recompense(member));
                } else {
                    self.roster[idx].announced = false;
                }
            } else if state.erosion >= RECOMPENSE_THRESHOLD {
                self.roster[idx].announced = true;
                self.log_push(format!(
                    "Day {}: {} has stopped asking. The recompense stands announced for the next rest",
                    self.day,
                    member.name()
                ));
                self.scene_line = Some(format!(
                    "{} has stopped asking to be fielded. What she is owed stands announced for the next rest — field her, or watch it land.",
                    member.name()
                ));
            }
        }
    }

    /// The morning after (§5/§6): Temptation 40, Faith
    /// empty, the dominant craving fed a tier at enemy rate,
    /// suspended clauses revived — and the ledger records
    /// the one clause she does not sign.
    fn break_vow(&mut self) {
        self.vow = match self.vow {
            Vow::Sworn => Vow::Broken,
            _ => Vow::Lapsed,
        };
        self.temptation = TEMPTATION_AFTER_BREAK;
        self.faith = 0;
        // The dominant craving: the installed track standing
        // in the most need.
        let dominant = Track::ALL
            .iter()
            .copied()
            .filter(|t| self.tracks[t.index()].installed())
            .max_by_key(|t| self.tracks[t.index()].need);
        if let Some(track) = dominant {
            self.tracks[track.index()].marks += BREAK_MARKS;
            self.log_push(format!(
                "Day {}: the vow broke — Umbra's break clause feeds the {} path",
                self.day,
                track.name()
            ));
        } else {
            self.log_push(format!("Day {}: the vow broke", self.day));
        }
        for clause in &mut self.ledger {
            if clause.status == ClauseStatus::Suspended {
                clause.status = ClauseStatus::Signed;
            }
        }
        self.sync_share();
        self.emit(Event::VowBroke);
    }

    /// Re-swear the vow — once, at double price (§5). Live
    /// self-play clauses suspend as it takes hold (§6).
    pub fn reswear(&mut self) -> Result<(), GameError> {
        match self.vow {
            Vow::Broken => {}
            Vow::Lapsed => return Err(GameError::ReswearSpent),
            _ => return Err(GameError::VowNotBroken),
        }
        if self.faith < RESWEAR_COST {
            return Err(GameError::InsufficientFunds {
                need: RESWEAR_COST,
                have: self.faith,
                currency: "Faith",
            });
        }
        self.faith -= RESWEAR_COST;
        self.vow = Vow::Resworn;
        let mut suspended: Vec<String> = Vec::new();
        for clause in &mut self.ledger {
            if clause.status == ClauseStatus::Signed && clause.self_play {
                clause.status = ClauseStatus::Suspended;
                suspended.push(clause.effect.clone());
            }
        }
        for effect in suspended {
            self.log_push(format!("Day {}: suspended by the vow — {effect}", self.day));
        }
        self.sync_share();
        self.log_push(format!("Day {}: the vow sworn again", self.day));
        self.emit(Event::Resworn);
        Ok(())
    }

    /// She enters subspace (the scene's completed hold).
    /// While the vow holds, the entry itself is exposure
    /// (§5: +5) — once per day; the trance is not a loophole
    /// she can farm.
    pub fn enter_subspace(&mut self) {
        if self.last_subspace_day == self.day {
            return;
        }
        self.last_subspace_day = self.day;
        if self.vow.holds() {
            self.temptation = (self.temptation + TEMPTATION_SUBSPACE).min(TEMPTATION_MAX);
        }
        self.emit(Event::Subspace);
    }

    // ---------- touch ----------

    /// A touch on the figure. If any track's need stands at
    /// cap, the fixation fires instead — deterministically,
    /// at her next turn, in its arena (D13): the turn is
    /// consumed by the act, which vents what it must. A
    /// fixation signs nothing and agrees to nothing (§15.1:
    /// fixation never consents).
    pub fn tap(&mut self) -> (Speaker, &'static str) {
        if self.cooldown_taps > 0 {
            self.cooldown_taps -= 1;
            if self.cooldown_taps == 0 {
                self.offer_next();
            }
        }
        if let Some(track) = self.fixated_track() {
            if self.anchorhold {
                // Tamsin's field control (party §11.2's
                // Table lesson): the Anchorhold is set, and
                // the fixation is held inside it — the need
                // vents, but the turn is not consumed, no
                // marks are written, and the vow is not fed.
                // The holding is spent doing it.
                self.anchorhold = false;
                self.tracks[track.index()].need = NEED_AFTER_FIXATION;
                self.log_push(format!(
                    "Day {}: the Anchorhold held {} — the turn stayed hers",
                    self.day,
                    track.fixation_name()
                ));
                let speaker = self.speaker();
                self.emit(Event::Voice(speaker));
                return (
                    speaker,
                    "The Anchorhold holds. The wanting passes through the held ground and out — the turn stays hers.",
                );
            }
            let s = &mut self.tracks[track.index()];
            s.need = NEED_AFTER_FIXATION;
            s.marks += FIXATION_MARKS;
            if self.vow.holds() {
                self.temptation = (self.temptation + TEMPTATION_FIXATION).min(TEMPTATION_MAX);
            }
            self.log_push(format!(
                "Day {}: fixation — {} took the turn",
                self.day,
                track.fixation_name()
            ));
            self.emit(Event::Fixation(track));
            let speaker = self.speaker();
            self.emit(Event::Voice(speaker));
            return (speaker, track.fixation_line());
        }
        let speaker = self.speaker();
        let lines: &[&str] = match speaker {
            Speaker::Solenne => &SOLENNE_LINES,
            Speaker::Umbra => &UMBRA_LINES,
        };
        let line = lines[self.reactions % lines.len()];
        self.reactions += 1;
        self.emit(Event::Voice(speaker));
        (speaker, line)
    }

    /// The track whose fixation would fire now: need at cap,
    /// greatest need first, design order breaks ties.
    fn fixated_track(&self) -> Option<Track> {
        Track::ALL
            .iter()
            .copied()
            .filter(|t| self.tracks[t.index()].need >= NEED_MAX)
            .max_by_key(|t| self.tracks[t.index()].need)
    }

    // ---------- the tracks' verbs ----------

    /// Practise a track's act (§15.1 elements 4–6): the only
    /// vent need has, besides slow rest decay. Output — and
    /// so the Lust it earns — is proportional to what was
    /// vented (D15). Investment deepens the vent; it never
    /// reduces the body's production.
    pub fn practice(&mut self, track: Track) -> Result<i32, GameError> {
        let state = self.tracks[track.index()];
        if !state.installed() {
            return Err(GameError::TrackNotInstalled(track));
        }
        if track.act_is_self_play() && self.vow.holds() {
            return Err(GameError::VowSuspendsSelfPlay);
        }
        let vent = (10 + 5 * state.investment).min(state.need);
        let s = &mut self.tracks[track.index()];
        s.need -= vent;
        s.marks += PRACTICE_MARKS;
        // Self-play earns no Lust while the vow holds
        // (§13.5) — and self-play acts are suspended then
        // anyway; the guard stands for the lapsed game.
        if !(track.act_is_self_play() && self.vow.holds()) {
            self.lust += vent / 2;
        }
        self.emit(Event::Practised(track));
        Ok(vent)
    }

    /// Invest Lust in a track's boon (§15.1 element 3), on
    /// the slice's single axis per track. The spend writes
    /// marks, like every Lust spend (§13.2).
    pub fn invest(&mut self, track: Track) -> Result<(), GameError> {
        let state = self.tracks[track.index()];
        if !state.installed() {
            return Err(GameError::TrackNotInstalled(track));
        }
        if state.investment >= INVEST_MAX {
            return Err(GameError::InvestmentCapped(track));
        }
        if self.lust < INVEST_COST {
            return Err(GameError::InsufficientFunds {
                need: INVEST_COST,
                have: self.lust,
                currency: "Lust",
            });
        }
        self.lust -= INVEST_COST;
        let s = &mut self.tracks[track.index()];
        s.investment += 1;
        s.marks += INVEST_MARKS;
        self.emit(Event::Invested(track));
        Ok(())
    }

    /// A purification rite (§13.4): Faith burns marks off a
    /// track. It lowers the track's level and slows accrual —
    /// and it never vents need (§14.6, the standing law).
    pub fn purify(&mut self, track: Track) -> Result<i32, GameError> {
        let state = self.tracks[track.index()];
        if state.marks <= 0 {
            return Err(GameError::NothingToPurify(track));
        }
        if self.faith < PURIFY_COST {
            return Err(GameError::InsufficientFunds {
                need: PURIFY_COST,
                have: self.faith,
                currency: "Faith",
            });
        }
        self.faith -= PURIFY_COST;
        // Sanctified ground (Vesper's lesson) deepens the
        // rite while it stands: two more marks burn.
        let burn = if self.blessed {
            PURIFY_BURN + 2
        } else {
            PURIFY_BURN
        };
        let burned = burn.min(state.marks);
        self.tracks[track.index()].marks -= burned;
        self.log_push(format!(
            "Day {}: purification burned {burned} marks from the {} ledger",
            self.day,
            track.name()
        ));
        self.emit(Event::Purified(track));
        Ok(burned)
    }

    // ---------- the campaign: chapters and the party ----------

    /// The current chapter — the level the campaign
    /// stands in.
    pub fn chapter(&self) -> Chapter {
        self.chapter
    }

    /// One member's standing.
    pub fn member(&self, member: Member) -> MemberState {
        self.roster[member.index()]
    }

    /// The member whose join waits at the chapter's
    /// turning, if any.
    pub fn pending_join(&self) -> Option<Member> {
        self.pending_join
    }

    /// Members currently fielded beside Solenne.
    pub fn active_count(&self) -> usize {
        self.roster
            .iter()
            .filter(|s| s.status == MemberStatus::Active)
            .count()
    }

    /// The ending the chronicle filed, once concluded.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// Take the latest narrative scene line, if any (a
    /// dream, a recompense, a joining, a chapter turn, an
    /// ending) — the shell speaks it and it is gone.
    pub fn take_scene_line(&mut self) -> Option<String> {
        self.scene_line.take()
    }

    /// The chapter's objectives, named and marked — the
    /// level's exit conditions, legible in the open
    /// (P3's discipline, applied to the campaign itself).
    pub fn chapter_objectives(&self) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        if let Some(member) = self.chapter.join_member() {
            let joined = self.roster[member.index()].status != MemberStatus::Present;
            out.push((format!("{} sworn to the party", member.name()), joined));
        }
        // §11.4: when the fifth member is sworn the cap
        // bites — exactly one member must take the bench
        // before the campaign moves on. Whom is the
        // player's rest-point decision (§8), never the
        // oath's.
        let sworn = self
            .roster
            .iter()
            .filter(|s| s.status != MemberStatus::Present)
            .count();
        if sworn >= 5 {
            out.push((
                "settle the roster: one member benched (§8's cap)".to_string(),
                self.active_count() <= 4,
            ));
        }
        if self.chapter == Chapter::Depth {
            out.push((
                "an ending stands ready for the chronicle".to_string(),
                self.ending_available().is_some() || self.ending.is_some(),
            ));
            return out;
        }
        out.push((
            format!(
                "sign {} clause(s) of the {} chapter ({} done)",
                self.chapter.sign_quota(),
                self.chapter.name(),
                self.signs_in_chapter
            ),
            self.signs_in_chapter >= self.chapter.sign_quota(),
        ));
        if let Some(member) = self.chapter.lesson_member() {
            out.push((
                format!("work {}'s lesson — {}", member.name(), member.lesson_name()),
                self.lesson_done,
            ));
        }
        out.push((
            "rest at the moonwell (the chapter turns on rested ink)".to_string(),
            self.rests_in_chapter >= 1,
        ));
        out
    }

    /// What still stands between the campaign and the
    /// next chapter, in words.
    pub fn missing_objectives(&self) -> Vec<String> {
        self.chapter_objectives()
            .into_iter()
            .filter(|(_, done)| !done)
            .map(|(text, _)| text)
            .collect()
    }

    /// Whether the chapter can turn now.
    pub fn can_advance(&self) -> bool {
        self.chapter != Chapter::Depth && self.missing_objectives().is_empty()
    }

    /// Turn the chapter: the campaign advances to the
    /// next level. The new chapter's authored table
    /// (§9's registry rows for it) is laid at the front
    /// of the queue, and its joining member — if it has
    /// one — waits to be sworn.
    pub fn advance_chapter(&mut self) -> Result<Chapter, GameError> {
        if self.chapter == Chapter::Depth {
            return Err(GameError::AtFinalChapter);
        }
        let missing = self.missing_objectives();
        if !missing.is_empty() {
            return Err(GameError::ChapterIncomplete(missing));
        }
        let next = self.chapter.next().expect("not the final chapter");
        self.chapter = next;
        self.signs_in_chapter = 0;
        self.rests_in_chapter = 0;
        self.lesson_done = false;
        // The chapter's table goes on the front of the
        // queue in registry order — behind whatever is
        // already on the table, ahead of the undrawn.
        let table = chapter_clauses(next);
        for clause in table.into_iter().rev() {
            self.queue.push_front(clause);
        }
        self.pending_join = next.join_member();
        self.log_push(format!(
            "Day {}: the chapter turned — {} begins",
            self.day,
            next.name()
        ));
        self.scene_line = Some(next.intro_line().to_string());
        self.emit(Event::ChapterAdvanced(next));
        Ok(next)
    }

    /// Swear the waiting member in (party §11.2: each
    /// join is a story event, not a roster edit). She
    /// fields beside Solenne. When she is the fifth
    /// sworn, the party stands over §8's cap until the
    /// player settles the roster at a rest point — the
    /// chapter will not turn over an unsettled roster
    /// (§11.4), and whom the bench takes is the player's
    /// decision, never the oath's.
    pub fn accept_join(&mut self) -> Result<Member, GameError> {
        let member = self.pending_join.take().ok_or(GameError::NoJoinPending)?;
        self.roster[member.index()].status = MemberStatus::Active;
        self.log_push(format!(
            "Day {}: {} was sworn to the party ({})",
            self.day,
            member.name(),
            member.role()
        ));
        self.scene_line = Some(member.join_line().to_string());
        self.emit(Event::Joined(member));
        Ok(member)
    }

    /// Attend to a member for the day: feed her expected
    /// share in Lust (T-47's bookkeeping in the slice's
    /// units). Attention is the counterplay to everything
    /// the neglect machinery does — it zeroes her neglect
    /// and stamps the day, so the rest's accounting knows
    /// she was tended.
    pub fn attend(&mut self, member: Member) -> Result<(), GameError> {
        let state = self.roster[member.index()];
        if state.status == MemberStatus::Present {
            return Err(GameError::MemberNotJoined(member));
        }
        if state.last_attend_day == self.day {
            return Err(GameError::AlreadyAttended(member));
        }
        if self.lust < ATTEND_COST {
            return Err(GameError::InsufficientFunds {
                need: ATTEND_COST,
                have: self.lust,
                currency: "Lust",
            });
        }
        self.lust -= ATTEND_COST;
        let s = &mut self.roster[member.index()];
        s.equity += 1;
        s.neglect = 0;
        s.last_attend_day = self.day;
        Ok(())
    }

    /// Work a member's lesson — the one system face her
    /// joining teaches (§11.2). The lesson sleeps until
    /// her first-night dream teaches it (§12.3), it does
    /// not reach the field from the bench (§8), and it is
    /// hers once a day. Working it is attention: her
    /// neglect zeroes and the day is stamped.
    pub fn member_act(&mut self, member: Member) -> Result<String, GameError> {
        let state = self.roster[member.index()];
        if state.status == MemberStatus::Present {
            return Err(GameError::MemberNotJoined(member));
        }
        if state.status == MemberStatus::Benched {
            return Err(GameError::MemberBenched(member));
        }
        if !state.dreamed {
            return Err(GameError::LessonNotTaught(member));
        }
        if state.last_act_day == self.day {
            return Err(GameError::MemberSpent(member));
        }
        let line = match member {
            Member::Wrenna => {
                // Tend: craving relief — the loudest
                // installed need breathes out by her hand;
                // uninstalled paths have no craving to
                // relieve yet, so the Dairy path itself
                // (hers) takes the relief.
                let target = Track::ALL
                    .iter()
                    .copied()
                    .filter(|t| self.tracks[t.index()].installed())
                    .max_by_key(|t| self.tracks[t.index()].need)
                    .unwrap_or(Track::Dairy);
                let s = &mut self.tracks[target.index()];
                s.need = (s.need - TEND_RELIEF).max(0);
                format!(
                    "Wrenna tends the {} craving — {} of pressure, answered with care.",
                    target.name(),
                    TEND_RELIEF
                )
            }
            Member::Petra => {
                // Balance: the equity ledger itself. The
                // party purse pays upkeep; every sworn
                // member's share is entered, and the most
                // neglected is entered twice — accounting
                // for people, in the open.
                if self.lust < BALANCE_COST {
                    return Err(GameError::InsufficientFunds {
                        need: BALANCE_COST,
                        have: self.lust,
                        currency: "Lust",
                    });
                }
                self.lust -= BALANCE_COST;
                let mut most_neglected: Option<Member> = None;
                for m in Member::ALL {
                    if self.roster[m.index()].status != MemberStatus::Present {
                        self.roster[m.index()].equity += 1;
                        if most_neglected
                            .map(|b| {
                                self.roster[m.index()].neglect > self.roster[b.index()].neglect
                            })
                            .unwrap_or(true)
                        {
                            most_neglected = Some(m);
                        }
                    }
                }
                if let Some(m) = most_neglected {
                    self.roster[m.index()].equity += 1;
                    self.roster[m.index()].neglect = 0;
                }
                "Petra balances the books: every share entered, the most neglected entered twice."
                    .to_string()
            }
            Member::Tamsin => {
                // Anchorhold: field control, set in the
                // ground — the next fixation is held.
                self.anchorhold = true;
                "Tamsin sets the Anchorhold. The field is held ground now; what comes will be held."
                    .to_string()
            }
            Member::Sable => {
                // Recon: the subtle feeds pay out — Lust
                // by her path's standing, and the next
                // signing's tell read in advance.
                let tier = self.tracks[Track::Brainwashed.index()].tier();
                let gain = 2 + tier;
                self.lust += gain;
                self.recon_ready = true;
                format!(
                    "Sable works the room at full volume and reports back: {gain} Lust of recon, and Umbra's next tell — read."
                )
            }
            Member::Vesper => {
                // Bless: a rite on sanctified ground —
                // Faith buys the ground until the next
                // rest's pressures land.
                if self.faith < 1 {
                    return Err(GameError::InsufficientFunds {
                        need: 1,
                        have: self.faith,
                        currency: "Faith",
                    });
                }
                self.faith -= 1;
                self.blessed = true;
                "Vesper officiates: the ground is sanctified until the next rest. Pressure will land at half weight; rites will burn deeper."
                    .to_string()
            }
        };
        let s = &mut self.roster[member.index()];
        s.neglect = 0;
        s.last_act_day = self.day;
        if self.chapter.lesson_member() == Some(member) {
            self.lesson_done = true;
        }
        self.log_push(format!(
            "Day {}: {} worked her lesson — {}",
            self.day,
            member.name(),
            member.lesson_name()
        ));
        self.emit(Event::MemberAct(member));
        Ok(line)
    }

    /// Swap a member between the field and the bench
    /// (party §8: at rest points only — one roster
    /// decision per cycle, refilled at rest). Fielding a
    /// fifth active member is refused by the cap.
    pub fn swap_member(&mut self, member: Member) -> Result<(), GameError> {
        let state = self.roster[member.index()];
        if state.status == MemberStatus::Present {
            return Err(GameError::MemberNotJoined(member));
        }
        if self.swaps_left == 0 {
            return Err(GameError::SwapSpent);
        }
        match state.status {
            MemberStatus::Active => {
                self.roster[member.index()].status = MemberStatus::Benched;
                self.log_push(format!(
                    "Day {}: {} takes the bench",
                    self.day,
                    member.name()
                ));
            }
            MemberStatus::Benched => {
                if self.active_count() >= 4 {
                    return Err(GameError::ActivePartyFull);
                }
                self.roster[member.index()].status = MemberStatus::Active;
                self.log_push(format!("Day {}: {} is fielded", self.day, member.name()));
            }
            MemberStatus::Present => unreachable!("checked above"),
        }
        self.swaps_left -= 1;
        Ok(())
    }

    /// The ending Depth currently offers, if any
    /// (setting §9; contracts §4 as amended 2026-11-27:
    /// the extremes are ending-gated — they stand only
    /// here, in the last chapter). Priority is the
    /// chronicle's: the Inversion is filed first because
    /// it is the rarest entry; a maxed path's Reprieve
    /// next; the Blessed Womb is the becoming that
    /// stayed on the book.
    pub fn ending_available(&self) -> Option<Ending> {
        if self.chapter != Chapter::Depth || self.ending.is_some() {
            return None;
        }
        if self.share_umbra >= INVERSION_SHARE {
            return Some(Ending::Inversion);
        }
        if Track::ALL
            .iter()
            .any(|t| self.tracks[t.index()].tier() >= 5)
        {
            return Some(Ending::Reprieve);
        }
        if self.tracks[Track::Breeding.index()].tier() >= 3 && self.signs_in_chapter >= 1 {
            return Some(Ending::BlessedWomb);
        }
        None
    }

    /// What the ending still waits on, in words.
    pub fn ending_missing(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.chapter != Chapter::Depth {
            out.push("the campaign must reach Depth".to_string());
            return out;
        }
        out.push(format!(
            "the Inversion: Umbra's share at {INVERSION_SHARE}% (now {}%)",
            self.share_umbra
        ));
        out.push("the Reprieve: a path standing at tier 5".to_string());
        out.push(
            "the Blessed Womb: the Breeding path at tier 3 and a Depth clause signed".to_string(),
        );
        out
    }

    /// Conclude the campaign: the chronicle files the
    /// ending Depth offers. The game does not end with it
    /// (P4: endings are structure, not a game over) — the
    /// nights continue past the filed page.
    pub fn conclude_ending(&mut self) -> Result<Ending, GameError> {
        if self.ending.is_some() {
            return Err(GameError::EndingAlreadyChosen);
        }
        let ending = self
            .ending_available()
            .ok_or_else(|| GameError::EndingUnavailable(self.ending_missing()))?;
        self.ending = Some(ending);
        self.log_push(format!(
            "Day {}: the chronicle files its ending — {}",
            self.day,
            ending.name()
        ));
        self.scene_line = Some(ending.line().to_string());
        self.emit(Event::Ending(ending));
        Ok(ending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- the opening position ----------

    #[test]
    fn new_game_opens_on_the_dreams_clause() {
        let g = Game::new();
        let pending = g.pending().expect("a clause is on the table");
        assert!(pending.trigger.contains("rests at the moonwell"));
        assert_eq!(pending.proposer, Proposer::Umbra);
        assert_eq!(g.pending_label().as_deref(), Some("§1.1"));
        assert_eq!(g.pending_overage(), 0);
        assert_eq!(g.vow(), Vow::Sworn);
        assert_eq!(g.denomination(), "Faith");
        assert_eq!(g.faith(), START_FAITH);
        assert_eq!(g.faith_max(), START_FAITH);
        assert_eq!(g.lust(), START_LUST);
        assert_eq!(g.share_umbra(), START_SHARE);
        assert_eq!(g.day(), 1);
        assert_eq!(g.live_clause_count(), 0);
        assert!(g.log().is_empty());
    }

    #[test]
    fn clause_value_follows_the_section5_formula() {
        let mut clause = Clause::new(
            1,
            "t",
            "e",
            Proposer::Umbra,
            None,
            false,
            ValueParts::new(3, 2),
        );
        assert_eq!(clause.value(), 6);
        clause.parts.restrictions = 1;
        assert_eq!(clause.value(), 3);
        clause.parts.restrictions = 2;
        assert_eq!(clause.value(), 2);
    }

    // ---------- signing, share, marks ----------

    #[test]
    fn signing_cedes_share_and_writes_marks() {
        let mut g = Game::new();
        let label = g.sign().expect("the dreams clause signs at face");
        assert_eq!(label, "§1.1");
        assert_eq!(g.share_umbra(), START_SHARE + 6);
        assert_eq!(g.live_clause_count(), 1);
        let brainwashed = g.track(Track::Brainwashed);
        assert_eq!(brainwashed.marks, 6);
        assert_eq!(brainwashed.conditioning(), 30);
        assert_eq!(brainwashed.tier(), 1);
        assert!(brainwashed.installed());
        // A suffered entry, while the vow holds: +4 (§12.4).
        assert_eq!(g.temptation(), TEMPTATION_PER_SIGN);
    }

    #[test]
    fn speaker_follows_the_dreams_clause() {
        let mut g = Game::new();
        assert_eq!(g.speaker(), Speaker::Solenne);
        g.sign().unwrap();
        assert_eq!(g.speaker(), Speaker::Umbra);
        g.faith = 20;
        g.strike(0).unwrap();
        assert_eq!(g.speaker(), Speaker::Solenne);
        assert_eq!(g.share_umbra(), START_SHARE);
    }

    #[test]
    fn labels_are_positional_and_renumber_after_strike() {
        let mut g = Game::new();
        g.sign().unwrap();
        g.sign().unwrap();
        g.sign().unwrap();
        assert_eq!(g.ledger_label(0).as_deref(), Some("§1.1"));
        assert_eq!(g.ledger_label(1).as_deref(), Some("§1.2"));
        assert_eq!(g.ledger_label(2).as_deref(), Some("§2.1"));
        g.faith = 20;
        g.strike(1).unwrap();
        assert_eq!(g.ledger_label(0).as_deref(), Some("§1.1"));
        assert_eq!(g.ledger_label(1), None);
        assert_eq!(g.ledger_label(2).as_deref(), Some("§2.1"));
        assert_eq!(g.live_clause_count(), 2);
    }

    // ---------- veto ----------

    #[test]
    fn veto_costs_faith_and_hardens_the_maximum() {
        let mut g = Game::new();
        g.veto().unwrap();
        assert_eq!(g.faith(), START_FAITH - 1);
        assert_eq!(g.faith_max(), START_FAITH + 1);
        assert_eq!(g.vetoed_count(), 1);
        assert!(g.pending().is_none());
        // Saying no to Umbra costs a little wanting, too (§5).
        assert_eq!(g.temptation(), TEMPTATION_PER_VETO);
    }

    #[test]
    fn veto_without_faith_is_a_typed_refusal() {
        let mut g = Game::new();
        for _ in 0..START_FAITH {
            g.veto().unwrap();
            for _ in 0..REPROPOSE_TAPS {
                g.tap();
            }
        }
        assert_eq!(g.faith(), 0);
        let err = g.veto().unwrap_err();
        assert_eq!(
            err,
            GameError::InsufficientFunds {
                need: 1,
                have: 0,
                currency: "Faith"
            }
        );
        // The refusal changed nothing: the clause still waits.
        assert!(g.pending().is_some());
        assert_eq!(g.vetoed_count(), START_FAITH as usize);
    }

    #[test]
    fn vetoed_clause_returns_after_three_taps() {
        let mut g = Game::new();
        g.veto().unwrap();
        g.tap();
        g.tap();
        assert!(g.pending().is_none());
        g.tap();
        let pending = g.pending().expect("she asks again");
        assert!(pending.trigger.contains("rests at the moonwell"));
    }

    // ---------- rest ----------

    #[test]
    fn rest_restores_faith_and_turns_the_day() {
        let mut g = Game::new();
        g.veto().unwrap();
        g.rest();
        assert_eq!(g.day(), 2);
        // The vow's daily stack grew the maximum first.
        assert_eq!(g.faith_max(), START_FAITH + 2);
        assert_eq!(g.faith(), START_FAITH);
    }

    // ---------- save ----------

    #[test]
    fn save_round_trip_preserves_the_ledger() {
        let mut g = Game::new();
        g.sign().unwrap();
        g.sign().unwrap();
        let json = serde_json::to_string(&g).expect("the game serializes");
        let back: Game = serde_json::from_str(&json).expect("the save restores");
        assert_eq!(back.share_umbra(), g.share_umbra());
        assert_eq!(back.ledger_label(0), g.ledger_label(0));
        assert_eq!(back.ledger_label(1), g.ledger_label(1));
        assert_eq!(back.live_clause_count(), 2);
        assert_eq!(back.track(Track::Brainwashed).marks, 10);
        assert_eq!(back.vow(), Vow::Sworn);
        assert_eq!(back.temptation(), g.temptation());
    }

    // ---------- striking ----------

    #[test]
    fn strike_costs_twice_value_in_the_current_denomination() {
        let mut g = Game::new();
        g.sign().unwrap();
        g.sign().unwrap();
        assert_eq!(g.strike_cost(0), Some(12));
        g.faith = 12;
        g.strike(0).unwrap();
        assert_eq!(g.faith(), 0);
        assert_eq!(g.share_umbra(), START_SHARE + 4);
        // Break the vow: the denomination flips to Lust.
        g.temptation = TEMPTATION_MAX;
        g.rest();
        assert_eq!(g.vow(), Vow::Broken);
        assert_eq!(g.denomination(), "Lust");
        assert_eq!(g.strike_cost(1), Some(8));
        g.strike(1).unwrap();
        assert_eq!(g.lust(), START_LUST - 8);
        assert_eq!(g.share_umbra(), START_SHARE);
    }

    #[test]
    fn strike_refusals_are_typed_and_change_nothing() {
        let mut g = Game::new();
        assert_eq!(g.strike(9), Err(GameError::LedgerIndex(9)));
        g.sign().unwrap();
        let err = g.strike(0).unwrap_err();
        assert_eq!(
            err,
            GameError::InsufficientFunds {
                need: 12,
                have: START_FAITH,
                currency: "Faith"
            }
        );
        assert_eq!(g.ledger()[0].status, ClauseStatus::Signed);
        g.faith = 12;
        g.strike(0).unwrap();
        assert_eq!(g.strike(0), Err(GameError::NotInForce(0)));
    }

    // ---------- generation (§16) ----------

    #[test]
    fn self_play_clause_cannot_sign_while_sworn() {
        let mut g = Game::new();
        g.sign().unwrap();
        g.sign().unwrap();
        g.sign().unwrap();
        // The first generated clause keys to the neglected
        // track — Dairy, untouched — and milking is self-play.
        let pending = g.pending().expect("Umbra drafts on");
        assert_eq!(pending.track, Some(Track::Dairy));
        assert!(pending.self_play);
        assert_eq!(g.sign(), Err(GameError::VowSuspendsSelfPlay));
        assert!(g.pending().is_some());
        assert_eq!(g.live_clause_count(), 3);
    }

    #[test]
    fn generated_clauses_key_to_the_neglected_track() {
        let mut g = Game::new();
        g.tracks[Track::Dairy.index()].marks = 9;
        g.queue.clear();
        g.pending = None;
        g.offer_next();
        // Dairy is fed; Slave stands emptiest, first in order.
        assert_eq!(g.pending().unwrap().track, Some(Track::Slave));
    }

    #[test]
    fn above_envelope_signing_pays_the_difference() {
        let mut g = Game::new();
        g.tracks[Track::Dairy.index()].marks = 5;
        g.queue.clear();
        g.pending = None;
        g.generated = 8; // the ninth draft: trigger weight 12
        g.offer_next();
        let pending = g.pending().unwrap();
        assert_eq!(pending.value(), 24);
        assert_eq!(g.pending_overage(), 24 - ENVELOPE);
        g.faith = 10;
        g.sign().unwrap();
        assert_eq!(g.faith(), 10 - (24 - ENVELOPE));
        assert_eq!(g.track(Track::Slave).marks, 24);
    }

    // ---------- the tracks' verbs ----------

    #[test]
    fn practice_vents_need_and_earns_lust_by_output() {
        let mut g = Game::new();
        g.tracks[Track::Slave.index()].marks = 10;
        g.tracks[Track::Slave.index()].need = 40;
        let vented = g.practice(Track::Slave).unwrap();
        assert_eq!(vented, 10);
        assert_eq!(g.track(Track::Slave).need, 30);
        assert_eq!(g.lust(), START_LUST + 5);
        // Investment deepens the vent (D15: feed ∝ output).
        g.tracks[Track::Slave.index()].investment = 2;
        let vented = g.practice(Track::Slave).unwrap();
        assert_eq!(vented, 20);
        assert_eq!(g.track(Track::Slave).need, 10);
        assert_eq!(g.lust(), START_LUST + 15);
    }

    #[test]
    fn practice_before_threshold_is_refused() {
        let mut g = Game::new();
        assert_eq!(
            g.practice(Track::Dairy),
            Err(GameError::TrackNotInstalled(Track::Dairy))
        );
    }

    #[test]
    fn self_play_act_suspends_while_sworn() {
        let mut g = Game::new();
        g.tracks[Track::Dairy.index()].marks = 10;
        assert_eq!(
            g.practice(Track::Dairy),
            Err(GameError::VowSuspendsSelfPlay)
        );
        // Service is not self-play; it answers even sworn.
        g.tracks[Track::Slave.index()].marks = 10;
        assert_eq!(g.practice(Track::Slave), Ok(0));
    }

    #[test]
    fn invest_buys_levels_and_writes_marks() {
        let mut g = Game::new();
        g.tracks[Track::Slave.index()].marks = 10;
        g.invest(Track::Slave).unwrap();
        assert_eq!(g.lust(), START_LUST - INVEST_COST);
        assert_eq!(g.track(Track::Slave).investment, 1);
        assert_eq!(g.track(Track::Slave).marks, 10 + INVEST_MARKS);
        g.tracks[Track::Slave.index()].investment = INVEST_MAX;
        assert_eq!(
            g.invest(Track::Slave),
            Err(GameError::InvestmentCapped(Track::Slave))
        );
        g.tracks[Track::Slave.index()].investment = 1;
        g.lust = 0;
        assert_eq!(
            g.invest(Track::Slave),
            Err(GameError::InsufficientFunds {
                need: INVEST_COST,
                have: 0,
                currency: "Lust"
            })
        );
    }

    #[test]
    fn purify_burns_marks_but_never_need() {
        let mut g = Game::new();
        g.tracks[Track::Brainwashed.index()].marks = 10;
        g.tracks[Track::Brainwashed.index()].need = 40;
        let burned = g.purify(Track::Brainwashed).unwrap();
        assert_eq!(burned, PURIFY_BURN);
        assert_eq!(g.track(Track::Brainwashed).marks, 10 - PURIFY_BURN);
        // §14.6, the standing law: need is untouched.
        assert_eq!(g.track(Track::Brainwashed).need, 40);
        assert_eq!(g.faith(), START_FAITH - PURIFY_COST);
        assert_eq!(
            g.purify(Track::Dairy),
            Err(GameError::NothingToPurify(Track::Dairy))
        );
    }

    // ---------- need and fixation (D13) ----------

    #[test]
    fn need_at_cap_fires_fixation_deterministically() {
        let mut g = Game::new();
        g.tracks[Track::Brainwashed.index()].need = NEED_MAX;
        let (speaker, line) = g.tap();
        assert_eq!(speaker, Speaker::Solenne);
        assert_eq!(line, Track::Brainwashed.fixation_line());
        assert_eq!(g.track(Track::Brainwashed).need, NEED_AFTER_FIXATION);
        assert_eq!(g.track(Track::Brainwashed).marks, FIXATION_MARKS);
        assert_eq!(g.temptation(), TEMPTATION_FIXATION);
    }

    #[test]
    fn rest_grows_need_and_unmet_cravings_feed_temptation() {
        let mut g = Game::new();
        g.tracks[Track::Brainwashed.index()].marks = 10; // tier 2
        g.tracks[Track::Brainwashed.index()].need = 60;
        g.rest();
        assert_eq!(g.temptation(), TEMPTATION_PER_UNMET);
        assert_eq!(g.track(Track::Brainwashed).need, 60 + 4 + 4 - NEED_DECAY);
    }

    // ---------- the vow (§5) ----------

    #[test]
    fn vow_breaks_at_rest_when_temptation_full_and_stacks_low() {
        let mut g = Game::new();
        g.tracks[Track::Bondage.index()].marks = 10;
        g.tracks[Track::Bondage.index()].need = 80;
        g.temptation = TEMPTATION_MAX;
        g.rest();
        assert_eq!(g.vow(), Vow::Broken);
        assert_eq!(g.temptation(), TEMPTATION_AFTER_BREAK);
        assert_eq!(g.faith(), 0);
        // The dominant craving was fed at enemy rate.
        assert_eq!(g.track(Track::Bondage).marks, 10 + BREAK_MARKS);
    }

    #[test]
    fn vow_holds_when_stacks_are_deep() {
        let mut g = Game::new();
        g.faith_max = 8;
        g.faith = 8;
        g.temptation = TEMPTATION_MAX;
        g.rest();
        assert_eq!(g.vow(), Vow::Sworn);
        assert_eq!(g.temptation(), TEMPTATION_AFTER_HOLD);
    }

    #[test]
    fn break_revives_and_reswear_suspends_self_play_clauses() {
        let mut g = Game::new();
        g.temptation = TEMPTATION_MAX;
        g.rest();
        assert_eq!(g.vow(), Vow::Broken);
        g.faith = 6;
        g.sign().unwrap(); // the dreams clause
        g.pending = Some(Clause::new(
            1,
            "the pail is left at her door at dawn",
            "Umbra shall decide when she gives milk",
            Proposer::Umbra,
            Some(Track::Dairy),
            true,
            ValueParts::new(3, 2),
        ));
        g.sign().unwrap(); // self-play signs freely, unsworn
        assert_eq!(g.share_umbra(), START_SHARE + 6 + 6);
        g.reswear().unwrap();
        assert_eq!(g.vow(), Vow::Resworn);
        assert_eq!(g.faith(), 6 - RESWEAR_COST);
        assert_eq!(g.ledger()[1].status, ClauseStatus::Suspended);
        assert_eq!(g.share_umbra(), START_SHARE + 6);
        // Break it again: the re-swear is spent, clauses revive.
        g.temptation = TEMPTATION_MAX;
        g.rest();
        assert_eq!(g.vow(), Vow::Lapsed);
        assert_eq!(g.ledger()[1].status, ClauseStatus::Signed);
        assert_eq!(g.reswear(), Err(GameError::ReswearSpent));
    }

    #[test]
    fn reswear_requires_a_broken_vow() {
        let mut g = Game::new();
        assert_eq!(g.reswear(), Err(GameError::VowNotBroken));
    }

    // ---------- equity (§16 D20) ----------

    #[test]
    fn sustained_equity_decays_conditioning() {
        // The arithmetic under test is §16 D20's decay
        // alone; Wrenna's first-night dream (§12.1) is a
        // separate designed system that also writes Dairy
        // marks at a rest, so both setups mark her dream
        // as already come — the decay numbers stay pure.
        let mut g = Game::new();
        g.roster[Member::Wrenna.index()].dreamed = true;
        g.tracks[Track::Dairy.index()].marks = 10;
        g.tracks[Track::Bondage.index()].marks = 10;
        g.rest();
        assert_eq!(g.track(Track::Dairy).marks, 8);
        assert_eq!(g.track(Track::Bondage).marks, 8);
        // Uneven tiers: no decay.
        let mut g2 = Game::new();
        g2.roster[Member::Wrenna.index()].dreamed = true;
        g2.tracks[Track::Dairy.index()].marks = 10;
        g2.tracks[Track::Bondage.index()].marks = 4;
        g2.rest();
        assert_eq!(g2.track(Track::Dairy).marks, 10);
        assert_eq!(g2.track(Track::Bondage).marks, 4);
    }

    // ---------- subspace, log, share bounds, events ----------

    #[test]
    fn subspace_feeds_temptation_once_per_day() {
        let mut g = Game::new();
        g.enter_subspace();
        assert_eq!(g.temptation(), TEMPTATION_SUBSPACE);
        g.enter_subspace();
        assert_eq!(g.temptation(), TEMPTATION_SUBSPACE);
        g.rest();
        g.enter_subspace();
        assert_eq!(g.temptation(), TEMPTATION_SUBSPACE * 2);
    }

    #[test]
    fn log_records_the_contract_and_caps_at_a_hundred() {
        let mut g = Game::new();
        g.sign().unwrap();
        assert!(g.log().last().unwrap().contains("signed §1.1"));
        for _ in 0..150 {
            g.log_push("entry".to_string());
        }
        assert_eq!(g.log().len(), LOG_CAP);
    }

    #[test]
    fn share_never_exceeds_its_bounds() {
        let mut g = Game::new();
        g.vow = Vow::Broken;
        g.lust = 100_000;
        for _ in 0..40 {
            let _ = g.sign();
        }
        assert!(g.share_umbra() <= 100);
        assert!(g.live_clause_count() >= 40);
    }

    // ---------- the campaign: chapters as levels ----------

    /// Drive a game forward with the verbs a player has:
    /// swear who waits, turn a finished chapter, work the
    /// chapter's lesson, sign what is offered (earning,
    /// refusing, or resting when the price cannot be
    /// paid), and conclude the ending Depth offers. The
    /// walk is the levels' entry→exit smoke: it must
    /// reach a filed ending in bounded steps.
    fn drive(g: &mut Game, budget: usize) -> usize {
        for step in 0..budget {
            if g.ending().is_some() {
                return step;
            }
            if g.pending_join().is_some() {
                g.accept_join().expect("the waiting member swears in");
                continue;
            }
            // An unsettled roster (five sworn, five
            // standing) is settled at the rest point:
            // bench the longest-standing member who is
            // not this chapter's teacher.
            if g.active_count() > 4 {
                let lesson = g.chapter().lesson_member();
                let mut settled = false;
                for m in Member::ALL {
                    if Some(m) != lesson
                        && g.member(m).status == MemberStatus::Active
                        && g.swap_member(m).is_ok()
                    {
                        settled = true;
                        break;
                    }
                }
                if settled {
                    continue;
                }
                g.rest();
                continue;
            }
            if g.chapter() != Chapter::Depth && g.can_advance() {
                g.advance_chapter().expect("a finished chapter turns");
                continue;
            }
            if g.chapter() == Chapter::Depth && g.ending_available().is_some() {
                g.conclude_ending().expect("the offered ending files");
                continue;
            }
            // The chapter's lesson sleeps until the dream:
            // rest to bring the dream (and the chapter's
            // rest objective with it).
            if let Some(m) = g.chapter().lesson_member() {
                let state = g.member(m);
                if state.status != MemberStatus::Present && !state.dreamed {
                    g.rest();
                    continue;
                }
                if g.member_act(m).is_ok() {
                    continue;
                }
            }
            match g.sign() {
                Ok(_) => {}
                Err(GameError::InsufficientFunds { .. }) => {
                    let mut earned = false;
                    for t in Track::ALL {
                        if !t.act_is_self_play() {
                            if let Ok(vented) = g.practice(t) {
                                if vented > 0 {
                                    earned = true;
                                    break;
                                }
                            }
                        }
                    }
                    if !earned {
                        g.rest();
                    }
                }
                Err(GameError::VowSuspendsSelfPlay) | Err(GameError::GateUnmet(_)) => {
                    if g.veto().is_err() {
                        g.rest();
                    }
                }
                Err(GameError::NoPendingProposal) => {
                    g.tap();
                }
                Err(e) => panic!("the walk met an unexpected refusal: {e}"),
            }
        }
        budget
    }

    #[test]
    fn campaign_opens_in_charter_with_the_start_pair() {
        let g = Game::new();
        assert_eq!(g.chapter(), Chapter::Charter);
        assert_eq!(Chapter::ALL.map(|c| c.number()), [1, 2, 3, 4, 5, 6]);
        assert_eq!(
            Chapter::ALL.map(|c| c.name()),
            ["Charter", "Battle", "Table", "Body", "World", "Depth"]
        );
        // The start pair (§11.1): Wrenna sworn and active;
        // the other four called and at their posts (§11.2).
        assert_eq!(g.member(Member::Wrenna).status, MemberStatus::Active);
        for m in [Member::Petra, Member::Sable, Member::Tamsin, Member::Vesper] {
            assert_eq!(g.member(m).status, MemberStatus::Present, "{}", m.name());
        }
        assert_eq!(g.active_count(), 1);
        assert!(g.pending_join().is_none());
        assert!(!g.can_advance(), "the tutorial chapter starts unplayed");
    }

    #[test]
    fn joins_are_staggered_one_per_chapter_in_design_order() {
        // The join table (§11.2), read straight off the
        // chapters: Petra, Tamsin, Sable, Vesper; Depth
        // join-free; Wrenna opens.
        assert_eq!(Chapter::Charter.join_member(), None);
        assert_eq!(Chapter::Battle.join_member(), Some(Member::Petra));
        assert_eq!(Chapter::Table.join_member(), Some(Member::Tamsin));
        assert_eq!(Chapter::Body.join_member(), Some(Member::Sable));
        assert_eq!(Chapter::World.join_member(), Some(Member::Vesper));
        assert_eq!(Chapter::Depth.join_member(), None);
        assert_eq!(Member::Wrenna.join_chapter(), Chapter::Charter);
        assert_eq!(Member::Petra.join_chapter(), Chapter::Battle);
        assert_eq!(Member::Tamsin.join_chapter(), Chapter::Table);
        assert_eq!(Member::Sable.join_chapter(), Chapter::Body);
        assert_eq!(Member::Vesper.join_chapter(), Chapter::World);
    }

    #[test]
    fn chapter_turn_refuses_until_objectives_stand() {
        let mut g = Game::new();
        let err = g.advance_chapter().unwrap_err();
        assert!(matches!(err, GameError::ChapterIncomplete(_)), "{err}");
        assert!(!g.missing_objectives().is_empty());
        // Play the Charter chapter honestly: sign its two
        // clauses, rest (Wrenna's dream night), tend.
        g.sign().unwrap();
        g.sign().unwrap();
        g.rest();
        assert!(
            g.member(Member::Wrenna).dreamed,
            "the first rest is her dream night"
        );
        g.member_act(Member::Wrenna)
            .expect("the dream taught the lesson");
        assert!(g.can_advance());
        assert_eq!(g.advance_chapter().unwrap(), Chapter::Battle);
        assert_eq!(g.pending_join(), Some(Member::Petra));
        assert_eq!(g.member(Member::Petra).status, MemberStatus::Present);
        g.accept_join().unwrap();
        assert_eq!(g.member(Member::Petra).status, MemberStatus::Active);
    }

    #[test]
    fn first_night_dream_writes_the_lust_mark_and_teaches() {
        let mut g = Game::new();
        // Before the dream, the lesson sleeps (§12.3).
        assert_eq!(
            g.member_act(Member::Wrenna),
            Err(GameError::LessonNotTaught(Member::Wrenna))
        );
        let before = g.track(Track::Dairy).marks;
        g.rest();
        let w = g.member(Member::Wrenna);
        assert!(w.dreamed);
        assert_eq!(g.track(Track::Dairy).marks, before + DREAM_MARKS);
        // The dream comes once (§12.1: each member, once).
        g.rest();
        assert_eq!(g.track(Track::Dairy).marks, before + DREAM_MARKS);
        assert!(g.member_act(Member::Wrenna).is_ok());
        // And the lesson is hers once a day.
        assert_eq!(
            g.member_act(Member::Wrenna),
            Err(GameError::MemberSpent(Member::Wrenna))
        );
    }

    #[test]
    fn gated_clauses_wait_for_their_gates() {
        let mut g = Game::new();
        // Walk to Battle and swear Petra in.
        g.sign().unwrap();
        g.sign().unwrap();
        g.rest();
        g.member_act(Member::Wrenna).unwrap();
        g.advance_chapter().unwrap();
        g.accept_join().unwrap();
        // The Battle table's first ungated clause is the
        // leftover feather clause or the tuition; the
        // gated yield-covenant (Slave tier ≥ 2) must not
        // be signable while its gate is down. Sign forward
        // until either the table empties or a gate refuses.
        let mut saw_gate = false;
        for _ in 0..6 {
            match g.sign() {
                Ok(_) => {}
                Err(GameError::GateUnmet(_)) => {
                    saw_gate = true;
                    break;
                }
                Err(_) => break,
            }
        }
        // The gate machinery must at minimum hold in the
        // core: a gated clause constructed against a fresh
        // game refuses with its gate named.
        let gated = Clause::new(
            2,
            "t",
            "e",
            Proposer::Umbra,
            Some(Track::Slave),
            false,
            ValueParts::new(3, 3),
        )
        .gated(Gate::TrackTier(Track::Slave, 2));
        assert!(g.gate_met(&gated) || saw_gate);
        let mut fresh = Game::new();
        fresh.pending = Some(gated);
        assert!(matches!(
            fresh.sign(),
            Err(GameError::GateUnmet(Gate::TrackTier(Track::Slave, 2)))
        ));
    }

    #[test]
    fn bench_machinery_accrues_announces_and_collects() {
        let mut g = Game::new();
        // Engineer the World-chapter position directly:
        // five sworn, Vesper benched, her gauge at the
        // threshold's edge.
        for m in Member::ALL {
            g.roster[m.index()].status = MemberStatus::Active;
            g.roster[m.index()].dreamed = true;
        }
        g.roster[Member::Vesper.index()].status = MemberStatus::Benched;
        g.chapter = Chapter::World;
        g.roster[Member::Vesper.index()].erosion = RECOMPENSE_THRESHOLD - BENCH_EROSION_PER_REST;
        let marks_before = g.track(Track::Breeding).marks;
        g.rest();
        // One rest of bench accrual crosses the threshold:
        // announced now, collected at the NEXT rest (§8).
        assert!(g.member(Member::Vesper).announced);
        assert_eq!(g.track(Track::Breeding).marks, marks_before);
        g.rest();
        let v = g.member(Member::Vesper);
        assert!(!v.announced);
        assert_eq!(v.erosion, 0, "the discharge vents the gauge entire");
        assert_eq!(
            g.track(Track::Breeding).marks,
            marks_before + RECOMPENSE_MARKS
        );
        assert!(g.log().iter().any(|l| l.contains("recompense")));
    }

    #[test]
    fn fielding_the_announced_member_forestalls_collection() {
        let mut g = Game::new();
        for m in Member::ALL {
            g.roster[m.index()].status = MemberStatus::Active;
            g.roster[m.index()].dreamed = true;
        }
        g.roster[Member::Vesper.index()].status = MemberStatus::Benched;
        g.roster[Member::Vesper.index()].announced = true;
        g.roster[Member::Vesper.index()].erosion = RECOMPENSE_THRESHOLD + 20;
        // The priced counterplay (§8): field her in the
        // cycle between announcement and collection. The
        // roster stands over the cap — bench another to
        // make the fielding the cycle's one decision… the
        // swap itself is the decision; field Vesper by
        // benching Wrenna first is two decisions, so the
        // counterplay runs across the rest: bench Wrenna
        // now (Vesper still announced), then at the rest
        // her announcement is still live — instead, field
        // her directly: the cap refuses only a FIFTH
        // active; with four active the fielding is legal.
        g.roster[Member::Wrenna.index()].status = MemberStatus::Benched;
        g.swap_member(Member::Vesper)
            .expect("fielding under the cap is legal");
        let marks_before = g.track(Track::Breeding).marks;
        g.rest();
        assert_eq!(g.track(Track::Breeding).marks, marks_before);
        assert!(!g.member(Member::Vesper).announced);
        assert_eq!(
            g.member(Member::Vesper).erosion,
            (RECOMPENSE_THRESHOLD + 20) / 2,
            "forestalling vents the gauge by half"
        );
    }

    #[test]
    fn swaps_are_rest_point_decisions_under_the_cap() {
        let mut g = Game::new();
        // Nobody to swap before they are sworn.
        assert_eq!(
            g.swap_member(Member::Petra),
            Err(GameError::MemberNotJoined(Member::Petra))
        );
        g.roster[Member::Petra.index()].status = MemberStatus::Active;
        g.swap_member(Member::Petra).unwrap();
        assert_eq!(g.member(Member::Petra).status, MemberStatus::Benched);
        // One decision per cycle: the second swap refuses.
        assert_eq!(g.swap_member(Member::Petra), Err(GameError::SwapSpent));
        g.rest();
        g.swap_member(Member::Petra).unwrap();
        assert_eq!(g.member(Member::Petra).status, MemberStatus::Active);
    }

    #[test]
    fn anchorhold_holds_a_fixation_without_consuming_the_turn() {
        let mut g = Game::new();
        g.roster[Member::Tamsin.index()].status = MemberStatus::Active;
        g.roster[Member::Tamsin.index()].dreamed = true;
        g.member_act(Member::Tamsin).unwrap();
        assert!(g.anchorhold);
        g.tracks[Track::Dairy.index()].need = NEED_MAX;
        let marks_before = g.track(Track::Dairy).marks;
        let (_, line) = g.tap();
        assert!(line.contains("Anchorhold"), "{line}");
        assert_eq!(g.track(Track::Dairy).marks, marks_before, "held: no marks");
        assert!(!g.anchorhold, "the holding is spent doing it");
        // Unhold the field and the same pressure consumes
        // the turn as a fixation, as before.
        g.tracks[Track::Dairy.index()].need = NEED_MAX;
        let (_, line) = g.tap();
        assert!(line.contains("fullness decides"), "{line}");
        assert_eq!(g.track(Track::Dairy).marks, marks_before + FIXATION_MARKS);
    }

    #[test]
    fn neglect_draws_umbras_aim_to_the_members_path() {
        let mut g = Game::new();
        // Sable sworn and left unattended: her neglect
        // stands at the aim threshold while every track
        // stands equal — Umbra's draft must key to
        // Brainwashed, Sable's own path (§16 via §11.2).
        g.roster[Member::Sable.index()].status = MemberStatus::Active;
        g.roster[Member::Sable.index()].neglect = 3;
        let clause = g.generate_clause();
        assert_eq!(clause.track, Some(Track::Brainwashed));
        // And while she stands active, her subtle feeds
        // make the draft heavier than the plain count.
        let mut plain = Game::new();
        let plain_clause = plain.generate_clause();
        assert!(clause.value() >= plain_clause.value());
    }

    #[test]
    fn endings_file_in_depth_only_and_once() {
        let mut g = Game::new();
        assert!(g.ending_available().is_none());
        assert!(g.conclude_ending().is_err());
        // Engineer a Depth position with Umbra dominant.
        g.chapter = Chapter::Depth;
        g.share_umbra = INVERSION_SHARE;
        assert_eq!(g.ending_available(), Some(Ending::Inversion));
        assert_eq!(g.conclude_ending().unwrap(), Ending::Inversion);
        assert_eq!(g.ending(), Some(Ending::Inversion));
        assert_eq!(g.conclude_ending(), Err(GameError::EndingAlreadyChosen));
        // The campaign continues past the filed page (P4).
        let day = g.day();
        g.rest();
        assert!(g.day() > day);
    }

    #[test]
    fn the_walk_plays_every_level_entry_to_exit() {
        let mut g = Game::new();
        let steps = drive(&mut g, 600);
        assert!(
            g.ending().is_some(),
            "the walk must file an ending; it stopped in {:?} after {steps} steps with {} missing",
            g.chapter(),
            g.missing_objectives().join("; ")
        );
        // Every level was entered: the log carries each
        // chapter turn and each swearing.
        let log = g.log().join("\n");
        for chapter in ["Battle", "Table", "Body", "World", "Depth"] {
            assert!(
                log.contains(&format!("{chapter} begins")),
                "missing {chapter}"
            );
        }
        for member in ["Petra", "Tamsin", "Sable", "Vesper"] {
            assert!(
                log.contains(&format!("{member} was sworn")),
                "missing {member}"
            );
        }
        assert!(log.contains("the chronicle files its ending"));
    }

    #[test]
    fn the_walk_is_deterministic() {
        let mut a = Game::new();
        let mut b = Game::new();
        drive(&mut a, 600);
        drive(&mut b, 600);
        assert_eq!(a.log(), b.log(), "same inputs, same campaign (P5)");
        assert_eq!(a.ending(), b.ending());
        assert_eq!(a.day(), b.day());
    }

    #[test]
    fn campaign_state_survives_the_save_round_trip() {
        let mut g = Game::new();
        drive(&mut g, 40);
        let text = serde_json::to_string(&g).expect("the campaign serializes");
        let back: Game = serde_json::from_str(&text).expect("and restores");
        assert_eq!(back.chapter(), g.chapter());
        assert_eq!(back.day(), g.day());
        assert_eq!(back.log(), g.log());
        for m in Member::ALL {
            assert_eq!(back.member(m), g.member(m), "{}", m.name());
        }
        assert_eq!(back.ending(), g.ending());
    }

    #[test]
    fn events_are_emitted_for_the_cue_pump() {
        let mut g = Game::new();
        g.sign().unwrap();
        let events = g.take_events();
        assert_eq!(
            events,
            vec![Event::Signed {
                track: Some(Track::Brainwashed)
            }]
        );
        assert!(g.take_events().is_empty());
        g.tap();
        assert!(matches!(g.take_events()[0], Event::Voice(_)));
    }
}
