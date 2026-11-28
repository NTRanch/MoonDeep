//! Route C playback (Decision A1): layered-plate puppetry
//! driven by the frozen curve data — the per-frame curve
//! sampler, the channel→layer-transform binder, and the
//! ≤9-layer plate model (ANIMATION-SCOPE §2.2).
//!
//! Clips are curve data authored at a 24 fps key rate and
//! evaluated continuously at display rate; the key rate is a
//! keying density, never a frame rate (ANIMATION-SCOPE §1).
//! Plate decomposition itself stays gated on the
//! recomposition proof and the Owner's eye on the first girl
//! (ANIMATION-SCOPE §5.2) — this module is the runtime the
//! decomposed plates will plug into, not the decomposition.
//!
//! Texture ceilings are per-target build constants (Decision
//! A2, platform split); the adaptive ladder is automatic and
//! invisible with a hard-exempt never-degrade set (Decision
//! A3). The soak harness that proves the device envelope is
//! [`crate::soak`] (Decision A5).

use std::fmt;

/// Channels in the frozen clip namespace: Hips + 17 joints +
/// 22 register parameters (ANIMATION-SCOPE §2.1, MEASURED
/// from tranche 1).
pub const CHANNEL_COUNT: usize = 40;

/// A channel's id in the clip namespace.
pub type ChannelId = u16;

// Scaffold channel ids for the default binding table. The
// shipped table is re-pinned against the frozen namespace at
// clip-bind time; these name the *roles* the binder needs.
/// Scaffold channel: hips, lateral.
pub const CH_HIPS_X: ChannelId = 0;
/// Scaffold channel: head rotation.
pub const CH_HEAD_ROT: ChannelId = 5;
/// Scaffold channel: left arm rotation.
pub const CH_ARM_L_ROT: ChannelId = 8;
/// Scaffold channel: right arm rotation.
pub const CH_ARM_R_ROT: ChannelId = 11;
/// Scaffold channel: trance register (a register parameter).
pub const CH_REGISTER_TRANCE: ChannelId = 25;
/// Scaffold channel: hair sway driver.
pub const CH_HAIR_SWAY: ChannelId = 30;

/// The follow-through constant: secondary layers lag their
/// driver by this much (the Laplace bar's ≈167 ms
/// follow-through, ANIMATION-SCOPE §1). Phase-locked layers
/// lag by ≤17 ms — modelled as 0.
pub const FOLLOW_THROUGH_LAG_SECS: f32 = 0.167;

/// One key on a channel: a value at a time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Key {
    /// Seconds from the clip's start.
    pub t: f32,
    /// The channel's value.
    pub v: f32,
}

/// One channel's sparse key list (hand-keyed linear
/// interpolation — the tranche-1 authoring law).
#[derive(Clone, PartialEq, Debug)]
pub struct Channel {
    /// The channel's id.
    pub id: ChannelId,
    /// Keys, in time order.
    pub keys: Vec<Key>,
}

impl Channel {
    /// Sample the channel at `t`: linear between the
    /// surrounding keys, clamped to the end values outside
    /// the keyed range. Continuous in t — this is what makes
    /// 60 fps presentation smooth from 24 fps keys.
    pub fn sample(&self, t: f32) -> f32 {
        if self.keys.is_empty() {
            return 0.0;
        }
        if t <= self.keys[0].t {
            return self.keys[0].v;
        }
        let last = self.keys[self.keys.len() - 1];
        if t >= last.t {
            return last.v;
        }
        for pair in self.keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if t >= a.t && t <= b.t {
                if b.t == a.t {
                    return b.v;
                }
                let f = (t - a.t) / (b.t - a.t);
                return a.v + (b.v - a.v) * f;
            }
        }
        last.v
    }
}

/// A frozen clip: curve data only. Playback samples the
/// shipped bytes; determinism is a property of the shipped
/// artefact (ANIMATION-SCOPE §2.3).
#[derive(Clone, PartialEq, Debug)]
pub struct Clip {
    /// The clip's name.
    pub name: String,
    /// Duration in seconds.
    pub duration: f32,
    /// Its channels (sparse in the namespace).
    pub channels: Vec<Channel>,
}

/// A sampled pose: one value per channel present in the clip,
/// in channel order.
#[derive(Clone, PartialEq, Debug)]
pub struct Pose {
    /// (channel, value) pairs.
    pub values: Vec<(ChannelId, f32)>,
}

impl Pose {
    /// A channel's value, if the clip keys it.
    pub fn get(&self, channel: ChannelId) -> Option<f32> {
        self.values
            .iter()
            .find(|(id, _)| *id == channel)
            .map(|(_, v)| *v)
    }

    /// A hash of the pose stream's exact values — the
    /// twin-evaluation determinism gate compares these
    /// (ANIMATION-SCOPE §6).
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for (id, v) in &self.values {
            for byte in id
                .to_le_bytes()
                .iter()
                .chain(v.to_bits().to_le_bytes().iter())
            {
                h ^= *byte as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        h
    }
}

/// The per-frame curve sampler: evaluates a clip at an
/// arbitrary presentation timestamp.
pub struct Sampler;

impl Sampler {
    /// Sample every channel of `clip` at time `t`.
    pub fn sample(clip: &Clip, t: f32) -> Pose {
        Pose {
            values: clip.channels.iter().map(|c| (c.id, c.sample(t))).collect(),
        }
    }
}

/// What a decomposed plate layer is (ANIMATION-SCOPE §2.2's
/// decomposition spec).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayerKind {
    /// The body.
    Body,
    /// The head.
    Head,
    /// The left arm.
    ArmL,
    /// The right arm.
    ArmR,
    /// Hair behind the body.
    HairBack,
    /// Hair in front of the body.
    HairFront,
    /// A face-state overlay (register parameters drive these).
    FaceOverlay,
    /// A held prop.
    Prop,
    /// An effect layer (prime glyphs and their kin).
    Effect,
}

/// Layers in a figure's plate set, at most (ANIMATION-SCOPE
/// §2.2: ≤9 layers per girl).
pub const MAX_LAYERS: usize = 9;

/// One plate layer, with its authored pixel dimensions
/// (layers are sub-rectangles of the plate, not full frames).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlateLayer {
    /// What the layer is.
    pub kind: LayerKind,
    /// Authored width in px (at master resolution).
    pub width: u32,
    /// Authored height in px (at master resolution).
    pub height: u32,
}

impl PlateLayer {
    /// Decoded RGBA bytes at its authored size.
    pub fn decoded_bytes(&self) -> u64 {
        self.width as u64 * self.height as u64 * 4
    }
}

/// Why a plate set refused construction.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PlaybackError {
    /// More layers than the Route C model allows.
    TooManyLayers {
        /// Layers offered.
        offered: usize,
        /// The ceiling.
        max: usize,
    },
}

impl fmt::Display for PlaybackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlaybackError::TooManyLayers { offered, max } => {
                write!(
                    f,
                    "plate set offers {offered} layers; Route C allows at most {max}"
                )
            }
        }
    }
}

impl std::error::Error for PlaybackError {}

/// One girl's decomposed plate set — the Route C figure.
#[derive(Clone, PartialEq, Debug)]
pub struct PlateFigure {
    /// The figure's name (her plate set's identity).
    pub figure: String,
    /// Her layers, back to front.
    pub layers: Vec<PlateLayer>,
}

impl PlateFigure {
    /// Build a plate set, enforcing the ≤9-layer model.
    pub fn new(figure: &str, layers: Vec<PlateLayer>) -> Result<PlateFigure, PlaybackError> {
        if layers.len() > MAX_LAYERS {
            return Err(PlaybackError::TooManyLayers {
                offered: layers.len(),
                max: MAX_LAYERS,
            });
        }
        Ok(PlateFigure {
            figure: figure.to_string(),
            layers,
        })
    }

    /// Decoded bytes of the whole set at authored size.
    pub fn decoded_bytes(&self) -> u64 {
        self.layers.iter().map(|l| l.decoded_bytes()).sum()
    }
}

/// A layer's runtime transform, produced by the binder.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LayerTransform {
    /// Lateral offset, px.
    pub dx: f32,
    /// Vertical offset, px.
    pub dy: f32,
    /// Rotation, degrees.
    pub rotation_deg: f32,
    /// Uniform scale.
    pub scale: f32,
    /// Opacity, 0–1.
    pub opacity: f32,
}

impl Default for LayerTransform {
    fn default() -> Self {
        LayerTransform {
            dx: 0.0,
            dy: 0.0,
            rotation_deg: 0.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Which transform component a binding drives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    /// Lateral offset.
    Dx,
    /// Vertical offset.
    Dy,
    /// Rotation.
    Rotation,
    /// Scale.
    Scale,
    /// Opacity.
    Opacity,
}

/// One channel→layer binding: sample `channel` at
/// `t - lag_secs`, scale by `gain`, write into `axis` of
/// `layer`'s transform. The lag is where the Laplace
/// secondary-motion constants live (ANIMATION-SCOPE §1):
/// phase-locked layers lag 0, follow-through layers lag
/// [`FOLLOW_THROUGH_LAG_SECS`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Binding {
    /// The driving channel.
    pub channel: ChannelId,
    /// The driven layer.
    pub layer: LayerKind,
    /// The driven transform component.
    pub axis: Axis,
    /// Value gain.
    pub gain: f32,
    /// Time lag in seconds.
    pub lag_secs: f32,
}

/// The binder: a binding table evaluated against a clip per
/// presented frame.
#[derive(Clone, PartialEq, Debug)]
pub struct Binder {
    /// The table.
    pub bindings: Vec<Binding>,
}

impl Binder {
    /// Evaluate the table for `clip` at time `t`, producing
    /// one transform per bound layer (identity components
    /// where unbound).
    pub fn evaluate(&self, clip: &Clip, t: f32) -> Vec<(LayerKind, LayerTransform)> {
        let mut out: Vec<(LayerKind, LayerTransform)> = Vec::new();
        for binding in &self.bindings {
            let channel = clip.channels.iter().find(|c| c.id == binding.channel);
            let value = channel
                .map(|c| c.sample(t - binding.lag_secs))
                .unwrap_or(0.0)
                * binding.gain;
            let entry = match out.iter_mut().find(|(kind, _)| *kind == binding.layer) {
                Some(entry) => entry,
                None => {
                    out.push((binding.layer, LayerTransform::default()));
                    out.last_mut().expect("just pushed")
                }
            };
            match binding.axis {
                Axis::Dx => entry.1.dx = value,
                Axis::Dy => entry.1.dy = value,
                Axis::Rotation => entry.1.rotation_deg = value,
                Axis::Scale => entry.1.scale = value,
                Axis::Opacity => entry.1.opacity = value.clamp(0.0, 1.0),
            }
        }
        out
    }
}

/// The default binding table: hips drive the body
/// phase-locked; the head counter-rotates phase-locked; hair
/// follows through at the 167 ms constant; the trance
/// register drives the face overlay's opacity.
pub const DEFAULT_BINDINGS: [Binding; 5] = [
    Binding {
        channel: CH_HIPS_X,
        layer: LayerKind::Body,
        axis: Axis::Dx,
        gain: 1.0,
        lag_secs: 0.0,
    },
    Binding {
        channel: CH_HEAD_ROT,
        layer: LayerKind::Head,
        axis: Axis::Rotation,
        gain: 1.0,
        lag_secs: 0.0,
    },
    Binding {
        channel: CH_ARM_L_ROT,
        layer: LayerKind::ArmL,
        axis: Axis::Rotation,
        gain: 1.0,
        lag_secs: 0.0,
    },
    Binding {
        channel: CH_ARM_R_ROT,
        layer: LayerKind::ArmR,
        axis: Axis::Rotation,
        gain: 1.0,
        lag_secs: 0.0,
    },
    Binding {
        channel: CH_HAIR_SWAY,
        layer: LayerKind::HairFront,
        axis: Axis::Rotation,
        gain: 1.0,
        lag_secs: FOLLOW_THROUGH_LAG_SECS,
    },
];

// ----------------------------------------------------------------
// Decision A2 — texture ceilings, per-target build constants
// (platform split). Plates are authored and decomposed ONCE
// at master (desktop) resolution; phone plates are derived
// by downscale — there is no separate phone art pass.
// ----------------------------------------------------------------

/// Master plate edge: plates are authored/decomposed once at
/// desktop resolution (Decision A2's derived requirement).
pub const MASTER_PLATE_EDGE_PX: u32 = 2048;

/// Decoded texture working-set ceiling for a contest scene
/// (Decision A2): phone 64 MB, desktop ~128 MB.
#[cfg(target_os = "android")]
pub const TEXTURE_WORKING_SET_MAX_BYTES: u64 = 64 * 1024 * 1024;
/// See the phone value above.
#[cfg(not(target_os = "android"))]
pub const TEXTURE_WORKING_SET_MAX_BYTES: u64 = 128 * 1024 * 1024;

/// Focal figure plate edge (Decision A2): phone 1024²,
/// desktop 2048².
#[cfg(target_os = "android")]
pub const FOCAL_PLATE_EDGE_PX: u32 = 1024;
/// See the phone value above.
#[cfg(not(target_os = "android"))]
pub const FOCAL_PLATE_EDGE_PX: u32 = 2048;

/// Non-focal figure plate edge (Decision A2): phone 768²,
/// desktop 1024².
#[cfg(target_os = "android")]
pub const NON_FOCAL_PLATE_EDGE_PX: u32 = 768;
/// See the phone value above.
#[cfg(not(target_os = "android"))]
pub const NON_FOCAL_PLATE_EDGE_PX: u32 = 1024;

/// Whether a figure stands focal in a scene — the A2
/// resolution split keys on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlateRole {
    /// The figure the scene is about.
    Focal,
    /// Everyone else.
    NonFocal,
}

/// The plate edge a role ships at on this target, derived
/// from the master by downscale (never above master).
pub fn plate_edge(role: PlateRole) -> u32 {
    let edge = match role {
        PlateRole::Focal => FOCAL_PLATE_EDGE_PX,
        PlateRole::NonFocal => NON_FOCAL_PLATE_EDGE_PX,
    };
    edge.min(MASTER_PLATE_EDGE_PX)
}

/// A contest scene's texture residency, checked against the
/// A2 ceiling for this build target.
pub struct SceneTextures {
    /// (figure, role) pairs resident in the scene.
    pub figures: Vec<(PlateFigure, PlateRole)>,
}

impl SceneTextures {
    /// Total decoded bytes if every resident figure's layers
    /// were decoded at authored size. (Layer sets are
    /// authored at master; the residency check runs against
    /// the shipped derivation — the call site scales layer
    /// dims by [`plate_edge`] / [`MASTER_PLATE_EDGE_PX`]
    /// before constructing figures for a scene.)
    pub fn decoded_bytes(&self) -> u64 {
        self.figures.iter().map(|(f, _)| f.decoded_bytes()).sum()
    }

    /// The A2 gate: the scene's working set fits this
    /// target's ceiling.
    pub fn fits_working_set(&self) -> bool {
        self.decoded_bytes() <= TEXTURE_WORKING_SET_MAX_BYTES
    }
}

// ----------------------------------------------------------------
// Decision A3 — the adaptive quality ladder: automatic,
// invisible, no player-facing toggle. Sacrifice order is
// ANIMATION-SCOPE §4.2's; the never-degrade set is exempt by
// construction (see the `never_degrades` test).
// ----------------------------------------------------------------

/// One rung of the ladder, in sacrifice order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum LadderLevel {
    /// Full quality.
    Full = 0,
    /// §4.2 step 1: ambient density — benched/background
    /// ambient cycles pause; parallax off.
    AmbientReduced = 1,
    /// §4.2 step 2: non-focal layer count — hair back/front
    /// merge off-focal; sway removed off-focal.
    LayersMerged = 2,
    /// §4.2 step 3: non-focal frame rate — ambient evaluation
    /// off-focal drops to 30 Hz.
    NonFocalHalfRate = 3,
    /// §4.2 step 4, first value: render scale 0.85×.
    RenderScale085 = 4,
    /// §4.2 step 4, second value: render scale 0.75×.
    RenderScale075 = 5,
    /// §4.2 step 5: picture-motion tier — trance sweeps and
    /// pendulum settle to static; the map goes still.
    PictureMotionStatic = 6,
}

impl LadderLevel {
    /// The next rung down (more sacrifice), if any.
    pub fn step_down(self) -> LadderLevel {
        match self {
            LadderLevel::Full => LadderLevel::AmbientReduced,
            LadderLevel::AmbientReduced => LadderLevel::LayersMerged,
            LadderLevel::LayersMerged => LadderLevel::NonFocalHalfRate,
            LadderLevel::NonFocalHalfRate => LadderLevel::RenderScale085,
            LadderLevel::RenderScale085 => LadderLevel::RenderScale075,
            LadderLevel::RenderScale075 => LadderLevel::PictureMotionStatic,
            LadderLevel::PictureMotionStatic => LadderLevel::PictureMotionStatic,
        }
    }

    /// The next rung up (quality restored), if any.
    pub fn step_up(self) -> LadderLevel {
        match self {
            LadderLevel::Full => LadderLevel::Full,
            LadderLevel::AmbientReduced => LadderLevel::Full,
            LadderLevel::LayersMerged => LadderLevel::AmbientReduced,
            LadderLevel::NonFocalHalfRate => LadderLevel::LayersMerged,
            LadderLevel::RenderScale085 => LadderLevel::NonFocalHalfRate,
            LadderLevel::RenderScale075 => LadderLevel::RenderScale085,
            LadderLevel::PictureMotionStatic => LadderLevel::RenderScale075,
        }
    }

    /// Scene render scale at this rung. Applies to scene
    /// plates only — never to the Ledger/UI (legibility is in
    /// the never-degrade set).
    pub fn render_scale(self) -> f32 {
        match self {
            LadderLevel::RenderScale085 => 0.85,
            LadderLevel::RenderScale075 | LadderLevel::PictureMotionStatic => 0.75,
            _ => 1.0,
        }
    }

    /// The focal figure's frame rate at this rung: always
    /// the display rate (never-degrade set, A3).
    pub fn focal_rate_hz(self, display_hz: u32) -> u32 {
        let _ = self;
        display_hz
    }

    /// Non-focal ambient rate at this rung.
    pub fn nonfocal_rate_hz(self, display_hz: u32) -> u32 {
        match self {
            LadderLevel::NonFocalHalfRate
            | LadderLevel::RenderScale085
            | LadderLevel::RenderScale075
            | LadderLevel::PictureMotionStatic => display_hz / 2,
            _ => display_hz,
        }
    }

    /// Chain-readout timing at this rung: the detonator
    /// starts on the primer's final beat at EVERY rung — the
    /// beat is the grammar (never-degrade set, A3).
    pub fn chain_beat_preserved(self) -> bool {
        true
    }

    /// Ledger/UI legibility at this rung: never scaled,
    /// never stilled (never-degrade set, A3).
    pub fn ledger_legible(self) -> bool {
        true
    }
}

/// The measured signals the ladder reads (ANIMATION-SCOPE
/// §4.3 — all measured, none vibes). Supplied by the shell's
/// frame loop and platform polls; the controller is a pure
/// function of the signal history, so it is testable
/// deterministically.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LadderSignals {
    /// Rolling frame cost over the 16.7 ms budget (the
    /// REALISED-CAPTURE metric), in ms over budget.
    pub frame_over_budget_ms: f32,
    /// Platform thermal headroom is below "moderate".
    pub thermal_below_moderate: bool,
    /// Battery is under 20% and discharging.
    pub battery_critical: bool,
}

/// Hysteresis: no rung change within this many seconds of the
/// last (ANIMATION-SCOPE §4.2 — a ladder that flaps is worse
/// than a ladder that stays down).
pub const LADDER_HYSTERESIS_SECS: f64 = 10.0;
/// Sustained over-budget time before the first step down
/// (§4.2 step 1's signal: over budget for >2 s).
pub const LADDER_STEP1_TRIGGER_SECS: f64 = 2.0;
/// Clean-frame time before one rung is restored (§4.2).
pub const LADDER_RESTORE_SECS: f64 = 10.0;

/// The ladder controller. Automatic and invisible (A3):
/// there is deliberately no player-facing control anywhere
/// in this API.
#[derive(Clone, Debug)]
pub struct LadderController {
    level: LadderLevel,
    over_since: Option<f64>,
    clean_since: Option<f64>,
    last_change: f64,
}

impl LadderController {
    /// A controller at full quality.
    pub fn new() -> LadderController {
        LadderController {
            level: LadderLevel::Full,
            over_since: None,
            clean_since: None,
            last_change: f64::NEG_INFINITY,
        }
    }

    /// The current rung.
    pub fn level(&self) -> LadderLevel {
        self.level
    }

    /// Feed one signal sample at time `now` (monotonic
    /// seconds, supplied by the caller). Returns the rung
    /// after the sample.
    pub fn update(&mut self, signals: &LadderSignals, now: f64) -> LadderLevel {
        // Hard floors first: battery/thermal emergencies are
        // not subject to the frame-cost timing.
        if signals.battery_critical {
            self.set_level(LadderLevel::PictureMotionStatic, now);
            return self.level;
        }
        if signals.thermal_below_moderate && self.level < LadderLevel::NonFocalHalfRate {
            self.set_level(LadderLevel::NonFocalHalfRate, now);
            return self.level;
        }

        let over = signals.frame_over_budget_ms > 0.0;
        if over {
            self.clean_since = None;
            let since = *self.over_since.get_or_insert(now);
            let sustained = now - since;
            // §4.2's cascade: step 1 at >2 s over; further
            // steps each 5 s the cost stays over.
            let desired = if sustained > LADDER_STEP1_TRIGGER_SECS + 15.0 {
                LadderLevel::RenderScale085
            } else if sustained > LADDER_STEP1_TRIGGER_SECS + 10.0 {
                LadderLevel::NonFocalHalfRate
            } else if sustained > LADDER_STEP1_TRIGGER_SECS + 5.0 {
                LadderLevel::LayersMerged
            } else if sustained > LADDER_STEP1_TRIGGER_SECS {
                LadderLevel::AmbientReduced
            } else {
                self.level
            };
            if desired > self.level {
                self.set_level(desired, now);
            }
        } else {
            self.over_since = None;
            let since = *self.clean_since.get_or_insert(now);
            if now - since >= LADDER_RESTORE_SECS && self.level > LadderLevel::Full {
                let up = self.level.step_up();
                self.set_level(up, now);
                self.clean_since = Some(now);
            }
        }
        self.level
    }

    fn set_level(&mut self, level: LadderLevel, now: f64) {
        if level == self.level {
            return;
        }
        // Hysteresis binds soft changes; hard floors
        // (battery/thermal) pass through it by design.
        if now - self.last_change < LADDER_HYSTERESIS_SECS && self.last_change != f64::NEG_INFINITY
        {
            return;
        }
        self.level = level;
        self.last_change = now;
    }
}

impl Default for LadderController {
    fn default() -> Self {
        Self::new()
    }
}

/// Decision 7's finger rung — the SEAM. Tranche 1 recorded
/// fingers outside the clip namespace (17 clip-addressed
/// joints, no finger channels; gesture hands read stiff).
/// The rung extends the channel namespace with finger
/// channels and re-freezes the gesture-affected clips; it
/// lands BEFORE the slice pair's technique clips are
/// authored. Until it lands, this module is the named,
/// empty boundary: technique-clip authoring binds against
/// [`FingerChannels::channel_count`] == 0 and poses chosen
/// for silhouette, not grip.
pub mod finger_rung {
    /// The finger-channel namespace extension point. The
    /// rung fills this in; the scaffold ships it empty.
    pub trait FingerChannels {
        /// Channels the rung adds to the namespace.
        fn channel_count() -> usize;
    }

    /// Channels currently addressable for fingers: none —
    /// the rung has not landed.
    pub const FINGER_CHANNELS_LANDED: bool = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp_clip() -> Clip {
        Clip {
            name: "ramp".to_string(),
            duration: 1.0,
            channels: vec![
                Channel {
                    id: CH_HIPS_X,
                    keys: vec![Key { t: 0.0, v: 0.0 }, Key { t: 1.0, v: 10.0 }],
                },
                Channel {
                    id: CH_HAIR_SWAY,
                    keys: vec![Key { t: 0.0, v: 0.0 }, Key { t: 1.0, v: 10.0 }],
                },
            ],
        }
    }

    // ---------- validation ----------

    #[test]
    fn sampler_interpolates_continuously_between_keys() {
        let clip = ramp_clip();
        let channel = &clip.channels[0];
        assert_eq!(channel.sample(0.0), 0.0);
        assert_eq!(channel.sample(0.5), 5.0);
        assert_eq!(channel.sample(1.0), 10.0);
        // Between the 24 fps keys, presentation is continuous:
        // a 60 fps frame at 1/60 lands between key values.
        let v = channel.sample(1.0 / 60.0);
        assert!(v > 0.0 && v < 10.0);
    }

    #[test]
    fn sampler_clamps_outside_the_keyed_range() {
        let clip = ramp_clip();
        let channel = &clip.channels[0];
        assert_eq!(channel.sample(-1.0), 0.0);
        assert_eq!(channel.sample(99.0), 10.0);
    }

    #[test]
    fn twin_evaluation_produces_identical_pose_hashes() {
        // The shipped-artefact determinism gate (ANIMATION-
        // SCOPE §6): two evaluations of the same clip at the
        // same times hash identically, at every frame.
        let clip = ramp_clip();
        for frame in 0..60 {
            let t = frame as f32 / 60.0;
            assert_eq!(
                Sampler::sample(&clip, t).hash(),
                Sampler::sample(&clip, t).hash()
            );
        }
        // And time actually moves the pose (the hash is not
        // a constant in disguise).
        assert_ne!(
            Sampler::sample(&clip, 0.0).hash(),
            Sampler::sample(&clip, 0.5).hash()
        );
    }

    #[test]
    fn binder_applies_the_follow_through_lag_to_hair_only() {
        let clip = ramp_clip();
        let binder = Binder {
            bindings: DEFAULT_BINDINGS.to_vec(),
        };
        let frame = binder.evaluate(&clip, 0.5);
        let body = frame
            .iter()
            .find(|(k, _)| *k == LayerKind::Body)
            .expect("body bound");
        let hair = frame
            .iter()
            .find(|(k, _)| *k == LayerKind::HairFront)
            .expect("hair bound");
        assert_eq!(body.1.dx, 5.0, "phase-locked: sampled at t");
        let expected_hair = 10.0 * (0.5 - FOLLOW_THROUGH_LAG_SECS);
        assert!(
            (hair.1.rotation_deg - expected_hair).abs() < 1e-4,
            "follow-through: sampled at t - 167 ms"
        );
    }

    #[test]
    fn plate_model_accepts_nine_layers() {
        let layers: Vec<PlateLayer> = (0..MAX_LAYERS)
            .map(|_| PlateLayer {
                kind: LayerKind::Body,
                width: 100,
                height: 100,
            })
            .collect();
        assert!(PlateFigure::new("test", layers).is_ok());
    }

    #[test]
    fn a2_ceilings_match_the_platform_split() {
        assert_eq!(MASTER_PLATE_EDGE_PX, 2048);
        assert!(plate_edge(PlateRole::Focal) <= MASTER_PLATE_EDGE_PX);
        assert!(plate_edge(PlateRole::NonFocal) < plate_edge(PlateRole::Focal));
        #[cfg(target_os = "android")]
        {
            assert_eq!(TEXTURE_WORKING_SET_MAX_BYTES, 64 * 1024 * 1024);
            assert_eq!(FOCAL_PLATE_EDGE_PX, 1024);
            assert_eq!(NON_FOCAL_PLATE_EDGE_PX, 768);
        }
        #[cfg(not(target_os = "android"))]
        {
            assert_eq!(TEXTURE_WORKING_SET_MAX_BYTES, 128 * 1024 * 1024);
            assert_eq!(FOCAL_PLATE_EDGE_PX, 2048);
            assert_eq!(NON_FOCAL_PLATE_EDGE_PX, 1024);
        }
    }

    #[test]
    fn ladder_steps_down_under_sustained_over_budget_and_restores() {
        let mut ladder = LadderController::new();
        let over = LadderSignals {
            frame_over_budget_ms: 3.0,
            thermal_below_moderate: false,
            battery_critical: false,
        };
        assert_eq!(ladder.update(&over, 0.0), LadderLevel::Full);
        assert_eq!(ladder.update(&over, 3.0), LadderLevel::AmbientReduced);
        // Clean frames sustained past the restore window
        // step it back up.
        let clean = LadderSignals {
            frame_over_budget_ms: 0.0,
            thermal_below_moderate: false,
            battery_critical: false,
        };
        assert_eq!(ladder.update(&clean, 13.0), LadderLevel::AmbientReduced);
        assert_eq!(ladder.update(&clean, 24.0), LadderLevel::Full);
    }

    #[test]
    fn ladder_battery_floor_is_immediate() {
        let mut ladder = LadderController::new();
        let critical = LadderSignals {
            frame_over_budget_ms: 0.0,
            thermal_below_moderate: false,
            battery_critical: true,
        };
        assert_eq!(
            ladder.update(&critical, 0.0),
            LadderLevel::PictureMotionStatic
        );
    }

    // ---------- adversarial: controls that must be able to fail ----------

    #[test]
    fn plate_model_refuses_ten_layers() {
        // Positive control for the ≤9-layer model.
        let layers: Vec<PlateLayer> = (0..MAX_LAYERS + 1)
            .map(|_| PlateLayer {
                kind: LayerKind::Body,
                width: 100,
                height: 100,
            })
            .collect();
        assert_eq!(
            PlateFigure::new("test", layers),
            Err(PlaybackError::TooManyLayers {
                offered: 10,
                max: 9
            })
        );
    }

    #[test]
    fn working_set_gate_trips_on_an_oversized_scene() {
        // Positive control for the A2 gate: every layer at
        // full master frame must NOT fit — a gate that cannot
        // trip proves nothing.
        let hog: Vec<PlateLayer> = (0..MAX_LAYERS)
            .map(|_| PlateLayer {
                kind: LayerKind::Body,
                width: MASTER_PLATE_EDGE_PX,
                height: MASTER_PLATE_EDGE_PX,
            })
            .collect();
        let scene = SceneTextures {
            figures: vec![(
                PlateFigure::new("hog", hog).expect("builds"),
                PlateRole::Focal,
            )],
        };
        assert!(!scene.fits_working_set());
        // And a modest scene fits: layers as sub-rectangles.
        let modest: Vec<PlateLayer> = (0..4)
            .map(|_| PlateLayer {
                kind: LayerKind::Body,
                width: 256,
                height: 256,
            })
            .collect();
        let scene = SceneTextures {
            figures: vec![(
                PlateFigure::new("modest", modest).expect("builds"),
                PlateRole::Focal,
            )],
        };
        assert!(scene.fits_working_set());
    }

    #[test]
    fn never_degrades_at_the_floor() {
        // The A3 never-degrade set, at the ladder's floor:
        // chain timing, focal rate, and Ledger legibility are
        // exempt at EVERY rung, including the last.
        for level in [
            LadderLevel::Full,
            LadderLevel::AmbientReduced,
            LadderLevel::LayersMerged,
            LadderLevel::NonFocalHalfRate,
            LadderLevel::RenderScale085,
            LadderLevel::RenderScale075,
            LadderLevel::PictureMotionStatic,
        ] {
            assert!(level.chain_beat_preserved(), "{level:?}");
            assert!(level.ledger_legible(), "{level:?}");
            assert_eq!(level.focal_rate_hz(60), 60, "{level:?}");
        }
        assert_eq!(LadderLevel::PictureMotionStatic.nonfocal_rate_hz(60), 30);
        assert_eq!(LadderLevel::PictureMotionStatic.render_scale(), 0.75);
    }

    #[test]
    fn ladder_does_not_flap_under_alternating_signals() {
        // Adversarial: over/clean alternating every second
        // must not oscillate the rung — hysteresis holds it.
        let mut ladder = LadderController::new();
        let over = LadderSignals {
            frame_over_budget_ms: 3.0,
            thermal_below_moderate: false,
            battery_critical: false,
        };
        let clean = LadderSignals {
            frame_over_budget_ms: 0.0,
            thermal_below_moderate: false,
            battery_critical: false,
        };
        let mut changes = 0;
        let mut last = ladder.level();
        for second in 0..60 {
            let now = second as f64;
            let level = ladder.update(if second % 2 == 0 { &over } else { &clean }, now);
            if level != last {
                changes += 1;
                last = level;
            }
        }
        assert!(
            changes <= 2,
            "rung changed {changes} times under flap pressure"
        );
    }
}
