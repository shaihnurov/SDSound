// <summary>
//! Tracks independent volume and mute controls for each listening source
// </summary>
//!
//! # Examples
//!
//! ```
//! use sdsound_domain::audio::{FrameCount, Gain, GainError};
//! use sdsound_domain::session::{SourceId, SourceState};
//!
//! let frames = FrameCount(4);
//! let mut laptop = SourceState::new(SourceId::new(1), Gain::UNITY, frames)?;
//! let mut phone = SourceState::new(SourceId::new(2), Gain::SILENCE, frames)?;
//! laptop.set_muted(true);
//! phone.set_gain(Gain::new(0.5)?);
//!
//! assert_eq!(laptop.advance_frame(), Gain::new(0.75)?);
//! assert_eq!(phone.advance_frame(), Gain::new(0.125)?);
//! assert_eq!(laptop.configured_gain(), Gain::UNITY);
//! assert!(!phone.is_muted());
//! # Ok::<(), GainError>(())
//! ```

mod source;

pub use source::{SourceId, SourceState};
