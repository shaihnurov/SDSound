// <summary>
//! Defines portable audio formats, checked block sizes and per-source controls
// </summary>

use std::num::NonZeroUsize;

pub mod audio;
pub mod session;

// <summary>
/// Returns the number of samples needed to hold complete audio frames
// </summary>
///
/// Each frame contains one sample per channel. Returns `Some(0)` for zero
/// frames and `None` if the sample count exceeds [`usize::MAX`].
///
/// # Examples
///
/// ```
/// use sdsound_domain::sample_count;
/// use std::num::NonZeroUsize;
///
/// let stereo = NonZeroUsize::new(2).unwrap();
/// assert_eq!(sample_count(480, stereo), Some(960));
/// ```
#[must_use]
pub fn sample_count(frames: usize, channels: NonZeroUsize) -> Option<usize> {
    frames.checked_mul(channels.get())
}

// <summary>
/// Checks interleaved sample counts and overflow boundaries
// </summary>
#[cfg(test)]
mod tests {
    use super::*;

    // <summary>
    /// Two channels per stereo frame
    // </summary>
    const STEREO: NonZeroUsize = NonZeroUsize::new(2).unwrap();

    // <summary>
    /// A mono frame contains one sample
    // </summary>
    #[test]
    fn mono_has_one_sample_per_frame() {
        assert_eq!(sample_count(480, NonZeroUsize::MIN), Some(480));
    }

    // <summary>
    /// A stereo frame contains both left and right samples
    // </summary>
    #[test]
    fn stereo_has_two_samples_per_frame() {
        assert_eq!(sample_count(256, STEREO), Some(512));
    }

    // <summary>
    /// All six channels contribute to each frame
    // </summary>
    #[test]
    fn counts_all_channels_in_six_channel_audio() {
        let channels = NonZeroUsize::new(6).unwrap();
        assert_eq!(sample_count(128, channels), Some(768));
    }

    // <summary>
    /// An empty buffer needs no samples even at the channel limit
    // </summary>
    #[test]
    fn zero_frames_need_no_samples() {
        assert_eq!(sample_count(0, NonZeroUsize::MAX), Some(0));
    }

    // <summary>
    /// Either factor can reach the limit when the other is one
    // </summary>
    #[test]
    fn accepts_the_maximum_sample_count() {
        assert_eq!(
            sample_count(usize::MAX, NonZeroUsize::MIN),
            Some(usize::MAX)
        );
        assert_eq!(sample_count(1, NonZeroUsize::MAX), Some(usize::MAX));
    }

    // <summary>
    /// The largest valid stereo count is one sample below `usize::MAX`
    // </summary>
    #[test]
    fn accepts_the_largest_representable_stereo_frame_count() {
        assert_eq!(sample_count(usize::MAX / 2, STEREO), Some(usize::MAX - 1));
    }

    // <summary>
    /// One more stereo frame would wrap the sample count to zero
    // </summary>
    #[test]
    fn rejects_the_first_overflowing_stereo_frame_count() {
        assert_eq!(sample_count(usize::MAX / 2 + 1, STEREO), None);
    }

    // <summary>
    /// Overflow remains detectable when wrapping would produce a nonzero count
    // </summary>
    #[test]
    fn rejects_overflow_at_the_maximum_frame_count() {
        assert_eq!(sample_count(usize::MAX, STEREO), None);
    }
}
