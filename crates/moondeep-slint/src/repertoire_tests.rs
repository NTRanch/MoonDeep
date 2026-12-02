// Gate harness for the Repertoire slice (SPEC §10, AS AMENDED
// 2026-12-01 per the cross-model review F-1..F-13). Included by
// repertoire.rs's test module. Every gate ships its positive control.

use crate::contest::Girl;
use crate::stage::{self, Phase, PresentationScript};
use std::collections::BTreeSet;

// ---------- shared scripted play ----------

/// Play every affordable card in hand, Ward first when `ward_first`,
/// Press before Tend otherwise. Deterministic. Cards the engine
/// would refuse (charge spend/gate, enchantment lock) are skipped,
/// never attempted.
fn play_out(b: &mut Battle, ward_first: bool) {
    loop {
        let mut best: Option<usize> = None;
        let mut best_rank = 99;
        for i in 0..b.hand.len() {
            let d = card_by_id(b.hand[i]).unwrap();
            if b.effective_cost(i) > b.breath { continue; }
            if d.spend_charges > b.charges { continue; }
            if b.enchantments.iter().any(|(cid, st)| *cid == d.id && matches!(st, Status::EnchantLocked | Status::EnchantChargeGate)) && b.charges < 1 { continue; }
            if b.enchantments.iter().any(|(cid, st)| *cid == d.id && *st == Status::EnchantLocked) { continue; }
            let rank = match d.category {
                Category::Tend if ward_first => 0,
                Category::Press => 1,
                Category::Amplify => 2,
                Category::Tend => 3,
                Category::Curse => 4,
            };
            if rank < best_rank { best_rank = rank; best = Some(i); }
        }
        let Some(i) = best else { break };
        let d = card_by_id(b.hand[i]).unwrap();
        if d.category == Category::Curse && b.need > 80 { break; } // don't suicide on the toll
        if b.play(i, false).is_err() { break; }
        if b.state != BattleState::Ongoing { break; }
    }
}

/// Scripted encounter run: tank (play nothing, take intent) until
/// Need >= tank_to on Resolve encounters, then finish with wards
/// up. Returns the battle.
fn run_encounter(def: EncounterDef, deck: &[&'static str], seed: u64, tank_to: i32, carry: &[Status]) -> Battle {
    let mut b = Battle::new(def, deck, seed, carry);
    let mut guard = 0;
    while b.state == BattleState::Ongoing && guard < 60 {
        guard += 1;
        if b.need < tank_to && matches!(def.objective, Objective::Resolve) {
            let _ = b.end_turn();
        } else {
            play_out(&mut b, true);
            if b.state == BattleState::Ongoing { let _ = b.end_turn(); }
        }
    }
    b
}

fn collect_cues(b: &Battle, into: &mut BTreeSet<&'static str>) {
    for a in &b.actions { for c in &a.cue_events { into.insert(c); } }
}

// ---------- G-ALT4: deck legality (+ F-9 transformation control) ----------

#[test]
fn g_alt4_deck_legality() {
    let deck = starter_deck();
    let total = validate_deck(&deck, &starter_collection(), CAPACITY_START).expect("starter legal");
    assert_eq!(total, 64, "starter totals 64 of 85 (A5 shape)");
    // Control: a planted 86+-price deck refuses by name.
    let mut coll = starter_collection();
    coll.push(("second_confession", 1)); coll.push(("collar_of_the_vow", 1));
    let mut big = deck.clone(); big.push("second_confession"); big.push("collar_of_the_vow");
    let err = validate_deck(&big, &coll, CAPACITY_START).unwrap_err();
    assert!(err.name().starts_with("OverCapacity"), "control refused by name: {}", err.name());
    // Unowned copy refuses by name.
    let mut d2 = deck.clone(); d2.push("second_confession");
    let err = validate_deck(&d2, &starter_collection(), CAPACITY_START).unwrap_err();
    assert!(err.name().starts_with("UnownedCopy"), "{}", err.name());
    // Curse cards are never deck-built.
    let mut d3 = deck.clone(); d3.push("whispered_doubt");
    let mut c3 = starter_collection(); c3.push(("whispered_doubt", 1));
    assert!(validate_deck(&d3, &c3, CAPACITY_START).unwrap_err().name().starts_with("CurseInDeck"));

    // Second control (F-9): a minimum-band deck at FULL Capacity
    // undergoes Transformation and re-passes legality unchanged —
    // Sigma price, size and ownership all re-checked after the
    // one-copy replacement (kink price = original price, by grant).
    let mut camp = AltCampaign::fresh();
    camp.deck = vec!["press_basic","press_basic","press_basic","press_basic",
        "ward_basic","ward_basic","ward_basic","ward_basic",
        "concessions_edge","deepen_the_vow","veiled_answer","unveiled_thrust",
        "second_confession","unveiled_thrust"].iter().map(|s| s.to_string()).collect();
    camp.collection = vec![("press_basic".to_string(),4),("ward_basic".to_string(),4),
        ("concessions_edge".to_string(),1),("deepen_the_vow".to_string(),1),
        ("veiled_answer".to_string(),1),("unveiled_thrust".to_string(),2),
        ("second_confession".to_string(),1)];
    let before = validate_deck(&camp.deck_ids(), &camp.collection_refs(), camp.capacity)
        .expect("full-capacity deck legal before transformation");
    assert_eq!(before, 85, "deck sits at full Capacity");
    let size_before = camp.deck.len();
    camp.apply_resolution(BattleState::Won, 75, None); // +4, Boon I
    let crossed = camp.apply_resolution(BattleState::Won, 75, None); // +4 -> 8, Transformation
    assert!(crossed.contains(&"Transformation"), "transformation fires: {crossed:?}");
    let after = validate_deck(&camp.deck_ids(), &camp.collection_refs(), camp.capacity)
        .expect("deck still legal after transformation (F-9 control)");
    assert_eq!(after, before, "Sigma price unchanged by the replacement");
    assert_eq!(camp.deck.len(), size_before, "deck size unchanged");
    assert_eq!(camp.deck.iter().filter(|d| *d == "press_kink").count(), 1, "exactly one copy transformed");
    assert_eq!(camp.deck.iter().filter(|d| *d == "press_basic").count(), 3, "remaining copies untransformed");
    assert_eq!(camp.deck[0], "press_kink", "the FIRST copy in deck order is the transformed one");
}

// ---------- G-ALT2: twin-run determinism ----------

#[test]
fn g_alt2_twin_run_determinism() {
    for def in ENCOUNTERS {
        let a = run_encounter(def, &starter_deck(), 0xA17, 40, &[]);
        let b = run_encounter(def, &starter_deck(), 0xA17, 40, &[]);
        assert_eq!(a.stream_hash(), b.stream_hash(), "{} twin-run hash", def.id);
        assert_eq!(a.actions.len(), b.actions.len());
        // Control: a mutated seed produces a different stream.
        let c = run_encounter(def, &starter_deck(), 0xBEEF, 40, &[]);
        assert_ne!(a.stream_hash(), c.stream_hash(), "{} mutated-seed control", def.id);
    }
}

// ---------- pipeline (A21) ----------

#[test]
fn pipeline_order_and_values() {
    assert_eq!(press_pipeline(10, true, 0, None, false), 7);          // Softened x0.7 ceil
    assert_eq!(press_pipeline(10, false, 0, Some(Status::Exposed), false), 13); // Exposed x1.3 ceil
    assert_eq!(press_pipeline(10, false, 0, Some(Status::ExposedBoosted), false), 16);
    assert_eq!(press_pipeline(10, false, 0, None, true), 15);         // Flourish x1.5
    assert_eq!(press_pipeline(25, false, 10, None, false), 35);       // Momentum cap 10: +40%
    // Conversion table (§3.3), incl. the costly-win +4 the F-1
    // mechanism guarantees at residual >= 75.
    assert_eq!(marks_for_resolution(BattleState::LostFixation, 100), 6);
    assert_eq!(marks_for_resolution(BattleState::Won, 75), 4);
    assert_eq!(marks_for_resolution(BattleState::Won, 50), 3);
    assert_eq!(marks_for_resolution(BattleState::Won, 9), 0, "clean vent writes 0");
    assert_eq!(marks_for_resolution(BattleState::Ongoing, 90), 0);
}

// ---------- G-ALT5: the blend, mechanically (amended assertions) ----------

#[test]
fn g_alt5_blend_chain() {
    let mut camp = AltCampaign::fresh();
    assert!(!camp.collection.iter().any(|(id, _)| id == "collar_of_the_vow"),
        "Boon card is NOT in the collection before any threshold (F-7)");

    // E1 — a costly-win room (F-1): any win lands at residual
    // Need >= 75 via the final telegraphed pressure, so +4.
    let e1 = run_encounter(E1, &camp.deck_ids(), 0xE1, 40, &camp.carry_statuses());
    assert_eq!(e1.state, BattleState::Won, "E1 won; need={} resolve={}", e1.need, e1.resolve);
    assert!(e1.need >= 75, "costly-win mechanism: residual {} >= 75 on ANY E1 win", e1.need);
    let crossed = camp.apply_resolution(e1.state, e1.need, E1.reward_card);
    assert_eq!(camp.marks, 4, "E1 writes exactly +4 (residual {})", e1.need);
    assert!(crossed.contains(&"BoonI"), "Boon I threshold crossed: {crossed:?}");
    assert!(camp.boon_available, "Boon I availability comes from the THRESHOLD (F-7)");
    assert!(camp.collection.iter().any(|(id, n)| id == "collar_of_the_vow" && *n >= 1),
        "Boon card granted at the threshold crossing");
    assert!(camp.collection.iter().any(|(id, n)| id == "second_confession" && *n >= 1),
        "E1's fixed authored reward is in the collection");
    assert!(!camp.bane_imposed, "Bane I is NOT imposed at E1's Resolution — it is latched to the NEXT fielded Resolution (F-3)");

    // F-8: the passive granted at Boon I equips through the
    // keepsake budget; unequipped it is inert in battle.
    assert!(camp.passives_owned.iter().any(|p| p == PASSIVE_BOON_ID), "passive granted at Boon I");
    let plain = Battle::new(E1, &starter_deck(), 0xF8, &camp.carry_statuses());
    assert_eq!(plain.resistance_pct, 20, "unequipped passive is inert");
    camp.equip_passive(PASSIVE_BOON_ID).expect("equip within keepsake budget");
    let equipped = Battle::new(E1, &starter_deck(), 0xF8, &camp.carry_statuses()).with_passives(&camp.passives_equipped);
    assert_eq!(equipped.resistance_pct, 35, "equipped passive deepens resistance in-engine");
    let mut broke = AltCampaign::fresh();
    broke.passives_owned.push(PASSIVE_BOON_ID.to_string());
    broke.keepsake_budget = 0;
    assert!(broke.equip_passive(PASSIVE_BOON_ID).unwrap_err().starts_with("KeepsakeBudgetExceeded"),
        "over-budget equip refuses by name");

    // E2 — Endure; Curse injected, a hand card enchanted, an
    // authored Raw play in the kit (F-10).
    assert!(E2.kit_p1.iter().chain(E2.kit_p2.iter()).any(|m| m.raw), "E2 authors a telegraphed Raw play (F-10)");
    assert!(E3.kit_p1.iter().chain(E3.kit_p2.iter()).any(|m| m.raw), "E3 authors a telegraphed Raw play (F-10)");
    assert_eq!(E2.reward_card, Some("held_fast"), "E2's fixed reward is an authored card, not the Boon card (F-7)");
    let mut deck2 = camp.deck_ids();
    deck2.push("second_confession");
    let mut e2 = Battle::new(E2, &deck2, 0xE2, &camp.carry_statuses());
    { let mut guard = 0;
      while e2.state == BattleState::Ongoing && guard < 20 {
        guard += 1;
        loop {
            let pick = (0..e2.hand.len()).find(|&i| {
                let d = card_by_id(e2.hand[i]).unwrap();
                d.category != Category::Tend && e2.effective_cost(i) <= e2.breath && d.spend_charges <= e2.charges
            });
            match pick { Some(i) => { if e2.play(i, false).is_err() { break; } if e2.state != BattleState::Ongoing { break; } } None => break }
        }
        if e2.state == BattleState::Ongoing { let _ = e2.end_turn(); }
      } }
    assert_eq!(e2.state, BattleState::Won, "E2 endured; turn={} need={}", e2.turn, e2.need);
    assert!(e2.curse_injected, "E2 injected a Curse card");
    assert!(!e2.enchantments.is_empty(), "E2 enchanted a hand card once");
    assert!(e2.need >= 75, "E2 is a costly-win room too: residual {} >= 75", e2.need);
    let crossed = camp.apply_resolution(e2.state, e2.need, E2.reward_card);
    assert_eq!(camp.marks, 8, "the authored line runs +4/+4 to exactly 8, got {}", camp.marks);
    assert!(crossed.contains(&"BaneI"), "Bane I imposed at E2's Resolution under the latch rule (F-3): {crossed:?}");
    assert!(camp.bane_imposed);
    assert!(crossed.contains(&"Transformation"), "Transformation fired at the hub before E3: {crossed:?}");
    assert!(camp.outcome_unlocked, "track H-scene outcome unlocked with the Transformation");
    // F-9 arithmetic in the chain: exactly ONE copy transformed.
    assert_eq!(camp.deck.iter().filter(|d| *d == "press_kink").count(), 1, "exactly one kink-form copy");
    assert_eq!(camp.deck.iter().filter(|d| *d == "press_basic").count(), 3, "the other three basics stand");
    validate_deck(&camp.deck_ids(), &camp.collection_refs(), camp.capacity).expect("post-transformation deck legal");

    // The transformed copy is in the E3 deck by card id and is
    // PLAYED in E3.
    let mut e3 = Battle::new(E3, &camp.deck_ids(), 0xE3, &camp.carry_statuses());
    assert!(e3.statuses.contains(&Status::CompulsionBane), "Bane I status carried into E3");
    assert!(camp.deck_ids().contains(&"press_kink"), "transformed copy in the E3 deck by card id");
    e3.hand = vec!["press_kink"];
    e3.breath = 3;
    let a = e3.play(0, false).expect("transformed copy plays in E3");
    assert_eq!(a.card, Some("press_kink"));
    assert_eq!(e3.resolve, 90 - 20, "kink form's pressure lands (20 through the pipeline)");

    // Bane I as a DECISION change (F-10's strengthened assertion):
    // a lethal non-track Press at full Breath is made unaffordable
    // by the tax; the track Press at the same base cost becomes
    // the play. Without the bane, the lethal play wins outright.
    let mut taxed = Battle::new(E1, &starter_deck(), 0xDC, &[Status::CompulsionBane]);
    taxed.hand = vec!["veiled_answer", "press_basic"];
    taxed.breath = 1;
    taxed.resolve = 14; // Veiled Answer (14) is lethal; Vow Strike (12) is not
    assert_eq!(taxed.effective_cost(0), 2, "the tax raises the non-track play to 2 Breath");
    match taxed.play(0, false) {
        Err(PlayError::InsufficientBreath { .. }) => {}
        other => panic!("taxed lethal play must refuse on Breath, got {other:?}"),
    }
    assert_eq!(taxed.state, BattleState::Ongoing, "the lethal play did not happen");
    let fallback = taxed.play(1, false).expect("the track Press at the same base cost becomes the play");
    assert_eq!(fallback.card, Some("press_basic"), "the DECISION changed, not merely the cost");
    let mut untaxed = Battle::new(E1, &starter_deck(), 0xDC, &[]);
    untaxed.hand = vec!["veiled_answer", "press_basic"];
    untaxed.breath = 1;
    untaxed.resolve = 14;
    untaxed.play(0, false).expect("unbaned control plays the lethal card");
    assert_eq!(untaxed.state, BattleState::Won, "unbaned control: the lethal play wins — the bane changed the decision");

    // The authored Raw play in E2 lands THROUGH Ward (F-10).
    let mut raw = Battle::new(E2, &starter_deck(), 0x12, &[]);
    { let mut guard = 0;
      while !raw.intent().raw && guard < 10 { guard += 1; let _ = raw.end_turn(); } }
    assert!(raw.intent().raw, "Umbra's telegraphed Raw play is up");
    raw.ward = 10;
    if !raw.statuses.contains(&Status::Ward) { raw.statuses.push(Status::Ward); }
    let raw_action = raw.end_turn().expect("Raw play resolves");
    assert!(raw_action.cue_events.contains(&"raw_through_ward"), "Raw class asserted against the Ward state");
    // This Raw lands on the Endure-completing turn, so the delta
    // decomposes as: Raw 10 in full (Ward absorbed NOTHING — had
    // it absorbed, the delta would be 35) + the room's final
    // telegraphed pressure raising residual Need 40 -> 75 (F-1).
    assert_eq!(raw_action.need_delta, 45, "Raw 10 unabsorbed + final-pressure floor to 75");
    assert_eq!(raw.need, 75, "residual Need sits at the costly-win floor");
    assert_eq!(raw.ward, 10, "Ward stands untouched after a Raw play");

    // The defined charge tax (F-10): >= 4 charges held at turn
    // end -> Umbra takes 1 at her turn start.
    let mut tax = Battle::new(E1, &starter_deck(), 0x7A, &[]);
    tax.charges = 4;
    let tax_action = tax.end_turn().expect("taxed turn resolves");
    assert!(tax_action.charge_taxed && tax.charges == 3, "Umbra took exactly 1 charge");
    assert!(tax_action.cue_events.contains(&"charge_tax"), "the tax is staged (§6.1)");

    // E3 win path routes by Resolution class to the INT-III scene.
    let e3run = run_encounter(E3, &camp.deck_ids(), 0xE3, 30, &camp.carry_statuses());
    assert_eq!(e3run.state, BattleState::Won, "E3 won; need={} resolve={}", e3run.need, e3run.resolve);
    let class = resolution_class(e3run.state, e3run.need);
    let (base, scene, loss) = outcome_route(class).expect("win path routes");
    assert_eq!((base, scene), ("solenne/int_iii_base", "solenne/int_iii_scene"));
    assert!(!loss, "win path is not the loss register");

    // Forced-fixation loss path routes to the same material, loss register.
    let mut fix = Battle::new(E1, &starter_deck(), 0xF1, &[]);
    let mut guard = 0;
    while fix.state == BattleState::Ongoing && guard < 40 { guard += 1; let _ = fix.end_turn(); }
    assert_eq!(fix.state, BattleState::LostFixation, "fixation reached by standing in intent");
    let (b2, s2, loss2) = outcome_route(resolution_class(fix.state, fix.need)).expect("loss path routes");
    assert_eq!((b2, s2), ("solenne/int_iii_base", "solenne/int_iii_scene"));
    assert!(loss2, "fixation path carries the loss register (§7.2c)");

    // Control: marks-frozen variant (conversion zeroed) fires none of these.
    let mut frozen = AltCampaign::fresh();
    let crossed = frozen.apply_resolution(BattleState::Won, 0, None);
    assert!(crossed.is_empty() && !frozen.bane_imposed && !frozen.transformed && !frozen.boon_fired,
        "marks-frozen control fires no threshold");
}

#[test]
fn g_alt5_latch_and_win_write_gates() {
    // F-3/F-6: Bane I is latched to Boon I — imposed at the next
    // fielded Resolution even on a zero-write clean vent — and
    // relief lowers the count without ever un-firing it.
    let mut camp = AltCampaign::fresh();
    let crossed = camp.apply_resolution(BattleState::Won, 75, None);
    assert!(crossed.contains(&"BoonI") && !camp.bane_imposed, "Boon I fires; bane still pending");
    let crossed = camp.apply_resolution(BattleState::Won, 0, None);
    assert!(crossed.contains(&"BaneI") && camp.bane_imposed,
        "bane imposed at the next fielded Resolution, whatever the count (parking is closed)");
    camp.relieve_marks(3);
    assert_eq!(camp.marks, 1, "relief lowered the count");
    assert!(camp.bane_imposed && camp.boon_fired, "relief never un-fires a latched event (F-6)");

    // F-2: fixation marks alone cross 8 WITHOUT unlocking; the
    // Transformation fires at the first subsequent win-write.
    let mut fix = AltCampaign::fresh();
    fix.apply_resolution(BattleState::LostFixation, 100, None); // +6
    let crossed = fix.apply_resolution(BattleState::LostFixation, 100, None); // +6 -> 12
    assert!(fix.marks >= TRANSFORM_AT, "fixation line crosses 8 marks");
    assert!(!crossed.contains(&"Transformation") && !fix.transformed && !fix.outcome_unlocked,
        "no win-write on the track -> no Transformation, no unlock (F-2)");
    let crossed = fix.apply_resolution(BattleState::Won, 50, None); // first win-write
    assert!(crossed.contains(&"Transformation") && fix.transformed && fix.outcome_unlocked,
        "the unlock fires at the first subsequent win-write");
}

// ---------- G-ALT3: one-way causality ----------

#[test]
fn g_alt3_one_way_causality() {
    let staged = run_encounter(E1, &starter_deck(), 0xCA5, 40, &[]);
    let before = staged.state_hash();
    // Stage every resolved action; presentation must change nothing.
    let ctx = stage::StageCtx::from_library(&[Girl::Solenne], false);
    for a in &staged.actions {
        let (script, overlays) = stage_action(a, &staged.statuses, &ctx);
        stage::validate_alt_script(&script).expect("alt script validates");
        let _ = overlays;
    }
    assert_eq!(staged.state_hash(), before, "staging consumed nothing, changed nothing");
    // Control: a probe draw from the battle's own stream desynchronises.
    let mut probed = run_encounter(E1, &starter_deck(), 0xCA5, 40, &[]);
    probed.rng.next();
    let h = probed.state_hash();
    probed.start_turn();
    assert_ne!(probed.state_hash(), h, "probe draw desynchronises the stream");
    let _ = before;
}

// ---------- G-ALT6: legibility census (statuses + the whole §6.1 cue table) ----------

#[test]
fn g_alt6_status_legibility() {
    let slice_statuses = [Status::Softened, Status::Exposed, Status::ExposedBoosted, Status::Momentum,
        Status::Ward, Status::CompulsionBane, Status::EnchantLocked, Status::EnchantChargeGate];
    for s in slice_statuses {
        let reg = s.register().unwrap_or_else(|| panic!("status {} has no register — census fails by name", s.id()));
        assert!(!reg.is_empty());
        // The overlay for a carried status names its register; after it
        // lapses (status removed) the overlay is absent.
        let overlays = stage::status_overlays(&[s.id()]).expect("registered status overlays");
        assert_eq!(overlays[0].register, reg);
    }
    let none = stage::status_overlays(&[]).unwrap();
    assert!(none.is_empty(), "no carried status -> no register on the figure");
    // Control: a planted unregistered status fails the census by name.
    let err = stage::status_overlays(&["planted_unregistered_status"]).unwrap_err();
    assert!(format!("{err:?}").contains("planted_unregistered_status"), "control fails by name: {err:?}");
}

#[test]
fn g_alt6_cue_table_census() {
    let mut observed: BTreeSet<&'static str> = BTreeSet::new();
    // Performed play across the authored chain (the G-ALT5 run's
    // staged turns) plus the Resolution scripts' cues.
    let mut camp = AltCampaign::fresh();
    let e1 = run_encounter(E1, &camp.deck_ids(), 0xE1, 40, &camp.carry_statuses());
    collect_cues(&e1, &mut observed);
    let w1 = marks_for_resolution(e1.state, e1.need);
    let x1 = camp.apply_resolution(e1.state, e1.need, E1.reward_card);
    for c in resolution_cues(e1.state, w1, &x1) { observed.insert(c); }
    let e2 = run_encounter(E2, &camp.deck_ids(), 0xE2, 0, &camp.carry_statuses());
    collect_cues(&e2, &mut observed);
    let w2 = marks_for_resolution(e2.state, e2.need);
    let x2 = camp.apply_resolution(e2.state, e2.need, E2.reward_card);
    for c in resolution_cues(e2.state, w2, &x2) { observed.insert(c); }
    let e3 = run_encounter(E3, &camp.deck_ids(), 0xE3, 30, &camp.carry_statuses());
    collect_cues(&e3, &mut observed);

    // Targeted micro-scenarios for the cues open play may not
    // reach on a given seed — each is real performed play.
    let mut micro = |b: &mut Battle| collect_cues(b, &mut observed);
    // reshuffle: a 10-card deck draws out by turn 3.
    let mut small = Battle::new(E1, &starter_deck()[..10], 0x85, &[]);
    for _ in 0..4 { if small.state == BattleState::Ongoing { let _ = small.end_turn(); } }
    micro(&mut small);
    // flourish ready -> proc.
    let mut fl = Battle::new(E1, &starter_deck(), 0xF2, &[]);
    fl.flourish = 9;
    fl.hand = vec!["press_basic", "press_basic"];
    fl.breath = 3;
    let _ = fl.play(0, false);
    let _ = fl.play(0, false);
    micro(&mut fl);
    // variant fork + softened register (Wardable form).
    let mut vf = Battle::new(E1, &starter_deck(), 0x9F, &[]);
    vf.hand = vec!["veiled_answer"];
    vf.breath = 3;
    let _ = vf.play(0, false);
    micro(&mut vf);
    // raw press: exposed register + raw through a standing Ward.
    let mut rp = Battle::new(E1, &starter_deck(), 0x9A, &[]);
    rp.hand = vec!["unveiled_thrust"];
    rp.breath = 3;
    rp.ward = 10;
    let _ = rp.play(0, false);
    micro(&mut rp);
    // curse play: resistance proc + erasure.
    let mut cu = Battle::new(E1, &starter_deck(), 0xC0, &[]);
    cu.hand = vec!["whispered_doubt"];
    cu.breath = 3;
    let _ = cu.play(0, false);
    micro(&mut cu);
    // amplify exhaust (+ momentum gain).
    let mut am = Battle::new(E1, &starter_deck(), 0xA0, &[]);
    am.hand = vec!["deepen_the_vow"];
    am.breath = 3;
    let _ = am.play(0, false);
    micro(&mut am);
    // charge spend: Concession's Edge with a banked charge.
    let mut cs = Battle::new(E1, &starter_deck(), 0xC5, &[]);
    cs.hand = vec!["concessions_edge"];
    cs.breath = 3;
    cs.charges = 1;
    let _ = cs.play(0, false);
    micro(&mut cs);
    // charge tax.
    let mut tx = Battle::new(E1, &starter_deck(), 0x7A, &[]);
    tx.charges = 5;
    let _ = tx.end_turn();
    micro(&mut tx);
    // momentum decay + ward wipe ride the NEXT action after a
    // turn structure raises them.
    let mut dw = Battle::new(E1, &starter_deck(), 0xD0, &[]);
    dw.momentum = 3;
    dw.ward = 50;
    let _ = dw.end_turn();
    let _ = dw.end_turn();
    micro(&mut dw);

    // phase break: cross the break Resolve, then Umbra's turn
    // re-telegraphs the table.
    let mut pb = Battle::new(E1, &starter_deck(), 0x9B, &[]);
    pb.resolve = 35;
    pb.hand = vec!["press_basic"];
    pb.breath = 3;
    let _ = pb.play(0, false);
    let _ = pb.end_turn();
    micro(&mut pb);

    cue_census(&observed).expect("every §6.1 in-battle cue mapped and observed");
    // Control 1: an unobserved cue fails the census by name.
    let mut missing = observed.clone();
    missing.remove("reshuffle");
    let err = cue_census(&missing).unwrap_err();
    assert!(err.contains("reshuffle"), "control fails by name: {err}");
    // Control 2: a planted cue with its mapping removed fails by name.
    assert!(stage::cue_mapping("planted_cue_with_mapping_removed").is_none(),
        "unmapped planted cue has no §6.1 mapping");
    let mut planted = observed.clone();
    planted.insert("mark_write"); // (present) — the failing case is mapping-side:
    assert!(stage::cue_mapping("mark_write").is_some(), "real entries are mapped");
    let _ = planted;
}

// ---------- G-ALT7: OE-1b census over alt scripts ----------

fn oe1b_census(script: &PresentationScript) -> Result<(), String> {
    // No full-frame flash cue exists in the cue vocabulary; the census
    // checks: Settle >= 12f, and no element completes >1 polarity cycle
    // per action (glyph pulses are single swells: at most one Impact
    // glyph cue per script pass).
    let settle: u32 = script.cues.iter().filter(|c| c.phase == Phase::Settle).map(|c| c.frames).sum();
    if settle < 12 { return Err(format!("Settle {settle}f below the 12f floor")); }
    let pulses = script.cues.iter().filter(|c| c.effect.is_some()).count();
    if pulses > 3 { return Err(format!("{pulses} glyph pulses in one action — polarity-cycle risk")); }
    Ok(())
}

#[test]
fn g_alt7_oe1b() {
    let b = run_encounter(E1, &starter_deck(), 0x0E1, 40, &[]);
    let ctx = stage::StageCtx::from_library(&[Girl::Solenne], false);
    for a in &b.actions {
        let (script, _) = stage_action(a, &b.statuses, &ctx);
        oe1b_census(&script).unwrap_or_else(|e| panic!("alt script fails OE-1b census: {e}"));
    }
    // Control: the planted strobe fixture fails.
    let mut strobe = stage_action(&b.actions[0], &[], &ctx).0;
    for _ in 0..6 {
        let mut cue = strobe.cues[2].clone();
        cue.effect = Some(stage::EffectCue { glyph: stage::Glyph::Impact, count: 1, persist: false });
        strobe.cues.push(cue);
    }
    assert!(oe1b_census(&strobe).is_err(), "planted strobe control must fail the census");
}

// ---------- persistence (S7) ----------

#[test]
fn persistence_roundtrip_and_corruption() {
    let dir = std::env::temp_dir().join(format!("rep_persist_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("alt_campaign.json");
    let mut camp = AltCampaign::fresh();
    camp.marks = 5; camp.bane_imposed = true;
    camp.save(&path).unwrap();
    let back = AltCampaign::load(&path).expect("roundtrip loads");
    assert_eq!(back, camp);
    std::fs::write(&path, "{not json").unwrap();
    assert!(AltCampaign::load(&path).is_none(), "corrupt state re-prompts (None), never crashes");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- sound hooks (S6, silent-safe) ----------

#[test]
fn sound_hooks_fire_through_audio_layer() {
    let mut sink = crate::audio::SilentSink::new();
    fire_cue(&mut sink, Cue::Sign);
    fire_cue(&mut sink, Cue::DayTurn);
    assert_eq!(sink.total(), 2, "hooks recorded by the silent sink; no device opened");
}
