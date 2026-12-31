// <summary>
//! Mixes up to two independently controlled inputs into one interleaved block
// </summary>

use super::{BlockDimensions, FormatError, Gain, SampleCount};
use crate::session::SourceState;

// <summary>
/// Mixes two optional sources into caller-owned interleaved `f32` storage
// </summary>
///
/// Supply time-aligned samples at the block's rate and in the agreed channel
/// order. Pass `None` for a disconnected source. For each `Some((state, samples))`,
/// the mixer calls [`SourceState::advance_frame`] once per output frame, even
/// when `samples` is empty. Keep each state across blocks.
///
/// Only complete input frames contribute. With `channels` samples per frame,
/// the consumed prefix is `min(samples.len() / channels, block.frames().0)`
/// frames. Missing frames and individual non-finite samples contribute silence.
/// Excess samples stay with the caller. No input is retained or queued.
///
/// Each contribution has a fixed factor of `0.5` in addition to the frame's
/// effective gain, even for a single source. The mixer uses `f64` intermediates
/// and clamps only the sum to `[-1.0, 1.0]` before converting back to `f32`.
/// It overwrites the entire output without allocation or blocking.
///
/// # Errors
///
/// Returns [`FormatError::IncompleteFrame`] for a partial output frame or
/// [`FormatError::SampleCountMismatch`] for the wrong number of complete frames.
/// On error the entire supplied output is silenced and neither source advances.
///
/// # Examples
///
/// ```
/// use sdsound_domain::audio::{AudioFormat, FrameCount, Gain, mix};
/// use sdsound_domain::session::{SourceId, SourceState};
///
/// let block = AudioFormat::new(48_000, 2)?.block_dimensions(FrameCount(2))?;
/// let mut a = SourceState::new(SourceId::new(1), Gain::UNITY, FrameCount(4))?;
/// let mut b = SourceState::new(SourceId::new(2), Gain::new(0.5)?, FrameCount(2))?;
/// let mut output = [0.0; 4];
/// mix(
///     block,
///     Some((&mut a, &[1.0, -1.0, 0.5, 0.0])),
///     Some((&mut b, &[1.0, 1.0, -1.0, 0.5])),
///     &mut output,
/// )?;
/// assert_eq!(output, [0.75, -0.25, 0.0, 0.125]);
///
/// a.set_muted(true);
/// mix(block, Some((&mut a, &[])), None, &mut output)?;
/// assert_eq!(output, [0.0; 4]);
/// assert_eq!(a.effective_gain().get(), 0.5);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn mix(
    block: BlockDimensions,
    mut a: Option<(&mut SourceState, &[f32])>,
    mut b: Option<(&mut SourceState, &[f32])>,
    output: &mut [f32],
) -> Result<(), FormatError> {
    if let Err(error) = block.validate_sample_count(SampleCount(output.len())) {
        output.fill(0.0);
        return Err(error);
    }

    let channels = block.format().channels().get();
    for frame in output.chunks_exact_mut(channels) {
        let (samples_a, gain_a) = next_frame(&mut a, channels);
        let (samples_b, gain_b) = next_frame(&mut b, channels);
        for (channel, sample) in frame.iter_mut().enumerate() {
            let first = contribution(samples_a.get(channel), gain_a);
            let second = contribution(samples_b.get(channel), gain_b);
            *sample = (first + second).clamp(-1.0, 1.0) as f32;
        }
    }
    Ok(())
}

// <summary>
/// Advances a connected source and borrows only its next complete frame
// </summary>
fn next_frame<'a>(
    input: &mut Option<(&mut SourceState, &'a [f32])>,
    channels: usize,
) -> (&'a [f32], Gain) {
    let Some((state, samples)) = input else {
        return (&[], Gain::SILENCE);
    };
    let gain = state.advance_frame();
    let Some((frame, rest)) = samples.split_at_checked(channels) else {
        return (&[], gain);
    };
    *samples = rest;
    (frame, gain)
}

// <summary>
/// Weights one finite sample with fixed headroom before summation
// </summary>
fn contribution(sample: Option<&f32>, gain: Gain) -> f64 {
    // Keep both products in f64 so half a subnormal can still contribute to the sum.
    match sample {
        Some(&value) if value.is_finite() => 0.5 * f64::from(gain.get()) * f64::from(value),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    // <summary>
    //! Checks individual contributions before summation and peak protection
    // </summary>

    use super::*;

    // <summary>
    /// Missing and non-finite samples contribute zero even at unity gain
    // </summary>
    #[test]
    fn silences_only_unavailable_or_non_finite_samples() {
        assert_eq!(contribution(None, Gain::UNITY), 0.0);
        for sample in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(contribution(Some(&sample), Gain::UNITY), 0.0);
        }
    }

    // <summary>
    /// Both finite extremes retain their full weighted magnitude before clamping
    // </summary>
    #[test]
    fn applies_headroom_without_clipping_finite_inputs() {
        for sample in [f32::MIN, f32::MAX, f32::from_bits(1)] {
            let weighted = contribution(Some(&sample), Gain::UNITY);
            assert_eq!(weighted + weighted, f64::from(sample));
        }
    }
}
