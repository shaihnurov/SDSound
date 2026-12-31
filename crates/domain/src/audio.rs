// <summary>
//! Defines interleaved audio blocks, independent timelines, gain and two-source mixing
// </summary>
//!
//! # Examples
//!
//! ```
//! use sdsound_domain::audio::{AudioFormat, FormatError, FrameCount, SampleCount};
//!
//! let stereo = AudioFormat::new(48_000, 2)?;
//! let block = stereo.block_dimensions(FrameCount(240))?;
//! assert_eq!(block.samples(), SampleCount(480));
//! assert_eq!(block.storage_bytes(), 1_920);
//! block.validate_sample_count(SampleCount(480))?;
//! # Ok::<(), FormatError>(())
//! ```

mod format;
mod gain;
mod mixer;

pub use format::{
    AudioFormat, BlockDimensions, FormatError, FrameCount, OutputFramePosition, SampleCount,
    SourceFramePosition,
};
pub(crate) use gain::GainRamp;
pub use gain::{Gain, GainError};
pub use mixer::mix;
