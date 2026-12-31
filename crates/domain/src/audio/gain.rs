// <summary>
//! Validates linear gain and interpolates it over complete output frames
// </summary>

use std::error::Error;
use std::fmt;
use std::num::NonZeroUsize;

use super::FrameCount;

// <summary>
/// A finite linear amplitude multiplier from silence to unity
// </summary>
///
/// The inclusive range `0.0..=1.0` permits attenuation only. Mixer headroom
/// is a separate policy.
///
/// ```compile_fail,E0423
/// use sdsound_domain::audio::Gain;
///
/// let invalid = Gain(1.5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gain(
    // <summary>
    /// Validated fraction of the original amplitude
    // </summary>
    f32,
);

// <summary>
/// Constructs and reads bounded linear gains
// </summary>
impl Gain {
    // <summary>
    /// A multiplier of zero
    // </summary>
    pub const SILENCE: Self = Self(0.0);

    // <summary>
    /// A multiplier that preserves the original amplitude
    // </summary>
    pub const UNITY: Self = Self(1.0);

    // <summary>
    /// Validates a linear multiplier without clamping the input
    // </summary>
    ///
    /// # Errors
    ///
    /// Returns [`GainError::NonFinite`] for NaN or infinity and
    /// [`GainError::OutOfRange`] for finite values outside `0.0..=1.0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use sdsound_domain::audio::{Gain, GainError};
    ///
    /// assert_eq!(Gain::new(0.5)?.get(), 0.5);
    /// assert_eq!(Gain::new(1.1), Err(GainError::OutOfRange));
    /// # Ok::<(), GainError>(())
    /// ```
    pub fn new(value: f32) -> Result<Self, GainError> {
        if !value.is_finite() {
            Err(GainError::NonFinite)
        } else if !(0.0..=1.0).contains(&value) {
            Err(GainError::OutOfRange)
        } else {
            Ok(Self(value))
        }
    }

    // <summary>
    /// Returns the validated linear multiplier
    // </summary>
    #[must_use]
    pub const fn get(self) -> f32 {
        self.0
    }
}

// <summary>
/// A gain or transition length validation failure
// </summary>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GainError {
    // <summary>
    /// The multiplier is NaN or infinite
    // </summary>
    NonFinite,
    // <summary>
    /// The finite multiplier is below silence or above unity
    // </summary>
    OutOfRange,
    // <summary>
    /// The transition would contain no output frames
    // </summary>
    ZeroTransitionFrames,
}

// <summary>
/// Describes the violated gain or frame constraint
// </summary>
impl fmt::Display for GainError {
    // <summary>
    /// Writes the validation failure without including input data
    // </summary>
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "gain must be finite",
            Self::OutOfRange => "gain must be between zero and one inclusive",
            Self::ZeroTransitionFrames => "a gain transition must contain at least one frame",
        })
    }
}

// <summary>
/// Reports gain validation failures without an underlying device error
// </summary>
impl Error for GainError {}

// <summary>
/// A linear transition driven solely by the number of output frames rendered
// </summary>
///
/// Commands and frame advances take constant work and space without allocation,
/// synchronization or clock reads. Keep this state across block boundaries.
#[derive(Debug)]
pub(crate) struct GainRamp {
    // <summary>
    /// Effective gain immediately before the first frame of the transition
    // </summary>
    start: Gain,
    // <summary>
    /// Exact gain at and after the final frame
    // </summary>
    target: Gain,
    // <summary>
    /// Positive duration of each transition in output frames
    // </summary>
    frames: NonZeroUsize,
    // <summary>
    /// Completed frames, capped at the transition length
    // </summary>
    elapsed: usize,
}

// <summary>
/// Interpolates from fixed endpoints so rounding errors never accumulate
// </summary>
impl GainRamp {
    // <summary>
    /// Starts at a steady gain with a fixed transition length
    // </summary>
    ///
    /// # Errors
    ///
    /// Returns [`GainError::ZeroTransitionFrames`] if `frames` is zero.
    pub(crate) fn new(initial: Gain, frames: FrameCount) -> Result<Self, GainError> {
        let frames = NonZeroUsize::new(frames.0).ok_or(GainError::ZeroTransitionFrames)?;
        Ok(Self {
            start: initial,
            target: initial,
            frames,
            elapsed: frames.get(),
        })
    }

    // <summary>
    /// Returns the destination of the current or completed transition
    // </summary>
    pub(crate) const fn target(&self) -> Gain {
        self.target
    }

    // <summary>
    /// Starts a new transition at the current gain only if the target changes
    // </summary>
    pub(crate) fn retarget(&mut self, target: Gain) {
        if target != self.target {
            self.start = self.current();
            self.target = target;
            self.elapsed = 0;
        }
    }

    // <summary>
    /// Returns the effective gain without advancing the output timeline
    // </summary>
    pub(crate) fn current(&self) -> Gain {
        let frames = self.frames.get();
        if self.elapsed >= frames {
            return self.target;
        }

        // Measure from the lower endpoint to avoid cancellation near silence.
        // Compute the remaining frames before conversion so the fraction stays
        // in [0, 1] and the last step survives even for very long fades.
        let (low, high, weight) = if self.start.0 < self.target.0 {
            (self.start.0, self.target.0, self.elapsed)
        } else {
            (self.target.0, self.start.0, frames - self.elapsed)
        };
        let fraction = weight as f64 / frames as f64;
        let low = f64::from(low);
        Gain((low + (f64::from(high) - low) * fraction) as f32)
    }

    // <summary>
    /// Advances one output frame and returns its gain for all channels
    // </summary>
    #[must_use]
    pub(crate) fn advance_frame(&mut self) -> Gain {
        // The strict bound leaves room for one increment even at usize::MAX.
        if self.elapsed < self.frames.get() {
            self.elapsed += 1;
        }
        self.current()
    }
}

#[cfg(test)]
mod tests {
    // <summary>
    //! Checks gain boundaries, frame progression and numerical stability
    // </summary>

    use super::*;

    // <summary>
    /// Valid inputs retain their multiplier down to the smallest positive float
    // </summary>
    #[test]
    fn accepts_silence_unity_and_intermediate_values() {
        assert_eq!(Gain::new(0.0), Ok(Gain::SILENCE));
        assert_eq!(Gain::new(-0.0), Ok(Gain::SILENCE));
        assert_eq!(Gain::new(1.0), Ok(Gain::UNITY));

        let below_unity = f32::from_bits(1.0_f32.to_bits() - 1);
        for value in [f32::from_bits(1), f32::MIN_POSITIVE, 0.3, 0.75, below_unity] {
            assert_eq!(Gain::new(value).unwrap().get(), value);
        }
    }

    // <summary>
    /// Even the nearest floats outside the interval fail validation
    // </summary>
    #[test]
    fn rejects_negative_values_and_amplification() {
        let above_unity = f32::from_bits(1.0_f32.to_bits() + 1);
        for value in [
            f32::MIN,
            -0.5,
            -f32::from_bits(1),
            above_unity,
            1.5,
            f32::MAX,
        ] {
            assert_eq!(Gain::new(value), Err(GainError::OutOfRange));
        }
    }

    // <summary>
    /// NaN and both infinities are distinct from finite range errors
    // </summary>
    #[test]
    fn rejects_non_finite_multipliers() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(Gain::new(value), Err(GainError::NonFinite));
        }
    }

    // <summary>
    /// A transition must include at least one output frame
    // </summary>
    #[test]
    fn rejects_zero_length_transitions() {
        assert_eq!(
            GainRamp::new(Gain::UNITY, FrameCount(0)).unwrap_err(),
            GainError::ZeroTransitionFrames
        );
    }

    // <summary>
    /// Four frames take four exact quarter steps in either direction
    // </summary>
    #[test]
    fn advances_before_returning_each_frame_gain() {
        let mut ramp = GainRamp::new(Gain::UNITY, FrameCount(4)).unwrap();
        ramp.retarget(Gain::SILENCE);
        assert_eq!(ramp.current(), Gain::UNITY);
        for expected in [0.75, 0.5, 0.25, 0.0] {
            assert_eq!(ramp.advance_frame().get(), expected);
        }
        ramp.retarget(Gain::UNITY);
        for expected in [0.25, 0.5, 0.75, 1.0] {
            assert_eq!(ramp.advance_frame().get(), expected);
        }
    }

    // <summary>
    /// A one-frame ramp lands on the requested value and stays there
    // </summary>
    #[test]
    fn completes_a_single_frame_transition_exactly() {
        let mut ramp = GainRamp::new(Gain::UNITY, FrameCount(1)).unwrap();
        let target = Gain::new(0.3).unwrap();
        ramp.retarget(target);
        assert_eq!(ramp.advance_frame(), target);
        assert_eq!(ramp.advance_frame(), target);
        assert_eq!(ramp.current(), target);
    }

    // <summary>
    /// Linear ramps stay monotonic and match rounded values exactly on narrow intervals
    // </summary>
    #[test]
    fn stays_finite_monotonic_and_linear_between_endpoints() {
        let frames = 239;
        let total = frames as f64;
        let below_unity = f32::from_bits(1.0_f32.to_bits() - 1);
        for (low, high) in [
            (0.0, 1.0),
            (0.1, 0.7),
            (0.0, f32::MIN_POSITIVE),
            (below_unity, 1.0),
        ] {
            // An absolute epsilon would accept any gain in either narrow interval.
            let require_exact = high - low <= f32::EPSILON;
            for (start, end) in [(low, high), (high, low)] {
                let initial = Gain::new(start).unwrap();
                let mut ramp = GainRamp::new(initial, FrameCount(frames)).unwrap();
                let target = Gain::new(end).unwrap();
                ramp.retarget(target);
                let mut previous = start;
                for frame in 1..=frames {
                    let value = ramp.advance_frame().get();
                    assert!(value.is_finite());
                    assert!((previous.min(end)..=previous.max(end)).contains(&value));

                    let elapsed = frame as f64;
                    let weighted_sum =
                        (total - elapsed) * f64::from(start) + elapsed * f64::from(end);
                    let expected = (weighted_sum / total) as f32;
                    if require_exact {
                        assert_eq!(value, expected, "{start:?} to {end:?} at frame {frame}");
                    } else {
                        assert!((value - expected).abs() <= f32::EPSILON);
                    }
                    previous = value;
                }
                assert_eq!(ramp.current(), target);
                assert_eq!(ramp.advance_frame(), target);
            }
        }
    }

    // <summary>
    /// A changed destination starts a full transition from the last rendered gain
    // </summary>
    #[test]
    fn retargets_without_jumping_or_restarting_identical_commands() {
        let mut ramp = GainRamp::new(Gain::SILENCE, FrameCount(4)).unwrap();
        ramp.retarget(Gain::UNITY);
        assert_eq!(ramp.advance_frame().get(), 0.25);
        ramp.retarget(Gain::UNITY);
        assert_eq!(ramp.advance_frame().get(), 0.5);

        ramp.retarget(Gain::SILENCE);
        assert_eq!(ramp.current().get(), 0.5);
        for expected in [0.375, 0.25, 0.125, 0.0] {
            ramp.retarget(Gain::SILENCE);
            assert_eq!(ramp.advance_frame().get(), expected);
        }
    }

    // <summary>
    /// Differently sized blocks yield the same sequence including the final short block
    // </summary>
    #[test]
    fn block_boundaries_preserve_progress() {
        let target = Gain::new(0.3).unwrap();
        let mut continuous = GainRamp::new(Gain::UNITY, FrameCount(17)).unwrap();
        continuous.retarget(target);
        let expected: [Gain; 17] = std::array::from_fn(|_| continuous.advance_frame());

        for block_size in [1, 2, 5, 16] {
            let mut split = GainRamp::new(Gain::UNITY, FrameCount(17)).unwrap();
            split.retarget(target);
            for block in expected.chunks(block_size) {
                for &gain in block {
                    assert_eq!(split.advance_frame(), gain);
                }
                assert_eq!(Some(split.current()), block.last().copied());
            }
            assert_eq!(split.current(), target);
        }
    }

    // <summary>
    /// A maximum-length fade retains its last small step and stops counting at the limit
    // </summary>
    #[test]
    fn handles_the_full_frame_count_range_in_constant_space() {
        let mut ramp = GainRamp::new(Gain::SILENCE, FrameCount(usize::MAX)).unwrap();
        ramp.retarget(Gain::UNITY);
        assert!(ramp.advance_frame().get() > 0.0);

        // Inspect distant positions without rendering usize::MAX frames.
        ramp.elapsed = usize::MAX / 2;
        assert!((ramp.current().get() - 0.5).abs() <= f32::EPSILON);
        ramp.elapsed = usize::MAX - 1;
        assert_eq!(ramp.advance_frame(), Gain::UNITY);
        ramp.retarget(Gain::SILENCE);
        ramp.elapsed = usize::MAX - 2;
        assert!(ramp.advance_frame().get() > 0.0);
        assert_eq!(ramp.advance_frame(), Gain::SILENCE);
        assert_eq!(ramp.advance_frame(), Gain::SILENCE);
        assert_eq!(ramp.elapsed, usize::MAX);
    }
}
