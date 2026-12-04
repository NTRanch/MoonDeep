//! The consent / age gate: the first screen, before any game
//! content exists (architecture doc, shell table: "Precedes any
//! core session; no game state exists behind it. Never bypassable
//! by any in-game flow — helper-like shortcuts, deep links, and
//! restored saves all land on the gate first").
//!
//! The gate asks once per install/profile. An affirmative
//! attestation is persisted as JSON beside the save slots and the
//! options file; later launches read it and pass straight
//! through. Anything else — a missing file, damaged JSON, a
//! record from another version, a record that does not affirm —
//! means the gate is shown again. Corruption re-prompts; it never
//! crashes and never silently admits.
//!
//! The warning copy below is DRAFT (festival phase 1, 2026-11-27):
//! drafted faithfully from the design material — the five tracks
//! (§15), the longitudinal sensitivities (§17), and the consent
//! guardrails (§16.7) — and marked as such. Final screen copy is
//! the Owner's approval (festival plan, Dec 17–19 window); until
//! then this text must not be mistaken for approved copy.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The attestation record's schema version. A record written by
/// another version is not evidence for this one: the gate shows.
pub const ATTESTATION_VERSION: u32 = 1;

/// The attestation file's name, in the app data directory beside
/// the save slots (`slot*.json`) and the options (`settings.json`).
pub const ATTESTATION_FILE: &str = "attestation.json";

// ----------------------------------------------------------------
// DRAFT gate copy — Owner approval pending (see module note).
// ----------------------------------------------------------------

/// The gate's heading.
pub const GATE_HEADING: &str = "Before the Moonwell";

/// The age line, stated plainly before anything else.
pub const GATE_AGE_LINE: &str = "MoonDeep is a game for adults. It contains explicit adult \
content, and it is meant only for players who are 18 years of age or older — or the age of \
majority where you live, if that is higher.";

/// What the game contains, named plainly, category by category,
/// in the game's own register. Drawn from §15 (the five tracks),
/// §17 (the sensitivities), and the hypnosis design.
pub const GATE_WARNINGS: &[&str] = &[
    "Hypnosis and trance — a presence who deepens trances, empties thoughts on cue, and \
conditions desire slowly, over many nights.",
    "Servitude — contracts of service and total power exchange: to be kept, to be told, \
and to wait to be told.",
    "Bondage and restraint — rope, cuffs and spreaders, blindfolds and gags; stillness \
imposed so the will can rest.",
    "Lactation — fullness that becomes someone else's work, and a body that keeps making more.",
    "Breeding — the vessel rite: fertility, quickening, and being used as the vessel.",
    "Growing sensitivities — oral and anal play, exhibition, impact, worn insertables, and \
vibration worked by spell and enchanted device; there is no electricity in this world.",
    "All of it is fiction. Everyone in it is an adult, and the conditioning of this world \
never overrides a refusal — hers, or yours.",
];

/// The line above the buttons: what entering means.
pub const GATE_CONSENT_LINE: &str = "The moonwell asks. It does not take an answer you did \
not give. If you enter, you attest that you are of age, and that you choose this with your \
eyes open.";

/// The affirmative button: the attestation itself.
pub const GATE_CONFIRM_LABEL: &str = "I AM OF AGE — ENTER";

/// The decline button: exits cleanly, to darkness.
pub const GATE_DECLINE_LABEL: &str = "I WILL NOT ENTER";

/// The whole warning body as one block, for the shell's single
/// text element: the age line, a blank line, the categories, a
/// blank line, the consent line.
pub fn gate_body() -> String {
    let mut body = String::from(GATE_AGE_LINE);
    body.push_str("\n\n");
    body.push_str(&GATE_WARNINGS.join("\n\n"));
    body.push_str("\n\n");
    body.push_str(GATE_CONSENT_LINE);
    body
}

/// The persisted attestation: the player affirmed, under this
/// schema version, at the gate.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Attestation {
    /// Schema version (ATTESTATION_VERSION at write time).
    pub version: u32,
    /// The affirmation itself. A record without it is no record.
    pub adult_confirmed: bool,
}

impl Attestation {
    /// The record a confirmation at the gate writes.
    pub fn new() -> Self {
        Attestation {
            version: ATTESTATION_VERSION,
            adult_confirmed: true,
        }
    }

    /// Whether this record admits the player past the gate: it
    /// must affirm, and it must speak this schema version.
    pub fn admits(&self) -> bool {
        self.adult_confirmed && self.version == ATTESTATION_VERSION
    }
}

impl Default for Attestation {
    fn default() -> Self {
        Self::new()
    }
}

/// Where the attestation lives for a data directory.
pub fn attestation_path(data_dir: &Path) -> PathBuf {
    data_dir.join(ATTESTATION_FILE)
}

/// Load the attestation for `data_dir`, if a valid one exists.
/// Missing, unreadable, or damaged state is `None` — the gate
/// re-prompts rather than crashing or guessing.
pub fn load(data_dir: &Path) -> Option<Attestation> {
    let text = std::fs::read_to_string(attestation_path(data_dir)).ok()?;
    let record: Attestation = serde_json::from_str(&text).ok()?;
    record.admits().then_some(record)
}

/// Whether the gate must be shown for `data_dir`: no valid
/// attestation on record.
pub fn gate_required(data_dir: &Path) -> bool {
    load(data_dir).is_none()
}

/// Persist an affirmative attestation for `data_dir`. Best
/// effort, like the options save: a failed write means the gate
/// shows again next launch — a re-prompt, never a lockout and
/// never a silent pass.
pub fn confirm(data_dir: &Path) {
    let record = Attestation::new();
    if let Ok(text) = serde_json::to_string_pretty(&record) {
        let _ = std::fs::write(attestation_path(data_dir), text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(0);

    /// A fresh, empty data directory per test (the fresh install).
    fn fresh_dir(tag: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "moondeep-gate-test-{}-{tag}-{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn first_run_requires_the_gate() {
        let dir = fresh_dir("first");
        assert!(gate_required(&dir));
        assert_eq!(load(&dir), None);
    }

    #[test]
    fn a_confirmed_attestation_persists_across_launches() {
        let dir = fresh_dir("persist");
        confirm(&dir);
        // The next launch reads the same directory: no gate.
        assert!(!gate_required(&dir));
        let record = load(&dir).expect("the attestation must load");
        assert!(record.admits());
        assert_eq!(record.version, ATTESTATION_VERSION);
    }

    #[test]
    fn corrupted_state_reprompts_rather_than_crashing() {
        let dir = fresh_dir("corrupt");
        std::fs::write(attestation_path(&dir), "{ not json at all").unwrap();
        assert!(gate_required(&dir));
        assert_eq!(load(&dir), None);
        // And the gate can still be answered from that state.
        confirm(&dir);
        assert!(!gate_required(&dir));
    }

    #[test]
    fn a_record_that_does_not_affirm_does_not_admit() {
        let dir = fresh_dir("noaffirm");
        let record = Attestation {
            version: ATTESTATION_VERSION,
            adult_confirmed: false,
        };
        std::fs::write(
            attestation_path(&dir),
            serde_json::to_string(&record).unwrap(),
        )
        .unwrap();
        assert!(gate_required(&dir));
    }

    #[test]
    fn a_record_from_another_version_does_not_admit() {
        let dir = fresh_dir("version");
        let record = Attestation {
            version: ATTESTATION_VERSION + 1,
            adult_confirmed: true,
        };
        std::fs::write(
            attestation_path(&dir),
            serde_json::to_string(&record).unwrap(),
        )
        .unwrap();
        assert!(gate_required(&dir));
    }

    #[test]
    fn the_draft_copy_names_the_content_plainly() {
        // The festival requires clear warnings; the draft must
        // name the design's own categories (§15 tracks, §17
        // sensitivities), not gesture at them.
        let body = gate_body().to_lowercase();
        for needle in [
            "18",
            "hypnosis",
            "servitude",
            "bondage",
            "lactation",
            "breeding",
            "oral",
            "anal",
            "exhibition",
            "insertables",
            "vibration",
            "adult",
        ] {
            assert!(body.contains(needle), "gate copy must name {needle}");
        }
    }
}
