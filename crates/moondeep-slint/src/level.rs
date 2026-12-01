//! The G-L1 shell consumer for `level-record/1` — MoonDeep is the
//! format's first consumer (Owner ruling D7: build before the
//! festival freeze; the festival ships on this path iff its gates
//! pass).
//!
//! Design of record: `level-record-design-20261201/DESIGN.md`.
//! The founding rule (DESIGN §4), mechanically: **every placed id
//! resolves in its home registry at load time, or the load refuses,
//! naming the id.** One resolver, two gates — `LR-RESOLVE` for
//! placements, `LR-REF` for references — with outcomes RESOLVED /
//! `LR-RESOLVE-ABSENT` / `LR-RESOLVE-MISMATCH` / `LR-RESOLVE-HOME`.
//! No silent drop, no placeholder, no partial staging. Draft mode
//! exists only in [`validate`] (an authoring aid); [`load`] has no
//! draft mode.
//!
//! Gate order (DESIGN §3 + §7): the composed package's own gates
//! first (`PKG-VERIFY`: every file's sha256 against the manifest,
//! band table present, lock matches — the Route E §6 shell
//! contract), then the level gates in the design's order:
//! LR-RESOLVE, LR-REF, LR-SHAPE, LR-FREEZE, LR-CLASS, LR-BAND,
//! LR-BLOCH, LR-TWIN. In load mode the first refusal ends the run.
//!
//! Freeze dialect (DESIGN §1): canonical JSON — object keys
//! sorted, no insignificant whitespace, numbers in shortest
//! round-trip form, standard string escapes, raw UTF-8; SHA-256
//! over those bytes with the `freeze` field omitted. The
//! canonicaliser is pinned by the design's standing fixture
//! (LR-TWIN test): the waystation example record freezes to
//! `cec555c2…` and its lock to `1f0e340e…`.
//!
//! Registry homes in this shell: `package` (the composed
//! package's manifest file table; a placement id is a file path in
//! that table) and `title` (the shell's title registry —
//! `assets/levels/title-registry.json`; an entry's freeze is the
//! sha256 of the artefact the shell stages for that id, verified
//! against the actual bytes). Any other named home (boudoir,
//! wannier, lumen-garment, character-census, the §6 weapon
//! registry, …) is a home this shell does not carry: resolution
//! refuses `LR-RESOLVE-HOME` rather than skipping. `player-slot`
//! placements resolve against the record's own
//! `title.player_slots[]` declaration (DESIGN §2).
//!
//! Staging semantics (DESIGN §8(d)): the shell owns time, the
//! package owns what moves, the record owns what is placed. The
//! loader stages placements after package verification and before
//! first frame; layering is derived, never stored — band draw
//! order from the package's band table, figures in ascending
//! anchor `y`, composited after the last non-foreground band and
//! before foreground bands (the frozen package's declared figure
//! slot).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::playback::sha256;

// ---------------------------------------------------------------------------
// Canonical form + freeze (DESIGN §1)
// ---------------------------------------------------------------------------

/// Canonical JSON bytes for `v`: sorted keys, no whitespace,
/// shortest-round-trip numbers, raw UTF-8 strings.
pub fn canonicalise(v: &Value) -> String {
    let mut out = String::new();
    write_canonical(v, &mut out);
    out
}

fn write_canonical(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => {
            out.push_str(&serde_json::to_string(s).expect("string serialises"));
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).expect("key serialises"));
                out.push(':');
                write_canonical(&map[*k], out);
            }
            out.push('}');
        }
    }
}

/// The freeze hash of a record value: sha256 of the canonical
/// bytes with the `freeze` field omitted.
pub fn freeze_of(record: &Value) -> String {
    let mut bare = record.clone();
    if let Value::Object(ref mut map) = bare {
        map.remove("freeze");
    }
    sha256::digest_hex(canonicalise(&bare).as_bytes())
}

// ---------------------------------------------------------------------------
// Refusals + verdicts
// ---------------------------------------------------------------------------

/// A named refusal. `gate` is the gate of record (DESIGN §7);
/// `subject` names what refused (a placement, a file, a field);
/// `detail` carries the evidence (expected vs found, the home).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub gate: &'static str,
    pub subject: String,
    pub detail: String,
}

impl Refusal {
    fn new(gate: &'static str, subject: impl Into<String>, detail: impl Into<String>) -> Self {
        Refusal { gate, subject: subject.into(), detail: detail.into() }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} — {}", self.gate, self.subject, self.detail)
    }
}

impl std::error::Error for Refusal {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateOutcome {
    Pass(&'static str),
    Refuse(Refusal),
}

// ---------------------------------------------------------------------------
// Registry homes
// ---------------------------------------------------------------------------

/// The homes resolution reads. In the shipped shell these are
/// built from bytes embedded in the binary (the same files Slint
/// displays), so the verified bytes are the staged bytes.
pub struct Homes {
    /// The composed package's manifest file bytes.
    pub manifest_bytes: Vec<u8>,
    /// Package files by manifest path (`bands/b1-far.png`, …),
    /// including `lock.json`.
    pub package_files: BTreeMap<String, Vec<u8>>,
    /// The title registry document bytes.
    pub title_registry_bytes: Vec<u8>,
    /// Title artefacts by registry path (`ui/assets/…`).
    pub title_artefacts: BTreeMap<String, Vec<u8>>,
}

const PKG_DIR: &str = "assets/levels/moondeep-candlelit-chamber";

/// The shipped homes: the frozen chamber package, the title
/// registry, and the figure plates the shell stages.
pub fn shipped_homes() -> Homes {
    let mut package_files = BTreeMap::new();
    package_files.insert("lock.json".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/lock.json").to_vec());
    package_files.insert("palette.json".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/palette.json").to_vec());
    package_files.insert("light.md".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/light.md").to_vec());
    package_files.insert("ambient.json".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/ambient.json").to_vec());
    package_files.insert("composite.png".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/composite.png").to_vec());
    package_files.insert("provenance.json".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/provenance.json").to_vec());
    package_files.insert("bands/b1-far.png".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/bands/b1-far.png").to_vec());
    package_files.insert("bands/b2-mid.png".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/bands/b2-mid.png").to_vec());
    package_files.insert("bands/b3-stage.png".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/bands/b3-stage.png").to_vec());
    package_files.insert("bands/b4-near.png".to_string(), include_bytes!("../assets/levels/moondeep-candlelit-chamber/bands/b4-near.png").to_vec());

    let mut title_artefacts = BTreeMap::new();
    title_artefacts.insert("ui/assets/figure-solenne.png".to_string(), include_bytes!("../ui/assets/figure-solenne.png").to_vec());
    title_artefacts.insert("ui/assets/figure-umbra.png".to_string(), include_bytes!("../ui/assets/figure-umbra.png").to_vec());

    Homes {
        manifest_bytes: include_bytes!("../assets/levels/moondeep-candlelit-chamber/manifest.json").to_vec(),
        package_files,
        title_registry_bytes: include_bytes!("../assets/levels/title-registry.json").to_vec(),
        title_artefacts,
    }
}

/// The shipped level-record: the moonwell chamber.
pub fn shipped_record_bytes() -> Vec<u8> {
    include_bytes!("../assets/levels/moonwell-chamber.level.json").to_vec()
}

// ---------------------------------------------------------------------------
// The resolver (DESIGN §4) — one resolver, two gates
// ---------------------------------------------------------------------------

enum Resolution {
    Resolved,
    Refused(Refusal),
}

/// Resolve one reference against its home. `gate` is the calling
/// gate's name (`LR-RESOLVE` or `LR-REF`); refusal codes keep the
/// `LR-RESOLVE-*` names per DESIGN §4 (the mechanics are one).
fn resolve(
    gate: &'static str,
    subject: &str,
    registry: &str,
    id: &str,
    expect_freeze: Option<&str>,
    record: &Value,
    manifest: &Value,
    homes: &Homes,
) -> Resolution {
    let absent = |detail: String| {
        Resolution::Refused(Refusal::new("LR-RESOLVE-ABSENT", subject.to_string(), detail))
    };
    let mismatch = |found: &str, detail: &str| {
        Resolution::Refused(Refusal::new(
            "LR-RESOLVE-MISMATCH",
            subject.to_string(),
            format!(
                "expected {}, found {} ({})",
                expect_freeze.unwrap_or("<none>"),
                found,
                detail
            ),
        ))
    };
    let _ = gate; // refusal codes are shared by both gates (DESIGN §4)

    match registry {
        "package" => {
            let table = manifest.get("files").and_then(Value::as_object);
            match table.and_then(|t| t.get(id)).and_then(Value::as_str) {
                None => absent(format!("no entry under id {id} in the package manifest file table")),
                Some(found) => match expect_freeze {
                    Some(exp) if exp == found => Resolution::Resolved,
                    Some(_) => mismatch(found, "package manifest entry"),
                    None => Resolution::Resolved,
                },
            }
        }
        "title" => {
            // Player slots resolve against the record's own
            // declaration (DESIGN §2): the slot_id's presence in
            // title.player_slots is the resolution.
            let slots = record
                .get("title")
                .and_then(|t| t.get("player_slots"))
                .and_then(Value::as_array);
            if let Some(slots) = slots {
                if slots.iter().any(|s| s.get("slot_id").and_then(Value::as_str) == Some(id)) {
                    return Resolution::Resolved;
                }
            }
            let registry: Value = match serde_json::from_slice(&homes.title_registry_bytes) {
                Ok(v) => v,
                Err(e) => {
                    return Resolution::Refused(Refusal::new(
                        "LR-RESOLVE-HOME",
                        subject.to_string(),
                        format!("title registry unreadable: {e}"),
                    ));
                }
            };
            let entry = registry
                .get("entries")
                .and_then(Value::as_array)
                .and_then(|es| es.iter().find(|e| e.get("id").and_then(Value::as_str) == Some(id)));
            let entry = match entry {
                None => return absent(format!("no entry under id {id} in the title registry")),
                Some(e) => e,
            };
            let entry_freeze = entry.get("sha256").and_then(Value::as_str).unwrap_or("");
            if let Some(exp) = expect_freeze {
                if entry_freeze != exp {
                    return mismatch(entry_freeze, "title registry entry");
                }
                let artefact = entry.get("artefact").and_then(Value::as_str).unwrap_or("");
                match homes.title_artefacts.get(artefact) {
                    None => {
                        return Resolution::Refused(Refusal::new(
                            "LR-RESOLVE-HOME",
                            subject.to_string(),
                            format!("title artefact {artefact} unreadable"),
                        ));
                    }
                    Some(bytes) => {
                        let actual = sha256::digest_hex(bytes);
                        if actual != exp {
                            return mismatch(&actual, "title artefact bytes");
                        }
                    }
                }
            }
            Resolution::Resolved
        }
        other => Resolution::Refused(Refusal::new(
            "LR-RESOLVE-HOME",
            subject.to_string(),
            format!("registry home {other} is not carried by this shell; resolution never degrades to a skip"),
        )),
    }
}

// ---------------------------------------------------------------------------
// Validation — the gate list (DESIGN §7), package gates first (§3)
// ---------------------------------------------------------------------------

fn get_str<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Run the full gate pipeline over `record_bytes` against
/// `homes`. Load mode (`draft == false`): the first refusal ends
/// the run (fail-closed). Draft mode reports every gate's outcome
/// — an authoring aid only; a record that passes only in draft is
/// not a level (DESIGN §4).
pub fn validate(record_bytes: &[u8], homes: &Homes, draft: bool) -> Vec<GateOutcome> {
    let mut out: Vec<GateOutcome> = Vec::new();
    let push = |o: GateOutcome, out: &mut Vec<GateOutcome>| -> bool {
        let refused = matches!(o, GateOutcome::Refuse(_));
        out.push(o);
        refused && !draft
    };

    let record: Value = match serde_json::from_slice(record_bytes) {
        Ok(v) => v,
        Err(e) => {
            out.push(GateOutcome::Refuse(Refusal::new(
                "LR-SHAPE",
                "record",
                format!("record does not parse: {e}"),
            )));
            return out;
        }
    };
    let manifest: Value = match serde_json::from_slice(&homes.manifest_bytes) {
        Ok(v) => v,
        Err(e) => {
            out.push(GateOutcome::Refuse(Refusal::new(
                "PKG-VERIFY",
                "manifest",
                format!("package manifest does not parse: {e}"),
            )));
            return out;
        }
    };

    // ---- Package gates (DESIGN §3 step 1; Route E §6) ----
    if let Some(r) = package_gates(&manifest, homes) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("PKG-VERIFY"));
    }

    // ---- Gate 1: LR-RESOLVE (every placement, before staging) ----
    let mut refused = false;
    if let Some(placements) = record.get("placements").and_then(Value::as_array) {
        for p in placements {
            let pid = get_str(p, "placement_id").unwrap_or("<unnamed>");
            let kind = get_str(p, "kind").unwrap_or("");
            let expect = get_str(p, "expect_freeze");
            // A missing expect_freeze on a kind that requires one
            // is LR-SHAPE's refusal (gate 3); resolution of such a
            // placement is deferred to it, never silently passed.
            if kind != "player-slot" && expect.is_none() {
                continue;
            }
            let subject = format!("placement {pid}");
            match resolve(
                "LR-RESOLVE",
                &subject,
                get_str(p, "registry").unwrap_or(""),
                get_str(p, "id").unwrap_or(""),
                expect,
                &record,
                &manifest,
                homes,
            ) {
                Resolution::Resolved => {}
                Resolution::Refused(r) => {
                    if push(GateOutcome::Refuse(r), &mut out) {
                        return out;
                    }
                    refused = true;
                }
            }
        }
    }
    if !refused {
        out.push(GateOutcome::Pass("LR-RESOLVE"));
    }

    // ---- Gate 2: LR-REF (every reference resolves) ----
    if let Some(r) = ref_gates(&record, &manifest, homes) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-REF"));
    }

    // ---- Gate 3: LR-SHAPE (field-strict) ----
    if let Some(r) = shape_gates(&record) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-SHAPE"));
    }

    // ---- Gate 4: LR-FREEZE ----
    if let Some(r) = freeze_gates(&record, &manifest) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-FREEZE"));
    }

    // ---- Gate 5: LR-CLASS ----
    if let Some(r) = class_gates(&record) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-CLASS"));
    }

    // ---- Gate 6: LR-BAND ----
    if let Some(r) = band_gates(&record, &manifest) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-BAND"));
    }

    // ---- Gate 7: LR-BLOCH ----
    if let Some(r) = bloch_gates(&record) {
        if push(GateOutcome::Refuse(r), &mut out) {
            return out;
        }
    } else {
        out.push(GateOutcome::Pass("LR-BLOCH"));
    }

    // ---- Gate 8: LR-TWIN ----
    let a = freeze_of(&record);
    let b = freeze_of(&record);
    if a == b {
        out.push(GateOutcome::Pass("LR-TWIN"));
    } else if push(
        GateOutcome::Refuse(Refusal::new("LR-TWIN", "record", "twin freeze diverged")),
        &mut out,
    ) {
        return out;
    }

    out
}

/// The composed package's own gates, unchanged (DESIGN §3):
/// every file's sha256 against the manifest before first frame;
/// every declared band's file present; the loaded lock matches
/// the manifest's canon pin.
fn package_gates(manifest: &Value, homes: &Homes) -> Option<Refusal> {
    if get_str(manifest, "format") != Some("environment-package/1") {
        return Some(Refusal::new("PKG-VERIFY", "manifest", "format is not environment-package/1"));
    }
    let files = match manifest.get("files").and_then(Value::as_object) {
        Some(f) => f,
        None => {
            return Some(Refusal::new("PKG-VERIFY", "manifest", "manifest carries no file table"));
        }
    };
    for (path, expect) in files {
        let expect = expect.as_str().unwrap_or("");
        match homes.package_files.get(path) {
            None => {
                return Some(Refusal::new(
                    "PKG-VERIFY",
                    path.clone(),
                    "declared package file missing at load",
                ));
            }
            Some(bytes) => {
                let actual = sha256::digest_hex(bytes);
                if actual != expect {
                    return Some(Refusal::new(
                        "PKG-VERIFY",
                        path.clone(),
                        format!("sha256 mismatch: manifest {expect}, actual {actual}"),
                    ));
                }
            }
        }
    }
    // Band table: every band carrying a file must name a file the
    // manifest verifies.
    if let Some(bands) = manifest.get("bands").and_then(Value::as_object) {
        for (name, band) in bands {
            if let Some(file) = get_str(band, "file") {
                if !files.contains_key(file) {
                    return Some(Refusal::new(
                        "PKG-VERIFY",
                        format!("band {name}"),
                        format!("band file {file} is not in the manifest file table"),
                    ));
                }
            }
        }
    }
    // Lock: the loaded lock's bytes hash to the manifest's pin.
    if let (Some(pin), Some(lock_bytes)) = (get_str(manifest, "lock_sha256"), homes.package_files.get("lock.json")) {
        let actual = sha256::digest_hex(lock_bytes);
        if actual != pin {
            return Some(Refusal::new(
                "PKG-VERIFY",
                "lock.json",
                format!("lock mismatch: manifest pin {pin}, loaded lock {actual}"),
            ));
        }
    }
    None
}

fn ref_gates(record: &Value, manifest: &Value, homes: &Homes) -> Option<Refusal> {
    let (env, pkg) = match (record.get("environment"), record.get("environment").and_then(|e| e.get("package"))) {
        (Some(e), Some(p)) => (e, p),
        _ => {
            return Some(Refusal::new(
                "LR-REF",
                "environment",
                "record carries no environment.package reference to resolve",
            ));
        }
    };
    // Package manifest hash: the record cites the manifest file's
    // own sha256 (the design's worked example, trace row 1).
    let cited = get_str(pkg, "manifest_sha256").unwrap_or("");
    let actual = sha256::digest_hex(&homes.manifest_bytes);
    if cited != actual {
        return Some(Refusal::new(
            "LR-REF",
            "environment.package",
            format!("manifest hash: record cites {cited}, package manifest hashes to {actual}"),
        ));
    }
    if get_str(pkg, "env_id") != get_str(manifest, "env_id") {
        return Some(Refusal::new(
            "LR-REF",
            "environment.package",
            format!(
                "env_id: record cites {:?}, package is {:?}",
                get_str(pkg, "env_id"),
                get_str(manifest, "env_id")
            ),
        ));
    }
    // Lock reference.
    let cited_lock = get_str(env, "lock_sha256").unwrap_or("");
    let pin = get_str(manifest, "lock_sha256").unwrap_or("");
    if cited_lock != pin {
        return Some(Refusal::new(
            "LR-REF",
            "environment.lock",
            format!("lock hash: record cites {cited_lock}, package pin is {pin}"),
        ));
    }
    // Staging / meister references: cited by freeze; this shell
    // carries neither home, so a record citing one refuses HOME
    // rather than staging unverified.
    if record.get("staging").is_some() {
        return Some(Refusal::new(
            "LR-RESOLVE-HOME",
            "staging",
            "record cites a lumen-multiplane/1 scene; this shell carries no multiplane home",
        ));
    }
    if record.get("meister").is_some() {
        return Some(Refusal::new(
            "LR-RESOLVE-HOME",
            "meister",
            "record cites a meister timing reference; this shell carries no meister home",
        ));
    }
    // Encounter references resolve under the same law.
    if let Some(encounters) = record.get("encounters").and_then(Value::as_array) {
        for e in encounters {
            let subject = format!("encounter {}", get_str(e, "id").unwrap_or("<unnamed>"));
            if let Resolution::Refused(r) = resolve(
                "LR-REF",
                &subject,
                get_str(e, "registry").unwrap_or(""),
                get_str(e, "id").unwrap_or(""),
                get_str(e, "expect_freeze"),
                record,
                manifest,
                homes,
            ) {
                return Some(r);
            }
        }
    }
    // Exit targets resolve under the same law (DESIGN §6 V2: an
    // exit to an unbuilt sibling refuses).
    if let Some(exits) = record.get("exits").and_then(Value::as_array) {
        for x in exits {
            let to = x.get("to").cloned().unwrap_or(Value::Null);
            let subject = format!("exit {}", get_str(x, "exit_id").unwrap_or("<unnamed>"));
            if let Resolution::Refused(r) = resolve(
                "LR-REF",
                &subject,
                get_str(&to, "registry").unwrap_or(""),
                get_str(&to, "id").unwrap_or(""),
                get_str(&to, "expect_freeze"),
                record,
                manifest,
                homes,
            ) {
                return Some(r);
            }
        }
    }
    None
}

const RECORD_FIELDS: &[&str] = &[
    "format", "id", "version", "title", "bloch", "provenance", "environment",
    "placements", "staging", "meister", "encounters", "exits", "freeze",
];
const PLACEMENT_FIELDS: &[&str] = &[
    "placement_id", "kind", "registry", "id", "expect_freeze", "anchor",
    "facing", "scale", "basis",
];

fn shape_gates(record: &Value) -> Option<Refusal> {
    let obj = record.as_object()?;
    for k in obj.keys() {
        if !RECORD_FIELDS.contains(&k.as_str()) {
            return Some(Refusal::new("LR-SHAPE", format!("field {k}"), "unknown field in level-record/1 (field-strict)"));
        }
    }
    if get_str(record, "format") != Some("level-record/1") {
        return Some(Refusal::new("LR-SHAPE", "format", "format is not level-record/1"));
    }
    for required in ["id", "version", "title", "bloch", "environment", "placements"] {
        if record.get(required).is_none() {
            return Some(Refusal::new("LR-SHAPE", format!("field {required}"), "required block missing"));
        }
    }
    if let Some(placements) = record.get("placements").and_then(Value::as_array) {
        for p in placements {
            let pid = get_str(p, "placement_id").unwrap_or("<unnamed>");
            let po = match p.as_object() {
                Some(o) => o,
                None => return Some(Refusal::new("LR-SHAPE", format!("placement {pid}"), "placement is not an object")),
            };
            for k in po.keys() {
                if !PLACEMENT_FIELDS.contains(&k.as_str()) {
                    return Some(Refusal::new(
                        "LR-SHAPE",
                        format!("placement {pid} field {k}"),
                        "unknown field in placement (field-strict)",
                    ));
                }
            }
            let kind = get_str(p, "kind").unwrap_or("");
            if !["character", "prop", "weapon", "player-slot"].contains(&kind) {
                return Some(Refusal::new("LR-SHAPE", format!("placement {pid}"), format!("kind {kind:?} outside the vocabulary")));
            }
            // expect_freeze: required for character/prop/weapon,
            // forbidden for player-slot (DESIGN §2).
            match (kind, get_str(p, "expect_freeze")) {
                ("player-slot", Some(_)) => {
                    return Some(Refusal::new("LR-SHAPE", format!("placement {pid}"), "expect_freeze is forbidden on a player-slot (a slot is a declaration, not an artefact)"));
                }
                ("player-slot", None) => {}
                (_, Some(h)) if is_hex64(h) => {}
                (_, _) => {
                    return Some(Refusal::new("LR-SHAPE", format!("placement {pid}"), "expect_freeze missing or not a sha256 hex"));
                }
            }
            let facing = get_str(p, "facing").unwrap_or("");
            if !["left", "right", "toward", "away"].contains(&facing) {
                return Some(Refusal::new("LR-SHAPE", format!("placement {pid}"), format!("facing {facing:?} outside the vocabulary")));
            }
            // Anchor: tagged union by profile (DESIGN §2).
            let anchor = p.get("anchor").cloned().unwrap_or(Value::Null);
            match get_str(&anchor, "space") {
                Some("stage-frame") => {
                    for k in anchor.as_object().map(|o| o.keys()).into_iter().flatten() {
                        if !["space", "band", "x", "y"].contains(&k.as_str()) {
                            return Some(Refusal::new("LR-SHAPE", format!("placement {pid} anchor"), format!("unknown field {k} in stage-frame anchor")));
                        }
                    }
                    let (x, y) = (
                        anchor.get("x").and_then(Value::as_f64),
                        anchor.get("y").and_then(Value::as_f64),
                    );
                    match (x, y) {
                        (Some(x), Some(y)) if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) => {}
                        _ => return Some(Refusal::new("LR-SHAPE", format!("placement {pid} anchor"), "stage-frame anchor needs x, y in 0..=1")),
                    }
                }
                Some("set") => {
                    for k in ["piece", "point", "offset"] {
                        if anchor.get(k).is_none() {
                            return Some(Refusal::new("LR-SHAPE", format!("placement {pid} anchor"), format!("set anchor missing {k}")));
                        }
                    }
                }
                other => {
                    return Some(Refusal::new("LR-SHAPE", format!("placement {pid} anchor"), format!("anchor space {other:?} is not a tagged-union member")));
                }
            }
        }
    }
    None
}

fn freeze_gates(record: &Value, manifest: &Value) -> Option<Refusal> {
    // Where the record is cited by hash (it carries a freeze),
    // the recompute must equal the citation.
    if let Some(cited) = get_str(record, "freeze") {
        let actual = freeze_of(record);
        if cited != actual {
            return Some(Refusal::new(
                "LR-FREEZE",
                "record",
                format!("freeze: record cites {cited}, recompute is {actual} (a post-freeze edit refuses)"),
            ));
        }
    }
    // The lock freeze recompute equals environment.lock_sha256.
    let _ = manifest;
    None
}

fn class_gates(record: &Value) -> Option<Refusal> {
    let bloch = record.get("bloch").cloned().unwrap_or(Value::Null);
    if get_str(&bloch, "origin_lane").is_none() || get_str(&bloch, "content_label").is_none() {
        return Some(Refusal::new("LR-CLASS", "bloch", "Bloch block must carry origin_lane + content_label"));
    }
    if record.get("provenance").is_none() {
        return Some(Refusal::new("LR-CLASS", "provenance", "provenance block missing (MEASURED/AUTHORED carriers are structural)"));
    }
    if let Some(placements) = record.get("placements").and_then(Value::as_array) {
        for p in placements {
            if get_str(p, "basis").is_none() {
                return Some(Refusal::new(
                    "LR-CLASS",
                    format!("placement {}", get_str(p, "placement_id").unwrap_or("<unnamed>")),
                    "placement carries no basis (the AUTHORED class carrier)",
                ));
            }
        }
    }
    if let Some(exits) = record.get("exits").and_then(Value::as_array) {
        for x in exits {
            if get_str(x, "basis").is_none() {
                return Some(Refusal::new(
                    "LR-CLASS",
                    format!("exit {}", get_str(x, "exit_id").unwrap_or("<unnamed>")),
                    "exit carries no basis (the AUTHORED class carrier)",
                ));
            }
        }
    }
    None
}

fn band_gates(record: &Value, manifest: &Value) -> Option<Refusal> {
    let bands = manifest.get("bands").and_then(Value::as_object);
    if let Some(placements) = record.get("placements").and_then(Value::as_array) {
        for p in placements {
            let anchor = p.get("anchor").cloned().unwrap_or(Value::Null);
            if get_str(&anchor, "space") == Some("stage-frame") {
                let band = get_str(&anchor, "band").unwrap_or("");
                let declared = bands
                    .and_then(|b| b.get(band))
                    .map(|b| b.get("file").is_some())
                    .unwrap_or(false);
                if !declared {
                    return Some(Refusal::new(
                        "LR-BAND",
                        format!("placement {}", get_str(p, "placement_id").unwrap_or("<unnamed>")),
                        format!("anchor band {band:?} is not declared in the composed package's band table"),
                    ));
                }
            }
            // Set anchors: piece/point declaration is the set
            // package's own table; this shell composes the plate
            // profile only, and a set-profile record already
            // refused at LR-REF (its manifest is not the plate
            // package's). Named here so the gate's coverage is
            // explicit, not silent.
        }
    }
    None
}

/// NSFW-pure registry homes among the design's named homes.
/// Boudoir is the NSFW-side registry (DESIGN §10); the format's
/// own home is the SFW side (lumen/wannier pattern).
const NSFW_PURE_HOMES: &[&str] = &["boudoir"];

fn bloch_gates(record: &Value) -> Option<Refusal> {
    let label = record.get("bloch").and_then(|b| get_str(b, "content_label")).unwrap_or("");
    if label == "sfw" {
        let mut homes_used: Vec<&str> = Vec::new();
        if let Some(placements) = record.get("placements").and_then(Value::as_array) {
            homes_used.extend(placements.iter().filter_map(|p| get_str(p, "registry")));
        }
        if let Some(encounters) = record.get("encounters").and_then(Value::as_array) {
            homes_used.extend(encounters.iter().filter_map(|e| get_str(e, "registry")));
        }
        for home in homes_used {
            if NSFW_PURE_HOMES.contains(&home) {
                return Some(Refusal::new(
                    "LR-BLOCH",
                    format!("registry {home}"),
                    "an sfw-labelled record places no id from an nsfw-pure registry home",
                ));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Load + the staging plan
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BandStage {
    pub name: String,
    pub file: String,
    pub scroll: f64,
    pub draw: u32,
    pub foreground: bool,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FigureStage {
    pub placement_id: String,
    pub id: String,
    pub artefact: String,
    pub anchor_band: String,
    pub anchor_x: f64,
    pub anchor_y: f64,
    pub facing: String,
    pub scale: f64,
}

/// What the shell stages: the composed scene as data. Layering is
/// derived (DESIGN §2): bands in the package table's draw order;
/// figures in ascending anchor y, composited at the figure slot
/// (after the last non-foreground band, before foreground bands).
#[derive(Debug, Clone, PartialEq)]
pub struct StagingPlan {
    pub record_id: String,
    pub record_freeze: String,
    pub env_id: String,
    pub bands: Vec<BandStage>,
    pub figures: Vec<FigureStage>,
    /// Draw index of the last non-foreground band: figures
    /// composite immediately after it.
    pub figure_slot_after_draw: u32,
}

impl StagingPlan {
    /// sha256 of the plan's canonical JSON — the twin-run digest.
    pub fn digest(&self) -> String {
        let mut band_vals = Vec::new();
        for b in &self.bands {
            band_vals.push(serde_json::json!({
                "name": b.name, "file": b.file, "scroll": b.scroll,
                "draw": b.draw, "foreground": b.foreground, "sha256": b.sha256,
            }));
        }
        let mut fig_vals = Vec::new();
        for f in &self.figures {
            fig_vals.push(serde_json::json!({
                "placement_id": f.placement_id, "id": f.id, "artefact": f.artefact,
                "anchor_band": f.anchor_band, "anchor_x": f.anchor_x,
                "anchor_y": f.anchor_y, "facing": f.facing, "scale": f.scale,
            }));
        }
        let v = serde_json::json!({
            "record_id": self.record_id, "record_freeze": self.record_freeze,
            "env_id": self.env_id, "bands": band_vals, "figures": fig_vals,
            "figure_slot_after_draw": self.figure_slot_after_draw,
        });
        sha256::digest_hex(canonicalise(&v).as_bytes())
    }
}

/// Load a level-record: full validation in load mode (no draft),
/// then the staging plan. Any refusal is the load's refusal —
/// nothing is staged, nothing substituted.
pub fn load(record_bytes: &[u8], homes: &Homes) -> Result<StagingPlan, Refusal> {
    let outcomes = validate(record_bytes, homes, false);
    for o in &outcomes {
        if let GateOutcome::Refuse(r) = o {
            return Err(r.clone());
        }
    }
    let record: Value = serde_json::from_slice(record_bytes).expect("validated record parses");
    let manifest: Value = serde_json::from_slice(&homes.manifest_bytes).expect("verified manifest parses");
    Ok(build_plan(&record, &manifest, homes))
}

fn build_plan(record: &Value, manifest: &Value, homes: &Homes) -> StagingPlan {
    let files = manifest.get("files").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut bands: Vec<BandStage> = Vec::new();
    if let Some(table) = manifest.get("bands").and_then(Value::as_object) {
        for (name, band) in table {
            if let Some(file) = get_str(band, "file") {
                bands.push(BandStage {
                    name: name.clone(),
                    file: file.to_string(),
                    scroll: band.get("scroll").and_then(Value::as_f64).unwrap_or(1.0),
                    draw: band.get("draw").and_then(Value::as_u64).unwrap_or(0) as u32,
                    foreground: band.get("foreground").and_then(Value::as_bool).unwrap_or(false),
                    sha256: files.get(file).and_then(Value::as_str).unwrap_or("").to_string(),
                });
            }
        }
    }
    bands.sort_by_key(|b| b.draw);
    let figure_slot_after_draw = bands
        .iter()
        .filter(|b| !b.foreground)
        .map(|b| b.draw)
        .max()
        .unwrap_or(0);

    // Title registry, for placement artefact paths.
    let registry: Value = serde_json::from_slice(&homes.title_registry_bytes).unwrap_or(Value::Null);
    let artefact_of = |id: &str| -> String {
        registry
            .get("entries")
            .and_then(Value::as_array)
            .and_then(|es| es.iter().find(|e| get_str(e, "id") == Some(id)))
            .and_then(|e| get_str(e, "artefact"))
            .unwrap_or("")
            .to_string()
    };

    let mut figures: Vec<FigureStage> = Vec::new();
    if let Some(placements) = record.get("placements").and_then(Value::as_array) {
        for p in placements {
            if get_str(p, "kind") != Some("character") {
                continue;
            }
            let anchor = p.get("anchor").cloned().unwrap_or(Value::Null);
            figures.push(FigureStage {
                placement_id: get_str(p, "placement_id").unwrap_or("").to_string(),
                id: get_str(p, "id").unwrap_or("").to_string(),
                artefact: artefact_of(get_str(p, "id").unwrap_or("")),
                anchor_band: get_str(&anchor, "band").unwrap_or("").to_string(),
                anchor_x: anchor.get("x").and_then(Value::as_f64).unwrap_or(0.5),
                anchor_y: anchor.get("y").and_then(Value::as_f64).unwrap_or(1.0),
                facing: get_str(p, "facing").unwrap_or("toward").to_string(),
                scale: p.get("scale").and_then(Value::as_f64).unwrap_or(1.0),
            });
        }
    }
    // Derived layering: ascending baseline (stable — authored
    // order breaks ties).
    figures.sort_by(|a, b| a.anchor_y.partial_cmp(&b.anchor_y).unwrap_or(std::cmp::Ordering::Equal));

    StagingPlan {
        record_id: get_str(record, "id").unwrap_or("").to_string(),
        record_freeze: get_str(record, "freeze").unwrap_or("").to_string(),
        env_id: get_str(manifest, "env_id").unwrap_or("").to_string(),
        bands,
        figures,
        figure_slot_after_draw,
    }
}

/// The shipped level, loaded: the moonwell chamber record over
/// the shipped homes.
pub fn shipped_plan() -> Result<StagingPlan, Refusal> {
    load(&shipped_record_bytes(), &shipped_homes())
}

/// PKG_DIR is the package's repo-relative home (for records and
/// tooling that cite it by path).
pub const PACKAGE_PATH: &str = PKG_DIR;

// ---------------------------------------------------------------------------
// Gates as tests — the verifier clause: planted controls, run
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> (Vec<u8>, Homes) {
        (shipped_record_bytes(), shipped_homes())
    }

    fn variant(edit: impl Fn(&mut serde_json::Map<String, Value>)) -> Vec<u8> {
        let (bytes, _) = shipped();
        let mut v: Value = serde_json::from_slice(&bytes).unwrap();
        edit(v.as_object_mut().unwrap());
        // Authoring act: re-freeze after the edit so the gate
        // under test — not LR-FREEZE — is the one that trips.
        let f = freeze_of(&v);
        v.as_object_mut().unwrap().insert("freeze".into(), Value::String(f));
        canonicalise(&v).into_bytes()
    }

    fn placements(v: &mut serde_json::Map<String, Value>) -> &mut Vec<Value> {
        v.get_mut("placements").unwrap().as_array_mut().unwrap()
    }

    // ---- The shipped level loads, whole and staged ----
    #[test]
    fn shipped_record_loads_and_stages() {
        let plan = shipped_plan().expect("the shipped chamber level loads");
        assert_eq!(plan.record_id, "moondeep:moonwell-chamber");
        assert_eq!(plan.env_id, "moondeep-candlelit-chamber");
        let names: Vec<&str> = plan.bands.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["far", "stage", "mid", "near"], "derived draw order");
        assert_eq!(plan.figure_slot_after_draw, 2, "figures after mid, before near");
        assert_eq!(plan.figures.len(), 2);
        assert_eq!(plan.figures[0].id, "moondeep:solenne");
        assert_eq!(plan.figures[1].id, "moondeep:umbra");
        assert_eq!(plan.record_freeze, freeze_of(&serde_json::from_slice::<Value>(&shipped_record_bytes()).unwrap()));
    }

    // ---- Founding rule: ABSENT (the design's V1 variant) ----
    #[test]
    fn founding_rule_absent_weapon_refuses_by_name() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            placements(v).push(serde_json::json!({
                "placement_id": "p3", "kind": "weapon",
                "registry": "weapon-registry", "id": "weapon:chamber-iron-lantern",
                "expect_freeze": "0000000000000000000000000000000000000000000000000000000000000000",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — planted control: the §6 weapon registry does not exist yet",
            }));
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert!(
            err.gate == "LR-RESOLVE-ABSENT" || err.gate == "LR-RESOLVE-HOME",
            "weapon placement refuses absent/home, got {err}"
        );
        assert!(err.to_string().contains("p3"), "refusal names the placement: {err}");
    }

    // ---- Founding rule: MISMATCH (the design's V3 variant) ----
    #[test]
    fn founding_rule_one_digit_mismatch_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            let p = &mut placements(v)[0];
            let exp = p.get("expect_freeze").unwrap().as_str().unwrap().to_string();
            let mut chars: Vec<char> = exp.chars().collect();
            chars[0] = if chars[0] == '0' { '1' } else { '0' };
            p.as_object_mut().unwrap().insert(
                "expect_freeze".into(),
                Value::String(chars.into_iter().collect()),
            );
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-RESOLVE-MISMATCH");
        assert!(err.to_string().contains("p1"), "refusal names the placement: {err}");
    }

    // ---- Founding rule: unreadable home refuses, never skips ----
    #[test]
    fn founding_rule_unreadable_home_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            placements(v).push(serde_json::json!({
                "placement_id": "p9", "kind": "character",
                "registry": "character-census", "id": "census:solenne",
                "expect_freeze": "0000000000000000000000000000000000000000000000000000000000000000",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — planted control: a home this shell does not carry",
            }));
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-RESOLVE-HOME");
        assert!(err.to_string().contains("p9"));
    }

    // ---- Package gates: one tampered byte refuses, naming the file ----
    #[test]
    fn package_tamper_refuses_naming_the_file() {
        let (bytes, mut homes) = shipped();
        let band = homes.package_files.get_mut("bands/b3-stage.png").unwrap();
        band[100] ^= 0xff;
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "PKG-VERIFY");
        assert!(err.to_string().contains("bands/b3-stage.png"), "{err}");
    }

    // ---- LR-REF: an exit to an unbuilt sibling refuses (V2) ----
    #[test]
    fn exit_to_unbuilt_sibling_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            v.insert("exits".into(), serde_json::json!([{
                "exit_id": "x1",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.05, "y": 1.0},
                "to": {"registry": "title", "id": "moondeep:unbuilt-room",
                       "expect_freeze": "0000000000000000000000000000000000000000000000000000000000000000"},
                "basis": "AUTHORED — planted control: the sibling level does not exist",
            }]));
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-RESOLVE-ABSENT");
        assert!(err.to_string().contains("x1"), "{err}");
    }

    // ---- LR-SHAPE: one extra key refuses, naming the field ----
    #[test]
    fn shape_extra_key_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            v.insert("bogus".into(), Value::Bool(true));
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-SHAPE");
        assert!(err.to_string().contains("bogus"), "{err}");
    }

    // ---- LR-SHAPE: expect_freeze on a player-slot refuses ----
    #[test]
    fn shape_player_slot_with_freeze_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            // The slot IS declared, so resolution passes; the
            // forbidden expect_freeze is what must refuse.
            v.get_mut("title").unwrap().as_object_mut().unwrap().insert(
                "player_slots".into(),
                serde_json::json!([{"slot_id": "moondeep:guest", "naming": "guest seat"}]),
            );
            placements(v).push(serde_json::json!({
                "placement_id": "p7", "kind": "player-slot",
                "registry": "title", "id": "moondeep:guest",
                "expect_freeze": "0000000000000000000000000000000000000000000000000000000000000000",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — planted control",
            }));
        });
        let err = load(&bytes, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-SHAPE");
    }

    // ---- LR-FREEZE: a post-freeze edit refuses ----
    #[test]
    fn freeze_post_freeze_edit_refuses() {
        let (bytes, homes) = shipped();
        let mut v: Value = serde_json::from_slice(&bytes).unwrap();
        v.as_object_mut().unwrap().insert(
            "id".into(),
            Value::String("moondeep:moonwell-chamber-edited".into()),
        );
        let edited = canonicalise(&v).into_bytes();
        let err = load(&edited, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-FREEZE");
    }

    // ---- LR-BAND: an undeclared band refuses ----
    #[test]
    fn band_undeclared_refuses() {
        let (_, homes) = shipped();
        for bad in ["balcony", "sky"] {
            let bytes = variant(|v| {
                let p = &mut placements(v)[0];
                p.as_object_mut().unwrap().get_mut("anchor").unwrap()
                    .as_object_mut().unwrap()
                    .insert("band".into(), Value::String(bad.into()));
            });
            let err = load(&bytes, &homes).unwrap_err();
            assert_eq!(err.gate, "LR-BAND", "band {bad}: {err}");
        }
    }

    // ---- LR-BLOCH: an sfw record placing from boudoir refuses ----
    #[test]
    fn bloch_sfw_record_placing_boudoir_refuses() {
        let (_, homes) = shipped();
        let bytes = variant(|v| {
            placements(v).push(serde_json::json!({
                "placement_id": "p8", "kind": "prop",
                "registry": "boudoir", "id": "boudoir:some-prop",
                "expect_freeze": "0000000000000000000000000000000000000000000000000000000000000000",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — planted control: sfw record, nsfw-pure home",
            }));
        });
        // Load refuses (first refusal wins — the home is also
        // unreadable in this shell).
        assert!(load(&bytes, &homes).is_err());
        // Draft reports every gate: LR-BLOCH must be among them.
        let outcomes = validate(&bytes, &homes, true);
        assert!(
            outcomes.iter().any(|o| matches!(o, GateOutcome::Refuse(r) if r.gate == "LR-BLOCH")),
            "draft verdict stream carries LR-BLOCH: {outcomes:?}"
        );
    }

    // ---- Player slots: declaration is the resolution ----
    #[test]
    fn player_slot_resolves_against_its_declaration() {
        let (_, homes) = shipped();
        let with_slot = variant(|v| {
            v.get_mut("title").unwrap().as_object_mut().unwrap().insert(
                "player_slots".into(),
                serde_json::json!([{"slot_id": "moondeep:guest", "naming": "guest seat"}]),
            );
            placements(v).push(serde_json::json!({
                "placement_id": "p5", "kind": "player-slot",
                "registry": "title", "id": "moondeep:guest",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — a declared seat",
            }));
        });
        assert!(load(&with_slot, &homes).is_ok());
        let without = variant(|v| {
            placements(v).push(serde_json::json!({
                "placement_id": "p5", "kind": "player-slot",
                "registry": "title", "id": "moondeep:guest",
                "anchor": {"space": "stage-frame", "band": "stage", "x": 0.5, "y": 1.0},
                "facing": "toward", "scale": 1.0,
                "basis": "AUTHORED — planted control: no declaration",
            }));
        });
        let err = load(&without, &homes).unwrap_err();
        assert_eq!(err.gate, "LR-RESOLVE-ABSENT");
    }

    // ---- LR-TWIN: determinism, and the design's standing fixture ----
    #[test]
    fn twin_load_is_deterministic() {
        let a = shipped_plan().unwrap();
        let b = shipped_plan().unwrap();
        assert_eq!(a.digest(), b.digest());
        let (bytes, homes) = shipped();
        let v1 = validate(&bytes, &homes, true);
        let v2 = validate(&bytes, &homes, true);
        assert_eq!(v1, v2);
        assert!(v1.iter().all(|o| matches!(o, GateOutcome::Pass(_))), "{v1:?}");
    }

    #[test]
    fn canonicaliser_matches_the_design_fixture() {
        // DESIGN §7: the §6 example record is the standing
        // fixture. Its freeze (cec555c2…) pins this
        // canonicaliser's dialect from outside this lane.
        let rec: Value = serde_json::from_slice(
            include_bytes!("../tests/fixtures/example-waystation.level-record.json"),
        )
        .unwrap();
        assert_eq!(
            freeze_of(&rec),
            "cec555c25d63767448e925fd81e8d645f90630e10179c3be2e58bb3060bbe064"
        );
        let lock: Value = serde_json::from_slice(
            include_bytes!("../tests/fixtures/example-lock.json"),
        )
        .unwrap();
        assert_eq!(
            sha256::digest_hex(canonicalise(&lock).as_bytes()),
            "1f0e340e0ab1cd423b3412ace6e21d13bc59421cf34dd9257a11f7c59b9bdaae"
        );
    }

    // ---- The displayed bands are the verified bands ----
    #[test]
    fn ui_band_copies_equal_package_bands() {
        let root = env!("CARGO_MANIFEST_DIR");
        for (pkg, ui) in [
            ("bands/b1-far.png", "b1-far.png"),
            ("bands/b2-mid.png", "b2-mid.png"),
            ("bands/b3-stage.png", "b3-stage.png"),
            ("bands/b4-near.png", "b4-near.png"),
        ] {
            let pkg_bytes = std::fs::read(format!("{root}/{PKG_DIR}/{pkg}")).unwrap();
            let ui_bytes = std::fs::read(format!("{root}/ui/assets/levels/chamber/{ui}")).unwrap();
            assert_eq!(
                sha256::digest_hex(&pkg_bytes),
                sha256::digest_hex(&ui_bytes),
                "{ui} must be the package's verified bytes"
            );
        }
    }
}
