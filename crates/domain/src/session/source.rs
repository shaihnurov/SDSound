// <summary>
//! Maintains the identity and listening controls of one logical source
// </summary>

use crate::audio::{FrameCount, Gain, GainError, GainRamp};

// <summary>
/// A stable logical source identifier within a listening session
// </summary>
///
/// The future Application layer will assign unique identifiers, check session
/// membership and reject stale commands. This value carries no device information.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SourceId(
    // <summary>
    /// Opaque value assigned by the caller
    // </summary>
    u64,
);

// <summary>
/// Wraps an explicitly assigned session-local identity
// </summary>
impl SourceId {
    // <summary>
    /// Creates an identifier without reserving it or checking uniqueness
    // </summary>
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
}

// <summary>
/// Independent gain, mute and transition progress for one source
// </summary>
///
/// Muting affects listening only. The stream stays connected. Stopping a
/// session or revoking permission must never wait for a gain transition.
/// Commands and frame advances require no allocation, locks or clock reads.
#[derive(Debug)]
pub struct SourceState {
    // <summary>
    /// Identity fixed for the lifetime of this source
    // </summary>
    id: SourceId,
    // <summary>
    /// Configured gain saved only while muted, including an explicit zero
    // </summary>
    muted_gain: Option<Gain>,
    // <summary>
    /// Transition to silence while muted or to the configured gain otherwise
    // </summary>
    ramp: GainRamp,
}

// <summary>
/// Applies desired control states independently of output block boundaries
// </summary>
impl SourceState {
    // <summary>
    /// Creates an unmuted source already at its initial gain
    // </summary>
    ///
    /// Each subsequent change of effective target takes `transition_frames`
    /// output frames. A single frame reaches the target on the next advance.
    ///
    /// # Errors
    ///
    /// Returns [`GainError::ZeroTransitionFrames`] for a zero-length transition.
    pub fn new(
        id: SourceId,
        initial_gain: Gain,
        transition_frames: FrameCount,
    ) -> Result<Self, GainError> {
        Ok(Self {
            id,
            muted_gain: None,
            ramp: GainRamp::new(initial_gain, transition_frames)?,
        })
    }

    // <summary>
    /// Returns the identity of this source
    // </summary>
    #[must_use]
    pub const fn id(&self) -> SourceId {
        self.id
    }

    // <summary>
    /// Returns the configured gain of this source even while muted
    // </summary>
    #[must_use]
    pub fn configured_gain(&self) -> Gain {
        self.muted_gain.unwrap_or(self.ramp.target())
    }

    // <summary>
    /// Returns the current effective gain without advancing the transition
    // </summary>
    #[must_use]
    pub fn effective_gain(&self) -> Gain {
        self.ramp.current()
    }

    // <summary>
    /// Returns the requested mute state immediately, including during a fade
    // </summary>
    #[must_use]
    pub const fn is_muted(&self) -> bool {
        self.muted_gain.is_some()
    }

    // <summary>
    /// Clears mute and ramps directly to a changed volume from the current gain
    // </summary>
    ///
    /// Resubmitting the configured gain preserves both mute and ramp progress.
    /// Changing the configured gain to zero clears mute even during a fade to silence.
    pub fn set_gain(&mut self, gain: Gain) {
        if gain != self.configured_gain() {
            self.muted_gain = None;
            self.ramp.retarget(gain);
        }
    }

    // <summary>
    /// Ramps to silence on mute and back to the configured gain on unmute
    // </summary>
    ///
    /// Repeating the current mute state preserves the saved gain and progress.
    pub fn set_muted(&mut self, muted: bool) {
        match (muted, self.muted_gain) {
            (true, None) => {
                self.muted_gain = Some(self.ramp.target());
                self.ramp.retarget(Gain::SILENCE);
            }
            (false, Some(gain)) => {
                self.muted_gain = None;
                self.ramp.retarget(gain);
            }
            _ => {}
        }
    }

    // <summary>
    /// Advances one output frame and returns the gain for all its channels
    // </summary>
    ///
    /// Call once per frame across successive blocks. The first call after a
    /// target change takes the first linear step. The final step returns the
    /// exact target, which remains stable until another change.
    #[must_use]
    pub fn advance_frame(&mut self) -> Gain {
        self.ramp.advance_frame()
    }
}

#[cfg(test)]
mod tests {
    // <summary>
    //! Checks independent source controls and interruptions of active transitions
    // </summary>

    use super::*;

    // <summary>
    /// Creates a source with a four-frame transition for control sequences
    // </summary>
    fn source(initial: Gain) -> SourceState {
        SourceState::new(SourceId::new(1), initial, FrameCount(4)).unwrap()
    }

    // <summary>
    /// Checks three intermediate frames and an exact, stable fourth frame
    // </summary>
    fn check_transition(source: &mut SourceState, steps: [f32; 3], target: Gain) {
        for expected in steps {
            let gain = source.advance_frame();
            assert!((gain.get() - expected).abs() <= f32::EPSILON);
            assert_eq!(source.effective_gain(), gain);
        }
        assert_eq!(source.advance_frame(), target);
        assert_eq!(source.advance_frame(), target);
    }

    // <summary>
    /// A source starts at its supplied gain without an implicit fade
    // </summary>
    #[test]
    fn starts_unmuted_with_a_stable_identity() {
        let initial = Gain::new(0.7).unwrap();
        let mut input = source(initial);
        assert_eq!(input.id(), SourceId::new(1));
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), initial);
        assert_eq!(input.effective_gain(), initial);
        assert_eq!(input.advance_frame(), initial);
        input.set_muted(true);
        input.set_gain(Gain::UNITY);
        assert_eq!(input.id(), SourceId::new(1));
    }

    // <summary>
    /// Invalid durations fail before a source can accept commands
    // </summary>
    #[test]
    fn rejects_a_zero_frame_duration() {
        let result = SourceState::new(SourceId::new(0), Gain::UNITY, FrameCount(0));
        assert_eq!(result.unwrap_err(), GainError::ZeroTransitionFrames);
    }

    // <summary>
    /// Setting the same volume repeatedly leaves a running transition on schedule
    // </summary>
    #[test]
    fn repeated_gain_commands_preserve_progress() {
        let mut input = source(Gain::SILENCE);
        for expected in [0.25, 0.5, 0.75, 1.0] {
            input.set_gain(Gain::UNITY);
            assert_eq!(input.configured_gain(), Gain::UNITY);
            assert_eq!(input.advance_frame().get(), expected);
        }
    }

    // <summary>
    /// Muting saves the selected volume until an explicit unmute restores it
    // </summary>
    #[test]
    fn mute_preserves_and_unmute_restores_the_configured_gain() {
        let selected = Gain::new(0.7).unwrap();
        let mut input = source(selected);
        input.set_muted(true);
        assert!(input.is_muted());
        assert_eq!(input.configured_gain(), selected);
        assert_eq!(input.effective_gain(), selected);
        check_transition(&mut input, [0.525, 0.35, 0.175], Gain::SILENCE);

        input.set_muted(false);
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), selected);
        assert_eq!(input.effective_gain(), Gain::SILENCE);
        check_transition(&mut input, [0.175, 0.35, 0.525], selected);
    }

    // <summary>
    /// Interrupting a volume increase saves the destination and fades from the current gain
    // </summary>
    #[test]
    fn mute_during_an_increase_keeps_the_requested_gain() {
        let mut input = source(Gain::SILENCE);
        input.set_gain(Gain::UNITY);
        assert_eq!(input.advance_frame().get(), 0.25);
        input.set_muted(true);
        assert_eq!(input.configured_gain(), Gain::UNITY);
        assert_eq!(input.effective_gain().get(), 0.25);
        check_transition(&mut input, [0.1875, 0.125, 0.0625], Gain::SILENCE);
        input.set_muted(false);
        check_transition(&mut input, [0.25, 0.5, 0.75], Gain::UNITY);
    }

    // <summary>
    /// Unmuting before silence reverses the fade from its last rendered frame
    // </summary>
    #[test]
    fn unmute_interrupts_a_mute_transition() {
        let mut input = source(Gain::UNITY);
        input.set_muted(true);
        assert_eq!(input.advance_frame().get(), 0.75);
        input.set_muted(false);
        assert_eq!(input.effective_gain().get(), 0.75);
        check_transition(&mut input, [0.8125, 0.875, 0.9375], Gain::UNITY);
    }

    // <summary>
    /// Adjusting a silent muted source skips the previously saved gain
    // </summary>
    #[test]
    fn changing_volume_while_muted_restores_only_the_new_gain() {
        let mut input = source(Gain::new(0.7).unwrap());
        input.set_muted(true);
        check_transition(&mut input, [0.525, 0.35, 0.175], Gain::SILENCE);

        let selected = Gain::new(0.3).unwrap();
        input.set_gain(selected);
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), selected);
        assert_eq!(input.effective_gain(), Gain::SILENCE);
        check_transition(&mut input, [0.075, 0.15, 0.225], selected);
    }

    // <summary>
    /// Adjusting volume during a mute fade goes directly to the new target
    // </summary>
    #[test]
    fn changing_volume_during_a_mute_fade_clears_mute_immediately() {
        let mut input = source(Gain::UNITY);
        input.set_muted(true);
        assert_eq!(input.advance_frame().get(), 0.75);
        let selected = Gain::new(0.25).unwrap();
        input.set_gain(selected);
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), selected);
        assert_eq!(input.effective_gain().get(), 0.75);
        check_transition(&mut input, [0.625, 0.5, 0.375], selected);
    }

    // <summary>
    /// Repeating mute, unmute or the saved volume never changes the restore point
    // </summary>
    #[test]
    fn repeated_commands_preserve_mute_and_both_fades() {
        let selected = Gain::new(0.5).unwrap();
        let mut input = source(selected);
        for expected in [0.375, 0.25, 0.125, 0.0] {
            input.set_muted(true);
            input.set_gain(selected);
            assert!(input.is_muted());
            assert_eq!(input.configured_gain(), selected);
            assert_eq!(input.advance_frame().get(), expected);
        }
        input.set_gain(selected);
        assert!(input.is_muted());
        for expected in [0.125, 0.25, 0.375, 0.5] {
            input.set_muted(false);
            assert!(!input.is_muted());
            assert_eq!(input.advance_frame().get(), expected);
        }
    }

    // <summary>
    /// Zero volume can be muted and unmuted without producing sound
    // </summary>
    #[test]
    fn zero_configured_gain_is_distinct_from_mute() {
        let mut input = source(Gain::SILENCE);
        assert!(!input.is_muted());
        input.set_muted(true);
        input.set_gain(Gain::SILENCE);
        assert!(input.is_muted());
        assert_eq!(input.advance_frame(), Gain::SILENCE);
        input.set_muted(false);
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), Gain::SILENCE);
        check_transition(&mut input, [0.0; 3], Gain::SILENCE);
    }

    // <summary>
    /// Selecting zero during a mute fade clears mute without restarting the fade
    // </summary>
    #[test]
    fn a_changed_volume_can_keep_the_same_effective_target() {
        let mut input = source(Gain::UNITY);
        input.set_muted(true);
        assert_eq!(input.advance_frame().get(), 0.75);
        input.set_gain(Gain::SILENCE);
        assert!(!input.is_muted());
        assert_eq!(input.configured_gain(), Gain::SILENCE);
        for expected in [0.5, 0.25, 0.0] {
            assert_eq!(input.advance_frame().get(), expected);
        }
    }

    // <summary>
    /// Changing or advancing one source leaves the other source's controls and progress alone
    // </summary>
    #[test]
    fn two_sources_advance_independently_at_different_rates() {
        let mut first = source(Gain::UNITY);
        let mut second =
            SourceState::new(SourceId::new(u64::MAX), Gain::SILENCE, FrameCount(2)).unwrap();
        assert_ne!(first.id(), second.id());
        second.set_gain(Gain::UNITY);
        assert_eq!(second.advance_frame().get(), 0.5);
        assert_eq!(first.effective_gain(), Gain::UNITY);

        first.set_muted(true);
        assert_eq!(first.advance_frame().get(), 0.75);
        first.set_gain(Gain::new(0.25).unwrap());
        assert_eq!(first.advance_frame().get(), 0.625);
        assert!(!second.is_muted());
        assert_eq!(second.configured_gain(), Gain::UNITY);
        assert_eq!(second.effective_gain().get(), 0.5);
        assert_eq!(second.advance_frame(), Gain::UNITY);
        assert_eq!(first.advance_frame().get(), 0.5);
    }
}
