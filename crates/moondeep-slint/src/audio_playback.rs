//! Real audio playback — the festival phase-1 gap G1 binding
//! (~/workspace/moondeep-festival-20261127/GAP-LIST.md §4):
//! a true sink behind the [`crate::audio::Sink`] contract,
//! so the cues the core already emits are *heard* on device
//! instead of only recorded.
//!
//! Shape: [`PlaybackSink`] resolves each cue through the
//! same `Cue::sample_id()` path the game already calls,
//! decodes the named sample from the embedded bank, and hands
//! the decoded PCM to a [`Backend`]. The production backend
//! is [`RodioBackend`] (rodio over cpal — ALSA/PipeWire on
//! desktop Linux, WASAPI on Windows, CoreAudio on macOS,
//! AAudio on Android: one dependency set, both targets of
//! the slice). Tests bind [`CaptureBackend`] instead, which
//! records the exact decoded PCM offered to the device, so
//! cue-to-sink routing is proven by instrumentation, never
//! by ear — the estate's audio-silence rule made structural
//! a second time: this code can be verified end to end on a
//! machine where no sound may be made.
//!
//! Failure posture, per the contract's spirit: playback is
//! decoration on the state machine, never a dependency of
//! it. A missing sample, an undecodable file, an absent
//! output device, or a stream failure degrades that cue —
//! and, for device failures, the whole sink — to silence.
//! Nothing here panics, and nothing here blocks: `emit`
//! returns after the cue is queued, not after it is heard.
//!
//! The bank is embedded (`include_bytes!`), not read from
//! disk: on Android the assets live inside the APK and the
//! filesystem path the desktop build sees does not exist,
//! so embedding is the one addressing scheme both targets
//! share. All 29 samples are WAV (the estate's own renders,
//! 48 kHz); the decoder is hound, and a non-WAV or corrupt
//! bank entry is a counted drop, not a crash.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rodio::Source;

use crate::audio::{Channel, Cue, Levels, Sink};

/// The embedded bytes of one named sample, or `None` if the
/// id names nothing in the bank. Ids are the file stems
/// `Cue::sample_id()` returns; the bank and the cue table
/// are kept in agreement by the tests below, which compare
/// every entry byte for byte against the asset on disk.
pub fn sample_bytes(id: &str) -> Option<&'static [u8]> {
    let bytes: &'static [u8] = match id {
        "bgm-scene-bed" => include_bytes!("../assets/audio/bgm-scene-bed.wav"),
        "bgm-day-turn" => include_bytes!("../assets/audio/bgm-day-turn.wav"),
        "sfx-sign" => include_bytes!("../assets/audio/sfx-sign.wav"),
        "sfx-veto" => include_bytes!("../assets/audio/sfx-veto.wav"),
        "sfx-strike" => include_bytes!("../assets/audio/sfx-strike.wav"),
        "sfx-vow-break" => include_bytes!("../assets/audio/sfx-vow-break.wav"),
        "sfx-vow-hold" => include_bytes!("../assets/audio/sfx-vow-hold.wav"),
        "sfx-resworn" => include_bytes!("../assets/audio/sfx-resworn.wav"),
        "sfx-subspace" => include_bytes!("../assets/audio/sfx-subspace.wav"),
        "sfx-practice-dairy" => include_bytes!("../assets/audio/sfx-practice-dairy.wav"),
        "sfx-practice-slave" => include_bytes!("../assets/audio/sfx-practice-slave.wav"),
        "sfx-practice-brainwashed" => {
            include_bytes!("../assets/audio/sfx-practice-brainwashed.wav")
        }
        "sfx-practice-bondage" => include_bytes!("../assets/audio/sfx-practice-bondage.wav"),
        "sfx-practice-breeding" => {
            include_bytes!("../assets/audio/sfx-practice-breeding.wav")
        }
        "sfx-invest-dairy" => include_bytes!("../assets/audio/sfx-invest-dairy.wav"),
        "sfx-invest-slave" => include_bytes!("../assets/audio/sfx-invest-slave.wav"),
        "sfx-invest-brainwashed" => {
            include_bytes!("../assets/audio/sfx-invest-brainwashed.wav")
        }
        "sfx-invest-bondage" => include_bytes!("../assets/audio/sfx-invest-bondage.wav"),
        "sfx-invest-breeding" => include_bytes!("../assets/audio/sfx-invest-breeding.wav"),
        "sfx-purify-dairy" => include_bytes!("../assets/audio/sfx-purify-dairy.wav"),
        "sfx-purify-slave" => include_bytes!("../assets/audio/sfx-purify-slave.wav"),
        "sfx-purify-brainwashed" => {
            include_bytes!("../assets/audio/sfx-purify-brainwashed.wav")
        }
        "sfx-purify-bondage" => include_bytes!("../assets/audio/sfx-purify-bondage.wav"),
        "sfx-purify-breeding" => include_bytes!("../assets/audio/sfx-purify-breeding.wav"),
        "sfx-fixation-dairy" => include_bytes!("../assets/audio/sfx-fixation-dairy.wav"),
        "sfx-fixation-slave" => include_bytes!("../assets/audio/sfx-fixation-slave.wav"),
        "sfx-fixation-brainwashed" => {
            include_bytes!("../assets/audio/sfx-fixation-brainwashed.wav")
        }
        "sfx-fixation-bondage" => {
            include_bytes!("../assets/audio/sfx-fixation-bondage.wav")
        }
        "sfx-fixation-breeding" => {
            include_bytes!("../assets/audio/sfx-fixation-breeding.wav")
        }
        _ => return None,
    };
    Some(bytes)
}

/// A decoded sample: interleaved f32 PCM in −1.0..1.0, plus
/// a hash of the *source* PCM (the exact integer samples in
/// the file, before float conversion) so a routing proof can
/// name the asset by its content, not its filename.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoded {
    /// Channel count of the source file.
    pub channels: u16,
    /// Sample rate of the source file, Hz.
    pub sample_rate: u32,
    /// Interleaved samples, normalised to −1.0..1.0.
    pub samples: Vec<f32>,
    /// FNV-1a hash over channels, rate, and every source
    /// sample — stable across runs and builds.
    pub pcm_hash: u64,
}

impl Decoded {
    /// Whole frames (one sample per channel) in the buffer.
    pub fn frames(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.samples.len() / self.channels as usize
        }
    }
}

/// FNV-1a 64, fed field by field. Small and dependency-free
/// on purpose: the hash is evidence, and evidence should not
/// need a crate to reproduce.
struct PcmHash(u64);

impl PcmHash {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn byte(&mut self, b: u8) {
        self.0 ^= u64::from(b);
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }
    fn word(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.byte(b);
        }
    }
    fn finish(self) -> u64 {
        self.0
    }
}

/// Decode one WAV asset. Errors are data, not panics: the
/// caller counts them as drops.
pub fn decode_wav(bytes: &[u8]) -> Result<Decoded, String> {
    let mut reader =
        hound::WavReader::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err(format!("degenerate WAV spec: {spec:?}"));
    }
    let mut hash = PcmHash::new();
    hash.word(u64::from(spec.channels));
    hash.word(u64::from(spec.sample_rate));
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            if !(1..=32).contains(&spec.bits_per_sample) {
                return Err(format!("unsupported WAV depth: {}", spec.bits_per_sample));
            }
            // 2^(bits−1) as f64 so the 32-bit case stays exact.
            let scale = (1.0f64 / ((1u64 << (spec.bits_per_sample - 1)) as f64)) as f32;
            let mut out = Vec::new();
            for s in reader.samples::<i32>() {
                let v = s.map_err(|e| e.to_string())?;
                hash.word(v as i64 as u64);
                out.push(v as f32 * scale);
            }
            out
        }
        hound::SampleFormat::Float => {
            let mut out = Vec::new();
            for s in reader.samples::<f32>() {
                let v = s.map_err(|e| e.to_string())?;
                hash.word(u64::from(v.to_bits()));
                out.push(v);
            }
            out
        }
    };
    if samples.is_empty() {
        return Err("WAV carries no samples".to_string());
    }
    Ok(Decoded {
        channels: spec.channels,
        sample_rate: spec.sample_rate,
        samples,
        pcm_hash: hash.finish(),
    })
}

/// Where decoded PCM goes. The production implementation
/// drives an output device; the test implementation records.
/// One method, no callbacks: `emit` stays synchronous and
/// the failure surface stays in the return value.
pub trait Backend {
    /// Queue one decoded sample on its channel at `gain`.
    /// BGM cues pass `looping` and replace whatever BGM is
    /// currently playing (a scene has one bed at a time);
    /// other channels layer. An `Err` is a device failure:
    /// the sink degrades to silence and does not retry.
    fn play(
        &mut self,
        channel: Channel,
        decoded: &Decoded,
        gain: f32,
        looping: bool,
    ) -> Result<(), String>;
}

/// The production backend: rodio players over the default
/// output device, one per channel so BGM replacement never
/// cuts an SFX tail.
pub struct RodioBackend {
    // Held for the stream's lifetime; dropping it closes
    // the device. Never read after construction.
    _device: rodio::MixerDeviceSink,
    bgm: rodio::Player,
    sfx: rodio::Player,
    voice: rodio::Player,
    stream_failed: Arc<AtomicBool>,
}

impl RodioBackend {
    /// Open the default output device. `Err` names why no
    /// device could be bound (headless host, no audio
    /// hardware, busy device) — the caller degrades.
    pub fn open() -> Result<Self, String> {
        let stream_failed = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stream_failed);
        let device = rodio::DeviceSinkBuilder::from_default_device()
            .map_err(|e| format!("no default output device: {e}"))?
            .with_error_callback(move |_err| {
                flag.store(true, Ordering::SeqCst);
            })
            .open_stream()
            .map_err(|e| format!("output stream failed to open: {e}"))?;
        let mixer = device.mixer();
        Ok(Self {
            bgm: rodio::Player::connect_new(mixer),
            sfx: rodio::Player::connect_new(mixer),
            voice: rodio::Player::connect_new(mixer),
            _device: device,
            stream_failed,
        })
    }
}

impl Backend for RodioBackend {
    fn play(
        &mut self,
        channel: Channel,
        decoded: &Decoded,
        gain: f32,
        looping: bool,
    ) -> Result<(), String> {
        if self.stream_failed.load(Ordering::SeqCst) {
            return Err("output stream failed".to_string());
        }
        // decode_wav already refuses zero channels / rate;
        // the NonZero wrap is rodio's spelling of the same
        // invariant, mapped to the failure return, not a panic.
        let channels = std::num::NonZero::new(decoded.channels)
            .ok_or_else(|| "zero-channel sample".to_string())?;
        let sample_rate = std::num::NonZero::new(decoded.sample_rate)
            .ok_or_else(|| "zero-rate sample".to_string())?;
        let source =
            rodio::buffer::SamplesBuffer::new(channels, sample_rate, decoded.samples.clone());
        let player = match channel {
            Channel::Bgm => &self.bgm,
            Channel::Sfx => &self.sfx,
            Channel::Voice => &self.voice,
        };
        if looping {
            player.clear();
            player.append(source.repeat_infinite().amplify(gain));
        } else {
            player.append(source.amplify(gain));
        }
        Ok(())
    }
}

/// One cue the sink actually handed to its backend — the
/// playback twin of `SilentSink`'s heard log. The PCM hash
/// and frame count are the routing evidence: they name the
/// asset by content at the moment it reached the backend.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    /// The sample that was played.
    pub sample_id: &'static str,
    /// The channel it played on.
    pub channel: Channel,
    /// The gain it was offered at (master × channel).
    pub gain: f32,
    /// Whether it loops (BGM beds do; nothing else does).
    pub looping: bool,
    /// Frames of PCM handed to the backend.
    pub frames: usize,
    /// Content hash of that PCM (see [`Decoded::pcm_hash`]).
    pub pcm_hash: u64,
}

/// The real sink: cues resolve through `Cue::sample_id()`,
/// decode from the embedded bank, and queue on the backend.
/// Every failure mode is a counter, and the counters are
/// the audit trail — a build whose audio silently died is
/// distinguishable from a build that was never asked.
pub struct PlaybackSink<B: Backend> {
    backend: Option<B>,
    open_error: Option<String>,
    played: Vec<Played>,
    total: usize,
    skipped_no_sample: usize,
    dropped_unknown: usize,
    dropped_undecodable: usize,
    failed: usize,
}

impl<B: Backend> PlaybackSink<B> {
    /// How many played entries the evidence log holds
    /// before the oldest fall off (the count is uncapped).
    pub const LOG_CAP: usize = 128;

    /// A sink over a working backend.
    pub fn with_backend(backend: B) -> Self {
        Self {
            backend: Some(backend),
            open_error: None,
            played: Vec::new(),
            total: 0,
            skipped_no_sample: 0,
            dropped_unknown: 0,
            dropped_undecodable: 0,
            failed: 0,
        }
    }

    /// A sink whose backend never opened (no device): every
    /// cue is counted as failed and nothing is heard. This
    /// is the graceful-degradation state, not an error path.
    pub fn without_backend(open_error: String) -> Self {
        Self {
            backend: None,
            open_error: Some(open_error),
            played: Vec::new(),
            total: 0,
            skipped_no_sample: 0,
            dropped_unknown: 0,
            dropped_undecodable: 0,
            failed: 0,
        }
    }

    /// Why the backend is absent, if it is.
    pub fn open_error(&self) -> Option<&str> {
        self.open_error.as_deref()
    }

    /// The cues that reached the backend, oldest first.
    pub fn played(&self) -> &[Played] {
        &self.played
    }

    /// Cues offered in total this session.
    pub fn total(&self) -> usize {
        self.total
    }

    /// Cues skipped because they name no sample (the Voice
    /// cue points — the named, admitted gap).
    pub fn skipped_no_sample(&self) -> usize {
        self.skipped_no_sample
    }

    /// Cues dropped because their sample id is not in the
    /// bank (a cue-table/bank disagreement — a bug, counted
    /// so it is visible rather than silent).
    pub fn dropped_unknown(&self) -> usize {
        self.dropped_unknown
    }

    /// Cues dropped because their bank entry did not decode.
    pub fn dropped_undecodable(&self) -> usize {
        self.dropped_undecodable
    }

    /// Cues lost to the device: no backend, or a backend
    /// that failed (and was retired) mid-session.
    pub fn failed(&self) -> usize {
        self.failed
    }

    /// Route one named sample. Split from `emit` so the
    /// failure paths can be driven directly in tests.
    fn route(&mut self, sample_id: &'static str, channel: Channel, gain: f32) {
        let Some(bytes) = sample_bytes(sample_id) else {
            self.dropped_unknown += 1;
            return;
        };
        self.play_bytes(sample_id, channel, gain, bytes);
    }

    /// Decode and hand one sample's bytes to the backend.
    fn play_bytes(&mut self, sample_id: &'static str, channel: Channel, gain: f32, bytes: &[u8]) {
        let decoded = match decode_wav(bytes) {
            Ok(d) => d,
            Err(_) => {
                self.dropped_undecodable += 1;
                return;
            }
        };
        let Some(backend) = self.backend.as_mut() else {
            self.failed += 1;
            return;
        };
        let looping = channel == Channel::Bgm;
        match backend.play(channel, &decoded, gain, looping) {
            Ok(()) => {
                self.played.push(Played {
                    sample_id,
                    channel,
                    gain,
                    looping,
                    frames: decoded.frames(),
                    pcm_hash: decoded.pcm_hash,
                });
                if self.played.len() > Self::LOG_CAP {
                    let excess = self.played.len() - Self::LOG_CAP;
                    self.played.drain(..excess);
                }
            }
            Err(_) => {
                // A failed device does not recover by being
                // asked again; retire it and stay silent.
                self.failed += 1;
                self.backend = None;
            }
        }
    }
}

impl PlaybackSink<RodioBackend> {
    /// Open the production sink: the rodio backend over the
    /// default device, or the degraded no-device sink with
    /// the reason recorded. Never fails — silence is a
    /// valid outcome, an absent game is not.
    pub fn open() -> Self {
        match RodioBackend::open() {
            Ok(backend) => Self::with_backend(backend),
            Err(e) => Self::without_backend(e),
        }
    }
}

impl<B: Backend> Sink for PlaybackSink<B> {
    fn emit(&mut self, cue: Cue, levels: Levels) {
        self.total += 1;
        let Some(sample_id) = cue.sample_id() else {
            self.skipped_no_sample += 1;
            return;
        };
        let gain = levels.gain_for(cue);
        self.route(sample_id, cue.channel(), gain);
    }
}

/// A backend that records instead of playing: the exact
/// decoded PCM each cue would have sent to the device,
/// captured as (channel, gain, looping, frames, hash).
/// This is the instrument the routing tests assert on, and
/// it doubles as a headless evidence backend.
#[derive(Default)]
pub struct CaptureBackend {
    /// Every play offered, in order.
    pub captured: Vec<Captured>,
}

/// One captured play: the identity of what would have been
/// heard, without a sound being made.
#[derive(Clone, Debug, PartialEq)]
pub struct Captured {
    /// Channel the play was offered on.
    pub channel: Channel,
    /// Gain it was offered at.
    pub gain: f32,
    /// Whether it was offered as a loop.
    pub looping: bool,
    /// Frames of PCM offered.
    pub frames: usize,
    /// Content hash of the PCM offered.
    pub pcm_hash: u64,
}

impl CaptureBackend {
    /// A fresh capture backend.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Backend for CaptureBackend {
    fn play(
        &mut self,
        channel: Channel,
        decoded: &Decoded,
        gain: f32,
        looping: bool,
    ) -> Result<(), String> {
        self.captured.push(Captured {
            channel,
            gain,
            looping,
            frames: decoded.frames(),
            pcm_hash: decoded.pcm_hash,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::{Speaker, Track};

    fn levels() -> Levels {
        Levels {
            master: 1.0,
            bgm: 0.8,
            sfx: 0.5,
            voice: 0.9,
        }
    }

    fn all_cues() -> Vec<Cue> {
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
        cues
    }

    // ---- validation ----

    #[test]
    fn bank_matches_the_assets_on_disk_byte_for_byte() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio");
        let cues = all_cues();
        assert_eq!(cues.len(), 29);
        for cue in cues {
            let id = cue.sample_id().expect("non-voice cue names a sample");
            let embedded = sample_bytes(id).expect("bank must carry every named sample");
            let on_disk =
                std::fs::read(dir.join(format!("{id}.wav"))).expect("asset file must exist");
            assert_eq!(
                embedded,
                &on_disk[..],
                "embedded bank entry for {id} differs from the asset on disk"
            );
        }
    }

    #[test]
    fn cue_reaches_backend_as_the_exact_decoded_asset() {
        let mut sink = PlaybackSink::with_backend(CaptureBackend::new());
        sink.emit(Cue::Sign, levels());
        // The evidence log and the backend agree: one play.
        assert_eq!(sink.played().len(), 1);
        let played = &sink.played()[0];
        assert_eq!(played.sample_id, "sfx-sign");
        assert_eq!(played.channel, Channel::Sfx);
        assert!((played.gain - 0.5).abs() < f32::EPSILON);
        assert!(!played.looping);
        // Sample-accurate identity: the PCM handed to the
        // backend decodes from the asset file itself.
        let expected = decode_wav(sample_bytes("sfx-sign").unwrap()).unwrap();
        assert_eq!(played.frames, expected.frames());
        assert_eq!(played.pcm_hash, expected.pcm_hash);
        assert!(played.frames > 0);
    }

    #[test]
    fn every_cue_routes_and_bgm_loops() {
        let mut sink = PlaybackSink::with_backend(CaptureBackend::new());
        for cue in all_cues() {
            sink.emit(cue, levels());
        }
        assert_eq!(sink.total(), 29);
        assert_eq!(sink.played().len(), 29);
        assert_eq!(sink.dropped_unknown(), 0);
        assert_eq!(sink.dropped_undecodable(), 0);
        assert_eq!(sink.failed(), 0);
        for played in sink.played() {
            assert_eq!(played.looping, played.channel == Channel::Bgm, "{played:?}");
            assert!(played.frames > 0, "{played:?}");
        }
        // The two BGM cues head the log, in emit order.
        assert_eq!(sink.played()[0].sample_id, "bgm-scene-bed");
        assert_eq!(sink.played()[1].sample_id, "bgm-day-turn");
    }

    #[test]
    fn voice_cues_are_a_counted_noop() {
        let mut sink = PlaybackSink::with_backend(CaptureBackend::new());
        sink.emit(Cue::Voice(Speaker::Umbra), levels());
        sink.emit(Cue::Voice(Speaker::Solenne), levels());
        assert_eq!(sink.total(), 2);
        assert_eq!(sink.skipped_no_sample(), 2);
        assert!(sink.played().is_empty());
    }

    // ---- adversarial ----

    #[test]
    fn unknown_sample_id_drops_without_touching_the_backend() {
        let mut sink = PlaybackSink::with_backend(CaptureBackend::new());
        sink.route("sfx-no-such-sample", Channel::Sfx, 0.5);
        assert_eq!(sink.dropped_unknown(), 1);
        assert!(sink.played().is_empty());
        assert_eq!(sink.failed(), 0);
    }

    #[test]
    fn corrupt_sample_drops_without_touching_the_backend() {
        let mut sink = PlaybackSink::with_backend(CaptureBackend::new());
        sink.play_bytes("sfx-sign", Channel::Sfx, 0.5, b"not a wav at all");
        sink.play_bytes("sfx-sign", Channel::Sfx, 0.5, &[]);
        assert_eq!(sink.dropped_undecodable(), 2);
        assert!(sink.played().is_empty());
        // And decode itself reports, never panics.
        assert!(decode_wav(b"RIFF").is_err());
        assert!(decode_wav(&[0u8; 64]).is_err());
    }

    struct FailingBackend;

    impl Backend for FailingBackend {
        fn play(
            &mut self,
            _channel: Channel,
            _decoded: &Decoded,
            _gain: f32,
            _looping: bool,
        ) -> Result<(), String> {
            Err("device on fire".to_string())
        }
    }

    #[test]
    fn backend_failure_degrades_to_silence_and_stays_there() {
        let mut sink = PlaybackSink::with_backend(FailingBackend);
        sink.emit(Cue::Sign, levels());
        sink.emit(Cue::Veto, levels());
        sink.emit(Cue::Strike, levels());
        // First failure retires the backend; later cues are
        // counted as failed without another device attempt,
        // and nothing ever panics or plays.
        assert_eq!(sink.failed(), 3);
        assert!(sink.played().is_empty());
        assert_eq!(sink.total(), 3);
    }

    #[test]
    fn absent_device_is_silence_not_a_crash() {
        let mut sink: PlaybackSink<CaptureBackend> =
            PlaybackSink::without_backend("no default output device".to_string());
        assert_eq!(sink.open_error(), Some("no default output device"));
        sink.emit(Cue::Sign, levels());
        assert_eq!(sink.failed(), 1);
        assert!(sink.played().is_empty());
    }

    /// Manual gate, not a CI test: opens the real default
    /// device and queues one cue. Run it only where the
    /// audio-silence rule is satisfied by the device itself
    /// (primo's null sink), with `pactl` confirming no
    /// physical-sink stream appears:
    /// `cargo test real_backend -- --ignored --nocapture`.
    #[test]
    #[ignore = "opens the real output device; manual null-sink verification only"]
    fn real_backend_opens_and_routes_one_cue() {
        let mut sink = PlaybackSink::open();
        assert!(
            sink.open_error().is_none(),
            "device open failed: {:?}",
            sink.open_error()
        );
        sink.emit(Cue::Sign, levels());
        assert_eq!(sink.played().len(), 1);
        assert_eq!(sink.failed(), 0);
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}
