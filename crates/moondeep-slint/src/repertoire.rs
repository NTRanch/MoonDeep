//! Repertoire — the alternate game structure (moondeep-alt-structure/1
//! SPEC §3/§4/§5/§8). A deck-builder campaign fought as staged
//! battles: pure, deterministic resolution in this module; the
//! presentation layer (`stage.rs`) consumes its resolved-action
//! records one-way and never feeds back (SPEC §9, G-ALT3).
//!
//! Bloch: origin_lane `moondeep-alt-structure-20261201`,
//! content_label nsfw. No dependency on `contest.rs` internals;
//! no RNG in resolution beyond the battle's own seeded
//! SplitMix64 stream (shuffle only), under twin-run discipline.

use serde::{Deserialize, Serialize};

use crate::audio::{Cue, Levels, Sink};
use crate::stage;

// ------------------------------------------------------------------
// Cards are data (A20). Effects resolve through the one pipeline (§5).
// ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Category { Press, Tend, Amplify, Curse }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Target { Enemy, SelfSide }

/// One card definition (A20 data row).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CardDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub grade: &'static str,
    pub cost: i32,          // Breath; -1 = X-cost (all remaining)
    pub price: u32,         // Capacity price (A20 MasteryPoints analogue)
    pub target: Target,
    pub resolve: i32,       // Press: base Resolve pressure
    pub ward: i32,          // Tend: Ward granted
    pub need_relief: i32,   // Tend: Need vented
    pub draw: u32,
    pub gain_charges: u32,  // Concession charges gained on play
    pub spend_charges: u32, // Concession charges required/spent
    pub raw: bool,          // Raw pressure: skips Ward (A18)
    pub exhaust: bool,      // Amplify exhausts (A11)
    pub flourish_gain: u32, // Flourish meter gained
    pub momentum_gain: u32, // Momentum stacks gained
    pub track_card: bool,   // belongs to Solenne's vow/corruption track family
    pub variant: bool,      // offers Wardable/Raw forms at play (A27)
}

const fn card(id: &'static str, name: &'static str, category: Category, grade: &'static str,
    cost: i32, price: u32, target: Target) -> CardDef {
    CardDef { id, name, category, grade, cost, price, target, resolve: 0, ward: 0,
        need_relief: 0, draw: 0, gain_charges: 0, spend_charges: 0, raw: false,
        exhaust: false, flourish_gain: 0, momentum_gain: 0, track_card: false, variant: false }
}

/// Solenne's charge family, named from her Kama profile
/// (PROFILES.md §18 (a)1, Umbra — Solenne's desiring self): the
/// places her cloth covers most strictly are "the concession
/// map, the desire leaking through the discipline". Charges are
/// **Concession** charges: gained by leaning into the concession,
/// spent on its payoffs. Cap 5 (A19).
pub const CHARGE_FAMILY: &str = "Concession";
pub const CHARGE_CAP: u32 = 5;
pub const CAPACITY_START: u32 = 85;

pub const PRESS_BASIC: CardDef = { let mut c = card("press_basic","Vow Strike",Category::Press,"Common",1,3,Target::Enemy); c.resolve = 12; c.track_card = true; c };
pub const PRESS_KINK: CardDef = { let mut c = card("press_kink","Fallen Vow Strike",Category::Press,"Rare",1,3,Target::Enemy); c.resolve = 20; c.gain_charges = 1; c.track_card = true; c };
pub const WARD_BASIC: CardDef = { let mut c = card("ward_basic","Held Breath",Category::Tend,"Common",1,3,Target::SelfSide); c.ward = 10; c.track_card = true; c };
pub const CHARGE_PRESS: CardDef = { let mut c = card("concessions_edge","Concession's Edge",Category::Press,"Uncommon",2,15,Target::Enemy); c.resolve = 18; c.gain_charges = 1; c.track_card = true; c };
pub const AMPLIFY: CardDef = { let mut c = card("deepen_the_vow","Deepen the Vow",Category::Amplify,"Uncommon",0,7,Target::SelfSide); c.exhaust = true; c.momentum_gain = 2; c.flourish_gain = 4; c };
pub const VARIANT: CardDef = { let mut c = card("veiled_answer","Veiled Answer",Category::Press,"Rare",1,13,Target::Enemy); c.resolve = 14; c.variant = true; c };
pub const RAW_PRESS: CardDef = { let mut c = card("unveiled_thrust","Unveiled Thrust",Category::Press,"Uncommon",2,5,Target::Enemy); c.resolve = 16; c.raw = true; c };
pub const REWARD_E1: CardDef = { let mut c = card("second_confession","Second Confession",Category::Press,"Rare",1,16,Target::Enemy); c.resolve = 14; c.gain_charges = 1; c.track_card = true; c };
pub const BOON_CARD: CardDef = { let mut c = card("collar_of_the_vow","Collar of the Vow",Category::Tend,"Epic",1,16,Target::SelfSide); c.ward = 14; c.draw = 1; c.track_card = true; c };
pub const CURSE_CARD: CardDef = { let mut c = card("whispered_doubt","Whispered Doubt",Category::Curse,"Curse",1,0,Target::SelfSide); c }; // playing it costs Breath and vents nothing; its Need toll is applied by Umbra's injection pressure — see Battle::play (curse toll +6 Need, status-origin)

pub const CARD_POOL: &[CardDef] = &[PRESS_BASIC, PRESS_KINK, WARD_BASIC, CHARGE_PRESS, AMPLIFY, VARIANT, RAW_PRESS, REWARD_E1, BOON_CARD, CURSE_CARD];

pub fn card_by_id(id: &str) -> Option<CardDef> { CARD_POOL.iter().copied().find(|c| c.id == id) }

/// Solenne's 12-card starter (SPEC §S3, A5 shape): Press basic x4,
/// Tend/Ward basic x4, four singletons. Total price 64 of 85.
pub fn starter_deck() -> Vec<&'static str> {
    let mut d = vec!["press_basic"; 4];
    d.extend(["ward_basic"; 4]);
    d.extend(["concessions_edge", "deepen_the_vow", "veiled_answer", "unveiled_thrust"]);
    d
}
pub fn starter_collection() -> Vec<(&'static str, u32)> {
    vec![("press_basic",4),("ward_basic",4),("concessions_edge",1),("deepen_the_vow",1),("veiled_answer",1),("unveiled_thrust",1)]
}

// ------------------------------------------------------------------
// Deck legality (A1): pure function, refused by name.
// ------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum DeckError {
    OverCapacity { total: u32, capacity: u32 },
    UnownedCopy { card: &'static str, copies: u32, owned: u32 },
    UnknownCard { card: String },
    BelowMinSize { size: usize, min: usize },
    CurseInDeck { card: &'static str },
}

impl DeckError {
    pub fn name(&self) -> String {
        match self {
            DeckError::OverCapacity { total, capacity } => format!("OverCapacity(total={total}, capacity={capacity})"),
            DeckError::UnownedCopy { card, copies, owned } => format!("UnownedCopy(card={card}, copies={copies}, owned={owned})"),
            DeckError::UnknownCard { card } => format!("UnknownCard(card={card})"),
            DeckError::BelowMinSize { size, min } => format!("BelowMinSize(size={size}, min={min})"),
            DeckError::CurseInDeck { card } => format!("CurseInDeck(card={card})"),
        }
    }
}

pub const DECK_MIN: usize = 10;

pub fn validate_deck(deck: &[&str], collection: &[(&str, u32)], capacity: u32) -> Result<u32, DeckError> {
    if deck.len() < DECK_MIN { return Err(DeckError::BelowMinSize { size: deck.len(), min: DECK_MIN }); }
    let mut total: u32 = 0;
    for id in deck {
        let def = card_by_id(id).ok_or_else(|| DeckError::UnknownCard { card: id.to_string() })?;
        if def.category == Category::Curse { return Err(DeckError::CurseInDeck { card: def.id }); }
        let copies = deck.iter().filter(|x| *x == id).count() as u32;
        let owned = collection.iter().find(|(c, _)| c == id).map(|(_, n)| *n).unwrap_or(0);
        if copies > owned { return Err(DeckError::UnownedCopy { card: def.id, copies, owned }); }
        total += def.price;
    }
    if total > capacity { return Err(DeckError::OverCapacity { total, capacity }); }
    Ok(total)
}

// ------------------------------------------------------------------
// Statuses (A24 bounded): each interacts; each owns a stage register
// (SPEC §3.1/§6, G-ALT6). Register names live in stage.rs's overlay.
// ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Status {
    Softened,          // dealer deals x0.7 (pipeline step 1)
    Exposed,           // bearer takes x1.3 (x1.6 boosted)
    ExposedBoosted,
    Momentum,          // stacks: +4%/stack on Press
    Ward,              // absorbs Need 1:1, wiped at owner's turn start
    CompulsionBane,    // Bane I: first non-track play each turn +1 Breath
    EnchantLocked,     // enchanted card: may not be played this turn (A28)
    EnchantChargeGate, // enchanted card: requires 1 Concession charge (A28)
}

impl Status {
    pub fn id(self) -> &'static str {
        match self {
            Status::Softened => "softened", Status::Exposed => "exposed",
            Status::ExposedBoosted => "exposed_boosted", Status::Momentum => "momentum",
            Status::Ward => "ward", Status::CompulsionBane => "compulsion_bane",
            Status::EnchantLocked => "enchant_locked", Status::EnchantChargeGate => "enchant_charge_gate",
        }
    }
    /// The register this status owns on its girl's figure.
    pub fn register(self) -> Option<&'static str> { stage::status_register(self.id()) }
}

// ------------------------------------------------------------------
// Encounters (A32: authored data) + intent (A31: face-up, scripted).
// ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Objective { Resolve, Endure(u32) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UmbraMove {
    pub name: &'static str,
    pub need: i32,
    pub raw: bool,
    pub inject_curse: bool,
    pub enchant: bool,
    pub status_origin: bool,
}

const fn umbra(name: &'static str, need: i32) -> UmbraMove { UmbraMove { name, need, raw: false, inject_curse: false, enchant: false, status_origin: false } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EncounterDef {
    pub id: &'static str,
    pub resolve: i32,
    pub objective: Objective,
    pub phase_break_resolve: Option<i32>,
    pub kit_p1: &'static [UmbraMove],
    pub kit_p2: &'static [UmbraMove],
    pub reward_card: Option<&'static str>,
}

pub const E1: EncounterDef = EncounterDef { id: "E1", resolve: 60, objective: Objective::Resolve,
    phase_break_resolve: Some(30),
    kit_p1: &[umbra("Clause of Longing", 8), umbra("Clause of Weight", 12)],
    kit_p2: &[umbra("Clause of Hunger", 10), umbra("Clause of the Garter Line", 14)],
    reward_card: Some("second_confession") };
pub const E2: EncounterDef = EncounterDef { id: "E2", resolve: 999, objective: Objective::Endure(4),
    phase_break_resolve: None,
    kit_p1: &[{ let mut m = umbra("Clause of Whispers", 9); m.inject_curse = true; m },
             { let mut m = umbra("Clause of Binding", 10); m.enchant = true; m },
             umbra("Clause of Pressure", 12)],
    kit_p2: &[umbra("Clause of Pressure", 12)],
    reward_card: Some("collar_of_the_vow") };
pub const E3: EncounterDef = EncounterDef { id: "E3", resolve: 90, objective: Objective::Resolve,
    phase_break_resolve: Some(45),
    kit_p1: &[umbra("Clause of Surrender", 12), { let mut m = umbra("Raw Clause of the Fall", 10); m.raw = true; m }],
    kit_p2: &[umbra("Clause of Triumph", 14), { let mut m = umbra("Raw Clause of Confession", 12); m.raw = true; m }],
    reward_card: None };
pub const ENCOUNTERS: [EncounterDef; 3] = [E1, E2, E3];

// ------------------------------------------------------------------
// Resolution pipeline (A21, fixed order).
// ------------------------------------------------------------------

fn ceil_div(n: i64, d: i64) -> i32 { ((n + d - 1) / d) as i32 }

/// Press pressure through Softened -> Momentum -> Exposed -> Flourish.
pub fn press_pipeline(base: i32, softened: bool, momentum: u32, exposed: Option<Status>, flourish_ready: bool) -> i32 {
    let mut v = base as i64;
    if softened { v = ceil_div(v * 7, 10) as i64; }                    // x0.7 ceil
    v += (v * 4 * momentum.min(10) as i64) / 100;                      // +4%/stack
    match exposed {
        Some(Status::Exposed) => v = ceil_div(v * 13, 10) as i64,      // x1.3 ceil
        Some(Status::ExposedBoosted) => v = ceil_div(v * 16, 10) as i64, // x1.6 ceil
        _ => {}
    }
    if flourish_ready { v = ceil_div(v * 3, 2) as i64; }               // x1.5
    v as i32
}

// ------------------------------------------------------------------
// Battle.
// ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BattleState { Ongoing, Won, LostFixation }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PlayError {
    NotInHand { index: usize },
    InsufficientBreath { card: &'static str, cost: i32, breath: i32 },
    EnchantedLocked { card: &'static str },
    EnchantedChargeGate { card: &'static str },
    BattleOver,
    WrongForm { card: &'static str },
}
impl PlayError { pub fn name(&self) -> String { format!("{:?}", self) } }

/// A resolved alt action: the record the presentation layer and
/// the gate harness consume one-way (SPEC §9).
#[derive(Clone, PartialEq, Debug)]
pub struct AltAction {
    pub seq: u32,
    pub turn: u32,
    pub card: Option<&'static str>,
    pub umbra_move: Option<&'static str>,
    pub resolve_delta: i32,
    pub need_delta: i32,
    pub defended: bool,       // effect vented/answered in full (Defended chain)
    pub citation: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
}

pub struct Battle {
    pub def: EncounterDef,
    rng: SplitMix64,
    pub draw_pile: Vec<&'static str>,
    pub hand: Vec<&'static str>,
    pub discard: Vec<&'static str>,
    pub exhaust: Vec<&'static str>,
    pub breath: i32,
    pub turn: u32,
    pub resolve: i32,
    pub need: i32,
    pub ward: i32,
    pub charges: u32,
    pub flourish: u32,
    pub momentum: u32,
    pub state: BattleState,
    pub phase: u32,
    kit_idx: usize,
    pub statuses: Vec<Status>,       // on Solenne
    pub umbra_statuses: Vec<Status>, // on Umbra
    pub enchantments: Vec<(&'static str, Status)>, // card id -> enchantment, this battle
    bane_taxed_this_turn: bool,
    enchant_fired: bool,
    curse_injected: bool,
    pub actions: Vec<AltAction>,
    seq: u32,
    /// Solenne's authored resistance to status-origin Need gain (%).
    pub resistance_pct: i32,
}

impl Battle {
    pub fn new(def: EncounterDef, deck: &[&'static str], seed: u64, carry_statuses: &[Status]) -> Battle {
        let mut b = Battle { def, rng: SplitMix64(seed), draw_pile: deck.to_vec(), hand: vec![], discard: vec![], exhaust: vec![],
            breath: 3, turn: 0, resolve: def.resolve, need: 0, ward: 0, charges: 0, flourish: 0, momentum: 0,
            state: BattleState::Ongoing, phase: 1, kit_idx: 0, statuses: carry_statuses.to_vec(), umbra_statuses: vec![],
            enchantments: vec![], bane_taxed_this_turn: false, enchant_fired: false, curse_injected: false,
            actions: vec![], seq: 0, resistance_pct: 20 };
        b.shuffle_draw_pile();
        b.start_turn();
        b
    }

    fn shuffle_draw_pile(&mut self) {
        for i in (1..self.draw_pile.len()).rev() {
            let j = (self.rng.next() % (i as u64 + 1)) as usize;
            self.draw_pile.swap(i, j);
        }
    }

    /// Umbra's face-up intent: the next move, always known (A31).
    pub fn intent(&self) -> UmbraMove {
        let kit = if self.phase == 1 { self.def.kit_p1 } else { self.def.kit_p2 };
        kit[self.kit_idx % kit.len()]
    }
    pub fn intent_queue(&self) -> Vec<UmbraMove> {
        let kit = if self.phase == 1 { self.def.kit_p1 } else { self.def.kit_p2 };
        (0..kit.len()).map(|k| kit[(self.kit_idx + k) % kit.len()]).collect()
    }

    fn start_turn(&mut self) {
        self.turn += 1;
        self.breath = 3; // Breath 3, fully refilled (A9)
        self.ward = 0;   // Ward wiped at owner's turn start (A22)
        if self.statuses.contains(&Status::Ward) { self.statuses.retain(|s| *s != Status::Ward); }
        self.momentum = self.momentum.saturating_sub(2); // decays -2 (A26)
        self.bane_taxed_this_turn = false;
        // Draw 5 fresh: non-retained hand discarded first (A8).
        let old = std::mem::take(&mut self.hand);
        self.discard.extend(old);
        for _ in 0..5 {
            if self.hand.len() >= 10 { break; }
            if self.draw_pile.is_empty() { // deck-out: reshuffle, no penalty (A13)
                self.draw_pile = std::mem::take(&mut self.discard);
                self.shuffle_draw_pile();
                if self.draw_pile.is_empty() { break; }
            }
            let c = self.draw_pile.pop().unwrap();
            self.hand.push(c);
        }
    }

    /// Effective Breath cost of a hand card, incl. the Bane I tax.
    pub fn effective_cost(&self, index: usize) -> i32 {
        let def = card_by_id(self.hand[index]).unwrap();
        let mut cost = if def.cost < 0 { self.breath } else { def.cost };
        if self.statuses.contains(&Status::CompulsionBane) && !def.track_card && !self.bane_taxed_this_turn && def.category != Category::Curse {
            cost += 1; // Bane I compulsion tax: first non-track play each turn
        }
        cost
    }

    /// Play hand card `index`. `raw_form` selects the Raw form of a
    /// variant card (A27); ignored (refused) for non-variant cards.
    pub fn play(&mut self, index: usize, raw_form: bool) -> Result<AltAction, PlayError> {
        if self.state != BattleState::Ongoing { return Err(PlayError::BattleOver); }
        if index >= self.hand.len() { return Err(PlayError::NotInHand { index }); }
        let id = self.hand[index];
        let def = card_by_id(id).unwrap();
        if raw_form && !def.variant { return Err(PlayError::WrongForm { card: def.id }); }
        // Enchantments (A28).
        let mut spend_extra_charge = false;
        for (cid, st) in &self.enchantments {
            if *cid == id {
                match st {
                    Status::EnchantLocked => return Err(PlayError::EnchantedLocked { card: def.id }),
                    Status::EnchantChargeGate => {
                        if self.charges < 1 { return Err(PlayError::EnchantedChargeGate { card: def.id }); }
                        spend_extra_charge = true;
                    }
                    _ => {}
                }
            }
        }
        if def.spend_charges > self.charges { return Err(PlayError::EnchantedChargeGate { card: def.id }); }
        let cost = self.effective_cost(index);
        if cost > self.breath { return Err(PlayError::InsufficientBreath { card: def.id, cost, breath: self.breath }); }
        let taxed = self.statuses.contains(&Status::CompulsionBane) && !def.track_card && !self.bane_taxed_this_turn && def.category != Category::Curse;
        self.breath -= cost;
        if taxed { self.bane_taxed_this_turn = true; }
        if spend_extra_charge { self.charges = self.charges.saturating_sub(1); }
        if def.spend_charges > 0 { self.charges -= def.spend_charges; }
        self.hand.remove(index);

        let need_before = self.need;
        let mut resolve_delta = 0;
        let mut defended = false;
        match def.category {
            Category::Press => {
                let flourish_ready = self.flourish >= 10;
                let exposed = self.umbra_statuses.iter().copied().find(|s| matches!(s, Status::Exposed | Status::ExposedBoosted));
                let softened = self.statuses.contains(&Status::Softened);
                let dmg = press_pipeline(def.resolve, softened, self.momentum, exposed, flourish_ready);
                if flourish_ready { self.flourish -= 10; }
                resolve_delta = -dmg;
                self.resolve -= dmg;
                self.flourish += 2;
            }
            Category::Tend => {
                self.ward += def.ward;
                if def.ward > 0 && !self.statuses.contains(&Status::Ward) { self.statuses.push(Status::Ward); }
                self.need = (self.need - def.need_relief).max(0);
            }
            Category::Amplify => {
                self.momentum = (self.momentum + def.momentum_gain).min(10);
                if def.momentum_gain > 0 && !self.statuses.contains(&Status::Momentum) { self.statuses.push(Status::Momentum); }
                self.flourish += def.flourish_gain;
            }
            Category::Curse => {
                // The curse's toll: status-origin Need, reduced by resistance.
                let toll = 6 - (6 * self.resistance_pct) / 100;
                self.apply_need(toll, false, true);
            }
        }
        if raw_form && def.variant { self.charges = (self.charges + 1).min(CHARGE_CAP); } // Raw form leans in
        if def.raw { self.apply_need(4, true, false); } // Raw plays raise own Need through Ward
        self.charges = (self.charges + def.gain_charges).min(CHARGE_CAP);
        if def.exhaust { self.exhaust.push(id); } else { self.discard.push(id); }
        if self.resolve <= 0 && self.def.objective == Objective::Resolve { self.state = BattleState::Won; }
        if self.need >= 100 { self.state = BattleState::LostFixation; self.need = 100; }
        self.seq += 1;
        let a = AltAction { seq: self.seq, turn: self.turn, card: Some(def.id), umbra_move: None,
            resolve_delta, need_delta: self.need - need_before, defended,
            citation: format!("{} — Resolve {:+}, Need {:+}", def.name, resolve_delta, self.need - need_before) };
        defended = false; let _ = defended;
        self.actions.push(a.clone());
        Ok(a)
    }

    /// Apply Need gain: Ward absorbs 1:1 unless Raw; status-origin
    /// gain is reduced by resistance (applied by caller for curse).
    fn apply_need(&mut self, amount: i32, raw: bool, _status_origin: bool) {
        let mut amt = amount;
        if !raw && self.ward > 0 {
            let absorbed = self.ward.min(amt);
            self.ward -= absorbed; amt -= absorbed;
            if self.ward == 0 { self.statuses.retain(|s| *s != Status::Ward); }
        }
        self.need = (self.need + amt).min(100);
    }

    /// End the turn: Umbra executes her face-up intent, front-to-back.
    pub fn end_turn(&mut self) -> Result<AltAction, PlayError> {
        if self.state != BattleState::Ongoing { return Err(PlayError::BattleOver); }
        let mv = self.intent();
        self.kit_idx += 1;
        let need_before = self.need;
        let ward_before = self.ward;
        self.apply_need(mv.need, mv.raw, mv.status_origin);
        let defended = !mv.raw && ward_before >= mv.need && mv.need > 0;
        if mv.inject_curse && !self.curse_injected {
            self.curse_injected = true;
            self.discard.push(CURSE_CARD.id); // injected burden; cycles back via reshuffle (A13/A29i)
        }
        if mv.enchant && !self.enchant_fired {
            self.enchant_fired = true;
            if let Some(first) = self.hand.first().copied() { // enchants a hand card once (A29ii)
                self.enchantments.push((first, Status::EnchantChargeGate));
            }
        }
        if self.need >= 100 { self.state = BattleState::LostFixation; self.need = 100; }
        // Phase break (two-phase boss, K-B §1.2): deterministic.
        if self.phase == 1 {
            if let Some(break_at) = self.def.phase_break_resolve {
                if self.resolve <= break_at { self.phase = 2; self.kit_idx = 0; } // re-telegraphed table
            }
        }
        self.seq += 1;
        let a = AltAction { seq: self.seq, turn: self.turn, card: None, umbra_move: Some(mv.name),
            resolve_delta: 0, need_delta: self.need - need_before, defended,
            citation: format!("Umbra: {} — Need {:+}", mv.name, self.need - need_before) };
        self.actions.push(a.clone());
        if self.state == BattleState::Ongoing {
            if let Objective::Endure(n) = self.def.objective {
                if self.turn >= n { self.state = BattleState::Won; return Ok(a); }
            }
            self.start_turn();
        }
        Ok(a)
    }

    /// Deterministic hash of the full alt state + event stream.
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut mix = |v: u64| { h ^= v; h = h.wrapping_mul(0x100000001b3); };
        mix(self.resolve as u64); mix(self.need as u64); mix(self.breath as u64);
        mix(self.turn as u64); mix(self.charges as u64); mix(self.flourish as u64); mix(self.momentum as u64);
        for c in &self.hand { for b in c.bytes() { mix(b as u64); } }
        for c in &self.draw_pile { for b in c.bytes() { mix(b as u64); } }
        for a in &self.actions { mix(a.seq as u64); mix(a.resolve_delta as u64); mix(a.need_delta as u64); }
        h
    }
    pub fn stream_hash(&self) -> u64 { self.state_hash() }
}

// ------------------------------------------------------------------
// Track marks: written at Resolution ONLY (SPEC §3.3 conversion).
// ------------------------------------------------------------------

pub const BOON_AT: i32 = 3;
pub const BANE_AT: i32 = 5;
pub const TRANSFORM_AT: i32 = 8;

/// SPEC §3.3 conversion (spec-authored design data): fixation +6;
/// won with residual Need +1 + floor(residual/25) (1-4); clean vent
/// (won, residual < 10) 0. Endure encounters additionally write +2
/// when a Curse was injected and endured (authored chain data for
/// the slice, SPEC §S4's guaranteed ladder).
pub fn marks_for_resolution(state: BattleState, residual_need: i32, curse_endured: bool) -> i32 {
    let mut m = match state {
        BattleState::LostFixation => 6,
        BattleState::Won => if residual_need < 10 { 0 } else { 1 + residual_need / 25 },
        BattleState::Ongoing => 0,
    };
    if curse_endured && state == BattleState::Won { m += 2; }
    m
}

/// Resolution classes for H-scene routing (SPEC §7).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ResolutionClass { WonClean, WonCostly, LostByFixation, Ongoing }
pub fn resolution_class(state: BattleState, residual_need: i32) -> ResolutionClass {
    match state {
        BattleState::LostFixation => ResolutionClass::LostByFixation,
        BattleState::Won => if residual_need < 10 { ResolutionClass::WonClean } else { ResolutionClass::WonCostly },
        BattleState::Ongoing => ResolutionClass::Ongoing,
    }
}

/// Route a Resolution class to Solenne's admitted INT-III scene
/// material through the existing scene layer (SPEC §S5/§7).
/// Returns (clip ids, loss_register) — loss path is staged as a
/// loss under interaction standard §7.2(c), never as a reward.
pub fn outcome_route(class: ResolutionClass) -> Option<(&'static str, &'static str, bool)> {
    match class {
        ResolutionClass::WonClean | ResolutionClass::WonCostly =>
            Some(("solenne/int_iii_base", "solenne/int_iii_scene", false)),
        ResolutionClass::LostByFixation =>
            Some(("solenne/int_iii_base", "solenne/int_iii_scene", true)),
        ResolutionClass::Ongoing => None,
    }
}

// ------------------------------------------------------------------
// Alt campaign persistence (SPEC §S7): beside the Descent state in
// the existing save discipline; corrupt state re-prompts, never crashes.
// ------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct AltCampaign {
    pub deck: Vec<String>,
    pub collection: Vec<(String, u32)>,
    pub marks: i32,
    pub chain_pos: usize, // next encounter index 0..3
    pub boon_available: bool,
    pub bane_imposed: bool,
    pub transformed: bool,
    pub outcome_unlocked: bool,
    pub capacity: u32,
}

impl AltCampaign {
    pub fn fresh() -> AltCampaign {
        AltCampaign { deck: starter_deck().iter().map(|s| s.to_string()).collect(),
            collection: starter_collection().iter().map(|(s, n)| (s.to_string(), *n)).collect(),
            marks: 0, chain_pos: 0, boon_available: false, bane_imposed: false,
            transformed: false, outcome_unlocked: false, capacity: CAPACITY_START }
    }
    pub fn deck_ids(&self) -> Vec<&'static str> {
        self.deck.iter().map(|s| card_by_id(s).map(|c| c.id).unwrap_or("press_basic")).collect()
    }
    pub fn collection_refs(&self) -> Vec<(&'static str, u32)> {
        self.collection.iter().filter_map(|(s, n)| card_by_id(s).map(|c| (c.id, *n))).collect()
    }
    /// Apply a battle's Resolution: the ONLY place marks move.
    /// Returns the thresholds crossed, in ladder order.
    pub fn apply_resolution(&mut self, state: BattleState, residual_need: i32, curse_endured: bool, reward: Option<&'static str>) -> Vec<&'static str> {
        let before = self.marks;
        self.marks += marks_for_resolution(state, residual_need, curse_endured);
        if let Some(r) = reward {
            // fixed authored reward (A35): card enters the collection.
            if let Some(e) = self.collection.iter_mut().find(|(id, _)| id == r) { e.1 += 1; }
            else { self.collection.push((r.to_string(), 1)); }
            if r == BOON_CARD.id { self.boon_available = true; }
        }
        let mut crossed = vec![];
        if before < BOON_AT && self.marks >= BOON_AT { crossed.push("BoonI"); }
        if before < BANE_AT && self.marks >= BANE_AT { self.bane_imposed = true; crossed.push("BaneI"); }
        if before < TRANSFORM_AT && self.marks >= TRANSFORM_AT && !self.transformed {
            self.transformed = true;
            // Transformation (A25 replacement): Press basic -> kink form, by card id.
            for d in self.deck.iter_mut() { if d == PRESS_BASIC.id { *d = PRESS_KINK.id.to_string(); } }
            if let Some(e) = self.collection.iter_mut().find(|(id, _)| id == PRESS_BASIC.id) {
                let n = e.1; e.1 = 0;
                if let Some(k) = self.collection.iter_mut().find(|(id, _)| id == PRESS_KINK.id) { k.1 += n; }
                else { self.collection.push((PRESS_KINK.id.to_string(), n)); }
            }
            self.outcome_unlocked = true;
            crossed.push("Transformation");
        }
        if state != BattleState::Ongoing { self.chain_pos = (self.chain_pos + 1).min(3); }
        crossed
    }
    pub fn carry_statuses(&self) -> Vec<Status> {
        if self.bane_imposed { vec![Status::CompulsionBane] } else { vec![] }
    }
    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(path, serde_json::to_string(self).unwrap_or_default())
    }
    /// Corrupt or missing state -> None (the shell re-prompts with a
    /// fresh campaign; never a crash — gate.rs posture).
    pub fn load(path: &std::path::Path) -> Option<AltCampaign> {
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&text).ok()
    }
}

/// Fire the alt mode's sound hooks through the existing audio layer
/// (SPEC §S6): silent-safe — the sink decides; tests use SilentSink
/// and no device is ever opened here.
pub fn fire_cue(sink: &mut dyn Sink, cue: Cue) { sink.emit(cue, Levels { master: 1.0, bgm: 1.0, sfx: 1.0, voice: 1.0 }); }

#[cfg(test)]
mod tests { use super::*; include!("repertoire_tests.rs"); }

// ------------------------------------------------------------------
// Staging bridge (SPEC §9): alt resolved actions wrap into the
// stage layer's record shape. Pure; consumes no battle RNG (G-ALT3).
// ------------------------------------------------------------------

/// Build the presentation script + status-register overlays for one
/// resolved alt action, through stage.rs's grammar (§6: Anticipation
/// 24f, Travel 4f, Contact 2f + hitstop 3f, Reaction 43f, Recovery
/// 30f, Settle >=12f; Defended chain 23/22/19/34f for answered plays).
pub fn stage_action(action: &AltAction, carried: &[Status], _ctx: &stage::StageCtx)
    -> (stage::PresentationScript, Vec<stage::StatusOverlay>)
{
    use stage::{ActionKind, EffectCue, Glyph, Phase, StageCue, Subject};
    let cue = |phase: Phase, frames: u32, subject: Subject| StageCue {
        phase, frames, subject, clip: None, channels: vec![], effect: None,
        citation: false, hold: false, trance: 0.0, mark: None };
    let kind = if action.umbra_move.is_some() { ActionKind::Pressure } else { ActionKind::Act };
    let subject = if action.umbra_move.is_some() { Subject::Umbra } else { Subject::Actor };
    let mut cues = vec![cue(Phase::Anticipation, 24, subject)];
    if action.defended {
        cues.push(cue(Phase::Contact, stage::DEFENDED_START, Subject::Target));
        cues.push(cue(Phase::Reaction, stage::DEFENDED_LOOP, Subject::Target));
        cues.push(cue(Phase::Reaction, stage::DEFENDED_HIT, Subject::Actor));
        cues.push(cue(Phase::Recovery, stage::DEFENDED_RECOVERY, subject));
    } else {
        cues.push(cue(Phase::Travel, 4, subject));
        let mut contact = cue(Phase::Contact, 2, Subject::Target);
        contact.effect = Some(EffectCue { glyph: Glyph::Impact, count: 1, persist: false });
        cues.push(contact);
        let mut hitstop = cue(Phase::Contact, 3, Subject::Target);
        hitstop.hold = true;
        cues.push(hitstop);
        cues.push(cue(Phase::Reaction, 43, Subject::Target));
        cues.push(cue(Phase::Recovery, 30, subject));
    }
    let mut settle = cue(Phase::Settle, 12, Subject::Stage);
    settle.citation = true;
    if action.need_delta > 0 && action.umbra_move.is_some() { settle.trance = 0.0; }
    cues.push(settle);
    let overlays = stage::status_overlays(&carried.iter().map(|s| s.id()).collect::<Vec<_>>())
        .expect("slice statuses are all registered (G-ALT6)");
    (stage::PresentationScript { seq: action.seq, kind, cues, primer_order: vec![],
        reduced: false, citation: action.citation.clone() }, overlays)
}
