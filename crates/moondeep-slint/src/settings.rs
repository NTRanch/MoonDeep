//! Player options, persisted as JSON beside the save slots.
//!
//! The options panel edits these live in the shell; the shell
//! harvests them when the panel closes and writes them here.
//! Loading is forgiving by design: a missing or damaged file is
//! the defaults, never an error the player sees.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Text speeds, as indices into the panel's segmented control.
pub const SPEED_SLOW: i32 = 0;
/// Normal text speed.
pub const SPEED_NORMAL: i32 = 1;
/// Fast text speed: lines land whole.
pub const SPEED_FAST: i32 = 2;

/// The options record.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Master volume, 0–100. Binds the cue plumbing's master
    /// gain (audio.rs) — the levels route even while the sink
    /// bound is the silent one.
    pub master: i32,
    /// Music volume, 0–100.
    pub bgm: i32,
    /// Voice volume, 0–100.
    pub voice: i32,
    /// One of SPEED_SLOW / SPEED_NORMAL / SPEED_FAST. Drives the
    /// dialogue typewriter in the shell — live in the prototype.
    pub text_speed: i32,
    /// Autosave to slot 1 on every ledger change and rest.
    pub autosave: bool,
    /// The adult register: Umbra's proposals (the contracts
    /// mechanic itself) only appear while this is on.
    pub adult: bool,
    /// Reduced motion (S8): the shell's animated surfaces snap
    /// instead of gliding. `#[serde(default)]` keeps settings
    /// files written before this field existed loading as off,
    /// per this module's forgiving-load rule.
    #[serde(default)]
    pub reduced_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            master: 80,
            bgm: 70,
            voice: 80,
            text_speed: SPEED_NORMAL,
            autosave: true,
            adult: true,
            reduced_motion: false,
        }
    }
}

impl Settings {
    /// Load from `path`, falling back to defaults on any problem.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Persist to `path`, best effort: options must never be able
    /// to break the game by failing to save.
    pub fn save(&self, path: &Path) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }

    /// Characters revealed per animation tick at the current
    /// speed. Fast is effectively "the whole line, now".
    pub fn chars_per_tick(&self) -> usize {
        match self.text_speed {
            SPEED_SLOW => 1,
            SPEED_FAST => usize::MAX,
            _ => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let s = Settings::default();
        assert!(s.autosave && s.adult);
        assert_eq!(s.chars_per_tick(), 3);
    }

    #[test]
    fn round_trip_through_json() {
        let s = Settings {
            master: 25,
            text_speed: SPEED_SLOW,
            ..Settings::default()
        };
        let text = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.chars_per_tick(), 1);
    }

    #[test]
    fn settings_written_before_reduced_motion_load_as_off() {
        // A settings.json from before the S8 fix has no
        // reduced_motion key; it must load, with the field off.
        let text =
            r#"{"master":80,"bgm":70,"voice":80,"text_speed":1,"autosave":true,"adult":true}"#;
        let s: Settings = serde_json::from_str(text).unwrap();
        assert!(!s.reduced_motion);
        assert_eq!(s.master, 80);
    }

    #[test]
    fn a_missing_file_is_the_defaults() {
        let s = Settings::load(Path::new("/nonexistent/moondeep/settings.json"));
        assert_eq!(s, Settings::default());
    }
}
