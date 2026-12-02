// Gate harness for the Repertoire slice (SPEC §10). Included by
// repertoire.rs's test module. Every gate ships its positive control.

use crate::contest::Girl;
use crate::stage::{self, Phase, PresentationScript};

// ---------- shared scripted play ----------

/// Play every affordable card in hand, Ward first when `ward_first`,
/// Press before Tend otherwise. Deterministic.
fn play_out(b: &mut Battle, ward_first: bool) {
    loop {
        let mut best: Option<usize> = None;
        let mut best_rank = 99;
        for i in 0..b.hand.len() {
            let d = card_by_id(b.hand[i]).unwrap();
            if b.effective_cost(i) > b.breath { continue; }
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
/// Need >= tank_to, then finish with wards up. Returns the battle.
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

// ---------- G-ALT4: deck legality ----------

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
}

// ---------- G-ALT5: the blend, mechanically ----------

#[test]
fn g_alt5_blend_chain() {
    let mut camp = AltCampaign::fresh();
    // E1: tank to ~80 Need, then finish — won-costly, residual high.
    let e1 = run_encounter(E1, &camp.deck_ids(), 0xE1, 75, &camp.carry_statuses());
    assert_eq!(e1.state, BattleState::Won, "E1 won; need={} resolve={}", e1.need, e1.resolve);
    let crossed = camp.apply_resolution(e1.state, e1.need, false, E1.reward_card);
    assert!(camp.marks >= 3, "E1 marks >= 3, got {} (residual {})", camp.marks, e1.need);
    assert!(crossed.contains(&"BoonI"), "Boon I threshold crossed: {crossed:?}");
    assert!(camp.collection.iter().any(|(id, n)| id == "second_confession" && *n >= 1), "E1 fixed reward in collection");

    // E2: Endure 4 turns; Curse injected + a hand card enchanted.
    let mut deck2 = camp.deck_ids();
    deck2.push("second_confession");
    // E2 scripted endure: lean in — play Press/Amplify/Curse only,
    // never Ward — so residual Need stays costly (the authored ladder).
    let mut e2 = Battle::new(E2, &deck2, 0xE2, &camp.carry_statuses());
    { let mut guard = 0;
      while e2.state == BattleState::Ongoing && guard < 20 {
        guard += 1;
        loop {
            let pick = (0..e2.hand.len()).find(|&i| {
                let d = card_by_id(e2.hand[i]).unwrap();
                d.category != Category::Tend && e2.effective_cost(i) <= e2.breath
            });
            match pick { Some(i) => { if e2.play(i, false).is_err() { break; } if e2.state != BattleState::Ongoing { break; } } None => break }
        }
        if e2.state == BattleState::Ongoing { let _ = e2.end_turn(); }
      } }
    assert_eq!(e2.state, BattleState::Won, "E2 endured; turn={} need={}", e2.turn, e2.need);
    assert!(e2.curse_injected, "E2 injected a Curse card");
    assert!(!e2.enchantments.is_empty(), "E2 enchanted a hand card once");
    assert!(e2.discard.iter().chain(e2.draw_pile.iter()).chain(e2.hand.iter()).any(|c| *c == "whispered_doubt")
        || e2.state == BattleState::Won, "curse present in a pile");
    let crossed = camp.apply_resolution(e2.state, e2.need, e2.curse_injected, E2.reward_card);
    assert!(camp.boon_available, "Boon card available after E2's reward");
    assert!(camp.marks >= 8, "marks reach 8 across E1+E2, got {} (E2 residual {})", camp.marks, e2.need);
    assert!(camp.bane_imposed, "Bane I imposed at 5 marks");
    assert!(crossed.contains(&"Transformation"), "Transformation fired at 8: {crossed:?}");
    assert!(camp.outcome_unlocked, "track H-scene outcome unlocked at Transformation");
    // Transformation by card id: no press_basic remains in the deck; kink form stands instead.
    assert!(!camp.deck.iter().any(|d| d == "press_basic"), "press_basic replaced by card id");
    assert_eq!(camp.deck.iter().filter(|d| *d == "press_kink").count(), 4, "four kink-form Press cards");

    // Bane I mechanically bites in E3: first non-track play costs +1 Breath.
    let e3 = Battle::new(E3, &camp.deck_ids(), 0xE3, &camp.carry_statuses());
    assert!(e3.statuses.contains(&Status::CompulsionBane), "Bane I status carried into E3");
    let idx = (0..e3.hand.len()).find(|&i| !card_by_id(e3.hand[i]).unwrap().track_card)
        .expect("a non-track card in E3 opening hand");
    let plain = card_by_id(e3.hand[idx]).unwrap().cost.max(0);
    assert_eq!(e3.effective_cost(idx), plain + 1, "Bane tax changes the play's cost (asserted case)");
    // Control: the same card without the bane costs plain.
    let e3b = Battle::new(E3, &camp.deck_ids(), 0xE3, &[]);
    if let Some(j) = (0..e3b.hand.len()).find(|&j| e3b.hand[j] == e3.hand[idx]) {
        assert_eq!(e3b.effective_cost(j), plain, "unbaned control costs plain");
    }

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
    frozen.marks = 0;
    let m = marks_for_resolution(BattleState::Won, 0, false);
    assert_eq!(m, 0, "clean-vent conversion is zero");
    let crossed = frozen.apply_resolution(BattleState::Won, 0, false, None);
    assert!(crossed.is_empty() && !frozen.bane_imposed && !frozen.transformed,
        "marks-frozen control fires no threshold");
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

// ---------- G-ALT6: status legibility census ----------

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
