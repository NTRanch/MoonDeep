//! INT-III interaction tranche 1 — scene gates G-I1..G-I4 and
//! G-I6 with their planted controls (moondeep-interaction-
//! standard/1 SS8). G-I5 runs over the rendered frames in the
//! compositor step; G-I7 is the Owner's eye on the pack this
//! harness feeds.
//!
//! Usage: int_t1_gates <solenne_arc.json> <out_dir>
//! Writes <out_dir>/gates_report.json and <out_dir>/frames.json
//! (288 performed frames of both scene clips, FrameState JSON).

use moondeep_slint::playback::{
    load_clip, sha256, ClipLibrary, LayerKind, ProdClip,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const TEMPLATE: &str = include_str!("../assets/interactions/INT-III.json");
const SCENE_WRENNA_BYTES: &[u8] =
    include_bytes!("../assets/clips/moondeep_wrenna_int_iii_scene.json");

fn face_map(fs_face: &Value) -> BTreeMap<String, f64> {
    fs_face
        .as_object()
        .expect("face object")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_f64().expect("weight")))
        .collect()
}

/// Closure census over a clip's frozen channels: every
/// channel's value at the range end must equal its value at
/// the range start (exact closure), and the near-seam sample
/// must be continuous with the start.
fn closure_census(clip: &ProdClip) -> (usize, f64) {
    let mut mismatches = 0usize;
    let mut max_seam_dev = 0.0f64;
    for ch in &clip.channels {
        let a = ch.sample(clip.start_frame as f32);
        let b = ch.sample(clip.end_frame as f32);
        if a.iter().zip(b.iter()).any(|(x, y)| (x - y).abs() > 1e-6) {
            mismatches += 1;
        }
        let near = ch.sample(clip.end_frame as f32 - 0.01);
        for (x, y) in near.iter().zip(a.iter()) {
            max_seam_dev = max_seam_dev.max((x - y).abs() as f64);
        }
    }
    (mismatches, max_seam_dev)
}

/// Arc conformance: sample face weights at each beat frame,
/// compare to targets. Returns (max_dev, failures, distinct
/// target sets reached).
fn arc_check(
    lib: &ClipLibrary,
    girl: &str,
    clip: &ProdClip,
    beats: &[(u32, BTreeMap<String, f64>)],
) -> (f64, Vec<String>, usize) {
    let performer = lib.performer(girl).expect("performer");
    let mut max_dev = 0.0f64;
    let mut failures = Vec::new();
    let mut reached: Vec<&BTreeMap<String, f64>> = Vec::new();
    for (frame, targets) in beats {
        let fs = performer.perform(clip, *frame as f32 / 24.0);
        let face_json = serde_json::from_str::<Value>(&fs.to_json()).expect("frame json");
        let sampled = face_map(&face_json["face"]);
        let mut beat_ok = true;
        for (field, target) in targets {
            let got = sampled.get(field).copied().unwrap_or(f64::NAN);
            let dev = (got - target).abs();
            if dev > max_dev {
                max_dev = dev;
            }
            if dev > 0.05 {
                beat_ok = false;
                failures.push(format!(
                    "{girl} beat@{frame} {field}: sampled {got:.4} vs target {target:.4}"
                ));
            }
        }
        if beat_ok && !reached.contains(&targets) {
            reached.push(targets);
        }
    }
    (max_dev, failures, reached.len())
}

fn targets_of(entry: &Value) -> BTreeMap<String, f64> {
    entry["targets"]
        .as_object()
        .expect("targets")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_f64().expect("target")))
        .collect()
}

/// G-I6: mechanical validation of an interaction-template/1
/// record (SS7.1 field-strictness, closed vocabularies, SS7.2
/// consent block, freeze-hash integrity).
fn validate_template(doc: &Value) -> Result<(), String> {
    let obj = doc.as_object().ok_or("record is not an object")?;
    let want: [&str; 13] = [
        "format", "id", "kama_ref", "geometry", "loop", "beats", "expression_arc",
        "carriers", "spectacle_attestation", "consent", "deviations", "provenance",
        "freeze_hash",
    ];
    for k in obj.keys() {
        if !want.contains(&k.as_str()) {
            return Err(format!("unknown field {k} refuses"));
        }
    }
    for k in want {
        if !obj.contains_key(k) {
            return Err(format!("missing field {k} refuses"));
        }
    }
    if obj["format"] != json!("interaction-template/1") {
        return Err("format is not interaction-template/1".into());
    }
    let axis = obj["geometry"]["axis"].as_str().unwrap_or("");
    if !["sagittal", "vertical", "rotary", "static"].contains(&axis) {
        return Err(format!("geometry.axis {axis:?} outside closed vocabulary"));
    }
    let amp = obj["geometry"]["amplitude_class"].as_str().unwrap_or("");
    if !["small", "medium", "large"].contains(&amp) {
        return Err(format!("amplitude_class {amp:?} outside closed vocabulary"));
    }
    let carriers = obj["carriers"].as_array().ok_or("carriers not an array")?;
    let vocab = ["expression", "micro_motion", "breath", "gaze", "pacing", "sound"];
    if carriers.len() < 3 {
        return Err("fewer than 3 carriers".into());
    }
    if !carriers.iter().any(|c| c == &json!("expression")) {
        return Err("expression carrier is mandatory".into());
    }
    for c in carriers {
        if !vocab.contains(&c.as_str().unwrap_or("")) {
            return Err(format!("carrier {c} outside closed vocabulary"));
        }
    }
    if obj["loop"]["closure"] != json!("exact") {
        return Err("loop closure is not exact".into());
    }
    let arc = obj["expression_arc"].as_array().ok_or("arc not an array")?;
    if arc.len() < 2 {
        return Err("expression arc has fewer than 2 entries (R2)".into());
    }
    for e in arc {
        let tf = e["transition_frames"].as_u64().unwrap_or(0);
        if tf < 8 {
            return Err(format!("transition_frames {tf} below the OE-1b floor of 8"));
        }
    }
    let excluded = obj["spectacle_attestation"]["excluded"]
        .as_array()
        .ok_or("excluded not an array")?;
    for s in ["S1", "S2", "S3", "S4", "S5", "S6", "S7"] {
        if !excluded.iter().any(|x| x == &json!(s)) {
            return Err(format!("spectacle attestation missing {s}"));
        }
    }
    // Consent block (SS7.2, mechanical).
    let consent = obj["consent"].as_object().ok_or("consent not an object")?;
    match consent["state_mechanic"].as_str().unwrap_or("") {
        "none" => {}
        "wakener" => {
            let release = consent
                .get("release_condition")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if release.is_empty() {
                return Err("wakener with empty release_condition refuses".into());
            }
            let disp = consent
                .get("state_disposition")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !["present-and-used", "present-but-defeated", "absent-permanent"].contains(&disp) {
                return Err(format!("state_disposition {disp:?} outside vocabulary"));
            }
            if disp == "absent-permanent" {
                let just = consent
                    .get("absence_justification")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if just.is_empty() {
                    return Err("absent-permanent without justification refuses".into());
                }
            }
        }
        other => return Err(format!("state_mechanic {other:?} outside vocabulary")),
    }
    // Freeze-hash integrity: sha256 of the canonical form
    // (sorted keys, no insignificant whitespace) minus the
    // freeze_hash field itself.
    let mut bare = obj.clone();
    let claimed = bare
        .remove("freeze_hash")
        .and_then(|v| v.as_str().map(str::to_string))
        .ok_or("freeze_hash missing")?;
    let canon = serde_json::to_string(&Value::Object(bare)).map_err(|e| e.to_string())?;
    let actual = sha256::digest_hex(canon.as_bytes());
    if actual != claimed {
        return Err(format!("freeze hash mismatch: claimed {claimed}, computed {actual}"));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let solenne_arc_path = &args[1];
    let out_dir = &args[2];
    std::fs::create_dir_all(out_dir).expect("out dir");

    let lib = ClipLibrary::load().expect("library loads");
    let mut report = Map::new();
    let mut gates = Map::new();

    // ---------- G-I1 determinism ----------
    let stream = |lib: &ClipLibrary| -> Vec<u64> {
        let mut out = Vec::new();
        for f in 0..288 {
            let t = f as f32 / 24.0;
            let a = lib.perform("wrenna", "int_iii_scene", t).expect("wrenna scene");
            let b = lib.perform("solenne", "int_iii_scene", t).expect("solenne scene");
            out.push(a.hash());
            out.push(b.hash());
        }
        out
    };
    let lib2 = ClipLibrary::load().expect("library loads twice");
    let s1 = stream(&lib);
    let s2 = stream(&lib2);
    let gi1_equal = s1 == s2;
    // Control: one mutated byte in the frozen scene bytes must
    // refuse admission (digest/admission sensitivity).
    let mut mutated = SCENE_WRENNA_BYTES.to_vec();
    let mid = mutated.len() / 2;
    mutated[mid] ^= 0x01;
    let gi1_control = load_clip(&mutated).is_err();
    gates.insert(
        "G-I1".into(),
        json!({"pass": gi1_equal && gi1_control,
               "twin_streams_identical": gi1_equal,
               "frames_hashed_per_stream": s1.len(),
               "control_mutated_byte_refused": gi1_control}),
    );

    // ---------- G-I2 loop closure ----------
    let mut gi2 = Map::new();
    let mut gi2_pass = true;
    for (girl, clip) in [
        ("wrenna", "int_iii_ride"),
        ("solenne", "int_iii_base"),
        ("wrenna", "int_iii_scene"),
        ("solenne", "int_iii_scene"),
    ] {
        let c = lib.clip(girl, clip).expect("clip");
        let (mism, seam) = closure_census(c);
        if mism != 0 {
            gi2_pass = false;
        }
        gi2.insert(
            format!("{girl}/{clip}"),
            json!({"channel_mismatches": mism, "max_seam_deviation": seam,
                   "frames": c.end_frame - c.start_frame}),
        );
    }
    // Control: a value-rotated (1-key-offset) loop must fail
    // the same census.
    let mut offset = lib.clip("wrenna", "int_iii_ride").expect("ride").clone();
    for ch in offset.channels.iter_mut() {
        if ch.keys.len() > 2 {
            let vals: Vec<_> = ch.keys.iter().map(|k| k.values.clone()).collect();
            let n = vals.len();
            for (i, k) in ch.keys.iter_mut().enumerate() {
                k.values = vals[(i + 1) % n].clone();
            }
        }
    }
    let (off_mism, _) = closure_census(&offset);
    let gi2_control = off_mism > 0;
    gi2.insert(
        "control_offset_loop_channel_mismatches".into(),
        json!(off_mism),
    );
    gates.insert(
        "G-I2".into(),
        json!({"pass": gi2_pass && gi2_control, "clips": gi2,
               "control_offset_loop_fails": gi2_control}),
    );

    // ---------- G-I3 expression-arc conformance ----------
    let template: Value = serde_json::from_str(TEMPLATE).expect("template parses");
    let wrenna_beats: Vec<(u32, BTreeMap<String, f64>)> = template["expression_arc"]
        .as_array()
        .expect("arc")
        .iter()
        .map(|e| {
            let name = e["beat"].as_str().expect("beat name");
            let at = template["beats"]
                .as_array()
                .expect("beats")
                .iter()
                .find(|b| b["name"] == json!(name))
                .map(|b| b["at_frame"].as_u64().expect("at_frame") as u32)
                .expect("beat frame");
            (at, targets_of(e))
        })
        .collect();
    let wrenna_scene = lib.clip("wrenna", "int_iii_scene").expect("wrenna scene");
    let (w_max, w_fail, w_distinct) = arc_check(&lib, "wrenna", wrenna_scene, &wrenna_beats);

    let solenne_arc: Value =
        serde_json::from_str(&std::fs::read_to_string(solenne_arc_path).expect("solenne arc"))
            .expect("solenne arc parses");
    let solenne_beats: Vec<(u32, BTreeMap<String, f64>)> = solenne_arc["beats"]
        .as_array()
        .expect("beats")
        .iter()
        .map(|b| {
            (
                b["at_frame"].as_u64().expect("at_frame") as u32,
                targets_of(b),
            )
        })
        .collect();
    let solenne_scene = lib.clip("solenne", "int_iii_scene").expect("solenne scene");
    let (s_max, s_fail, s_distinct) = arc_check(&lib, "solenne", solenne_scene, &solenne_beats);

    // Control: a flattened (single-target) arc must fail.
    let mut flat = wrenna_scene.clone();
    for ch in flat.channels.iter_mut() {
        if ["eyelid_aperture", "brow_raise", "brow_angle", "mouth_open", "mouth_shape"]
            .contains(&ch.name.as_str())
        {
            let v0 = ch.keys[0].values.clone();
            let end = ch.keys.last().expect("last").frame;
            ch.keys = vec![
                moondeep_slint::playback::ProdKey { frame: 0, step: false, values: v0.clone() },
                moondeep_slint::playback::ProdKey { frame: end, step: true, values: v0 },
            ];
        }
    }
    let (_, flat_fail, _) = arc_check(&lib, "wrenna", &flat, &wrenna_beats);
    let gi3_control = !flat_fail.is_empty();
    let gi3_pass = w_fail.is_empty() && s_fail.is_empty() && w_distinct >= 2 && s_distinct >= 2;
    gates.insert(
        "G-I3".into(),
        json!({"pass": gi3_pass && gi3_control,
               "wrenna_max_deviation": w_max, "wrenna_failures": w_fail,
               "wrenna_distinct_targets_reached": w_distinct,
               "solenne_max_deviation": s_max, "solenne_failures": s_fail,
               "solenne_distinct_targets_reached": s_distinct,
               "control_flattened_arc_fails": gi3_control,
               "control_flattened_failures": flat_fail.len()}),
    );

    // ---------- G-I4 spectacle census ----------
    let spectacle_vocab = [
        "particle", "flash", "bloom", "aura", "glyph", "strobe", "sparkle", "ember",
        "petal", "speed_line", "impact_star",
    ];
    let census = |names: &[String]| -> Vec<String> {
        names
            .iter()
            .filter(|n| {
                let low = n.to_lowercase();
                spectacle_vocab.iter().any(|v| low.contains(v))
            })
            .cloned()
            .collect()
    };
    let mut scene_names: Vec<String> = Vec::new();
    for (girl, clip) in [
        ("wrenna", "int_iii_ride"),
        ("solenne", "int_iii_base"),
        ("wrenna", "int_iii_scene"),
        ("solenne", "int_iii_scene"),
    ] {
        let c = lib.clip(girl, clip).expect("clip");
        scene_names.push(c.name.clone());
        for ch in &c.channels {
            scene_names.push(format!("{}:{}", ch.name, ch.property));
        }
    }
    let found = census(&scene_names);
    let mut effect_layer_used = false;
    for f in 0..288 {
        let t = f as f32 / 24.0;
        for girl in ["wrenna", "solenne"] {
            let fs = lib.perform(girl, "int_iii_scene", t).expect("perform");
            if fs.layer(LayerKind::Effect).is_some() {
                effect_layer_used = true;
            }
        }
    }
    let mut planted = scene_names.clone();
    planted.push("moondeep/wrenna/particle_burst".to_string());
    let planted_found = census(&planted);
    let gi4_pass = found.is_empty() && !effect_layer_used && !planted_found.is_empty();
    gates.insert(
        "G-I4".into(),
        json!({"pass": gi4_pass,
               "spectacle_elements_found": found,
               "effect_layer_used_by_scene_clips": effect_layer_used,
               "manifest_entries_censused": scene_names.len(),
               "control_planted_particle_clip_flagged": !planted_found.is_empty()}),
    );

    // ---------- G-I6 consent-block + template validation ----------
    let real = validate_template(&template);
    let mut wakener_bad = template.clone();
    wakener_bad["consent"] = json!({"state_mechanic": "wakener", "release_condition": "",
        "state_disposition": "present-and-used"});
    let wakener_refused = validate_template(&wakener_bad).is_err();
    let mut extra_field = template.clone();
    extra_field
        .as_object_mut()
        .expect("obj")
        .insert("surprise".into(), json!(1));
    let extra_refused = validate_template(&extra_field).is_err();
    let mut tampered = template.clone();
    tampered["freeze_hash"] = json!("0".repeat(64));
    let tamper_refused = validate_template(&tampered).is_err();
    let gi6_pass = real.is_ok() && wakener_refused && extra_refused && tamper_refused;
    gates.insert(
        "G-I6".into(),
        json!({"pass": gi6_pass,
               "template_validates": real.is_ok(),
               "template_error": real.err(),
               "control_wakener_empty_release_refused": wakener_refused,
               "control_unknown_field_refused": extra_refused,
               "control_tampered_freeze_refused": tamper_refused}),
    );

    report.insert("gates".into(), Value::Object(gates));
    report.insert(
        "canon_pin".into(),
        json!(moondeep_slint::playback::CANON_PIN),
    );
    report.insert(
        "template_freeze_hash".into(),
        template["freeze_hash"].clone(),
    );
    std::fs::write(
        format!("{out_dir}/gates_report.json"),
        serde_json::to_string_pretty(&Value::Object(report.clone())).expect("report json"),
    )
    .expect("write report");

    // ---------- frame stream for the compositor / G-I5 ----------
    let mut frames = Vec::new();
    for f in 0..288 {
        let t = f as f32 / 24.0;
        let w = lib.perform("wrenna", "int_iii_scene", t).expect("w");
        let s = lib.perform("solenne", "int_iii_scene", t).expect("s");
        frames.push(json!({
            "frame": f,
            "wrenna": serde_json::from_str::<Value>(&w.to_json()).expect("w json"),
            "solenne": serde_json::from_str::<Value>(&s.to_json()).expect("s json"),
            "wrenna_hash": w.hash(),
            "solenne_hash": s.hash(),
        }));
    }
    std::fs::write(
        format!("{out_dir}/frames.json"),
        serde_json::to_string(&json!(frames)).expect("frames json"),
    )
    .expect("write frames");

    let all_pass = report["gates"]
        .as_object()
        .expect("gates")
        .values()
        .all(|g| g["pass"].as_bool().unwrap_or(false));
    println!("INT-III gates (G-I1..I4, G-I6): {}", if all_pass { "PASS" } else { "FAIL" });
}
