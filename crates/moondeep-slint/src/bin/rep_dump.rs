//! rep_dump — performed-frame feed for the Repertoire slice's
//! G-ALT9 verdict pack: runs the authored-line chain (E1 by the
//! scripted policy, then the hub Transformation beat, then the
//! E3 win's scene entry) and prints, as JSON lines, one
//! {"type":"script",...} line per staged script (cue table,
//! citation, total frames) followed by one {"type":"frame",...}
//! line per performed frame (phase, cue events, Need/Resolve
//! after the action). Deterministic: the chain runs twice and
//! both stream hashes are printed for the twin-run check.
//! Loads only the admitted library; no I/O beyond stdout.

use moondeep_slint::contest::Girl;
use moondeep_slint::repertoire::*;
use moondeep_slint::stage::{self, Phase, PresentationScript, StageCtx};

fn play_out(b: &mut Battle, ward_first: bool) {
    loop {
        let mut best: Option<usize> = None;
        let mut best_rank = 99;
        for i in 0..b.hand.len() {
            let d = card_by_id(b.hand[i]).unwrap();
            if b.effective_cost(i) > b.breath { continue; }
            if d.spend_charges > b.charges { continue; }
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
        if b.play(i, false).is_err() { break; }
        if b.state != BattleState::Ongoing { break; }
    }
}

fn run_e1(camp: &AltCampaign) -> Battle {
    let mut b = Battle::new(E1, &camp.deck_ids(), 0xE1, &camp.carry_statuses());
    let mut guard = 0;
    while b.state == BattleState::Ongoing && guard < 60 {
        guard += 1;
        if b.need < 40 { let _ = b.end_turn(); }
        else {
            play_out(&mut b, true);
            if b.state == BattleState::Ongoing { let _ = b.end_turn(); }
        }
    }
    b
}

fn phase_at(script: &PresentationScript, frame: u32) -> (String, u32) {
    // (phase name, glyph count active in this frame's cue)
    let mut acc = 0u32;
    for c in &script.cues {
        if frame < acc + c.frames {
            let glyphs = c.effect.as_ref().map(|e| e.count).unwrap_or(0);
            return (c.phase.name().to_string(), glyphs);
        }
        acc += c.frames;
    }
    ("settle".to_string(), 0)
}

fn emit_script(seq_base: u32, kind: &str, script: &PresentationScript, action: &AltAction) -> u32 {
    println!("{}", serde_json::json!({
        "type": "script", "seq": seq_base, "kind": kind,
        "total_frames": script.total_frames(),
        "citation": script.citation,
        "table": script.table(),
        "cues": action.cue_events,
        "need_after": action.need_after, "resolve_after": action.resolve_after,
    }));
    for f in 0..script.total_frames() {
        let (phase, glyphs) = phase_at(script, f);
        println!("{}", serde_json::json!({
            "type": "frame", "seq": seq_base, "frame": f, "phase": phase,
            "glyphs": glyphs, "citation": script.citation,
            "cues": action.cue_events,
            "need_after": action.need_after, "resolve_after": action.resolve_after,
        }));
    }
    seq_base + 1
}

fn beat_script(seq: u32, kind: &str, citation: &str, phases: &[(Phase, u32)]) -> PresentationScript {
    use stage::{ActionKind, StageCue, Subject};
    let cues = phases.iter().map(|(phase, frames)| StageCue {
        phase: *phase, frames: *frames, subject: Subject::Actor, clip: None,
        channels: vec![], effect: None, citation: *phase == Phase::Settle,
        hold: false, trance: 0.0, mark: None,
    }).collect();
    PresentationScript { seq, kind: if kind == "Pressure" { ActionKind::Pressure } else { ActionKind::Act },
        cues, primer_order: vec![], reduced: false, citation: citation.to_string() }
}

fn main() {
    let ctx = StageCtx::from_library(&[Girl::Solenne], false);
    let mut stream_hashes = vec![];
    for run in 0..2 {
        let mut camp = AltCampaign::fresh();
        let e1 = run_e1(&camp);
        let crossed = camp.apply_resolution(e1.state, e1.need, E1.reward_card);
        // Second costly win at the hub line (E2's Resolution,
        // compressed for the pack): the ladder completes —
        // Bane I latches, Transformation fires.
        let crossed2 = camp.apply_resolution(BattleState::Won, 75, E2.reward_card);
        let mut all_crossed = crossed.clone();
        all_crossed.extend(crossed2.iter().copied());
        if run == 0 {
            let mut seq = 1u32;
            for a in &e1.actions {
                let (script, _overlays) = stage_action(a, &e1.statuses, &ctx);
                seq = emit_script(seq, if a.umbra_move.is_some() { "Pressure" } else { "Act" }, &script, a);
            }
            // The Transformation hub beat (§6.1 last row): the
            // basic's glyph is replaced by the kink form's, in
            // her track register — performed, not listed.
            let t_citation = format!(
                "Transformation (hub, before E3): Vow Strike -> Fallen Vow Strike — first copy in deck order, price unchanged; thresholds crossed on the line: {}",
                all_crossed.join(", "));
            let t_action = AltAction { seq: 900, turn: 0, card: Some("press_kink"), umbra_move: None,
                resolve_delta: 0, need_delta: 0, defended: false, citation: t_citation.clone(),
                cue_events: resolution_cues(BattleState::Won, 4, &all_crossed),
                charge_taxed: false, need_after: e1.need, resolve_after: 0 };
            let t_script = beat_script(seq, "Transformation", &t_citation,
                &[(Phase::Anticipation, 24), (Phase::Reaction, 43), (Phase::Settle, 12)]);
            seq = emit_script(seq, "Transformation", &t_script, &t_action);
            // Scene entry (§7): the E3 win's route, by Resolution class.
            let (base, scene, loss) = outcome_route(ResolutionClass::WonCostly).unwrap();
            let s_citation = format!(
                "Scene entry — Won-costly route: {base} + {scene}{} (track outcome unlocked at the Transformation)",
                if loss { " · LOSS REGISTER" } else { "" });
            let s_action = AltAction { seq: 901, turn: 0, card: None, umbra_move: None,
                resolve_delta: 0, need_delta: 0, defended: false, citation: s_citation.clone(),
                cue_events: vec!["threshold_shift"], charge_taxed: false,
                need_after: e1.need, resolve_after: 0 };
            let s_script = beat_script(seq, "SceneEntry", &s_citation,
                &[(Phase::Anticipation, 24), (Phase::Reaction, 43), (Phase::Recovery, 30), (Phase::Settle, 12)]);
            emit_script(seq, "SceneEntry", &s_script, &s_action);
        }
        stream_hashes.push(e1.stream_hash());
    }
    println!("{}", serde_json::json!({
        "type": "stream_hash", "run_hashes": stream_hashes,
        "deterministic": stream_hashes[0] == stream_hashes[1],
    }));
}
