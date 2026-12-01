//! stage_dump — evidence driver for the battle presentation
//! layer (tranche 1): runs the staged-turn harness and
//! prints, as JSON lines, the script tables and every
//! performed frame of every script — the feed the verdict
//! pack's compositor and the OE-1b census consume.
//!
//! Usage: stage_dump [--reduced]
//! Output: one `{"type":"script",...}` line per script
//! (cue table, citation, degradation-ladder step), then one
//! `{"type":"frame",...}` line per performed frame on one
//! shared clock. Loads only the admitted library; performs
//! no I/O beyond stdout.

use moondeep_slint::contest::Girl;
use moondeep_slint::stage::harness::{run_staged, STAGED_TURN_SEED};
use moondeep_slint::stage::{
    eval_frame, ActionKind, Glyph, StageCtx, Subject,
};

fn glyph_name(g: Glyph) -> String {
    match g {
        Glyph::Prime(p) => format!("prime:{}", p.name()),
        Glyph::Impact => "impact".to_string(),
        Glyph::Telegraph => "telegraph".to_string(),
        Glyph::Fixation => "fixation".to_string(),
        Glyph::Clear => "clear".to_string(),
    }
}

fn subject_name(s: Subject) -> String {
    match s {
        Subject::Actor => "actor".to_string(),
        Subject::Target => "target".to_string(),
        Subject::PrimeGirl(f) => format!("prime:{}", f.girl().name().to_lowercase()),
        Subject::Umbra => "umbra".to_string(),
        Subject::Stage => "stage".to_string(),
    }
}

fn main() {
    let reduced = std::env::args().any(|a| a == "--reduced");
    let fielded = [Girl::Solenne, Girl::Wrenna];
    let ctx = StageCtx::from_library(&fielded, reduced);
    let (run, scripts) = run_staged(&ctx, STAGED_TURN_SEED);

    for (action, script) in run.actions.iter().zip(&scripts) {
        // Degradation ladder step for this script (§7.2):
        // an admitted technique clip performs → 1; a fielded
        // girl's default staging → 2; a static-plate girl →
        // 3; Umbra → 4.
        let step = match action.kind {
            ActionKind::Pressure => 4,
            _ => {
                let actor = action.actor.unwrap_or(Girl::Solenne);
                if script.cues.iter().any(|c| c.clip.is_some()) {
                    1
                } else if ctx.plated.contains(&actor) {
                    2
                } else {
                    3
                }
            }
        };
        println!(
            "{}",
            serde_json::json!({
                "type": "script",
                "seq": script.seq,
                "kind": format!("{:?}", script.kind),
                "ladder_step": step,
                "reduced": script.reduced,
                "total_frames": script.total_frames(),
                "citation": script.citation,
                "table": script.table(),
            })
        );
    }

    let mut clock0 = 0u32;
    for (action, script) in run.actions.iter().zip(&scripts) {
        for f in 0..script.total_frames() {
            let frame = eval_frame(&ctx, action, script, &action.primes_after, f, clock0);
            let mut girls = serde_json::Map::new();
            for (girl, state) in &frame.figures {
                girls.insert(
                    girl.name().to_lowercase(),
                    serde_json::from_str::<serde_json::Value>(&state.to_json())
                        .unwrap_or(serde_json::Value::Null),
                );
            }
            println!(
                "{}",
                serde_json::json!({
                    "type": "frame",
                    "seq": script.seq,
                    "frame": f,
                    "phase": frame.phase.map(|p| p.name()),
                    "girls": girls,
                    "umbra_rot": frame.umbra_rot,
                    "glyphs": frame.glyphs.iter().map(|(s, g, n)| {
                        serde_json::json!([subject_name(*s), glyph_name(*g), n])
                    }).collect::<Vec<_>>(),
                    "marks": frame.marks.iter().map(|g| g.name().to_lowercase()).collect::<Vec<_>>(),
                    "standing": frame.standing_primes.iter().map(|(p, g)| {
                        serde_json::json!([p.name(), g.name().to_lowercase()])
                    }).collect::<Vec<_>>(),
                    "citation": frame.citation,
                })
            );
        }
        clock0 += script.total_frames();
    }
}
