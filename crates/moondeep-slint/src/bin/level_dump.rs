//! G-L1 level staging dump: loads the shipped level-record
//! (moonwell chamber) through the G-L1 consumer and prints the
//! gate stream, the staging plan, and its digest — the twin-run
//! evidence surface (two runs must be byte-identical).

use moondeep_slint::level;

fn main() {
    let homes = level::shipped_homes();
    let record = level::shipped_record_bytes();

    let outcomes = level::validate(&record, &homes, false);
    for o in &outcomes {
        match o {
            level::GateOutcome::Pass(g) => println!("PASS {g}"),
            level::GateOutcome::Refuse(r) => println!("REFUSE {r}"),
        }
    }

    match level::load(&record, &homes) {
        Ok(plan) => {
            println!("record: {} freeze {}", plan.record_id, plan.record_freeze);
            println!("env: {}", plan.env_id);
            for b in &plan.bands {
                println!(
                    "band draw={} {} file={} scroll={} foreground={} sha256={}",
                    b.draw, b.name, b.file, b.scroll, b.foreground, b.sha256
                );
            }
            println!("figure-slot-after-draw: {}", plan.figure_slot_after_draw);
            for f in &plan.figures {
                println!(
                    "figure {} id={} artefact={} band={} x={} y={} facing={} scale={}",
                    f.placement_id, f.id, f.artefact, f.anchor_band,
                    f.anchor_x, f.anchor_y, f.facing, f.scale
                );
            }
            println!("plan-digest: {}", plan.digest());
        }
        Err(r) => {
            println!("LOAD REFUSED: {r}");
            std::process::exit(1);
        }
    }
}
