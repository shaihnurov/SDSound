// <summary>
//! Validates the format and dimensions of interleaved `f32` audio
// </summary>

use std::error::Error;
use std::fmt;
use std::num::{NonZeroU32, NonZeroUsize};

use crate::sample_count;

// <summary>
/// A length in complete frames, each containing one sample per channel
// </summary>
///
/// ```compile_fail,E0308
/// use sdsound_domain::audio::{FrameCount, SampleCount};
///
/// let frames: FrameCount = SampleCount(480);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameCount(
    // <summary>
    /// Number of frames in the span
    // </summary>
    ///
    /// [`sample_count`] accepts zero. [`AudioFormat::block_dimensions`] requires at least one.
    pub usize,
);

// <summary>
/// A length in individual samples across all channels
// </summary>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SampleCount(
    // <summary>
    /// Number of samples, including zero for an empty slice
    // </summary>
    ///
    /// For an interleaved `f32` slice, use its length directly.
    pub usize,
);

// <summary>
/// A zero-based frame index on one source's own timeline
// </summary>
///
/// ```compile_fail,E0308
/// use sdsound_domain::audio::{OutputFramePosition, SourceFramePosition};
///
/// let output: OutputFramePosition = SourceFramePosition(0);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceFramePosition(
    // <summary>
    /// Frame index since the start of this source's timeline
    // </summary>
    ///
    /// The caller keeps track of which source owns the position.
    pub u64,
);

// <summary>
/// A zero-based frame index on the receiver's output timeline
// </summary>
///
/// ```compile_fail,E0308
/// use sdsound_domain::audio::{FrameCount, OutputFramePosition};
///
/// let length: FrameCount = OutputFramePosition(240);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputFramePosition(
    // <summary>
    /// Frame index since the start of the receiver's output timeline
    // </summary>
    ///
    /// Each output frame advances the index by one regardless of channel count.
    pub u64,
);

// <summary>
/// The rate and channel count of interleaved internal `f32` samples
// </summary>
///
/// Channel count alone does not specify speaker positions or channel order.
/// Device formats and network encodings are separate from this representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AudioFormat {
    // <summary>
    /// Complete frames per second
    // </summary>
    sample_rate_hz: NonZeroU32,
    // <summary>
    /// Samples per frame
    // </summary>
    channels: NonZeroUsize,
}

// <summary>
/// Checks format inputs and derives sizes for complete interleaved frames
// </summary>
impl AudioFormat {
    // <summary>
    /// Creates an internal format from a rate in hertz and a channel count
    // </summary>
    ///
    /// # Errors
    ///
    /// Returns [`FormatError::ZeroSampleRate`] or [`FormatError::ZeroChannels`]
    /// when the corresponding input is zero.
    pub fn new(sample_rate_hz: u32, channels: usize) -> Result<Self, FormatError> {
        Ok(Self {
            sample_rate_hz: NonZeroU32::new(sample_rate_hz).ok_or(FormatError::ZeroSampleRate)?,
            channels: NonZeroUsize::new(channels).ok_or(FormatError::ZeroChannels)?,
        })
    }

    // <summary>
    /// Returns the sample rate in hertz
    // </summary>
    #[must_use]
    pub const fn sample_rate_hz(self) -> NonZeroU32 {
        self.sample_rate_hz
    }

    // <summary>
    /// Returns the number of channels in each frame
    // </summary>
    #[must_use]
    pub const fn channels(self) -> NonZeroUsize {
        self.channels
    }

    // <summary>
    /// Calculates the sample count and storage size for a nonempty block
    // </summary>
    ///
    /// Both products must fit in [`usize`]. This checks arithmetic only.
    /// A valid byte count can exceed [`isize::MAX`] or available memory.
    ///
    /// # Errors
    ///
    /// Returns [`FormatError::EmptyBlock`] for zero frames,
    /// [`FormatError::SampleCountOverflow`] if frames times channels overflows,
    /// or [`FormatError::ByteCountOverflow`] if the `f32` storage size overflows.
    pub fn block_dimensions(self, frames: FrameCount) -> Result<BlockDimensions, FormatError> {
        if frames.0 == 0 {
            return Err(FormatError::EmptyBlock);
        }

        let samples =
            sample_count(frames.0, self.channels).ok_or(FormatError::SampleCountOverflow)?;
        let storage_bytes = samples
            .checked_mul(size_of::<f32>())
            .ok_or(FormatError::ByteCountOverflow)?;

        Ok(BlockDimensions {
            format: self,
            frames,
            samples: SampleCount(samples),
            storage_bytes,
        })
    }
}

// <summary>
/// Checked dimensions of a nonempty block of complete interleaved frames
// </summary>
///
/// Construct with [`AudioFormat::block_dimensions`]. No samples are stored.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockDimensions {
    // <summary>
    /// Format used for both size calculation and length validation
    // </summary>
    format: AudioFormat,
    // <summary>
    /// Nonzero number of complete frames
    // </summary>
    frames: FrameCount,
    // <summary>
    /// Checked product of frames and channels
    // </summary>
    samples: SampleCount,
    // <summary>
    /// Checked size of all interleaved samples in bytes
    // </summary>
    storage_bytes: usize,
}

// <summary>
/// Exposes validated sizes and checks an actual sample length against them
// </summary>
impl BlockDimensions {
    // <summary>
    /// Returns the format of this block
    // </summary>
    #[must_use]
    pub const fn format(&self) -> AudioFormat {
        self.format
    }

    // <summary>
    /// Returns the number of complete frames in this block
    // </summary>
    #[must_use]
    pub const fn frames(&self) -> FrameCount {
        self.frames
    }

    // <summary>
    /// Returns the number of samples across all channels in this block
    // </summary>
    #[must_use]
    pub const fn samples(&self) -> SampleCount {
        self.samples
    }

    // <summary>
    /// Returns the mathematical size of the internal `f32` samples in bytes
    // </summary>
    #[must_use]
    pub const fn storage_bytes(&self) -> usize {
        self.storage_bytes
    }

    // <summary>
    /// Checks that a sample length covers exactly this block
    // </summary>
    ///
    /// # Errors
    ///
    /// Returns [`FormatError::IncompleteFrame`] for a partial final frame or
    /// [`FormatError::SampleCountMismatch`] for too few or too many whole frames.
    ///
    /// # Examples
    ///
    /// ```
    /// use sdsound_domain::audio::{AudioFormat, FormatError, FrameCount, SampleCount};
    ///
    /// let block = AudioFormat::new(44_100, 2)?.block_dimensions(FrameCount(2))?;
    /// let samples = [0.0_f32; 4];
    /// block.validate_sample_count(SampleCount(samples.len()))?;
    /// assert_eq!(block.validate_sample_count(SampleCount(3)), Err(FormatError::IncompleteFrame));
    /// # Ok::<(), FormatError>(())
    /// ```
    pub fn validate_sample_count(&self, actual: SampleCount) -> Result<(), FormatError> {
        if actual == self.samples {
            Ok(())
        } else if actual.0 % self.format.channels != 0 {
            Err(FormatError::IncompleteFrame)
        } else {
            Err(FormatError::SampleCountMismatch)
        }
    }
}

// <summary>
/// A format, block size or interleaved length validation failure
// </summary>
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatError {
    // <summary>
    /// The sample rate is zero hertz
    // </summary>
    ZeroSampleRate,
    // <summary>
    /// A frame has no channels
    // </summary>
    ZeroChannels,
    // <summary>
    /// A nonempty block was requested with zero frames
    // </summary>
    EmptyBlock,
    // <summary>
    /// The number of interleaved samples exceeds `usize::MAX`
    // </summary>
    SampleCountOverflow,
    // <summary>
    /// The sample count fits but the storage size exceeds `usize::MAX` bytes
    // </summary>
    ByteCountOverflow,
    // <summary>
    /// The sample length is not a multiple of the channel count
    // </summary>
    IncompleteFrame,
    // <summary>
    /// The sample length contains a different number of whole frames
    // </summary>
    SampleCountMismatch,
}

// <summary>
/// Describes each validation failure without including sample data
// </summary>
impl fmt::Display for FormatError {
    // <summary>
    /// Writes the failed format or size constraint
    // </summary>
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroSampleRate => "sample rate must be positive",
            Self::ZeroChannels => "channel count must be positive",
            Self::EmptyBlock => "a block must contain at least one frame",
            Self::SampleCountOverflow => "sample count exceeds usize::MAX",
            Self::ByteCountOverflow => "sample storage exceeds usize::MAX bytes",
            Self::IncompleteFrame => "sample length ends in a partial frame",
            Self::SampleCountMismatch => "sample length does not match the block",
        })
    }
}

// <summary>
/// Reports domain validation failures without an underlying device error
// </summary>
impl Error for FormatError {}

#[cfg(test)]
mod tests {
    // <summary>
    //! Checks format invariants, interleaved lengths and frame positions
    // </summary>

    use super::*;

    // <summary>
    /// The reference stereo block holds 480 internal samples in 1,920 bytes
    // </summary>
    #[test]
    fn stereo_block_at_48_khz_has_the_expected_dimensions() {
        let stereo = AudioFormat::new(48_000, 2).unwrap();
        let block = stereo.block_dimensions(FrameCount(240)).unwrap();

        assert_eq!(block.format(), stereo);
        assert_eq!(block.format().sample_rate_hz().get(), 48_000);
        assert_eq!(block.format().channels().get(), 2);
        assert_eq!(block.frames(), FrameCount(240));
        assert_eq!(block.samples(), SampleCount(480));
        assert_eq!(block.storage_bytes(), 1_920);
        assert_eq!(block.validate_sample_count(SampleCount(480)), Ok(()));
    }

    // <summary>
    /// Storage depends on the frame and channel counts at any positive rate
    // </summary>
    #[test]
    fn supports_mono_and_multichannel_blocks_at_other_rates() {
        for (rate, channels, frames, samples, bytes) in
            [(44_100, 1, 441, 441, 1_764), (96_000, 6, 128, 768, 3_072)]
        {
            let format = AudioFormat::new(rate, channels).unwrap();
            let block = format.block_dimensions(FrameCount(frames)).unwrap();

            assert_eq!(format.sample_rate_hz().get(), rate);
            assert_eq!(format.channels().get(), channels);
            assert_eq!(block.samples(), SampleCount(samples));
            assert_eq!(block.storage_bytes(), bytes);
        }
    }

    // <summary>
    /// One frame at one hertz with one channel needs a single sample
    // </summary>
    #[test]
    fn accepts_the_smallest_nonempty_block() {
        let mono = AudioFormat::new(1, 1).unwrap();
        let block = mono.block_dimensions(FrameCount(1)).unwrap();

        assert_eq!(block.samples(), SampleCount(1));
        assert_eq!(block.storage_bytes(), size_of::<f32>());
        assert_eq!(block.validate_sample_count(SampleCount(1)), Ok(()));
    }

    // <summary>
    /// Both format fields must be positive
    // </summary>
    #[test]
    fn rejects_zero_rate_and_zero_channels_separately() {
        assert_eq!(AudioFormat::new(0, 2), Err(FormatError::ZeroSampleRate));
        assert_eq!(AudioFormat::new(48_000, 0), Err(FormatError::ZeroChannels));
    }

    // <summary>
    /// A zero-length span has a sample count but cannot form a block
    // </summary>
    #[test]
    fn rejects_empty_blocks_without_restricting_sample_count() {
        let format = AudioFormat::new(48_000, 2).unwrap();
        assert_eq!(sample_count(0, format.channels()), Some(0));
        assert_eq!(
            format.block_dimensions(FrameCount(0)),
            Err(FormatError::EmptyBlock)
        );
    }

    // <summary>
    /// A partial frame is invalid even when the length is a multiple of two
    // </summary>
    #[test]
    fn rejects_incomplete_frames_on_either_side_of_the_expected_length() {
        let format = AudioFormat::new(48_000, 6).unwrap();
        let block = format.block_dimensions(FrameCount(2)).unwrap();

        for samples in [1, 10, 11, 13, 14] {
            assert_eq!(
                block.validate_sample_count(SampleCount(samples)),
                Err(FormatError::IncompleteFrame)
            );
        }
    }

    // <summary>
    /// Whole frames must fill the block exactly
    // </summary>
    #[test]
    fn rejects_empty_short_and_oversized_sample_lengths() {
        let stereo = AudioFormat::new(44_100, 2).unwrap();
        let block = stereo.block_dimensions(FrameCount(2)).unwrap();

        for samples in [0, 2, 6] {
            assert_eq!(
                block.validate_sample_count(SampleCount(samples)),
                Err(FormatError::SampleCountMismatch)
            );
        }
    }

    // <summary>
    /// The widest format is valid even when one frame exceeds the byte limit
    // </summary>
    #[test]
    fn accepts_maximum_format_inputs_and_checks_storage_separately() {
        let format = AudioFormat::new(u32::MAX, usize::MAX).unwrap();
        assert_eq!(format.sample_rate_hz(), NonZeroU32::MAX);
        assert_eq!(format.channels(), NonZeroUsize::MAX);
        assert_eq!(sample_count(1, format.channels()), Some(usize::MAX));
        assert_eq!(
            format.block_dimensions(FrameCount(1)),
            Err(FormatError::ByteCountOverflow)
        );
    }

    // <summary>
    /// Sample multiplication fails before any byte calculation can wrap
    // </summary>
    #[test]
    fn rejects_the_first_stereo_sample_overflow() {
        let stereo = AudioFormat::new(48_000, 2).unwrap();
        let first_overflow = usize::MAX / 2 + 1;
        assert_eq!(
            stereo.block_dimensions(FrameCount(first_overflow)),
            Err(FormatError::SampleCountOverflow)
        );
    }

    // <summary>
    /// Arithmetic can succeed beyond the size limit of a Rust allocation
    // </summary>
    #[test]
    fn accepts_the_largest_whole_sample_storage_size() {
        let mono = AudioFormat::new(44_100, 1).unwrap();
        let samples = usize::MAX / size_of::<f32>();
        let block = mono.block_dimensions(FrameCount(samples)).unwrap();

        assert_eq!(block.samples(), SampleCount(samples));
        assert_eq!(
            block.storage_bytes(),
            usize::MAX - usize::MAX % size_of::<f32>()
        );
        assert!(isize::try_from(block.storage_bytes()).is_err());
        assert_eq!(block.validate_sample_count(SampleCount(samples)), Ok(()));
    }

    // <summary>
    /// One more mono sample fits in usize while its storage size does not
    // </summary>
    #[test]
    fn rejects_the_first_byte_overflow_with_a_valid_sample_count() {
        let mono = AudioFormat::new(44_100, 1).unwrap();
        let first_overflow = usize::MAX / size_of::<f32>() + 1;
        assert_eq!(
            sample_count(first_overflow, mono.channels()),
            Some(first_overflow)
        );
        assert_eq!(
            mono.block_dimensions(FrameCount(first_overflow)),
            Err(FormatError::ByteCountOverflow)
        );
    }

    // <summary>
    /// Both timelines start at zero and retain their full index range
    // </summary>
    #[test]
    fn positions_preserve_zero_and_large_frame_indices() {
        for index in [0, 240, u64::from(u32::MAX) + 1, u64::MAX] {
            assert_eq!(SourceFramePosition(index).0, index);
            assert_eq!(OutputFramePosition(index).0, index);
        }
    }
}
