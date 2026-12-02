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
    /// The left upper arm (shoulder + arm bones).
    UArmL,
    /// The right upper arm.
    UArmR,
    /// The left forearm + hand (forearm, hand, fingers).
    FarmL,
    /// The right forearm + hand.
    FarmR,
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
    /// A scene's decoded plate bytes exceed the target's A2
    /// working-set ceiling (production budget gate).
    SceneOverBudget {
        /// Measured decoded bytes.
        bytes: u64,
        /// The target's ceiling.
        ceiling: u64,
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
            PlaybackError::SceneOverBudget { bytes, ceiling } => {
                write!(
                    f,
                    "scene plates decode to {bytes} bytes; the A2 ceiling is {ceiling}"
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
        layer: LayerKind::UArmL,
        axis: Axis::Rotation,
        gain: 1.0,
        lag_secs: 0.0,
    },
    Binding {
        channel: CH_ARM_R_ROT,
        layer: LayerKind::UArmR,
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

// ================================================================
// Production wiring — the admitted tranche-1 clips (2026-11-27,
// Descent playback lane). The scaffold above is the Route C
// model; this section is the shipped artefact: the eight clips
// the Owner admitted on 2026-11-27 (Solenne 19:27 PT, Wrenna
// 19:28 PT; ~/workspace/moondeep-animation-tranche1-20261127/
// RECORD.md), their plate geometry measured from the LIP-cured
// rigs, and the performer that turns frozen curve data into
// per-frame plate transforms.
//
// Admission is fail-closed and hash-bound: a clip enters the
// library only if its embedded freeze hash is in the admitted
// set AND its file bytes hash to the admitted digest AND it
// names the admitted rig. The struck greeting_wave v1 is
// refused by name (by hash) before any other check can pass
// it. Canon pin (sha256 of the eight freeze hashes,
// Solenne-then-Wrenna in RECORD order):
// a1eb772a3c59c8f6a7afae8421ce57abead79b2e631089f4890140f26e86fc26
//
// Amendment (2026-11-28): greeting_wave v3 (freeze
// c70eda0e...) was admitted by Owner ruling (2026-11-28
// 14:17 PT), superseding v2 (freeze 431041b3...) in the
// admitted set; the pin above is the current set's pin.
// The tranche-1 pin was
// 71a58c984ae615cbe828dcc146c1504581c90f5cb77cfb64b908ce1b6c171079.
// v2's file is retained in the library, unembedded (see
// the greeting_wave entry in ADMITTED_CLIPS).
// ================================================================

/// Minimal SHA-256 (FIPS 180-4), in-crate so the build stays
/// hermetic — the crate's dependency set does not grow for a
/// digest check.
pub mod sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    /// The SHA-256 digest of `data`, lowercase hex.
    pub fn digest_hex(data: &[u8]) -> String {
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let bit_len = (data.len() as u64).wrapping_mul(8);
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.chunks_exact(64) {
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    chunk[4 * i],
                    chunk[4 * i + 1],
                    chunk[4 * i + 2],
                    chunk[4 * i + 3],
                ]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
                (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        let mut out = String::with_capacity(64);
        for word in h {
            out.push_str(&format!("{word:08x}"));
        }
        out
    }
}

/// The canon pin: sha256 of the admitted clips' freeze
/// hashes concatenated in tranche-RECORD order (Solenne's
/// four, then Wrenna's four). Recorded before this lane wrote
/// any code; the `canon_pin_matches_the_admitted_set` test
/// re-derives it from [`ADMITTED_CLIPS`]. Re-derived
/// 2026-11-28 for the greeting_wave v3 admission (the
/// tranche-1 pin was
/// 71a58c984ae615cbe828dcc146c1504581c90f5cb77cfb64b908ce1b6c171079).
/// Amendment (2026-12-01, pour-in stream 2, Owner
/// gap-fix authorization 20:42 PT): fifteen tranche-1
/// clips admitted — Petra's three, Sable's four, Tamsin's
/// four (idle/blink at their live v2 freezes, swap-in of
/// 2026-11-28), Vesper's four, all Owner-admitted
/// 2026-11-27 — appended in cast order after the twelve;
/// their plate sets were decomposed from the LIP-cured
/// rigs by the descent-playback pipeline of record, so
/// every admitted clip now has a performer. The pin above
/// is the twenty-seven-clip set's pin; the twelve-clip
/// pin 1074e6db39f14fb855b3d48a453b101766d64f41667b67bc53f6fe0c013d3657
/// is superseded.
/// Amendment (2026-12-01, interaction tranche 1, Owner
/// builds-on-spec order): four INT-III clips admitted
/// (solenne/int_iii_base, solenne/int_iii_scene,
/// wrenna/int_iii_ride, wrenna/int_iii_scene), appended to
/// the set in that order; the pin above is the twelve-clip
/// set's pin. The twelve-clip pin supersedes the
/// eight-clip pin
/// a1eb772a3c59c8f6a7afae8421ce57abead79b2e631089f4890140f26e86fc26
/// (interaction tranche 1 amendment, below).
pub const CANON_PIN: &str = "d7c365f054d7c437c1c953ef490ff39a2828d851b9980b8ee56b1bd572603c04";

/// The rig every admitted clip names (the LIP-cured template's
/// clip-side identity hash, embedded in all eight files).
pub const ADMITTED_RIG_SHA256: &str =
    "eac603ddfa583dbc49bfae1279cf103b42db0770f96dcc33ba51c04fc2c66bfb";

/// The struck greeting_wave v1 freeze hash. A clip carrying
/// it is refused by name — it is the lane's standing positive
/// control for the admission gate.
pub const STRUCK_GREETING_WAVE_V1_FREEZE: &str =
    "42ed68bb4bb4d03df716a22539e4bb39952b9cdfa3ce4466b2a1558212e3d875";

/// One admitted clip: identity, freeze hash, and the sha256
/// of its frozen file bytes, all from the tranche-1 RECORD.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AdmittedClip {
    /// Girl key (lowercase, as in the clip name).
    pub girl: &'static str,
    /// Clip key (as in the clip name).
    pub clip: &'static str,
    /// The clip's embedded freeze hash.
    pub freeze_sha256: &'static str,
    /// sha256 of the frozen file's bytes.
    pub file_sha256: &'static str,
}

/// The admitted set — only these twenty-seven clips may
/// enter the library. Everything else is refused as
/// unadmitted.
pub const ADMITTED_CLIPS: [AdmittedClip; 27] = [
    AdmittedClip {
        girl: "solenne",
        clip: "idle_breath",
        freeze_sha256: "253ac4edae4e616d5dcd11cb166998028a04a593bddb0495fddffa02095c2b51",
        file_sha256: "e0146f7e27f2be3240ba3c3e365e674de3bbb40dc2f46d9699cc7afc597a7e5f",
    },
    AdmittedClip {
        girl: "solenne",
        clip: "blink_look",
        freeze_sha256: "ec55139fe2fe5cd77bb9d973eeea6bb7dc844670ca46b0df14f1d7ef104cbf30",
        file_sha256: "a317d2b858dce0168bff8e87b9960d3a3380f99daa70e893e6c0da21448c2227",
    },
    AdmittedClip {
        girl: "solenne",
        clip: "mouth_patterns",
        freeze_sha256: "db3065e2f2e2c84a17e807264f035fd62a6ad3dbd25d84750d513858e3d98985",
        file_sha256: "3f893db7db640eac53f254ec58c20f24141395c12484d8b2958c6d87403e4010",
    },
    AdmittedClip {
        girl: "solenne",
        clip: "vow_of_the_guard",
        freeze_sha256: "b1b52207d729fc0aa529a02b1d5a93f34b8aff6056c3e0fd336252404022d65c",
        file_sha256: "8edbe0923e972fe285cf842eff60f91f4f2d724972347e25945a0e4a62f39794",
    },
    AdmittedClip {
        girl: "wrenna",
        clip: "idle_breath",
        freeze_sha256: "f8d31004645c3fc92a48860f6f0865b9c3abc985d62258a402c1990bfa75402d",
        file_sha256: "d0fa85ad89feef40984ae395c03dedc237f67ef79759f23b8b974352060f9f87",
    },
    AdmittedClip {
        girl: "wrenna",
        clip: "blink_look",
        freeze_sha256: "0cbce1239f088d224b66b2f3c3413c668534c66e01dc64ca47dd09cb6e74fdcd",
        file_sha256: "8a116b8b3c2c86dcc9f0cb6e5c456a4330b1bfe0c3a495c29ea4b69ff07b02f5",
    },
    AdmittedClip {
        girl: "wrenna",
        clip: "mouth_patterns",
        freeze_sha256: "afdc6541d1184315fc4bed3680f04c4ff12d453d198da6e8aaebae69f0401833",
        file_sha256: "44f5070fdd0cf6d628c80bc83b99b79a81278955643f2a51a82230719df91612",
    },
    // greeting_wave v3, admitted 2026-11-28 (Owner ruling
    // 14:17 PT). Supersedes v2 (admitted 2026-11-27): freeze
    // 431041b3c0878f06208c586e9f47f409151ef5399463e6267615c8b8fca18477,
    // file sha256
    // da525416e1b975e6fc05f3d238ca1eed4ac01ed5e898e18993aeffeda60010a3,
    // retained in the library at
    // assets/clips/moondeep_wrenna_greeting_wave.source.json,
    // no longer embedded.
    AdmittedClip {
        girl: "wrenna",
        clip: "greeting_wave",
        freeze_sha256: "c70eda0ebb4bd917fd84473f73da8fc7e87804e826bb91de8807d494a8c58ab9",
        file_sha256: "b74e41fb284726e447ffdf3cc5284b77e86813df2de1989f35141a34a621e45c",
    },
    // INT-III interaction tranche 1 (2026-12-01): the Rider
    // loop + governed scene per performer, authored under
    // moondeep-interaction-standard/1 S1-2 and admitted via
    // this same freeze-hash path (Owner builds-on-spec
    // order, 2026-12-01 09:38 PT). Template INT-III freeze
    // 7232794ad7f806c67e66688d9530c070ea6278bcd105b232ff87d2392b802e91.
    AdmittedClip {
        girl: "solenne",
        clip: "int_iii_base",
        freeze_sha256: "feb0f7c57e1d84d2b35242e8480b22d9caf15b17894f5221b80f23ac177830df",
        file_sha256: "889ed34a5876acd7d9116d86bb7d7d3a5daf388637c2d7204c8a2f826cdc0104",
    },
    AdmittedClip {
        girl: "solenne",
        clip: "int_iii_scene",
        freeze_sha256: "0e2c8c7f1464c49036d3d11af53b3760f5133acb5fc1c423c2a42573f88d2635",
        file_sha256: "fe11d8df3ffa0d66e28215503c45a7d9df00ffbdd51944ecd78dd9532f53c4c6",
    },
    AdmittedClip {
        girl: "wrenna",
        clip: "int_iii_ride",
        freeze_sha256: "c6717165de34052f06c329e31c7358b3fd532b9656d348472557057acedb3670",
        file_sha256: "832eb1dfd0eb7bcd21e954bf20b39bc6a753e0360c7c450d8c79177b8bb81bc8",
    },
    AdmittedClip {
        girl: "wrenna",
        clip: "int_iii_scene",
        freeze_sha256: "208ab263cf7ed6689128406429d866e7e3f69bbecdb6ad6172b40ce82ff8d8d2",
        file_sha256: "385d8f84c3034b31affbd80238b62b38920bccc9b811b581722910fff6f0666f",
    },
    AdmittedClip {
        girl: "petra",
        clip: "idle_breath",
        freeze_sha256: "75fd2b1f5c7f596ae331a174b6f1f9dc42e71afb468a0412f3d17ff755f19909",
        file_sha256: "89a35e54ee0faf2b3bf817f73060e8539129df7f3cf13f04233bc6af5409cb47",
    },
    AdmittedClip {
        girl: "petra",
        clip: "blink_look",
        freeze_sha256: "da6774199b9cc43c4c860d3a8d13bbf1d4c05cbf05523d765736122f24c13171",
        file_sha256: "c4080dcdeef68c088aafc88897edc6eecb09e4799f366c540b27c2a50daf3b7d",
    },
    AdmittedClip {
        girl: "petra",
        clip: "mouth_patterns",
        freeze_sha256: "fce3d25db1b424d4ad72f54893ff0e6da02889eb7e9d95bac4899a478443d5d4",
        file_sha256: "49096c563b49b040335faf46c09aa0767a9d09e16045b796177e3f3cdad0f441",
    },
    AdmittedClip {
        girl: "sable",
        clip: "idle_breath",
        freeze_sha256: "8671a8d68090686af6a209647852b7e35dc26e53671a7ed8f09982b742ce7158",
        file_sha256: "6dbca5fd5a1a07977fb88fc587ee53265fd5034b07b421f9025d34f41d7f8de8",
    },
    AdmittedClip {
        girl: "sable",
        clip: "blink_look",
        freeze_sha256: "0404706ed6eb6ba68b969d8f9be7d271b1bd75123d5c51aae99c0f61513af758",
        file_sha256: "8654b6fb6dd20bfa9a6172efc19976f650dfc12f6a2825193ededc1ef1a59765",
    },
    AdmittedClip {
        girl: "sable",
        clip: "mouth_patterns",
        freeze_sha256: "ea614175714f14e3e1346c53131625a1197006a3c7cd6582f8015725bb0087c0",
        file_sha256: "1bed4f55762233fbc8f2ddf112b8f63a7c6effe7db0f9ab6bb7f4971450bf55a",
    },
    AdmittedClip {
        girl: "sable",
        clip: "cantors_laugh",
        freeze_sha256: "543287c9b97dd80b1c3f3808f180db1a6bc374ac7373d941bbb5b93b35a25ad6",
        file_sha256: "11cad2916fad32bed3fa97d1aaa9d7dc0118ae40fa9652c7c34581dddd078dc9",
    },
    AdmittedClip {
        girl: "tamsin",
        clip: "idle_breath",
        freeze_sha256: "d9db703218312c88ae39b1fe642f164e303b48aeeb32bb5f9cf182d0f9e98a98",
        file_sha256: "b2b983bd63f713a9571048f0836496ee6289f9cdbe2795fca92e33a0494c110f",
    },
    AdmittedClip {
        girl: "tamsin",
        clip: "blink_look",
        freeze_sha256: "39c34fbcd691281f9d9f8a566fc2e6acaa06b945607761903f9c866f5a082d86",
        file_sha256: "2fb7a02f166426ac046f23d4e6385bbaf3389fd49e663055be398dca1dcd1bb1",
    },
    AdmittedClip {
        girl: "tamsin",
        clip: "mouth_patterns",
        freeze_sha256: "b769245f0107df52dcce04c601222b06eae3e3e6f3c1a3ae77d2c6848dca317c",
        file_sha256: "92991f5e37b7c72f742511852be6486e3960bdb7a713eb5ecd6011de06e9db3a",
    },
    AdmittedClip {
        girl: "tamsin",
        clip: "wardens_nod",
        freeze_sha256: "4ed40ebb51698b55a79439ea2bd7e3bb623ef3ec7c4c3e39b5aee6cc952b6d93",
        file_sha256: "223ac559c243de8c43e7e850b34e3dcc31be42d7d06d701aa23f3c1761b3419c",
    },
    AdmittedClip {
        girl: "vesper",
        clip: "idle_breath",
        freeze_sha256: "7b49001e70154a30b69bdb1b392604884c9a76ce2fe955327533aaa2c614f86e",
        file_sha256: "e6ca470e648f4df86d799a22012cdf9f49f1ceddc8447efda57becc686ad5fb2",
    },
    AdmittedClip {
        girl: "vesper",
        clip: "blink_look",
        freeze_sha256: "406fc47d6bbcc7d6b1bfcdc8f84c80f141780afb1d861e5772ad1585eb01a112",
        file_sha256: "de6ec0b68167e0d2c62b27463a059ec50ea152db1cb840c124bf68236f7b61ca",
    },
    AdmittedClip {
        girl: "vesper",
        clip: "mouth_patterns",
        freeze_sha256: "043533aeb5a2e84a2d52bfe309983ca0ac01fb7617b8c651e4e367ca9e034a7e",
        file_sha256: "008423a2cae42bc8e30aff79cb563528c767369620f3ef3bed5359541b4df500",
    },
    AdmittedClip {
        girl: "vesper",
        clip: "rite_salute",
        freeze_sha256: "53a040c03b3e1668e9698cbc5f0f21637a71d7775f97a3c97a17a46bfc08baee",
        file_sha256: "0e1aecd23f28f2dbb4f239fbcf44a7c0433276670ee1ef1cc98bf1e4abd12fb5",
    },
];

/// Why a clip refused admission to the library.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LoadError {
    /// The bytes are not JSON, or not the clip format.
    WrongFormat(String),
    /// The freeze block (or its hash) is absent.
    MissingFreeze,
    /// The clip is the struck greeting_wave v1, refused by
    /// hash before any other check could pass it.
    Struck {
        /// The struck freeze hash found.
        freeze_sha256: String,
    },
    /// A well-formed frozen clip that is not in the admitted
    /// set (another girl's clip, a future tranche, a forgery
    /// with an unknown freeze hash).
    Unadmitted {
        /// The clip's declared name.
        name: String,
        /// The clip's freeze hash.
        freeze_sha256: String,
    },
    /// The freeze hash is admitted but the file bytes do not
    /// hash to the admitted digest — the curve data was
    /// altered after freezing.
    DigestMismatch {
        /// The admitted digest.
        expected: String,
        /// The digest of the bytes offered.
        actual: String,
    },
    /// The clip names a rig other than the admitted one.
    RigMismatch {
        /// The rig hash the clip names.
        rig: String,
    },
    /// The clip's structure is malformed (channel shapes,
    /// key values, ranges).
    Malformed(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::WrongFormat(why) => write!(f, "not a torogao-motion-clip/2: {why}"),
            LoadError::MissingFreeze => write!(f, "clip carries no freeze hash"),
            LoadError::Struck { freeze_sha256 } => write!(
                f,
                "clip freeze {freeze_sha256} is STRUCK (greeting_wave v1) and is refused"
            ),
            LoadError::Unadmitted {
                name,
                freeze_sha256,
            } => write!(
                f,
                "clip {name} (freeze {freeze_sha256}) is not in the admitted set"
            ),
            LoadError::DigestMismatch { expected, actual } => write!(
                f,
                "clip bytes hash to {actual}; the admitted digest is {expected}"
            ),
            LoadError::RigMismatch { rig } => {
                write!(f, "clip names rig {rig}, not the admitted rig")
            }
            LoadError::Malformed(why) => write!(f, "malformed clip: {why}"),
        }
    }
}

impl std::error::Error for LoadError {}

#[derive(serde::Deserialize)]
struct RawClip {
    format: String,
    name: String,
    rate: RawRate,
    range: RawRange,
    rig: String,
    freeze: Option<RawFreeze>,
    channels: Vec<RawChannel>,
}

#[derive(serde::Deserialize)]
struct RawRate {
    num: u32,
    den: u32,
}

#[derive(serde::Deserialize, Clone, Copy)]
struct RawRange {
    start: u32,
    end: u32,
}

#[derive(serde::Deserialize)]
struct RawFreeze {
    sha256: String,
}

#[derive(serde::Deserialize)]
struct RawChannel {
    target: RawTarget,
    keys: Vec<RawKey>,
}

#[derive(serde::Deserialize)]
struct RawTarget {
    kind: String,
    name: String,
    property: String,
}

#[derive(serde::Deserialize)]
struct RawKey {
    frame: u32,
    interp: String,
    value: serde_json::Value,
}

/// One key of a production channel: values quantized to the
/// shipped 1e-4 grid at load (ANIMATION-SCOPE §2.3).
#[derive(Clone, PartialEq, Debug)]
pub struct ProdKey {
    /// Frame index in the clip's range.
    pub frame: u32,
    /// Hold this key's value until the next key (the frozen
    /// `step` interpolation); otherwise lerp to the next key.
    pub step: bool,
    /// Component values: 3 (translation), 4 (rotation quat
    /// xyzw), or 1 (parameter, per-mille).
    pub values: Vec<f32>,
}

/// One channel of a production clip, in frozen-file order.
/// The scalar channel id of component `k` of the channel at
/// index `i` in the namespace is `i * 8 + k`.
#[derive(Clone, PartialEq, Debug)]
pub struct ProdChannel {
    /// `joint` or `parameter`.
    pub kind: String,
    /// Joint name (`mixamorig:Head`) or parameter name.
    pub name: String,
    /// `translation`, `rotation`, or `value`.
    pub property: String,
    /// Keys in frame order.
    pub keys: Vec<ProdKey>,
}

impl ProdChannel {
    /// Components per key value.
    pub fn components(&self) -> usize {
        match self.property.as_str() {
            "translation" => 3,
            "rotation" => 4,
            _ => 1,
        }
    }

    /// Sample every component at fractional frame `frame`
    /// (already wrapped into the clip's range by the caller).
    pub fn sample(&self, frame: f32) -> Vec<f32> {
        let n = self.components();
        if self.keys.is_empty() {
            return vec![0.0; n];
        }
        let first = &self.keys[0];
        if frame <= first.frame as f32 {
            return first.values.clone();
        }
        let last = &self.keys[self.keys.len() - 1];
        if frame >= last.frame as f32 {
            return last.values.clone();
        }
        for pair in self.keys.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if frame >= a.frame as f32 && frame <= b.frame as f32 {
                if a.step || b.frame == a.frame {
                    return a.values.clone();
                }
                let f = (frame - a.frame as f32) / (b.frame - a.frame) as f32;
                return a
                    .values
                    .iter()
                    .zip(b.values.iter())
                    .map(|(x, y)| x + (y - x) * f)
                    .collect();
            }
        }
        last.values.clone()
    }
}

/// A loaded, admitted clip: frozen curve data on the shipped
/// quantization grid.
#[derive(Clone, PartialEq, Debug)]
pub struct ProdClip {
    /// Full clip name (`moondeep/solenne/idle_breath`).
    pub name: String,
    /// Girl key.
    pub girl: String,
    /// Clip key.
    pub clip: String,
    /// The admitted freeze hash.
    pub freeze_sha256: String,
    /// Key rate (24 for every admitted clip).
    pub rate_fps: f32,
    /// First frame of the range.
    pub start_frame: u32,
    /// Last frame of the range (the loop wraps here).
    pub end_frame: u32,
    /// Channels in frozen-file order.
    pub channels: Vec<ProdChannel>,
    /// The largest |quantized − authored| over every key
    /// value, measured at load. The §2.3 shipped-encoding
    /// bound is 1e-4; the loader stores the measurement so
    /// the gate is a number, not a claim.
    pub max_quantize_deviation: f64,
}

impl ProdClip {
    /// Sample the clip at presentation time `t` (seconds),
    /// wrapping over the clip's loop range, as a scaffold
    /// [`Pose`] in the production scalar namespace
    /// (channel_index × 8 + component).
    pub fn sample_pose(&self, t: f32) -> Pose {
        let span = (self.end_frame - self.start_frame) as f32;
        let mut frame = t * self.rate_fps;
        if span > 0.0 {
            frame = frame.rem_euclid(span);
        }
        let frame = self.start_frame as f32 + frame.max(0.0);
        let mut values = Vec::new();
        for (i, channel) in self.channels.iter().enumerate() {
            for (k, v) in channel.sample(frame).iter().enumerate() {
                values.push(((i * 8 + k) as ChannelId, *v));
            }
        }
        Pose { values }
    }

    /// One channel's sampled components at time `t`.
    pub fn sample_channel(&self, name: &str, property: &str, t: f32) -> Option<Vec<f32>> {
        let channel = self
            .channels
            .iter()
            .find(|c| c.name == name && c.property == property)?;
        let span = (self.end_frame - self.start_frame) as f32;
        let mut frame = t * self.rate_fps;
        if span > 0.0 {
            frame = frame.rem_euclid(span);
        }
        Some(channel.sample(self.start_frame as f32 + frame.max(0.0)))
    }

    /// A parameter's sampled value at time `t` (per-mille).
    pub fn sample_param(&self, name: &str, t: f32) -> f32 {
        self.sample_channel(name, "value", t)
            .map(|v| v[0])
            .unwrap_or(0.0)
    }
}

/// The shipped quantization grid (ANIMATION-SCOPE §2.3).
const QUANTIZE_GRID: f64 = 1e-4;

fn quantize(v: f64) -> f32 {
    ((v / QUANTIZE_GRID).round() * QUANTIZE_GRID) as f32
}

/// Load a clip from its frozen bytes, enforcing admission in
/// order: format → freeze present → struck refusal → admitted
/// freeze → name match → file digest → rig → structure. Any
/// failure is a refusal; nothing partially loads.
pub fn load_clip(bytes: &[u8]) -> Result<ProdClip, LoadError> {
    let raw: RawClip =
        serde_json::from_slice(bytes).map_err(|e| LoadError::WrongFormat(e.to_string()))?;
    if raw.format != "torogao-motion-clip/2" {
        return Err(LoadError::WrongFormat(format!(
            "format is {:?}",
            raw.format
        )));
    }
    let freeze = raw
        .freeze
        .as_ref()
        .ok_or(LoadError::MissingFreeze)?
        .sha256
        .clone();
    if freeze == STRUCK_GREETING_WAVE_V1_FREEZE {
        return Err(LoadError::Struck {
            freeze_sha256: freeze,
        });
    }
    let admitted = ADMITTED_CLIPS
        .iter()
        .find(|a| a.freeze_sha256 == freeze)
        .ok_or_else(|| LoadError::Unadmitted {
            name: raw.name.clone(),
            freeze_sha256: freeze.clone(),
        })?;
    let expected_name = format!("moondeep/{}/{}", admitted.girl, admitted.clip);
    if raw.name != expected_name {
        return Err(LoadError::Malformed(format!(
            "freeze {} is admitted as {expected_name}, but the clip names itself {:?}",
            freeze, raw.name
        )));
    }
    let actual = sha256::digest_hex(bytes);
    if actual != admitted.file_sha256 {
        return Err(LoadError::DigestMismatch {
            expected: admitted.file_sha256.to_string(),
            actual,
        });
    }
    if raw.rig != ADMITTED_RIG_SHA256 {
        return Err(LoadError::RigMismatch { rig: raw.rig });
    }
    if raw.channels.len() != CHANNEL_COUNT {
        return Err(LoadError::Malformed(format!(
            "namespace is {CHANNEL_COUNT} channels; clip carries {}",
            raw.channels.len()
        )));
    }
    if raw.range.end <= raw.range.start {
        return Err(LoadError::Malformed("empty frame range".into()));
    }
    let mut max_dev: f64 = 0.0;
    let mut channels = Vec::with_capacity(raw.channels.len());
    for rc in &raw.channels {
        let want = match rc.target.property.as_str() {
            "translation" => 3,
            "rotation" => 4,
            "value" => 1,
            other => return Err(LoadError::Malformed(format!("unknown property {other:?}"))),
        };
        let mut keys = Vec::with_capacity(rc.keys.len());
        for rk in &rc.keys {
            let values: Vec<f64> = match &rk.value {
                serde_json::Value::Number(n) => {
                    vec![
                        n.as_f64()
                            .ok_or_else(|| LoadError::Malformed("non-numeric key value".into()))?,
                    ]
                }
                serde_json::Value::Array(items) => items
                    .iter()
                    .map(|v| {
                        v.as_f64()
                            .ok_or_else(|| LoadError::Malformed("non-numeric key component".into()))
                    })
                    .collect::<Result<Vec<f64>, LoadError>>()?,
                _ => return Err(LoadError::Malformed("key value is not numeric".into())),
            };
            if values.len() != want {
                return Err(LoadError::Malformed(format!(
                    "channel {} {} wants {want} components, key carries {}",
                    rc.target.name,
                    rc.target.property,
                    values.len()
                )));
            }
            let quantized: Vec<f32> = values
                .iter()
                .map(|&v| {
                    let q = quantize(v);
                    max_dev = max_dev.max((q as f64 - v).abs());
                    q
                })
                .collect();
            keys.push(ProdKey {
                frame: rk.frame,
                step: rk.interp == "step",
                values: quantized,
            });
        }
        channels.push(ProdChannel {
            kind: rc.target.kind.clone(),
            name: rc.target.name.clone(),
            property: rc.target.property.clone(),
            keys,
        });
    }
    Ok(ProdClip {
        name: raw.name.clone(),
        girl: admitted.girl.to_string(),
        clip: admitted.clip.to_string(),
        freeze_sha256: freeze,
        rate_fps: raw.rate.num as f32 / raw.rate.den.max(1) as f32,
        start_frame: raw.range.start,
        end_frame: raw.range.end,
        channels,
        max_quantize_deviation: max_dev,
    })
}

#[derive(serde::Deserialize)]
struct RawManifest {
    canvas_master: [u32; 2],
    pivots_px: std::collections::BTreeMap<String, [f32; 2]>,
    hips_px_per_metre: std::collections::BTreeMap<String, [f32; 2]>,
    angle_sensitivity_deg_per_deg:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, f32>>,
    arm_z_curves_deg: std::collections::BTreeMap<String, std::collections::BTreeMap<String, f32>>,
    plates: std::collections::BTreeMap<String, RawPlate>,
    face_plates: std::collections::BTreeMap<String, RawPlate>,
}

#[derive(serde::Deserialize)]
struct RawPlate {
    rect: [u32; 4],
}

/// One girl's measured plate geometry: pivots, the hips
/// screen-scale, the per-joint angle sensitivities, and the
/// unwrapped arm-z curves — all measured from renders of the
/// LIP-cured rig in the binder's own session (the
/// decomposition record carries the method). The performer
/// consumes exactly this; nothing here is tuned by hand.
#[derive(Clone, PartialEq, Debug)]
pub struct PlateGeom {
    /// Master canvas (plates are authored once at this size).
    pub canvas: [u32; 2],
    /// Named pivots in master px (hips, neck, head,
    /// shoulder_l/r, hand_l/r).
    pub pivots: std::collections::BTreeMap<String, [f32; 2]>,
    /// Screen px per metre of clip-space hips Δx / Δz, as
    /// [dx, dy] each.
    pub hips_ppm: std::collections::BTreeMap<String, [f32; 2]>,
    /// In-plane plate-angle gain per joint per Euler axis
    /// (deg per deg), joints: neck, head, arm_l, arm_r,
    /// forearm_l, forearm_r; axes [x, y, z].
    pub sensitivity: std::collections::BTreeMap<String, [f32; 3]>,
    /// Unwrapped distal-angle curve for the left arm's
    /// z-rotation: (joint deg, plate deg) points.
    pub arm_curve_l: Vec<(f32, f32)>,
    /// Same, right arm.
    pub arm_curve_r: Vec<(f32, f32)>,
    /// The eight plate layers (kind, width, height) at master.
    pub layers: Vec<(LayerKind, u32, u32)>,
    /// Face-state plates (state name, width, height) at
    /// master — neutral plus the eight driven states.
    pub face_states: Vec<(String, u32, u32)>,
}

fn layer_kind(name: &str) -> Option<LayerKind> {
    match name {
        "body" => Some(LayerKind::Body),
        "head" => Some(LayerKind::Head),
        "uarm_l" => Some(LayerKind::UArmL),
        "uarm_r" => Some(LayerKind::UArmR),
        "farm_l" => Some(LayerKind::FarmL),
        "farm_r" => Some(LayerKind::FarmR),
        "hair_back" => Some(LayerKind::HairBack),
        "hair_front" => Some(LayerKind::HairFront),
        _ => None,
    }
}

/// The layer kind's name in the plate manifest / compositor
/// vocabulary.
pub fn layer_kind_name(kind: LayerKind) -> &'static str {
    match kind {
        LayerKind::Body => "body",
        LayerKind::Head => "head",
        LayerKind::UArmL => "uarm_l",
        LayerKind::UArmR => "uarm_r",
        LayerKind::FarmL => "farm_l",
        LayerKind::FarmR => "farm_r",
        LayerKind::HairBack => "hair_back",
        LayerKind::HairFront => "hair_front",
        LayerKind::FaceOverlay => "face",
        LayerKind::Prop => "prop",
        LayerKind::Effect => "effect",
    }
}

fn unwrap_curve(points: &std::collections::BTreeMap<String, f32>) -> Vec<(f32, f32)> {
    let mut raw: Vec<(f32, f32)> = points
        .iter()
        .filter_map(|(k, v)| k.parse::<f32>().ok().map(|x| (x, *v)))
        .collect();
    raw.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![(0.0, 0.0)];
    let mut offset = 0.0f32;
    let mut prev: Option<f32> = None;
    for (x, v) in raw {
        let mut v = v;
        if let Some(p) = prev {
            while v + offset - p < -180.0 {
                offset += 360.0;
            }
            while v + offset - p > 180.0 {
                offset -= 360.0;
            }
            v += offset;
        }
        prev = Some(v);
        out.push((x, v));
    }
    out
}

/// Evaluate an unwrapped (joint deg → plate deg) curve:
/// piecewise-linear, odd-symmetric for negative inputs,
/// extrapolated past the last point at the last segment's
/// slope.
fn eval_curve(curve: &[(f32, f32)], x: f32) -> f32 {
    if x < 0.0 {
        return -eval_curve(curve, -x);
    }
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if x >= a.0 && x <= b.0 {
            if b.0 == a.0 {
                return b.1;
            }
            let f = (x - a.0) / (b.0 - a.0);
            return a.1 + (b.1 - a.1) * f;
        }
    }
    let n = curve.len();
    if n >= 2 {
        let (a, b) = (curve[n - 2], curve[n - 1]);
        let slope = if b.0 > a.0 {
            (b.1 - a.1) / (b.0 - a.0)
        } else {
            1.0
        };
        return b.1 + (x - b.0) * slope;
    }
    x
}

impl PlateGeom {
    /// Parse a plate manifest (the decomposition's output,
    /// shipped beside the plates).
    pub fn from_manifest(json: &str) -> Result<PlateGeom, LoadError> {
        let raw: RawManifest =
            serde_json::from_str(json).map_err(|e| LoadError::WrongFormat(e.to_string()))?;
        let mut sensitivity = std::collections::BTreeMap::new();
        for (joint, axes) in &raw.angle_sensitivity_deg_per_deg {
            sensitivity.insert(
                joint.clone(),
                [
                    axes.get("x").copied().unwrap_or(0.0),
                    axes.get("y").copied().unwrap_or(0.0),
                    axes.get("z").copied().unwrap_or(0.0),
                ],
            );
        }
        let mut layers = Vec::new();
        for (name, plate) in &raw.plates {
            let kind = layer_kind(name)
                .ok_or_else(|| LoadError::Malformed(format!("unknown plate layer {name}")))?;
            layers.push((kind, plate.rect[2], plate.rect[3]));
        }
        // Back-to-front plate order (the compositor's order).
        let order = [
            LayerKind::HairBack,
            LayerKind::Body,
            LayerKind::UArmL,
            LayerKind::UArmR,
            LayerKind::FarmL,
            LayerKind::FarmR,
            LayerKind::Head,
            LayerKind::HairFront,
        ];
        layers
            .sort_by_key(|(kind, _, _)| order.iter().position(|k| k == kind).unwrap_or(usize::MAX));
        let face_states = raw
            .face_plates
            .iter()
            .map(|(name, plate)| (name.clone(), plate.rect[2], plate.rect[3]))
            .collect();
        Ok(PlateGeom {
            canvas: raw.canvas_master,
            pivots: raw.pivots_px,
            hips_ppm: raw.hips_px_per_metre,
            sensitivity,
            arm_curve_l: unwrap_curve(
                raw.arm_z_curves_deg
                    .get("arm_l_z")
                    .ok_or_else(|| LoadError::Malformed("manifest lacks arm_l_z curve".into()))?,
            ),
            arm_curve_r: unwrap_curve(
                raw.arm_z_curves_deg
                    .get("arm_r_z")
                    .ok_or_else(|| LoadError::Malformed("manifest lacks arm_r_z curve".into()))?,
            ),
            layers,
            face_states,
        })
    }

    /// The scaffold plate figure (the eight layers) for the A2
    /// scene accounting.
    pub fn figure(&self, girl: &str) -> Result<PlateFigure, PlaybackError> {
        PlateFigure::new(
            girl,
            self.layers
                .iter()
                .map(|(kind, width, height)| PlateLayer {
                    kind: *kind,
                    width: *width,
                    height: *height,
                })
                .collect(),
        )
    }

    /// Decoded bytes of the layers alone at master.
    pub fn layer_bytes(&self) -> u64 {
        self.layers
            .iter()
            .map(|(_, w, h)| *w as u64 * *h as u64 * 4)
            .sum()
    }

    /// Decoded bytes of every face-state plate at master
    /// (the residency model keeps all states resident: the
    /// compositor crossfades up to three mouth states plus
    /// eye/brow states in one frame).
    pub fn face_bytes(&self) -> u64 {
        self.face_states
            .iter()
            .map(|(_, w, h)| *w as u64 * *h as u64 * 4)
            .sum()
    }

    /// This figure's decoded bytes at a plate role on this
    /// target: master bytes scaled by (role edge / master
    /// edge)² — the A2 derivation (plates authored once,
    /// shipped derivations are downscales).
    pub fn decoded_bytes_at(&self, role: PlateRole) -> u64 {
        let scale = plate_edge(role) as f64 / MASTER_PLATE_EDGE_PX as f64;
        ((self.layer_bytes() + self.face_bytes()) as f64 * scale * scale) as u64
    }
}

/// A scene budget check with the measurement attached: the
/// A2 gate as a `Result`, so an over-budget scene is refused
/// with its byte count named, not silently clamped.
pub fn check_scene_budget(figures: &[(PlateGeom, PlateRole)]) -> Result<u64, PlaybackError> {
    let total: u64 = figures
        .iter()
        .map(|(g, role)| g.decoded_bytes_at(*role))
        .sum();
    if total > TEXTURE_WORKING_SET_MAX_BYTES {
        return Err(PlaybackError::SceneOverBudget {
            bytes: total,
            ceiling: TEXTURE_WORKING_SET_MAX_BYTES,
        });
    }
    Ok(total)
}

/// Face-state weights for one frame, in plate-state names.
/// Produced from the register parameters by the binder law
/// (the tranche-1 binder's morph bindings, restated for
/// plates): eyelid aperture delta drives close/open, brow
/// raise drives up/relax, brow angle drives sad (+only), and
/// the mouth is the bilinear split over the three mouth
/// plates (the smile plates embody the binder's ×0.5 smile
/// gain, so weights are pure deltas).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FaceWeights {
    /// Fac_Eye_Close plate weight.
    pub eye_close: f32,
    /// Fac_Eye_L_Open + R_Open plate weight.
    pub eye_open: f32,
    /// Fac_Ebr_Up plate weight.
    pub brow_up: f32,
    /// Fac_Ebr_Relax plate weight.
    pub brow_relax: f32,
    /// Fac_Ebr_Sad plate weight.
    pub brow_sad: f32,
    /// Mouth open plate weight: o·(1−s).
    pub mth_open: f32,
    /// Mouth smile plate weight: s·(1−o).
    pub mth_smile: f32,
    /// Mouth open-smile plate weight: o·s.
    pub mth_open_smile: f32,
}

impl FaceWeights {
    /// (state name, weight) pairs in compositor order.
    pub fn states(&self) -> [(&'static str, f32); 8] {
        [
            ("eye_close", self.eye_close),
            ("eye_open", self.eye_open),
            ("brow_up", self.brow_up),
            ("brow_relax", self.brow_relax),
            ("brow_sad", self.brow_sad),
            ("mth_open", self.mth_open),
            ("mth_smile", self.mth_smile),
            ("mth_open_smile", self.mth_open_smile),
        ]
    }
}

/// One performed frame: the root translation (master px),
/// one transform per plate layer, and the face weights. This
/// is the Route C sampler's shipped output — the shell (and
/// the proof compositor) consume exactly this.
#[derive(Clone, PartialEq, Debug)]
pub struct FrameState {
    /// Root (whole-figure) translation, master px.
    pub root: [f32; 2],
    /// Layer transforms, back to front.
    pub layers: Vec<(LayerKind, LayerTransform)>,
    /// Face-state weights.
    pub face: FaceWeights,
}

impl FrameState {
    /// One layer's transform.
    pub fn layer(&self, kind: LayerKind) -> Option<&LayerTransform> {
        self.layers.iter().find(|(k, _)| *k == kind).map(|(_, t)| t)
    }

    /// A hash of the frame's exact values — the twin-run
    /// determinism gate compares these across independent
    /// evaluations (D-1397).
    pub fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |h: &mut u64, v: f32| {
            for byte in v.to_bits().to_le_bytes() {
                *h ^= byte as u64;
                *h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        mix(&mut h, self.root[0]);
        mix(&mut h, self.root[1]);
        for (_, t) in &self.layers {
            mix(&mut h, t.dx);
            mix(&mut h, t.dy);
            mix(&mut h, t.rotation_deg);
            mix(&mut h, t.scale);
            mix(&mut h, t.opacity);
        }
        for (_, w) in self.face.states() {
            mix(&mut h, w);
        }
        h
    }

    /// The frame state as the proof compositor's JSON:
    /// `{root, layers: {kind: {dx, dy, rot}}, face}` in
    /// master px / degrees.
    pub fn to_json(&self) -> String {
        let mut layers = String::new();
        for (i, (kind, t)) in self.layers.iter().enumerate() {
            if i > 0 {
                layers.push_str(", ");
            }
            layers.push_str(&format!(
                "\"{}\": {{\"dx\": {}, \"dy\": {}, \"rot\": {}}}",
                layer_kind_name(*kind),
                t.dx,
                t.dy,
                t.rotation_deg
            ));
        }
        let mut face = String::new();
        for (i, (name, w)) in self.face.states().iter().enumerate() {
            if i > 0 {
                face.push_str(", ");
            }
            face.push_str(&format!("\"{name}\": {w}"));
        }
        format!(
            "{{\"root\": [{}, {}], \"layers\": {{{layers}}}, \"face\": {{{face}}}}}",
            self.root[0], self.root[1]
        )
    }
}

/// ZYX Euler extraction (degrees) from a quat (x, y, z, w) —
/// the pinned convention the decomposition's sensitivities
/// were measured against.
fn quat_euler_deg(q: [f32; 4]) -> [f32; 3] {
    let [x, y, z, w] = q;
    let ex = (2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y));
    let ey = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0).asin();
    let ez = (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z));
    [ex.to_degrees(), ey.to_degrees(), ez.to_degrees()]
}

/// A joint's Euler angles at time `t`, absolute from the
/// rig's rest pose (the binder law: joint quats are bound as
/// pose-bone local rotations directly, and the plate
/// sensitivities were measured from rest). Frame 0 of an
/// admitted clip is near rest but not exactly on it — the
/// authored chin-down discipline sits ~1 deg off — so the
/// performer binds absolute angles exactly as the binder
/// does; the `frame_zero_deviation_is_small_and_measured`
/// test characterizes the offset: a shared authored stance
/// (arms z +/-6 deg, elbows flexed -10/-16 deg, per-clip
/// neck/head pitch up to ~3 deg), identical at frame 0 of
/// all eight clips.
fn joint_euler(clip: &ProdClip, name: &str, t: f32) -> [f32; 3] {
    let v = clip
        .sample_channel(name, "rotation", t)
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0, 1.0]);
    let norm = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] + v[3] * v[3])
        .sqrt()
        .max(1e-9);
    quat_euler_deg([v[0] / norm, v[1] / norm, v[2] / norm, v[3] / norm])
}

/// The performer: frozen curve data + measured plate
/// geometry → per-frame plate transforms (Decision A1's
/// channel→layer binding, production form).
///
/// Binding law, per layer:
/// - every layer takes the root translation (hips Δ through
///   the measured px-per-metre matrix; Δy rides the x scale,
///   the one derived-not-measured term — the admitted clips
///   key Δy only in the vow's bow, by 2 mm);
/// - Head / HairFront / FaceOverlay rotate about the neck
///   pivot by the sensitivity-weighted neck+head ROLL,
///   translate laterally by sin(total yaw) × the neck→head
///   pivot distance (a look is a translation of the face
///   plate, not a rotation), and translate down by
///   (1 − cos(total spine pitch)) × the same distance —
///   the head centre's arc drop (a bow: the sin term is
///   depth motion a plate cannot show);
/// - HairBack takes the head angle sampled
///   [`FOLLOW_THROUGH_LAG_SECS`] earlier, × 0.6;
/// - arms are TWO plates per side (the wave proof forced
///   the split: one rigid plate put the forearm's waggle at
///   the shoulder pivot, amplified, and could not flex the
///   elbow at all). The upper arm rotates about the shoulder
///   pivot: the arm joint's z through the measured unwrapped
///   distal curve, its x/y through the linear sensitivities;
///   the plate carries a root wedge toward the pivot (the
///   mesh's arm tube is open, its rim ~96 px from the joint
///   — decomposition record). The forearm plate's transform
///   composes: rotation = upper rotation + the forearm's
///   three axes through their measured sensitivities, about
///   the elbow pivot, translated by the elbow's displacement
///   under the upper arm's rotation. Forearm depth
///   foreshortening (elbow pitch toward camera) is not
///   plate-modelled; shoulders (clavicle) are not either —
///   the hands ride inside the forearm plates and the D7
///   finger rung is the named cure for gesture hands;
/// - the body plate never rotates (spine arch is a named
///   residual, visible in the vow's expected-vs-seen).
pub struct Performer {
    geom: PlateGeom,
}

impl Performer {
    /// A performer over one girl's plate geometry.
    pub fn new(geom: PlateGeom) -> Performer {
        Performer { geom }
    }

    /// The geometry in use.
    pub fn geom(&self) -> &PlateGeom {
        &self.geom
    }

    /// The head group's in-plane rotation: the roll (z)
    /// components through their measured gains. (The yaw
    /// components are NOT rotations of the plate — see
    /// [`Performer::head_dx`].)
    fn head_angle(&self, clip: &ProdClip, t: f32) -> f32 {
        let mut angle = 0.0;
        for joint in ["mixamorig:Neck", "mixamorig:Head"] {
            let key = joint.trim_start_matches("mixamorig:").to_lowercase();
            let gains = self.geom.sensitivity.get(&key);
            let e = joint_euler(clip, joint, t);
            if let Some(g) = gains {
                angle += g[2] * e[2];
            }
        }
        angle
    }

    /// The head group's lateral translation for a look:
    /// total yaw (neck + head) swinging the head centre on
    /// its arc about the neck pivot, sin(yaw) x the
    /// neck->head pivot distance. The decomposition's yaw
    /// "sensitivities" (1.9 / 4.2 deg-per-deg) measure the
    /// chin point's polar swing about a near axis, not a
    /// plate rotation — binding them as rotation produced a
    /// ~39 deg plate tilt for blink_look's 11 deg look (the
    /// expected-vs-seen proof caught it). The arc law is the
    /// geometric restatement; its sign is pinned by the same
    /// proof.
    fn head_dx(&self, clip: &ProdClip, t: f32, neck_head_dist: f32) -> f32 {
        let yaw: f32 = ["mixamorig:Neck", "mixamorig:Head"]
            .iter()
            .map(|j| joint_euler(clip, j, t)[1])
            .sum();
        yaw.to_radians().sin() * neck_head_dist
    }

    /// The upper arm's plate angle: the arm joint's z
    /// through the unwrapped distal curve, x/y through the
    /// linear sensitivities.
    fn upper_angle(&self, clip: &ProdClip, side: &str, t: f32) -> f32 {
        let (arm_joint, curve) = match side {
            "l" => ("mixamorig:LeftArm", &self.geom.arm_curve_l),
            _ => ("mixamorig:RightArm", &self.geom.arm_curve_r),
        };
        let arm = joint_euler(clip, arm_joint, t);
        let mut angle = eval_curve(curve, arm[2]);
        if let Some(g) = self.geom.sensitivity.get(&format!("arm_{side}")) {
            angle += g[0] * arm[0] + g[1] * arm[1];
        }
        angle
    }

    /// The forearm's own plate angle (its three axes through
    /// the measured sensitivities), relative to the upper
    /// arm.
    fn fore_angle(&self, clip: &ProdClip, side: &str, t: f32) -> f32 {
        let fore_joint = match side {
            "l" => "mixamorig:LeftForeArm",
            _ => "mixamorig:RightForeArm",
        };
        let fore = joint_euler(clip, fore_joint, t);
        match self.geom.sensitivity.get(&format!("forearm_{side}")) {
            Some(g) => g[0] * fore[0] + g[1] * fore[1] + g[2] * fore[2],
            None => 0.0,
        }
    }

    /// One arm's two plate transforms: the upper arm about
    /// its shoulder pivot, and the forearm composed on it —
    /// rotation (upper + forearm) about the elbow pivot,
    /// translated by the elbow's displacement under the
    /// upper rotation (master px, the compositor's
    /// convention: rotate about the plate pivot, then
    /// translate).
    fn arm_transforms(
        &self,
        clip: &ProdClip,
        side: &str,
        t: f32,
    ) -> (LayerTransform, LayerTransform) {
        let upper = self.upper_angle(clip, side, t);
        let fore = self.fore_angle(clip, side, t);
        let tf = |dx: f32, dy: f32, rot: f32| LayerTransform {
            dx,
            dy,
            rotation_deg: rot,
            scale: 1.0,
            opacity: 1.0,
        };
        let shoulder = self
            .geom
            .pivots
            .get(&format!("shoulder_{side}"))
            .copied()
            .unwrap_or([0.0, 0.0]);
        let elbow = self
            .geom
            .pivots
            .get(&format!("elbow_{side}"))
            .copied()
            .unwrap_or(shoulder);
        let th = upper.to_radians();
        let (sin, cos) = (th.sin(), th.cos());
        let rel = [elbow[0] - shoulder[0], elbow[1] - shoulder[1]];
        let moved = [
            shoulder[0] + rel[0] * cos - rel[1] * sin,
            shoulder[1] + rel[0] * sin + rel[1] * cos,
        ];
        (
            tf(0.0, 0.0, upper),
            tf(moved[0] - elbow[0], moved[1] - elbow[1], upper + fore),
        )
    }

    /// Perform `clip` at presentation time `t`.
    pub fn perform(&self, clip: &ProdClip, t: f32) -> FrameState {
        // Root: hips translation delta through the measured
        // px-per-metre matrix.
        let hips_now = clip
            .sample_channel("mixamorig:Hips", "translation", t)
            .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
        let hips_0 = clip
            .sample_channel("mixamorig:Hips", "translation", 0.0)
            .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
        let d = [
            hips_now[0] - hips_0[0],
            hips_now[1] - hips_0[1],
            hips_now[2] - hips_0[2],
        ];
        let ppm_x = self.geom.hips_ppm.get("x").copied().unwrap_or([0.0, 0.0]);
        let ppm_z = self.geom.hips_ppm.get("z").copied().unwrap_or([0.0, 0.0]);
        let root = [
            d[0] * ppm_x[0] + d[2] * ppm_z[0],
            -d[1] * ppm_x[0] + d[2] * ppm_z[1],
        ];

        // Head group: roll angle, yaw translation, and
        // the bow translation (total spine pitch).
        let head_angle = self.head_angle(clip, t);
        let pitch_total: f32 = [
            "mixamorig:Spine",
            "mixamorig:Spine2",
            "mixamorig:Neck",
            "mixamorig:Head",
        ]
        .iter()
        .map(|j| joint_euler(clip, j, t)[0])
        .sum();
        let neck = self.geom.pivots.get("neck").copied().unwrap_or([0.0, 0.0]);
        let head = self.geom.pivots.get("head").copied().unwrap_or(neck);
        let neck_head_dist = ((neck[0] - head[0]).powi(2) + (neck[1] - head[1]).powi(2)).sqrt();
        let head_dy = neck_head_dist * (1.0 - pitch_total.to_radians().cos());

        let head_dx = self.head_dx(clip, t, neck_head_dist);
        let hair_angle = 0.6 * self.head_angle(clip, t - FOLLOW_THROUGH_LAG_SECS);
        let (uarm_l, farm_l) = self.arm_transforms(clip, "l", t);
        let (uarm_r, farm_r) = self.arm_transforms(clip, "r", t);

        let tf = |dx: f32, dy: f32, rot: f32| LayerTransform {
            dx,
            dy,
            rotation_deg: rot,
            scale: 1.0,
            opacity: 1.0,
        };
        let layers = vec![
            (LayerKind::HairBack, tf(head_dx, head_dy, hair_angle)),
            (LayerKind::Body, tf(0.0, 0.0, 0.0)),
            (LayerKind::UArmL, uarm_l),
            (LayerKind::UArmR, uarm_r),
            (LayerKind::FarmL, farm_l),
            (LayerKind::FarmR, farm_r),
            (LayerKind::Head, tf(head_dx, head_dy, head_angle)),
            (LayerKind::HairFront, tf(head_dx, head_dy, head_angle)),
        ];

        // Face weights: register deltas from frame 0, the
        // binder law restated for plates (per-mille → 0–1).
        let delta =
            |name: &str| (clip.sample_param(name, t) - clip.sample_param(name, 0.0)) / 1000.0;
        let da = delta("eyelid_aperture");
        let dr = delta("brow_raise");
        let o = delta("mouth_open").clamp(0.0, 1.0);
        let s = delta("mouth_shape").clamp(0.0, 1.0);
        let face = FaceWeights {
            eye_close: (-da).clamp(0.0, 1.0),
            eye_open: da.clamp(0.0, 1.0),
            brow_up: dr.clamp(0.0, 1.0),
            brow_relax: (-dr).clamp(0.0, 1.0),
            brow_sad: delta("brow_angle").clamp(0.0, 1.0),
            mth_open: o * (1.0 - s),
            mth_smile: s * (1.0 - o),
            mth_open_smile: o * s,
        };

        FrameState { root, layers, face }
    }
}

/// The shipped clip library: the twenty-seven admitted clips and
/// the six girls' plate geometries, embedded in the build.
/// Loading is admission-checked by [`load_clip`] — a build
/// whose embedded bytes fail admission does not start (the
/// `library_loads_the_admitted_set` test is the gate).
pub struct ClipLibrary {
    clips: Vec<ProdClip>,
    performers: std::collections::BTreeMap<String, Performer>,
}

const CLIP_BYTES: [(&str, &str, &[u8]); 27] = [
    (
        "solenne",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_solenne_idle_breath.json"),
    ),
    (
        "solenne",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_solenne_blink_look.json"),
    ),
    (
        "solenne",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_solenne_mouth_patterns.json"),
    ),
    (
        "solenne",
        "vow_of_the_guard",
        include_bytes!("../assets/clips/moondeep_solenne_vow_of_the_guard.json"),
    ),
    (
        "wrenna",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_wrenna_idle_breath.json"),
    ),
    (
        "wrenna",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_wrenna_blink_look.json"),
    ),
    (
        "wrenna",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_wrenna_mouth_patterns.json"),
    ),
    (
        "wrenna",
        "greeting_wave",
        include_bytes!("../assets/clips/moondeep_wrenna_greeting_wave.json"),
    ),
    (
        "solenne",
        "int_iii_base",
        include_bytes!("../assets/clips/moondeep_solenne_int_iii_base.json"),
    ),
    (
        "solenne",
        "int_iii_scene",
        include_bytes!("../assets/clips/moondeep_solenne_int_iii_scene.json"),
    ),
    (
        "wrenna",
        "int_iii_ride",
        include_bytes!("../assets/clips/moondeep_wrenna_int_iii_ride.json"),
    ),
    (
        "wrenna",
        "int_iii_scene",
        include_bytes!("../assets/clips/moondeep_wrenna_int_iii_scene.json"),
    ),
    (
        "petra",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_petra_idle_breath.json"),
    ),
    (
        "petra",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_petra_blink_look.json"),
    ),
    (
        "petra",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_petra_mouth_patterns.json"),
    ),
    (
        "sable",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_sable_idle_breath.json"),
    ),
    (
        "sable",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_sable_blink_look.json"),
    ),
    (
        "sable",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_sable_mouth_patterns.json"),
    ),
    (
        "sable",
        "cantors_laugh",
        include_bytes!("../assets/clips/moondeep_sable_cantors_laugh.json"),
    ),
    (
        "tamsin",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_tamsin_idle_breath.json"),
    ),
    (
        "tamsin",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_tamsin_blink_look.json"),
    ),
    (
        "tamsin",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_tamsin_mouth_patterns.json"),
    ),
    (
        "tamsin",
        "wardens_nod",
        include_bytes!("../assets/clips/moondeep_tamsin_wardens_nod.json"),
    ),
    (
        "vesper",
        "idle_breath",
        include_bytes!("../assets/clips/moondeep_vesper_idle_breath.json"),
    ),
    (
        "vesper",
        "blink_look",
        include_bytes!("../assets/clips/moondeep_vesper_blink_look.json"),
    ),
    (
        "vesper",
        "mouth_patterns",
        include_bytes!("../assets/clips/moondeep_vesper_mouth_patterns.json"),
    ),
    (
        "vesper",
        "rite_salute",
        include_bytes!("../assets/clips/moondeep_vesper_rite_salute.json"),
    ),
];

const MANIFESTS: [(&str, &str); 6] = [
    (
        "solenne",
        include_str!("../assets/plates/solenne/manifest.json"),
    ),
    (
        "wrenna",
        include_str!("../assets/plates/wrenna/manifest.json"),
    ),
    (
        "petra",
        include_str!("../assets/plates/petra/manifest.json"),
    ),
    (
        "sable",
        include_str!("../assets/plates/sable/manifest.json"),
    ),
    (
        "tamsin",
        include_str!("../assets/plates/tamsin/manifest.json"),
    ),
    (
        "vesper",
        include_str!("../assets/plates/vesper/manifest.json"),
    ),
];

impl ClipLibrary {
    /// Load the embedded library. Fails if any embedded clip
    /// refuses admission or any manifest fails to parse —
    /// the shipped artefact is only ever the admitted set.
    pub fn load() -> Result<ClipLibrary, LoadError> {
        let mut clips = Vec::with_capacity(CLIP_BYTES.len());
        for (_, _, bytes) in CLIP_BYTES {
            clips.push(load_clip(bytes)?);
        }
        let mut performers = std::collections::BTreeMap::new();
        for (girl, manifest) in MANIFESTS {
            performers.insert(
                girl.to_string(),
                Performer::new(PlateGeom::from_manifest(manifest)?),
            );
        }
        Ok(ClipLibrary { clips, performers })
    }

    /// The admitted clips.
    pub fn clips(&self) -> &[ProdClip] {
        &self.clips
    }

    /// One admitted clip by (girl, clip) key.
    pub fn clip(&self, girl: &str, clip: &str) -> Option<&ProdClip> {
        self.clips.iter().find(|c| c.girl == girl && c.clip == clip)
    }

    /// One girl's performer.
    pub fn performer(&self, girl: &str) -> Option<&Performer> {
        self.performers.get(girl)
    }

    /// Perform (girl, clip) at time `t`, if admitted.
    pub fn perform(&self, girl: &str, clip: &str, t: f32) -> Option<FrameState> {
        let clip = self.clip(girl, clip)?;
        let performer = self.performers.get(girl)?;
        Some(performer.perform(clip, t))
    }

    /// The gallery content id for a clip (Decision 8's
    /// witness key): `clip:<girl>/<clip>`.
    pub fn content_id(girl: &str, clip: &str) -> String {
        format!("clip:{girl}/{clip}")
    }
}

/// The process-wide library handle.
pub fn library() -> &'static ClipLibrary {
    static LIBRARY: std::sync::OnceLock<ClipLibrary> = std::sync::OnceLock::new();
    LIBRARY.get_or_init(|| {
        ClipLibrary::load().expect("embedded clips are the admitted set; admission is test-gated")
    })
}

#[cfg(test)]
mod production_tests {
    use super::*;

    const STRUCK_V1_BYTES: &[u8] = include_bytes!("../tests/fixtures/struck_greeting_wave_v1.json");
    const UNADMITTED_BYTES: &[u8] =
        include_bytes!("../tests/fixtures/unadmitted_petra_inspection_point.json");

    fn embedded(girl: &str, clip: &str) -> &'static [u8] {
        CLIP_BYTES
            .iter()
            .find(|(g, c, _)| *g == girl && *c == clip)
            .map(|(_, _, b)| *b)
            .expect("embedded")
    }

    // ---------- validation ----------

    #[test]
    fn sha256_matches_fips_vectors() {
        assert_eq!(
            sha256::digest_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256::digest_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn canon_pin_matches_the_admitted_set() {
        // The pin recorded before this lane wrote code,
        // re-derived from the table it pins.
        let concat: String = ADMITTED_CLIPS.iter().map(|a| a.freeze_sha256).collect();
        assert_eq!(sha256::digest_hex(concat.as_bytes()), CANON_PIN);
    }

    #[test]
    fn library_loads_the_admitted_set() {
        let lib = ClipLibrary::load().expect("the admitted set loads");
        assert_eq!(lib.clips().len(), 27);
        for admitted in ADMITTED_CLIPS {
            let clip = lib
                .clip(admitted.girl, admitted.clip)
                .expect("admitted clip present");
            assert_eq!(clip.freeze_sha256, admitted.freeze_sha256);
            assert_eq!(clip.channels.len(), CHANNEL_COUNT);
        }
    }

    #[test]
    fn shipped_quantization_stays_inside_the_encoding_bound() {
        // ANIMATION-SCOPE §2.3: shipped values sit on a 1e-4
        // grid; the measured deviation is the gate.
        let lib = ClipLibrary::load().expect("loads");
        for clip in lib.clips() {
            assert!(
                clip.max_quantize_deviation <= 1e-4,
                "{} deviates {}",
                clip.name,
                clip.max_quantize_deviation
            );
        }
    }

    #[test]
    fn frame_zero_deviation_is_small_and_measured() {
        // Characterization, not a premise: the performer
        // binds joint angles absolutely (as the binder
        // does). Frame 0 of every admitted clip is a shared
        // authored stance — arms z +/-6 deg, elbows flexed
        // -10/-16 deg (out-of-plane; it lands in the
        // rigid-arm residual), neck/head pitch up to ~3 deg.
        // This test measures the largest frame-0 deviation
        // over the MODELLED joints and bounds it, so a
        // future clip authored from a genuinely different
        // stance trips loudly instead of performing it
        // silently.
        // Pour-in amendment (2026-12-01): Tamsin's two
        // stance clips (idle_breath, wardens_nod) carry her
        // planted-hands register pose at frame 0 — the
        // tranche-1 record's posed-frame-0 class — with the
        // right forearm flexed -28 deg, measured here. The
        // bound moves to 30 deg on that evidence; every
        // other admitted clip in the 27-clip set measures
        // inside the original 20 deg characterization.
        const MODELLED: [&str; 8] = [
            "mixamorig:Spine",
            "mixamorig:Spine2",
            "mixamorig:Neck",
            "mixamorig:Head",
            "mixamorig:LeftArm",
            "mixamorig:RightArm",
            "mixamorig:LeftForeArm",
            "mixamorig:RightForeArm",
        ];
        let lib = ClipLibrary::load().expect("loads");
        let mut max_dev = 0.0f32;
        for clip in lib.clips() {
            for joint in MODELLED {
                let e = joint_euler(clip, joint, 0.0);
                for axis in e {
                    max_dev = max_dev.max(axis.abs());
                }
            }
            for channel in &clip.channels {
                if channel.property == "translation" {
                    let v = &channel.keys[0].values;
                    assert!(
                        v[0].abs() < 1e-3 && v[2].abs() < 1e-3,
                        "{} hips start off-axis: {v:?}",
                        clip.name
                    );
                }
            }
        }
        assert!(
            max_dev <= 30.0,
            "largest modelled frame-0 deviation is {max_dev} deg"
        );
    }

    #[test]
    fn twin_performance_is_frame_identical() {
        // D-1397 twin criterion at the performer level: two
        // independently loaded libraries produce identical
        // frame-state hashes for every frame of every clip.
        let a = ClipLibrary::load().expect("a loads");
        let b = ClipLibrary::load().expect("b loads");
        for admitted in ADMITTED_CLIPS {
            let clip_a = a.clip(admitted.girl, admitted.clip).expect("a clip");
            let frames = clip_a.end_frame - clip_a.start_frame;
            for frame in 0..=frames {
                let t = frame as f32 / clip_a.rate_fps;
                let ha = a
                    .perform(admitted.girl, admitted.clip, t)
                    .expect("a performs")
                    .hash();
                let hb = b
                    .perform(admitted.girl, admitted.clip, t)
                    .expect("b performs")
                    .hash();
                assert_eq!(ha, hb, "{} frame {frame}", admitted.clip);
            }
        }
    }

    #[test]
    fn budgets_fit_both_platform_tiers_for_the_slice_scene() {
        // The slice scene: both girls focal. Measured from
        // the real plate rects, against A2's ceilings.
        let lib = ClipLibrary::load().expect("loads");
        let solenne = lib.performer("solenne").expect("solenne").geom();
        let wrenna = lib.performer("wrenna").expect("wrenna").geom();
        // The decomposition's own byte counts, recomputed
        // from the shipped manifests.
        assert_eq!(solenne.layer_bytes(), 9452412);
        assert_eq!(wrenna.layer_bytes(), 9057416);
        let desktop = check_scene_budget(&[
            (solenne.clone(), PlateRole::Focal),
            (wrenna.clone(), PlateRole::Focal),
        ])
        .expect("desktop scene fits");
        assert!(desktop <= 128 * 1024 * 1024, "desktop bytes {desktop}");
        // Phone tier: the same figures at the phone focal
        // scale (1024/2048) against the 64 MB ceiling —
        // computed explicitly because the host build's cfg
        // constants are the desktop ones.
        let phone_scale = 0.5f64;
        let phone_bytes: u64 = [solenne, wrenna]
            .iter()
            .map(|g| ((g.layer_bytes() + g.face_bytes()) as f64 * phone_scale * phone_scale) as u64)
            .sum();
        assert!(phone_bytes <= 64 * 1024 * 1024, "phone bytes {phone_bytes}");
    }

    #[test]
    fn performer_moves_the_wave_arm_and_the_blink() {
        let lib = ClipLibrary::load().expect("loads");
        // The wave's peak (frame 40 of 96 at 24 fps): the
        // right arm plate must be well up.
        let wave = lib
            .perform("wrenna", "greeting_wave", 40.0 / 24.0)
            .expect("wave performs");
        let arm_r = wave.layer(LayerKind::UArmR).expect("upper arm layer");
        assert!(
            arm_r.rotation_deg > 90.0,
            "wave upper arm at {} deg",
            arm_r.rotation_deg
        );
        // The forearm plate composes on the upper arm: at
        // the wave's peak its rotation differs from the
        // upper arm's (the waggle lives at the elbow now,
        // not amplified at the shoulder) and it is
        // translated by the elbow's displacement.
        let farm_r = wave.layer(LayerKind::FarmR).expect("forearm layer");
        assert!(
            (farm_r.rotation_deg - arm_r.rotation_deg).abs() > 1.0,
            "forearm waggle {} vs upper {}",
            farm_r.rotation_deg,
            arm_r.rotation_deg
        );
        assert!(
            farm_r.dx.abs() + farm_r.dy.abs() > 10.0,
            "forearm elbow displacement ({}, {})",
            farm_r.dx,
            farm_r.dy
        );
        // Solenne's idle blink (keys 82→84: aperture 960→60
        // per-mille): at frame 84 the eye-close weight is
        // 0.9 by the binder law.
        let blink = lib
            .perform("solenne", "idle_breath", 84.0 / 24.0)
            .expect("blink performs");
        assert!(
            blink.face.eye_close > 0.8,
            "eye_close {}",
            blink.face.eye_close
        );
        // blink_look closes fully somewhere in its range.
        let max_close = (0..=96)
            .map(|f| {
                lib.perform("solenne", "blink_look", f as f32 / 24.0)
                    .expect("performs")
                    .face
                    .eye_close
            })
            .fold(0.0f32, f32::max);
        assert!(max_close > 0.8, "blink_look max eye_close {max_close}");
        // And at frame 0 every face weight is zero (deltas
        // from the plate pose).
        let rest = lib
            .perform("solenne", "blink_look", 0.0)
            .expect("rest performs");
        for (name, w) in rest.face.states() {
            assert!(w.abs() < 1e-6, "{name} at rest is {w}");
        }
    }

    #[test]
    fn performed_frames_still_advance_at_the_ladder_floor() {
        // A3's never-degrade set at the floor, for performed
        // frames: the focal figure's motion is not stilled
        // by the ladder (the performer takes no ladder input
        // — this test pins that the floor's other exemptions
        // hold beside live focal motion).
        let floor = LadderLevel::PictureMotionStatic;
        assert!(floor.chain_beat_preserved());
        assert!(floor.ledger_legible());
        assert_eq!(floor.focal_rate_hz(60), 60);
        let lib = ClipLibrary::load().expect("loads");
        let a = lib.perform("solenne", "idle_breath", 0.0).expect("a");
        let b = lib
            .perform("solenne", "idle_breath", 1.0 / 60.0)
            .expect("b");
        assert_ne!(a.hash(), b.hash(), "idle breath advances frame to frame");
    }

    // ---------- adversarial: controls that must be able to fail ----------

    #[test]
    fn struck_greeting_wave_v1_is_refused_by_hash() {
        // THE positive control for the admission gate: the
        // struck v1 (same name as the admitted v2) must be
        // refused, by name, before anything else can pass it.
        assert_eq!(
            load_clip(STRUCK_V1_BYTES),
            Err(LoadError::Struck {
                freeze_sha256: STRUCK_GREETING_WAVE_V1_FREEZE.to_string()
            })
        );
    }

    #[test]
    fn unadmitted_clip_is_refused() {
        // Petra's inspection_point v2 is a genuine frozen
        // clip — and it was explicitly NOT ADMITTED by the
        // Owner's 2026-11-27 verdict, so the loader refuses
        // it (its v3 re-author has no admission verdict).
        match load_clip(UNADMITTED_BYTES) {
            Err(LoadError::Unadmitted { name, .. }) => {
                assert_eq!(name, "moondeep/petra/inspection_point");
            }
            other => panic!("expected Unadmitted, got {other:?}"),
        }
    }

    #[test]
    fn corrupted_curve_data_trips_the_digest_gate() {
        // Flip one digit inside an admitted clip's curve
        // data: the freeze hash still names the admitted
        // clip, but the bytes no longer hash to the admitted
        // digest — refused.
        let mut bytes = embedded("solenne", "idle_breath").to_vec();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let pos = text
            .find("960.0")
            .expect("a per-mille key value to corrupt");
        bytes[pos] = b'9';
        bytes[pos + 1] = b'6';
        bytes[pos + 2] = b'1';
        match load_clip(&bytes) {
            Err(LoadError::DigestMismatch { .. }) => {}
            other => panic!("expected DigestMismatch, got {other:?}"),
        }
    }

    #[test]
    fn corrupted_curve_changes_the_performance_hash() {
        // The determinism gate's positive control: mutate
        // one key in a loaded clip and the performed frame
        // hash MUST move (a hash that cannot change proves
        // nothing).
        let lib = ClipLibrary::load().expect("loads");
        let mut clip = lib.clip("solenne", "idle_breath").expect("clip").clone();
        let performer = lib.performer("solenne").expect("performer");
        let before = performer.perform(&clip, 1.0).hash();
        let channel = clip
            .channels
            .iter_mut()
            .find(|c| c.name == "eyelid_aperture")
            .expect("aperture channel");
        channel.keys[1].values[0] -= 500.0;
        let after = performer.perform(&clip, 1.0).hash();
        assert_ne!(before, after);
    }

    #[test]
    fn oversized_scene_is_refused_with_its_bytes_named() {
        // Positive control for the production budget gate:
        // a scene of full-frame plates must be refused.
        let geom = PlateGeom {
            canvas: [2048, 2458],
            pivots: Default::default(),
            hips_ppm: Default::default(),
            sensitivity: Default::default(),
            arm_curve_l: vec![(0.0, 0.0)],
            arm_curve_r: vec![(0.0, 0.0)],
            layers: (0..6)
                .map(|_| (LayerKind::Body, MASTER_PLATE_EDGE_PX, 2458))
                .collect(),
            face_states: vec![("neutral".to_string(), MASTER_PLATE_EDGE_PX, 2458)],
        };
        match check_scene_budget(&[(geom, PlateRole::Focal)]) {
            Err(PlaybackError::SceneOverBudget { bytes, ceiling }) => {
                assert!(bytes > ceiling);
            }
            other => panic!("expected SceneOverBudget, got {other:?}"),
        }
    }

    #[test]
    fn missing_freeze_and_wrong_format_are_refused() {
        assert!(matches!(load_clip(b"{}"), Err(LoadError::WrongFormat(_))));
        assert!(matches!(
            load_clip(b"not json"),
            Err(LoadError::WrongFormat(_))
        ));
        let no_freeze = br#"{"format": "torogao-motion-clip/2",
            "name": "moondeep/solenne/idle_breath",
            "rate": {"num": 24, "den": 1},
            "range": {"start": 0, "end": 96},
            "rig": "eac603ddfa583dbc49bfae1279cf103b42db0770f96dcc33ba51c04fc2c66bfb",
            "channels": []}"#;
        assert_eq!(load_clip(no_freeze), Err(LoadError::MissingFreeze));
    }
}
