//! The thermal soak harness (Decision A5) — STAGED.
//!
//! The soak device is the Owner's Flip 7, and the run itself
//! is the Owner's act: this module is the harness that run
//! will use, built and unit-proven now, executed when a
//! soakable build exists. Nothing here runs a device, and
//! nothing schedules anything.
//!
//! Protocol (ANIMATION-SCOPE §6): full battery, a 40-minute
//! scripted Descent looping tier-III-heavy contests at ladder
//! step 0; log fps stability, thermal status, battery delta,
//! and ladder steps taken. The battery budget — ≤8% per
//! Descent — is TARGET-TO-VERIFY: the first real run's
//! measured delta re-pins it (ANIMATION-SCOPE §4.1).

use crate::contest::{Contest, Girl, SLICE_TECHNIQUES};
use crate::playback::LadderLevel;

/// The soak's nominal duration: one long Descent, 40 minutes
/// (ANIMATION-SCOPE §6 protocol).
pub const SOAK_DURATION_SECS: f64 = 2400.0;

/// Battery budget per Descent, percent — TARGET-TO-VERIFY
/// (no estate measurement exists yet; the first soak run's
/// delta re-pins this number, ANIMATION-SCOPE §4.1).
pub const SOAK_BATTERY_BUDGET_PCT: f64 = 8.0;

/// The deepest ladder rung a passing soak may touch:
/// §4.2 steps ≤2 engaged (LadderLevel's discriminants are
/// the step numbers).
pub const SOAK_MAX_LADDER_LEVEL: LadderLevel = LadderLevel::LayersMerged;

/// One scripted action in the soak's Descent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoakAction {
    /// Play the named slice technique.
    Play(&'static str),
    /// End the contest turn.
    EndTurn,
}

/// Build the soak script: a deterministic, chain-heavy
/// contest loop — the heaviest chain load the slice cards
/// express. Per cycle: Solenne primes Held, Wrenna primes
/// Mercy, Solenne's detonator (keyed to Mercy) consumes
/// both primes cross-girl, a plain card fills the Breath,
/// and the turn ends. The soak is a load script, not slice
/// content, and says so.
pub fn soak_script(cycles: usize) -> Vec<SoakAction> {
    let mut script = Vec::with_capacity(cycles * 5);
    for _ in 0..cycles {
        script.push(SoakAction::Play("Vow of the Guard"));
        script.push(SoakAction::Play("Tend"));
        script.push(SoakAction::Play("Oath's Answer"));
        script.push(SoakAction::Play("Held Line"));
        script.push(SoakAction::EndTurn);
    }
    script
}

/// Drive a scripted contest — the harness core the device
/// run wraps with its frame/thermal/battery sampling.
/// Returns the number of chain events that reached a tier.
pub fn drive_script(script: &[SoakAction]) -> usize {
    let fielded = [Girl::Solenne, Girl::Wrenna, Girl::Petra];
    let mut contest = Contest::new(&fielded, true, u32::MAX, 0x50A5);
    let mut tiered = 0;
    for action in script {
        match action {
            SoakAction::Play(name) => {
                if let Some(technique) = SLICE_TECHNIQUES.iter().find(|t| t.name == *name) {
                    if let Ok(event) = contest.play(technique) {
                        if event.tier.is_some() {
                            tiered += 1;
                        }
                    }
                }
            }
            SoakAction::EndTurn => {
                let _ = contest.end_turn();
            }
        }
        if contest.state() != crate::contest::ContestState::Ongoing {
            contest = Contest::new(&fielded, true, u32::MAX, 0x50A5);
        }
    }
    tiered
}

/// One sample from a soak run, as the device harness logs it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SoakSample {
    /// Seconds from run start.
    pub t_secs: f64,
    /// Frame cost for the sampled frame, ms.
    pub frame_cost_ms: f32,
    /// Battery level, percent.
    pub battery_pct: f64,
    /// The ladder rung at sample time.
    pub ladder: LadderLevel,
}

/// Why a soak failed — every reason is a measured line, not
/// a vibe (the verifier clause, applied to A5).
#[derive(Clone, PartialEq, Debug)]
pub enum SoakFailure {
    /// The run ended before the protocol duration.
    TooShort {
        /// Seconds actually covered.
        ran_secs: f64,
    },
    /// Battery delta exceeded the budget.
    Battery {
        /// Percent consumed.
        delta_pct: f64,
    },
    /// The ladder stepped deeper than the pass allows.
    LadderTooDeep {
        /// The deepest rung seen.
        deepest: LadderLevel,
    },
    /// Mean frame cost exceeded the 60 fps budget.
    FrameCost {
        /// Mean frame cost, ms.
        mean_ms: f32,
    },
}

/// The soak's verdict.
#[derive(Clone, PartialEq, Debug)]
pub enum SoakVerdict {
    /// Every criterion held.
    Pass,
    /// The criteria that failed, all of them.
    Fail(Vec<SoakFailure>),
}

/// Evaluate a completed run's samples against the protocol.
/// Pure and deterministic — the same samples always earn the
/// same verdict, on any machine.
pub fn evaluate_soak(samples: &[SoakSample]) -> SoakVerdict {
    let mut failures = Vec::new();
    if samples.is_empty() {
        return SoakVerdict::Fail(vec![SoakFailure::TooShort { ran_secs: 0.0 }]);
    }
    let span = samples[samples.len() - 1].t_secs - samples[0].t_secs;
    if span < SOAK_DURATION_SECS {
        failures.push(SoakFailure::TooShort { ran_secs: span });
    }
    let battery_delta = samples[0].battery_pct - samples[samples.len() - 1].battery_pct;
    if battery_delta > SOAK_BATTERY_BUDGET_PCT {
        failures.push(SoakFailure::Battery {
            delta_pct: battery_delta,
        });
    }
    if let Some(deepest) = samples.iter().map(|s| s.ladder).max() {
        if deepest > SOAK_MAX_LADDER_LEVEL {
            failures.push(SoakFailure::LadderTooDeep { deepest });
        }
    }
    let mean_ms = samples.iter().map(|s| s.frame_cost_ms).sum::<f32>() / samples.len() as f32;
    if mean_ms > 16.7 {
        failures.push(SoakFailure::FrameCost { mean_ms });
    }
    if failures.is_empty() {
        SoakVerdict::Pass
    } else {
        SoakVerdict::Fail(failures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nominal_samples() -> Vec<SoakSample> {
        (0..=40)
            .map(|i| SoakSample {
                t_secs: i as f64 * 60.0,
                frame_cost_ms: 11.0,
                battery_pct: 100.0 - i as f64 * 0.15,
                ladder: LadderLevel::Full,
            })
            .collect()
    }

    // ---------- validation ----------

    #[test]
    fn script_is_deterministic_and_tier_heavy() {
        let a = soak_script(8);
        let b = soak_script(8);
        assert_eq!(a, b);
        let tiered = drive_script(&a);
        assert!(tiered > 0, "the script assembles real chains");
    }

    #[test]
    fn nominal_run_passes() {
        // 41 samples × 60 s = 2400 s span; battery delta
        // 40 × 0.15 = 6% ≤ 8%; ladder at Full; frames 11 ms.
        assert_eq!(evaluate_soak(&nominal_samples()), SoakVerdict::Pass);
    }

    // ---------- adversarial: planted failures must fail ----------

    #[test]
    fn planted_battery_drain_fails() {
        // Positive control: a 12% drain must trip the budget.
        let mut samples = nominal_samples();
        for (i, s) in samples.iter_mut().enumerate() {
            s.battery_pct = 100.0 - i as f64 * 0.3;
        }
        let verdict = evaluate_soak(&samples);
        assert!(
            matches!(verdict, SoakVerdict::Fail(ref f) if f.iter().any(|x| matches!(x, SoakFailure::Battery { .. })))
        );
    }

    #[test]
    fn planted_ladder_spike_and_short_run_fail() {
        let mut samples = nominal_samples();
        samples.truncate(10);
        samples[5].ladder = LadderLevel::RenderScale075;
        let verdict = evaluate_soak(&samples);
        match verdict {
            SoakVerdict::Fail(failures) => {
                assert!(
                    failures
                        .iter()
                        .any(|x| matches!(x, SoakFailure::TooShort { .. }))
                );
                assert!(
                    failures
                        .iter()
                        .any(|x| matches!(x, SoakFailure::LadderTooDeep { .. }))
                );
            }
            SoakVerdict::Pass => panic!("planted failures must not pass"),
        }
    }

    #[test]
    fn empty_run_fails_closed() {
        assert!(matches!(evaluate_soak(&[]), SoakVerdict::Fail(_)));
    }
}
