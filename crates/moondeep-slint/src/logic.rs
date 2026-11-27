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
            status: ClauseStatus::Proposed,
        }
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
    #[serde(skip)]
    events: Vec<Event>,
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
        let track = self.most_neglected_track();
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
        let tw = 3 + n as i32;
        let veto = 1 + (n % 2) as i32;
        Clause::new(
            2 + (n % 2),
            trigger,
            effect,
            Proposer::Umbra,
            Some(track),
            self_play,
            ValueParts::new(tw, 2),
        )
        .veto(veto)
    }

    fn offer_next(&mut self) {
        if self.pending.is_none() && self.cooldown_taps == 0 {
            self.pending = self
                .queue
                .pop_front()
                .or_else(|| Some(self.generate_clause()));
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
        let overage = (clause.value() - ENVELOPE).max(0);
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
            self.temptation = (self.temptation + unmet * TEMPTATION_PER_UNMET).min(TEMPTATION_MAX);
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
        self.emit(Event::Rested);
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
        let burned = PURIFY_BURN.min(state.marks);
        self.tracks[track.index()].marks -= burned;
        self.log_push(format!(
            "Day {}: purification burned {burned} marks from the {} ledger",
            self.day,
            track.name()
        ));
        self.emit(Event::Purified(track));
        Ok(burned)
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
        let mut g = Game::new();
        g.tracks[Track::Dairy.index()].marks = 10;
        g.tracks[Track::Bondage.index()].marks = 10;
        g.rest();
        assert_eq!(g.track(Track::Dairy).marks, 8);
        assert_eq!(g.track(Track::Bondage).marks, 8);
        // Uneven tiers: no decay.
        let mut g2 = Game::new();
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
