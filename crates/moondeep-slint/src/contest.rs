//! The Descent contest — the moonwell negotiation loop under
//! pressure, played with technique cards (PLAN §3.1, Decision 1).
//!
//! Umbra drafts clauses; the fielded party answers with
//! techniques from their discipline families (PLAN §4). Chains
//! are cross-girl by construction (PLAN §5): one girl primes,
//! another detonates. Umbra's next move is telegraphed a full
//! turn ahead (Decision 1's banked telegraph law) — the contest
//! is sequencing under known information, never hidden
//! information.
//!
//! Everything here is run-scoped: a contest reads no campaign
//! state and writes none. Need in a contest is a mirror of the
//! campaign's 0–100 need scale, held locally; a fixation that
//! fires here ends the contest, not the campaign (PLAN §6.3).

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::logic::Member;

/// A girl who can stand in a contest. Solenne is the
/// protagonist — not a [`Member`] — so the contest names its
/// own roster type rather than bending the roster's.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Girl {
    /// The pure outer self; the Vow family (PLAN §4).
    Solenne,
    /// The white mage; the Tend family.
    Wrenna,
    /// The alchemist; the Balance family.
    Petra,
    /// The black mage; the Recon family.
    Sable,
    /// The druid; the Anchorhold family.
    Tamsin,
    /// The knight; the Bless family.
    Vesper,
}

impl Girl {
    /// Her discipline family (PLAN §4's table).
    pub fn family(self) -> Family {
        match self {
            Girl::Solenne => Family::Vow,
            Girl::Wrenna => Family::Tend,
            Girl::Petra => Family::Balance,
            Girl::Sable => Family::Recon,
            Girl::Tamsin => Family::Anchorhold,
            Girl::Vesper => Family::Bless,
        }
    }

    /// The roster member she is, where she is one. Solenne
    /// stands outside the roster by design.
    pub fn member(self) -> Option<Member> {
        match self {
            Girl::Solenne => None,
            Girl::Wrenna => Some(Member::Wrenna),
            Girl::Petra => Some(Member::Petra),
            Girl::Sable => Some(Member::Sable),
            Girl::Tamsin => Some(Member::Tamsin),
            Girl::Vesper => Some(Member::Vesper),
        }
    }

    /// Her name.
    pub fn name(self) -> &'static str {
        match self {
            Girl::Solenne => "Solenne",
            Girl::Wrenna => "Wrenna",
            Girl::Petra => "Petra",
            Girl::Sable => "Sable",
            Girl::Tamsin => "Tamsin",
            Girl::Vesper => "Vesper",
        }
    }
}

/// One party member's craft, as a card family (PLAN §4).
/// Umbra has no family here — she plays clauses, and the
/// asymmetry is the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Family {
    /// Solenne — endure, cleanse, protect the table.
    Vow,
    /// Wrenna — relief, sustain, mercy primes.
    Tend,
    /// Petra — dose, transmute, equity play.
    Balance,
    /// Sable — information, telegraph depth.
    Recon,
    /// Tamsin — binding, holding, field control.
    Anchorhold,
    /// Vesper — consecration, rite, Faith play.
    Bless,
}

impl Family {
    /// The prime this family's primer writes (PLAN §5).
    pub fn prime(self) -> Prime {
        match self {
            Family::Vow => Prime::Held,
            Family::Tend => Prime::Mercy,
            Family::Balance => Prime::Volatile,
            Family::Recon => Prime::Read,
            Family::Anchorhold => Prime::Bound,
            Family::Bless => Prime::Consecrated,
        }
    }

    /// The girl whose family this is.
    pub fn girl(self) -> Girl {
        match self {
            Family::Vow => Girl::Solenne,
            Family::Tend => Girl::Wrenna,
            Family::Balance => Girl::Petra,
            Family::Recon => Girl::Sable,
            Family::Anchorhold => Girl::Tamsin,
            Family::Bless => Girl::Vesper,
        }
    }
}

/// A named state a primer writes on the contest (PLAN §5).
/// Primes persist until the end of the next turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Prime {
    /// Solenne's guard stands.
    Held,
    /// Wrenna's mercy is offered.
    Mercy,
    /// Petra's dose is unstable, in the useful way.
    Volatile,
    /// Sable has read the tell.
    Read,
    /// Tamsin's binding holds.
    Bound,
    /// Vesper's ground is consecrated.
    Consecrated,
}

impl Prime {
    /// The prime's name, as the Ledger cites it.
    pub fn name(self) -> &'static str {
        match self {
            Prime::Held => "Held",
            Prime::Mercy => "Mercy",
            Prime::Volatile => "Volatile",
            Prime::Read => "Read",
            Prime::Bound => "Bound",
            Prime::Consecrated => "Consecrated",
        }
    }
}

/// What a technique does in the chain grammar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Role {
    /// Writes its family's prime.
    Primer,
    /// Consumes a live prime it triggers on.
    Detonator,
    /// No chain role; honest work.
    Plain,
}

/// One technique card (PLAN §4). `effect` is the need it vents
/// from the loudest fielded girl when played flat; a detonation
/// multiplies it by the chain tier.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Technique {
    /// The card's name.
    pub name: &'static str,
    /// The family — and so the girl — it belongs to.
    pub family: Family,
    /// Breath cost before any chain discount.
    pub cost: u32,
    /// Its chain role.
    pub role: Role,
    /// For a detonator: the prime it triggers on.
    pub triggers: Option<Prime>,
    /// Need vented at ×1 (flat play).
    pub effect: i32,
}

/// Two techniques fused into a named combined card (PLAN §4):
/// the chain made permanent. In-run combines are run-scoped
/// and consume both parents for that Descent.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CombinedCard {
    /// The combined card's name.
    pub name: &'static str,
    /// The priming family (played first in the fusion).
    pub primer_family: Family,
    /// The detonating family.
    pub detonator_family: Family,
    /// Breath cost.
    pub cost: u32,
    /// Need vented when played.
    pub effect: i32,
}

/// The slice families' techniques (PLAN §7a: 10 techniques +
/// 2 combined for Solenne + Wrenna). Numbers are scaffold
/// tuning — the deterministic balance sims of PLAN §7a set
/// the shipped values, not this table.
///
/// Trigger assignment is the grammar's load-bearing detail:
/// each slice detonator triggers on the OTHER family's prime,
/// because chains are cross-girl by construction (PLAN §5) —
/// a detonator keyed to its own family's prime could only
/// ever self-detonate, which the contest refuses.
pub const SLICE_TECHNIQUES: [Technique; 10] = [
    Technique {
        name: "Vow of the Guard",
        family: Family::Vow,
        cost: 1,
        role: Role::Primer,
        triggers: None,
        effect: 6,
    },
    Technique {
        name: "Held Line",
        family: Family::Vow,
        cost: 1,
        role: Role::Plain,
        triggers: None,
        effect: 10,
    },
    Technique {
        name: "Oath's Answer",
        family: Family::Vow,
        cost: 2,
        role: Role::Detonator,
        triggers: Some(Prime::Mercy),
        effect: 14,
    },
    Technique {
        name: "Quiet Vigil",
        family: Family::Vow,
        cost: 1,
        role: Role::Plain,
        triggers: None,
        effect: 8,
    },
    Technique {
        name: "Sworn Reprieve",
        family: Family::Vow,
        cost: 2,
        role: Role::Plain,
        triggers: None,
        effect: 16,
    },
    Technique {
        name: "Tend",
        family: Family::Tend,
        cost: 1,
        role: Role::Primer,
        triggers: None,
        effect: 8,
    },
    Technique {
        name: "Cool Compress",
        family: Family::Tend,
        cost: 1,
        role: Role::Plain,
        triggers: None,
        effect: 12,
    },
    Technique {
        name: "Mercy's Answer",
        family: Family::Tend,
        cost: 2,
        role: Role::Detonator,
        triggers: Some(Prime::Held),
        effect: 12,
    },
    Technique {
        name: "Herbal Draught",
        family: Family::Tend,
        cost: 1,
        role: Role::Plain,
        triggers: None,
        effect: 9,
    },
    Technique {
        name: "Steady Hands",
        family: Family::Tend,
        cost: 2,
        role: Role::Plain,
        triggers: None,
        effect: 15,
    },
];

/// The slice's combined cards — one per play order of the
/// slice pair, because the grammar is directional: who primes
/// and who detonates is the card.
pub const SLICE_COMBINED: [CombinedCard; 2] = [
    CombinedCard {
        name: "Guarded Mercy",
        primer_family: Family::Vow,
        detonator_family: Family::Tend,
        cost: 2,
        effect: 22,
    },
    CombinedCard {
        name: "Tended Oath",
        primer_family: Family::Tend,
        detonator_family: Family::Vow,
        cost: 2,
        effect: 22,
    },
];

/// Breath per turn (PLAN §5: LUNA's 3→4 shape, renamed).
pub const BREATH_PER_TURN: u32 = 3;
/// The well-gift that grants a fourth Breath (PLAN §3, §5).
pub const BREATH_WITH_GIFT: u32 = 4;
/// A detonator played on a live prime costs this much less
/// Breath (PLAN §5; minimum 0) — chaining is literally cheaper
/// than playing flat, so the economy teaches the grammar.
pub const CHAIN_DISCOUNT: u32 = 1;
/// Need at which the fixation takes her and the contest is
/// lost (PLAN §3.1, §6.3). Mirrors the campaign's 0–100 need
/// scale; contest-local, never written back.
pub const NEED_CAP: i32 = 100;

/// An encounter's authored objective (A2-1, adapting
/// Aura2's authored per-encounter objectives): the win rule
/// is encounter data, not a global constant.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Objective {
    /// Win by resolving `n` plays (today's behaviour: every
    /// resolved play advances progress by one).
    Quota(u32),
    /// Win by reaching the turn count with Need < 100:
    /// after `turns` completed turns, if no fixation has
    /// taken a girl, the contest is Won. (Need at cap still
    /// loses, checked before this win in `end_turn`.)
    Survive(u32),
    /// Win by resolving `quota` plays by the end of turn
    /// `turns`; if the turn count runs out first, the
    /// contest is Lost (the clock pattern).
    QuotaByTurn(u32, u32),
}

impl Objective {
    /// The play quota, where this objective has one.
    pub fn quota(self) -> Option<u32> {
        match self {
            Objective::Quota(q) | Objective::QuotaByTurn(q, _) => Some(q),
            Objective::Survive(_) => None,
        }
    }
}

/// The contest state Umbra's draw source reads (A2-1 phase
/// hook, minimal): the seam later phase transitions key
/// on. The slice encounters' draw formula does not branch
/// on it — behaviour under the hook is provably unchanged
/// (unit test `phase_hook_context_does_not_change_slice_draws`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UmbraContext {
    /// The loudest fielded girl's Need.
    pub max_need: i32,
    /// The current turn (from 1).
    pub turn: u32,
    /// Primes standing on the contest.
    pub standing_primes: usize,
}

/// One authored slice encounter (A2-1): encounter data the
/// Descent fields a contest from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EncounterDef {
    /// The encounter's name, as the Ledger cites it.
    pub name: &'static str,
    /// The fielded girls, in contest order.
    pub fielded: &'static [Girl],
    /// The Sounding well-gift (a fourth Breath).
    pub gift_breath: bool,
    /// The authored objective.
    pub objective: Objective,
    /// The contest seed.
    pub seed: u64,
}

/// The two slice encounters, with authored objectives in
/// playable contrast (A2-1): one Quota, one Survive.
pub const SLICE_ENCOUNTERS: [EncounterDef; 2] = [
    EncounterDef {
        name: "The First Clause",
        fielded: &[Girl::Solenne, Girl::Wrenna],
        gift_breath: false,
        objective: Objective::Quota(6),
        seed: 20261201,
    },
    EncounterDef {
        name: "The Long Table",
        fielded: &[Girl::Solenne, Girl::Wrenna],
        gift_breath: true,
        objective: Objective::Survive(4),
        seed: 20261202,
    },
];

/// How many of Umbra's moves stand telegraphed face-up
/// (A2-1: the telegraph is a queue of the next 2 moves,
/// drawn at contest start and refilled at `end_turn`;
/// a queued move is immutable once drawn — the banked
/// telegraph law, unchanged).
pub const TELEGRAPH_QUEUE_LEN: usize = 2;

/// Chain tier multipliers (PLAN §5 names ×1.5 for tier I and
/// ×2 for tier II; tier III's is scaffold tuning, to be set by
/// the balance sims).
pub const CHAIN_I_MULTIPLIER: f32 = 1.5;
/// See [`CHAIN_I_MULTIPLIER`].
pub const CHAIN_II_MULTIPLIER: f32 = 2.0;
/// Scaffold tuning — PLAN names tier III ("the Full Table")
/// without a multiplier.
pub const CHAIN_III_MULTIPLIER: f32 = 3.0;

/// How deep a chain ran (PLAN §5).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ChainTier {
    /// Prime → detonate.
    I,
    /// Two primes stacked before one detonation.
    II,
    /// Prime → prime → detonate across three girls inside
    /// one turn: the Full Table (Decision 6: fully playable,
    /// a general mechanic, not a staged moment).
    III,
}

impl ChainTier {
    /// The tier's effect multiplier.
    pub fn multiplier(self) -> f32 {
        match self {
            ChainTier::I => CHAIN_I_MULTIPLIER,
            ChainTier::II => CHAIN_II_MULTIPLIER,
            ChainTier::III => CHAIN_III_MULTIPLIER,
        }
    }

    /// The tier's numeral, as the Ledger cites it.
    pub fn numeral(self) -> &'static str {
        match self {
            ChainTier::I => "I",
            ChainTier::II => "II",
            ChainTier::III => "III",
        }
    }
}

/// Umbra's next move, announced a full turn ahead (Decision
/// 1). The value is fixed when telegraphed; there is no API
/// that mutates it — what executes at the turn's end is this
/// value, by construction.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OpposingMove {
    /// The move's name, as announced.
    pub name: String,
    /// Which fielded girl it presses (index into the
    /// contest's combatants).
    pub target: usize,
    /// Need it will add to her.
    pub pressure: i32,
    /// Whether it is a fixation-class move (the heavy class
    /// the telegraph law names explicitly, PLAN §5).
    pub fixation_class: bool,
}

/// Names for Umbra's drafted pressure, in the world's
/// register. Scaffold content; chapter pools refine it.
const MOVE_NAMES: [&str; 4] = [
    "a clause, drafted in the well's hand",
    "the pendulum, swung wide",
    "a condition, laid gently down",
    "the deep water, rising",
];

/// One fielded girl's contest standing.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Combatant {
    /// Who she is.
    pub girl: Girl,
    /// Her contest need (0–[`NEED_CAP`]); at cap, the
    /// fixation takes her.
    pub need: i32,
}

/// A prime standing on the contest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct LivePrime {
    prime: Prime,
    girl: Girl,
    played_turn: u32,
}

/// What a played technique did — the chain citation the
/// Descent's Ledger records (PLAN §5: the chain is auditable
/// in the game's own record).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChainEvent {
    /// The detonator's family, when a chain fired.
    pub detonator: Option<Family>,
    /// The primer families consumed, in play order.
    pub primers: Vec<Family>,
    /// The tier reached, when a chain fired.
    pub tier: Option<ChainTier>,
    /// Breath actually spent.
    pub breath_spent: u32,
    /// Need actually vented.
    pub effect_applied: i32,
}

/// Whether a contest still runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ContestState {
    /// Moves remain.
    Ongoing,
    /// The node's objective stands complete.
    Won,
    /// A fixation took a fielded girl.
    Lost,
}

/// Why a contest verb refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ContestError {
    /// The contest is already decided.
    AlreadyDecided,
    /// Not enough Breath for the card as priced.
    InsufficientBreath {
        /// What the card costs (after any discount).
        cost: u32,
        /// Breath in hand.
        breath: u32,
    },
    /// The technique's girl is not fielded in this contest.
    NotFielded(Family),
    /// A detonator tried to consume its own girl's prime —
    /// chains are cross-girl by construction (PLAN §5).
    SelfDetonation,
}

impl fmt::Display for ContestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContestError::AlreadyDecided => write!(f, "the contest is already decided"),
            ContestError::InsufficientBreath { cost, breath } => {
                write!(f, "the card costs {cost} Breath; {breath} in hand")
            }
            ContestError::NotFielded(family) => {
                write!(f, "{} is not fielded in this contest", family.girl().name())
            }
            ContestError::SelfDetonation => {
                write!(
                    f,
                    "a chain is cross-girl by construction; she cannot detonate her own prime"
                )
            }
        }
    }
}

impl std::error::Error for ContestError {}

/// SplitMix64 — the Descent's seeded stream (shared with the
/// map generator in [`crate::descent`]). Std-only on purpose:
/// the crate's dependency set does not grow for a scaffold.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A stream seeded by `seed`.
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A draw in `0..n` (n > 0), by modulo — adequate for
    /// layout and move selection at this scale.
    pub fn below(&mut self, n: u64) -> u64 {
        debug_assert!(n > 0);
        self.next_u64() % n
    }
}

/// A contest: the negotiation loop under pressure, at one
/// node of a Descent.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contest {
    combatants: Vec<Combatant>,
    breath: u32,
    breath_max: u32,
    turn: u32,
    telegraph_queue: VecDeque<OpposingMove>,
    rng: Rng,
    live_primes: Vec<LivePrime>,
    objective_progress: u32,
    objective: Objective,
    state: ContestState,
}

impl Contest {
    /// Open a contest for the fielded girls. `gift_breath` is
    /// the Sounding well-gift that grants a fourth Breath.
    /// The first telegraph is drawn at opening, so Umbra's
    /// first move is known before the first card is played.
    pub fn new(fielded: &[Girl], gift_breath: bool, objective_quota: u32, seed: u64) -> Contest {
        Self::new_with_objective(
            fielded,
            gift_breath,
            Objective::Quota(objective_quota),
            seed,
        )
    }

    /// Open a contest under an authored objective (A2-1).
    /// The telegraph queue is drawn at opening — the next
    /// [`TELEGRAPH_QUEUE_LEN`] moves are known before the
    /// first card is played.
    pub fn new_with_objective(
        fielded: &[Girl],
        gift_breath: bool,
        objective: Objective,
        seed: u64,
    ) -> Contest {
        let mut rng = Rng::new(seed ^ 0xC0FF_EE00_1234_5678);
        // The opening draw's phase-hook context: no Need,
        // no primes, turn 1 — the state at contest start.
        let opening = UmbraContext {
            max_need: 0,
            turn: 1,
            standing_primes: 0,
        };
        let mut telegraph_queue = VecDeque::with_capacity(TELEGRAPH_QUEUE_LEN);
        for _ in 0..TELEGRAPH_QUEUE_LEN {
            telegraph_queue.push_back(Self::draw_move(&mut rng, fielded.len(), &opening));
        }
        Contest {
            combatants: fielded
                .iter()
                .map(|&girl| Combatant { girl, need: 0 })
                .collect(),
            breath: if gift_breath {
                BREATH_WITH_GIFT
            } else {
                BREATH_PER_TURN
            },
            breath_max: if gift_breath {
                BREATH_WITH_GIFT
            } else {
                BREATH_PER_TURN
            },
            turn: 1,
            telegraph_queue,
            rng,
            live_primes: Vec::new(),
            objective_progress: 0,
            objective,
            state: ContestState::Ongoing,
        }
    }

    /// Open the contest an authored encounter defines.
    pub fn from_encounter(encounter: &EncounterDef) -> Contest {
        Self::new_with_objective(
            encounter.fielded,
            encounter.gift_breath,
            encounter.objective,
            encounter.seed,
        )
    }

    fn draw_move(rng: &mut Rng, combatant_count: usize, ctx: &UmbraContext) -> OpposingMove {
        // Phase hook (A2-1): the draw source receives the
        // contest state. The slice encounters' formula does
        // not branch on it — same stream consumption and
        // same moves for every context (proven in tests).
        debug_assert!(ctx.turn >= 1);
        let _ = ctx.max_need;
        let _ = ctx.standing_primes;
        let name = MOVE_NAMES[rng.below(MOVE_NAMES.len() as u64) as usize].to_string();
        let target = if combatant_count == 0 {
            0
        } else {
            rng.below(combatant_count as u64) as usize
        };
        let fixation_class = rng.below(4) == 0;
        let pressure = if fixation_class {
            18 + rng.below(8) as i32
        } else {
            7 + rng.below(8) as i32
        };
        OpposingMove {
            name,
            target,
            pressure,
            fixation_class,
        }
    }

    /// The phase-hook context of the contest right now.
    fn umbra_context(&self) -> UmbraContext {
        UmbraContext {
            max_need: self.combatants.iter().map(|c| c.need).max().unwrap_or(0),
            turn: self.turn,
            standing_primes: self.live_primes.len(),
        }
    }

    /// Draw the next telegraph through the phase hook.
    fn draw_telegraph(&mut self) -> OpposingMove {
        let ctx = self.umbra_context();
        Self::draw_move(&mut self.rng, self.combatants.len(), &ctx)
    }

    /// The move Umbra will execute at this turn's end —
    /// announced a full turn ahead, fixed since it was drawn.
    pub fn telegraph(&self) -> &OpposingMove {
        &self.telegraph_queue[0]
    }

    /// Umbra's telegraphed queue, front first (A2-1): the
    /// next [`TELEGRAPH_QUEUE_LEN`] moves, face-up. Queued
    /// moves are immutable once drawn — no API mutates them;
    /// the queue only advances at `end_turn`.
    pub fn telegraph_queue(&self) -> Vec<OpposingMove> {
        self.telegraph_queue.iter().cloned().collect()
    }

    /// Breath in hand.
    pub fn breath(&self) -> u32 {
        self.breath
    }

    /// The current turn (from 1).
    pub fn turn(&self) -> u32 {
        self.turn
    }

    /// Whether the contest still runs, and how it ended.
    pub fn state(&self) -> ContestState {
        self.state
    }

    /// Objective progress against its target: plays
    /// resolved against the quota for Quota objectives;
    /// turns survived (completed turns) against the turn
    /// count for Survive.
    pub fn objective(&self) -> (u32, u32) {
        match self.objective {
            Objective::Quota(q) | Objective::QuotaByTurn(q, _) => (self.objective_progress, q),
            Objective::Survive(t) => (self.turn.saturating_sub(1), t),
        }
    }

    /// The authored objective this contest runs under.
    pub fn objective_kind(&self) -> Objective {
        self.objective
    }

    /// The fielded girls and their need.
    pub fn combatants(&self) -> &[Combatant] {
        &self.combatants
    }

    /// The performed frame for a fielded girl's contest
    /// stance — her admitted idle_breath, performed by the
    /// production playback library at time `t`. A girl who
    /// is not fielded has no stage frame.
    pub fn stage_frame(&self, girl: Girl, t: f32) -> Option<crate::playback::FrameState> {
        if !self.combatants.iter().any(|c| c.girl == girl) {
            return None;
        }
        crate::playback::library().perform(&girl.name().to_lowercase(), "idle_breath", t)
    }

    /// The primes standing on the contest, as (prime, girl).
    pub fn live_primes(&self) -> Vec<(Prime, Girl)> {
        self.live_primes.iter().map(|p| (p.prime, p.girl)).collect()
    }

    /// What playing `technique` would cost right now —
    /// the chain discount applied exactly when a detonation
    /// would fire (a live prime it triggers on, from another
    /// girl). The quote and the charge never disagree: both
    /// read this function.
    pub fn quoted_cost(&self, technique: &Technique) -> u32 {
        if self.detonation_primes(technique).is_some() {
            technique.cost.saturating_sub(CHAIN_DISCOUNT)
        } else {
            technique.cost
        }
    }

    /// The live primes a detonator would consume, if it would
    /// detonate at all: its trigger prime stands, laid by a
    /// different girl. `None` — it plays flat.
    fn detonation_primes(&self, technique: &Technique) -> Option<Vec<LivePrime>> {
        if technique.role != Role::Detonator {
            return None;
        }
        let trigger = technique.triggers?;
        let girl = technique.family.girl();
        let has_trigger = self
            .live_primes
            .iter()
            .any(|p| p.prime == trigger && p.girl != girl);
        if has_trigger {
            Some(self.live_primes.clone())
        } else {
            None
        }
    }

    /// Play a technique. Primers write their prime; detonators
    /// consume every standing prime when their trigger stands
    /// (PLAN §5, chain II: the detonator reads both); anything
    /// else plays flat at full cost — no phantom discount.
    pub fn play(&mut self, technique: &Technique) -> Result<ChainEvent, ContestError> {
        if self.state != ContestState::Ongoing {
            return Err(ContestError::AlreadyDecided);
        }
        let girl = technique.family.girl();
        if !self.combatants.iter().any(|c| c.girl == girl) {
            return Err(ContestError::NotFielded(technique.family));
        }
        // Cross-girl law, stated as a refusal rather than a
        // silent flat play: a detonator whose trigger stands
        // only on its own girl's prime may not fire at all.
        if technique.role == Role::Detonator {
            if let Some(trigger) = technique.triggers {
                let own_only = self
                    .live_primes
                    .iter()
                    .any(|p| p.prime == trigger && p.girl == girl)
                    && !self
                        .live_primes
                        .iter()
                        .any(|p| p.prime == trigger && p.girl != girl);
                if own_only {
                    return Err(ContestError::SelfDetonation);
                }
            }
        }
        let cost = self.quoted_cost(technique);
        if cost > self.breath {
            return Err(ContestError::InsufficientBreath {
                cost,
                breath: self.breath,
            });
        }
        self.breath -= cost;

        let mut event = ChainEvent {
            detonator: None,
            primers: Vec::new(),
            tier: None,
            breath_spent: cost,
            effect_applied: 0,
        };

        match technique.role {
            Role::Primer => {
                let prime = technique.family.prime();
                // A standing prime of the same name refreshes
                // rather than stacking with itself.
                self.live_primes.retain(|p| p.prime != prime);
                self.live_primes.push(LivePrime {
                    prime,
                    girl,
                    played_turn: self.turn,
                });
                event.effect_applied = self.vent(technique.effect);
            }
            Role::Detonator => {
                if let Some(consumed) = self.detonation_primes(technique) {
                    let this_turn: Vec<&LivePrime> = consumed
                        .iter()
                        .filter(|p| p.played_turn == self.turn && p.girl != girl)
                        .collect();
                    let distinct_girls: Vec<Girl> = {
                        let mut girls: Vec<Girl> = this_turn.iter().map(|p| p.girl).collect();
                        girls.sort_by_key(|g| g.name());
                        girls.dedup();
                        girls
                    };
                    let tier = if consumed.len() >= 2 && distinct_girls.len() >= 2 {
                        ChainTier::III
                    } else if consumed.len() >= 2 {
                        ChainTier::II
                    } else {
                        ChainTier::I
                    };
                    event.primers = consumed.iter().map(|p| p.girl.family()).collect();
                    event.detonator = Some(technique.family);
                    event.tier = Some(tier);
                    self.live_primes.clear();
                    let amplified = (technique.effect as f32 * tier.multiplier()).round() as i32;
                    event.effect_applied = self.vent(amplified);
                } else {
                    event.effect_applied = self.vent(technique.effect);
                }
            }
            Role::Plain => {
                event.effect_applied = self.vent(technique.effect);
            }
        }

        self.objective_progress += 1;
        if let Some(quota) = self.objective.quota() {
            if self.objective_progress >= quota {
                self.state = ContestState::Won;
            }
        }
        Ok(event)
    }

    /// Vent `amount` of need from the loudest fielded girl
    /// (Tend's semantics, generalised: relief lands where the
    /// pressure is). Returns what was actually vented.
    fn vent(&mut self, amount: i32) -> i32 {
        if let Some(loudest) = self.combatants.iter_mut().max_by_key(|c| c.need) {
            let vented = amount.min(loudest.need);
            loudest.need -= vented;
            return vented.max(0);
        }
        0
    }

    /// End the turn: Umbra executes the telegraphed move —
    /// the very value that stood announced — primes past
    /// their persistence expire, Breath refills, and the next
    /// move is telegraphed. Returns the move that executed.
    pub fn end_turn(&mut self) -> Result<OpposingMove, ContestError> {
        if self.state != ContestState::Ongoing {
            return Err(ContestError::AlreadyDecided);
        }
        let executed = self
            .telegraph_queue
            .pop_front()
            .expect("the telegraph queue is always TELEGRAPH_QUEUE_LEN deep");
        if let Some(target) = self.combatants.get_mut(executed.target) {
            target.need = (target.need + executed.pressure).min(NEED_CAP);
        }
        if self.combatants.iter().any(|c| c.need >= NEED_CAP) {
            self.state = ContestState::Lost;
        }
        // Primes persist until the end of the NEXT turn
        // (PLAN §5): a prime played on turn N is live through
        // the end of turn N+1.
        let now = self.turn;
        self.live_primes.retain(|p| now <= p.played_turn);
        self.turn += 1;
        self.breath = self.breath_max;
        // Refill the queue (A2-1): the drawn move stands
        // behind the already-queued one, immutable.
        let drawn = self.draw_telegraph();
        self.telegraph_queue.push_back(drawn);
        // End-of-turn objective checks (A2-1), after the
        // Need-cap loss above: Survive wins by reaching its
        // turn count still standing; QuotaByTurn's clock
        // runs out. (A quota already met won inside `play`.)
        if self.state == ContestState::Ongoing {
            let completed = self.turn - 1;
            match self.objective {
                Objective::Survive(turns) if completed >= turns => {
                    self.state = ContestState::Won;
                }
                Objective::QuotaByTurn(_, turns) if completed >= turns => {
                    self.state = ContestState::Lost;
                }
                _ => {}
            }
        }
        Ok(executed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn technique(name: &str) -> Technique {
        SLICE_TECHNIQUES
            .iter()
            .find(|t| t.name == name)
            .copied()
            .unwrap_or_else(|| panic!("slice technique {name} exists"))
    }

    fn pair() -> Vec<Girl> {
        vec![Girl::Solenne, Girl::Wrenna]
    }

    // ---------- validation: the honest paths ----------

    #[test]
    fn breath_opens_at_three_and_the_gift_makes_four() {
        let plain = Contest::new(&pair(), false, 6, 42);
        assert_eq!(plain.breath(), BREATH_PER_TURN);
        let gifted = Contest::new(&pair(), true, 6, 42);
        assert_eq!(gifted.breath(), BREATH_WITH_GIFT);
    }

    #[test]
    fn playing_a_primer_writes_its_prime() {
        let mut c = Contest::new(&pair(), false, 6, 42);
        let event = c.play(&technique("Tend")).expect("Tend plays");
        assert_eq!(event.tier, None);
        assert_eq!(c.live_primes(), vec![(Prime::Mercy, Girl::Wrenna)]);
    }

    #[test]
    fn detonation_discounts_exactly_one_breath() {
        let mut c = Contest::new(&pair(), false, 9, 42);
        c.play(&technique("Tend"))
            .expect("prime: Wrenna writes Mercy");
        // Solenne's detonator triggers on Mercy — cross-girl.
        let answer = technique("Oath's Answer");
        assert_eq!(c.quoted_cost(&answer), answer.cost - CHAIN_DISCOUNT);
        let before = c.breath();
        let event = c.play(&answer).expect("detonate");
        assert_eq!(event.tier, Some(ChainTier::I));
        assert_eq!(before - c.breath(), answer.cost - CHAIN_DISCOUNT);
    }

    #[test]
    fn tier_three_assembles_across_three_girls_in_one_turn() {
        // Decision 6: tier III is a general mechanic. The
        // fielded set is the contest's input; with three girls
        // fielded, prime → prime → detonate inside one turn
        // reaches the Full Table.
        let fielded = vec![Girl::Solenne, Girl::Wrenna, Girl::Petra];
        let mut c = Contest::new(&fielded, true, 12, 7);
        let volatile = Technique {
            name: "Volatile Dose",
            family: Family::Balance,
            cost: 1,
            role: Role::Primer,
            triggers: None,
            effect: 5,
        };
        c.play(&technique("Vow of the Guard")).expect("prime 1");
        c.play(&volatile).expect("prime 2");
        let event = c.play(&technique("Mercy's Answer")).expect("detonate");
        assert_eq!(event.tier, Some(ChainTier::III));
        assert_eq!(event.primers.len(), 2);
    }

    #[test]
    fn telegraph_is_the_move_that_executes() {
        // The Decision 1 law, mechanically: across seeds and
        // turns, what executes is what stood announced.
        for seed in 0..24u64 {
            let mut c = Contest::new(&pair(), false, 100, seed);
            for _ in 0..6 {
                let announced = c.telegraph().clone();
                let executed = c.end_turn().expect("turn ends");
                assert_eq!(announced, executed, "seed {seed}");
                if c.state() != ContestState::Ongoing {
                    break;
                }
            }
        }
    }

    #[test]
    fn objective_quota_wins_the_contest() {
        let mut c = Contest::new(&pair(), true, 2, 42);
        c.play(&technique("Held Line")).expect("one");
        assert_eq!(c.state(), ContestState::Ongoing);
        c.play(&technique("Cool Compress")).expect("two");
        assert_eq!(c.state(), ContestState::Won);
    }

    // ---------- adversarial: refusals and controls ----------

    #[test]
    fn detonator_without_a_live_prime_pays_full_cost() {
        // Positive control for the discount: no prime, no
        // discount — the discount cannot fire phantom.
        let mut c = Contest::new(&pair(), false, 9, 42);
        let answer = technique("Mercy's Answer");
        assert_eq!(c.quoted_cost(&answer), answer.cost);
        let event = c.play(&answer).expect("plays flat");
        assert_eq!(event.tier, None);
        assert_eq!(event.breath_spent, answer.cost);
    }

    #[test]
    fn self_detonation_is_refused() {
        // The slice detonators are keyed cross-family, so the
        // refusal is proven with a synthetic same-family
        // detonator — the v1 pool will contain such cards,
        // and the law must hold when it does.
        let mut c = Contest::new(&pair(), false, 9, 42);
        c.play(&technique("Tend"))
            .expect("prime: Wrenna writes Mercy");
        let selfish = Technique {
            name: "Mercy's Own Answer",
            family: Family::Tend,
            cost: 2,
            role: Role::Detonator,
            triggers: Some(Prime::Mercy),
            effect: 12,
        };
        assert_eq!(c.play(&selfish), Err(ContestError::SelfDetonation));
    }

    #[test]
    fn stage_frames_exist_only_for_fielded_girls() {
        let c = Contest::new(&[Girl::Solenne, Girl::Wrenna], false, 12, 7);
        assert!(c.stage_frame(Girl::Solenne, 0.0).is_some());
        assert!(c.stage_frame(Girl::Wrenna, 0.5).is_some());
        // Not fielded: no stage frame, however good her clip.
        assert!(c.stage_frame(Girl::Petra, 0.0).is_none());
        // Fielded motion advances with time.
        let a = c.stage_frame(Girl::Solenne, 0.0).expect("a");
        let b = c.stage_frame(Girl::Solenne, 1.0).expect("b");
        assert_ne!(a.hash(), b.hash());
    }

    #[test]
    fn unfielded_family_is_refused() {
        let mut c = Contest::new(&pair(), false, 9, 42);
        let petra_card = Technique {
            name: "Dose",
            family: Family::Balance,
            cost: 1,
            role: Role::Plain,
            triggers: None,
            effect: 5,
        };
        assert_eq!(
            c.play(&petra_card),
            Err(ContestError::NotFielded(Family::Balance))
        );
    }

    #[test]
    fn insufficient_breath_refuses_and_spends_nothing() {
        let mut c = Contest::new(&pair(), false, 9, 42);
        c.play(&technique("Sworn Reprieve")).expect("2 Breath");
        let before = c.breath();
        let refusal = c.play(&technique("Steady Hands"));
        assert!(matches!(
            refusal,
            Err(ContestError::InsufficientBreath { .. })
        ));
        assert_eq!(c.breath(), before, "a refused play spends nothing");
    }

    #[test]
    fn need_at_cap_loses_and_decided_contests_refuse_verbs() {
        let mut c = Contest::new(&pair(), false, 100, 3);
        // Drive need to cap through telegraphed pressure only:
        // end turns until the fixation lands (bounded).
        for _ in 0..40 {
            if c.state() != ContestState::Ongoing {
                break;
            }
            c.end_turn().expect("turn ends");
        }
        assert_eq!(c.state(), ContestState::Lost);
        assert_eq!(
            c.play(&technique("Held Line")),
            Err(ContestError::AlreadyDecided)
        );
    }

    #[test]
    fn primes_expire_after_the_next_turn() {
        let mut c = Contest::new(&pair(), false, 100, 42);
        c.play(&technique("Tend")).expect("prime on turn 1");
        c.end_turn().expect("turn 1 ends");
        assert_eq!(c.live_primes().len(), 1, "live through the next turn");
        c.end_turn().expect("turn 2 ends");
        assert!(
            c.live_primes().is_empty(),
            "expired at the end of the next turn"
        );
    }

    #[test]
    fn same_seed_same_contest_opening() {
        // Determinism control: identical seeds deal identical
        // telegraphs; the scaffold's stream is reproducible.
        let a = Contest::new(&pair(), false, 6, 99);
        let b = Contest::new(&pair(), false, 6, 99);
        assert_eq!(a.telegraph(), b.telegraph());
        let other = Contest::new(&pair(), false, 6, 100);
        assert_ne!(a.telegraph(), other.telegraph());
    }

    // ---------- A2-1: telegraph queue, objectives, phase hook ----------

    #[test]
    fn telegraph_queue_is_two_deep_and_front_is_the_telegraph() {
        let mut c = Contest::new(&pair(), false, 100, 42);
        for _ in 0..4 {
            let queue = c.telegraph_queue();
            assert_eq!(queue.len(), TELEGRAPH_QUEUE_LEN);
            assert_eq!(&queue[0], c.telegraph());
            // Plays do not touch the queue (it advances
            // only at end_turn; queued moves are immutable).
            let before = c.telegraph_queue();
            let _ = c.play(&technique("Held Line"));
            assert_eq!(c.telegraph_queue(), before);
            if c.state() != ContestState::Ongoing {
                break;
            }
            c.end_turn().expect("turn ends");
        }
    }

    #[test]
    fn telegraph_queue_shifts_at_end_turn() {
        // The queue law: what executes is the front; the
        // second queued move becomes the front, untouched;
        // a fresh move is drawn behind it.
        for seed in 0..24u64 {
            let mut c = Contest::new(&pair(), false, 100, seed);
            for _ in 0..5 {
                let queue = c.telegraph_queue();
                let executed = c.end_turn().expect("turn ends");
                assert_eq!(executed, queue[0], "seed {seed}");
                assert_eq!(c.telegraph(), &queue[1], "seed {seed}");
                assert_eq!(c.telegraph_queue().len(), TELEGRAPH_QUEUE_LEN);
                if c.state() != ContestState::Ongoing {
                    break;
                }
            }
        }
    }

    #[test]
    fn phase_hook_context_does_not_change_slice_draws() {
        // Positive control for the phase hook: identical
        // streams under wildly different contexts — the
        // hook is a seam, not a behaviour change.
        let calm = UmbraContext { max_need: 0, turn: 1, standing_primes: 0 };
        let dire = UmbraContext { max_need: 99, turn: 12, standing_primes: 3 };
        for seed in 0..16u64 {
            let mut a = Rng::new(seed);
            let mut b = Rng::new(seed);
            for _ in 0..6 {
                assert_eq!(
                    Contest::draw_move(&mut a, 2, &calm),
                    Contest::draw_move(&mut b, 2, &dire),
                    "seed {seed}"
                );
            }
        }
    }

    #[test]
    fn slice_encounters_carry_the_authored_contrast() {
        assert_eq!(SLICE_ENCOUNTERS[0].objective, Objective::Quota(6));
        assert_eq!(SLICE_ENCOUNTERS[1].objective, Objective::Survive(4));
        for enc in SLICE_ENCOUNTERS {
            let c = Contest::from_encounter(&enc);
            assert_eq!(c.objective_kind(), enc.objective);
            assert_eq!(c.telegraph_queue().len(), TELEGRAPH_QUEUE_LEN);
        }
    }

    #[test]
    fn survive_objective_wins_by_reaching_the_turn_count() {
        let mut c = Contest::new_with_objective(&pair(), false, Objective::Survive(2), 42);
        c.end_turn().expect("turn 1 survived");
        assert_eq!(c.state(), ContestState::Ongoing);
        assert_eq!(c.objective(), (1, 2));
        c.end_turn().expect("turn 2 survived");
        assert_eq!(c.state(), ContestState::Won);
        assert_eq!(c.objective(), (2, 2));
    }

    #[test]
    fn survive_objective_still_loses_at_the_need_cap() {
        // The cap is checked before the Survive win: a long
        // Survive under pure telegraphed pressure is lost,
        // never won by endurance it did not have.
        let mut c = Contest::new_with_objective(&pair(), false, Objective::Survive(40), 3);
        for _ in 0..40 {
            if c.state() != ContestState::Ongoing {
                break;
            }
            c.end_turn().expect("turn ends");
        }
        assert_eq!(c.state(), ContestState::Lost);
    }

    #[test]
    fn quota_by_turn_wins_in_time_and_times_out() {
        let mut in_time = Contest::new_with_objective(&pair(), true, Objective::QuotaByTurn(2, 3), 42);
        in_time.play(&technique("Held Line")).expect("one");
        in_time.play(&technique("Cool Compress")).expect("two");
        assert_eq!(in_time.state(), ContestState::Won);

        let mut clocked = Contest::new_with_objective(&pair(), false, Objective::QuotaByTurn(9, 2), 42);
        clocked.end_turn().expect("turn 1");
        assert_eq!(clocked.state(), ContestState::Ongoing);
        clocked.end_turn().expect("turn 2");
        assert_eq!(clocked.state(), ContestState::Lost, "the clock ran out");
    }

    #[test]
    fn twin_run_determinism_on_both_slice_encounters() {
        // A2-1 determinism gate (D-1397 shape): same seed +
        // same verbs => identical resolved stream — the
        // full verb-by-verb record (events, executed moves,
        // queue after each verb, needs, state) hashed.
        fn drive(enc: &EncounterDef) -> u64 {
            let mut c = Contest::from_encounter(enc);
            let mut transcript = String::new();
            let script = ["Vow of the Guard", "Tend", "Oath's Answer"];
            for name in script {
                if c.state() != ContestState::Ongoing {
                    break;
                }
                let t = SLICE_TECHNIQUES.iter().find(|t| t.name == name).unwrap();
                if let Ok(ev) = c.play(t) {
                    transcript += &format!("{ev:?}|{:?}|{:?};", c.telegraph_queue(), c.state());
                }
            }
            for _ in 0..6 {
                if c.state() != ContestState::Ongoing {
                    break;
                }
                match c.end_turn() {
                    Ok(mv) => transcript +=
                        &format!("{mv:?}|{:?}|{:?};", c.telegraph_queue(), c.combatants()),
                    Err(e) => transcript += &format!("{e};"),
                }
            }
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for b in transcript.bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            h
        }
        for enc in SLICE_ENCOUNTERS {
            assert_eq!(drive(&enc), drive(&enc), "encounter {}", enc.name);
            // Control: a different seed must diverge (the
            // harness can tell difference from sameness).
            let mut alt = enc;
            alt.seed += 1;
            assert_ne!(drive(&enc), drive(&alt), "encounter {} control", enc.name);
        }
    }
}
