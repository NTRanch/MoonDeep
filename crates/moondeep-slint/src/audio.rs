//! Audio cue plumbing — the adoption plan's T5 posture
//! (~/workspace/moondeep-torogao-adoption-20261126/PLAN.md
//! §1.8): torogao's runtime has **no audio path** tonight, so
//! MoonDeep's own-core build ships the cue **contract** wired
//! end to end, with silence behind it — honestly labelled,
//! never faked.
//!
//! The contract: the core state machine emits `Event`s; the
//! shell drains them after every verb and maps each to a
//! `Cue` at a named cue point, routed through a `Sink` with
//! the player's levels. Two sinks implement the contract:
//! [`SilentSink`], which records what it was asked to play
//! (a bounded log the options screen can show) and plays
//! nothing — the explicit headless/test sink — and the real
//! playback sink in [`crate::audio_playback`], bound by default
//! since festival phase 1 (gap G1) now that the samples
//! have landed. The shell binds one or the other; the core
//! neither knows nor cares which.
//!
//! A cue point names its sample here, with the estate's
//! identical-sample rule: one sample per cue point, hashed in
//! the record. The 29 non-voice samples landed 2026-11-27
//! (estate-produced on primo: torori DSP + deterministic
//! synthesis; hashes and measurements in
//! ~/workspace/moondeep-audio-20261127/ASSET-MANIFEST.md).
//! The two `Voice` cue points still name `None`: no admitted
//! Solenne voice exists and Umbra's candidate direction is
//! not admitted — voice stays a named gap, never faked.

use crate::logic::{Event, Speaker, Track};

/// One cue point in the game's soundscape.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    /// A scene (screen) was entered.
    SceneEnter,
    /// A clause entered the Ledger.
    Sign,
    /// A clause was refused.
    Veto,
    /// A clause graduated out of the Ledger.
    Strike,
    /// The day turned.
    DayTurn,
    /// A track's act was practised.
    Practice(Track),
    /// Lust was invested in a track.
    Invest(Track),
    /// A purification rite burned marks.
    Purify(Track),
    /// A fixation fired and took her turn.
    Fixation(Track),
    /// The vow broke.
    VowBreak,
    /// The vow held against a full Temptation.
    VowHold,
    /// The vow was sworn again.
    Resworn,
    /// She entered subspace.
    Subspace,
    /// A voice line was drawn.
    Voice(Speaker),
}

impl Cue {
    /// The sample this cue point plays: the file stem of its
    /// asset under `assets/audio/` — one per cue point, per
    /// the identical-sample rule. `None` only for `Voice`:
    /// no admitted voice exists yet (named gap, see the
    /// module doc).
    pub fn sample_id(self) -> Option<&'static str> {
        match self {
            Cue::SceneEnter => Some("bgm-scene-bed"),
            Cue::DayTurn => Some("bgm-day-turn"),
            Cue::Sign => Some("sfx-sign"),
            Cue::Veto => Some("sfx-veto"),
            Cue::Strike => Some("sfx-strike"),
            Cue::Practice(t) => Some(match t {
                Track::Dairy => "sfx-practice-dairy",
                Track::Slave => "sfx-practice-slave",
                Track::Brainwashed => "sfx-practice-brainwashed",
                Track::Bondage => "sfx-practice-bondage",
                Track::Breeding => "sfx-practice-breeding",
            }),
            Cue::Invest(t) => Some(match t {
                Track::Dairy => "sfx-invest-dairy",
                Track::Slave => "sfx-invest-slave",
                Track::Brainwashed => "sfx-invest-brainwashed",
                Track::Bondage => "sfx-invest-bondage",
                Track::Breeding => "sfx-invest-breeding",
            }),
            Cue::Purify(t) => Some(match t {
                Track::Dairy => "sfx-purify-dairy",
                Track::Slave => "sfx-purify-slave",
                Track::Brainwashed => "sfx-purify-brainwashed",
                Track::Bondage => "sfx-purify-bondage",
                Track::Breeding => "sfx-purify-breeding",
            }),
            Cue::Fixation(t) => Some(match t {
                Track::Dairy => "sfx-fixation-dairy",
                Track::Slave => "sfx-fixation-slave",
                Track::Brainwashed => "sfx-fixation-brainwashed",
                Track::Bondage => "sfx-fixation-bondage",
                Track::Breeding => "sfx-fixation-breeding",
            }),
            Cue::VowBreak => Some("sfx-vow-break"),
            Cue::VowHold => Some("sfx-vow-hold"),
            Cue::Resworn => Some("sfx-resworn"),
            Cue::Subspace => Some("sfx-subspace"),
            Cue::Voice(_) => None,
        }
    }

    /// The channel the cue rides: music, ambience, or voice —
    /// the three levels the options screen already stores.
    pub fn channel(self) -> Channel {
        match self {
            Cue::Voice(_) => Channel::Voice,
            Cue::SceneEnter | Cue::DayTurn => Channel::Bgm,
            _ => Channel::Sfx,
        }
    }
}

impl From<&Event> for Cue {
    fn from(event: &Event) -> Self {
        match event {
            Event::Signed { .. } => Cue::Sign,
            Event::Vetoed => Cue::Veto,
            Event::Struck => Cue::Strike,
            Event::Rested => Cue::DayTurn,
            Event::Practised(t) => Cue::Practice(*t),
            Event::Invested(t) => Cue::Invest(*t),
            Event::Purified(t) => Cue::Purify(*t),
            Event::Fixation(t) => Cue::Fixation(*t),
            Event::VowBroke => Cue::VowBreak,
            Event::VowHeld => Cue::VowHold,
            Event::Resworn => Cue::Resworn,
            Event::Subspace => Cue::Subspace,
            Event::Voice(s) => Cue::Voice(*s),
            // The campaign layer's events ride the cues
            // their fiction already owns: a swearing is a
            // signing, a dream is the scene's hold, a
            // chapter turn turns the day, a recompense is
            // her track's fixation weather, a lesson is her
            // path's practice, and an ending re-enters the
            // scene entire.
            Event::Joined(_) => Cue::Sign,
            Event::Dream(_) => Cue::Subspace,
            Event::ChapterAdvanced(_) => Cue::DayTurn,
            Event::Recompense(m) => Cue::Fixation(m.track()),
            Event::MemberAct(m) => Cue::Practice(m.track()),
            Event::Ending(_) => Cue::SceneEnter,
        }
    }
}

/// The mixer's channels — the options screen's three stored
/// volumes (BGM / SFX / Voice) plus the master.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel {
    /// Background music and scene beds.
    Bgm,
    /// Interface and event sounds.
    Sfx,
    /// Spoken lines.
    Voice,
}

/// Playback levels, 0.0–1.0 per channel, derived from the
/// player's stored volumes (0–100 in settings).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Levels {
    /// Master gain.
    pub master: f32,
    /// BGM gain.
    pub bgm: f32,
    /// SFX gain.
    pub sfx: f32,
    /// Voice gain.
    pub voice: f32,
}

impl Levels {
    /// The gain a cue would play at: master × its channel.
    pub fn gain_for(&self, cue: Cue) -> f32 {
        let channel = match cue.channel() {
            Channel::Bgm => self.bgm,
            Channel::Sfx => self.sfx,
            Channel::Voice => self.voice,
        };
        (self.master * channel).clamp(0.0, 1.0)
    }
}

/// Where cues go. Implemented by [`SilentSink`] (records,
/// plays nothing) and by the playback sink in
/// [`crate::audio_playback`] (plays on device); the shell neither
/// knows nor cares which sink is bound.
pub trait Sink {
    /// Offer one cue at the given levels.
    fn emit(&mut self, cue: Cue, levels: Levels);
}

/// The silent-safe default: records every cue it is offered
/// in a bounded log and plays nothing. The log is evidence —
/// the plumbing can be verified end to end (cue points fire,
/// levels route) without a sound ever being made.
#[derive(Default)]
pub struct SilentSink {
    heard: Vec<(Cue, f32)>,
    total: usize,
}

impl SilentSink {
    /// How many cues the log holds before the oldest fall off.
    pub const LOG_CAP: usize = 128;

    /// A fresh, silent sink.
    pub fn new() -> Self {
        Self::default()
    }

    /// The cues offered so far, oldest first, each with the
    /// gain it would have played at.
    pub fn heard(&self) -> &[(Cue, f32)] {
        &self.heard
    }

    /// How many cues have been offered in total this session
    /// (the log is capped; this count is not).
    pub fn total(&self) -> usize {
        self.total
    }
}

impl Sink for SilentSink {
    fn emit(&mut self, cue: Cue, levels: Levels) {
        let gain = levels.gain_for(cue);
        self.total += 1;
        self.heard.push((cue, gain));
        if self.heard.len() > Self::LOG_CAP {
            let excess = self.heard.len() - Self::LOG_CAP;
            self.heard.drain(..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels() -> Levels {
        Levels {
            master: 1.0,
            bgm: 0.8,
            sfx: 0.5,
            voice: 0.9,
        }
    }

    #[test]
    fn every_core_event_maps_to_a_cue() {
        let events = [
            Event::Signed { track: None },
            Event::Vetoed,
            Event::Struck,
            Event::Rested,
            Event::Practised(Track::Dairy),
            Event::Invested(Track::Slave),
            Event::Purified(Track::Bondage),
            Event::Fixation(Track::Breeding),
            Event::VowBroke,
            Event::VowHeld,
            Event::Resworn,
            Event::Subspace,
            Event::Voice(Speaker::Umbra),
        ];
        let cues: Vec<Cue> = events.iter().map(Cue::from).collect();
        assert_eq!(cues.len(), events.len());
        assert_eq!(cues[0], Cue::Sign);
        assert_eq!(cues[3], Cue::DayTurn);
        assert_eq!(cues[12], Cue::Voice(Speaker::Umbra));
    }

    #[test]
    fn gains_route_master_times_channel() {
        let l = levels();
        assert!((l.gain_for(Cue::Sign) - 0.5).abs() < f32::EPSILON);
        assert!((l.gain_for(Cue::SceneEnter) - 0.8).abs() < f32::EPSILON);
        assert!((l.gain_for(Cue::Voice(Speaker::Solenne)) - 0.9).abs() < f32::EPSILON);
        let muted = Levels { master: 0.0, ..l };
        assert_eq!(muted.gain_for(Cue::Sign), 0.0);
    }

    #[test]
    fn silent_sink_records_and_caps() {
        let mut sink = SilentSink::new();
        for _ in 0..(SilentSink::LOG_CAP + 10) {
            sink.emit(Cue::Sign, levels());
        }
        assert_eq!(sink.heard().len(), SilentSink::LOG_CAP);
        assert_eq!(sink.total(), SilentSink::LOG_CAP + 10);
        assert!(sink.heard().iter().all(|(c, _)| *c == Cue::Sign));
        // The non-voice samples landed 2026-11-27 (Owner
        // go-ahead, decision walk 06:41 PT): Sign names its
        // sample. This assertion previously pinned
        // `Cue::Sign.sample_id() == None` ("the gap is
        // structural"); it was updated deliberately with the
        // wiring, not silently — see the lane record at
        // ~/workspace/moondeep-audio-20261127/RECORD.md.
        assert_eq!(Cue::Sign.sample_id(), Some("sfx-sign"));
        // Voice still names no sample: no admitted voice
        // exists (named gap).
        assert_eq!(Cue::Voice(Speaker::Solenne).sample_id(), None);
        assert_eq!(Cue::Voice(Speaker::Umbra).sample_id(), None);
    }

    #[test]
    fn named_samples_exist_on_disk() {
        let tracks = [
            Track::Dairy,
            Track::Slave,
            Track::Brainwashed,
            Track::Bondage,
            Track::Breeding,
        ];
        let mut cues = vec![
            Cue::SceneEnter,
            Cue::DayTurn,
            Cue::Sign,
            Cue::Veto,
            Cue::Strike,
            Cue::VowBreak,
            Cue::VowHold,
            Cue::Resworn,
            Cue::Subspace,
        ];
        for t in tracks {
            cues.push(Cue::Practice(t));
            cues.push(Cue::Invest(t));
            cues.push(Cue::Purify(t));
            cues.push(Cue::Fixation(t));
        }
        assert_eq!(cues.len(), 29);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio");
        for cue in cues {
            let id = cue.sample_id().expect("non-voice cue must name a sample");
            let path = dir.join(format!("{id}.wav"));
            assert!(path.is_file(), "missing sample file for {cue:?}: {path:?}");
        }
    }
}
