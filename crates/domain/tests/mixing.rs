// <summary>
//! Exercises the public two-source mixer with synthetic interleaved audio
// </summary>

#![cfg(test)]

use sdsound_domain::audio::{AudioFormat, BlockDimensions, FormatError, FrameCount, Gain, mix};
use sdsound_domain::session::{SourceId, SourceState};

// <summary>
/// Validates the requested output dimensions at 48 kHz
// </summary>
fn block(channels: usize, frames: usize) -> BlockDimensions {
    AudioFormat::new(48_000, channels)
        .unwrap()
        .block_dimensions(FrameCount(frames))
        .unwrap()
}

// <summary>
/// Starts an independent source at the given gain and transition length
// </summary>
fn source(id: u64, gain: Gain, frames: usize) -> SourceState {
    SourceState::new(SourceId::new(id), gain, FrameCount(frames)).unwrap()
}

// <summary>
/// Unity inputs add with fixed headroom, including silence and opposite phases
// </summary>
#[test]
fn mixes_mono_reference_samples() {
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::UNITY, 4);
    let mut output = [f32::NAN; 7];
    mix(
        block(1, 7),
        Some((&mut a, &[1.0, 1.0, 1.0, -1.0, 0.0, f32::NAN, 0.8])),
        Some((&mut b, &[1.0, 0.0, -1.0, -1.0, 0.0, 1.0, 0.4])),
        &mut output,
    )
    .unwrap();
    assert_eq!(output[..6], [1.0, 0.5, 0.0, -1.0, 0.0, 0.5]);
    // Allow one f32 spacing at 0.6 for rounding the decimal inputs and sum.
    assert!((output[6] - 0.6).abs() <= f32::EPSILON / 2.0);
}

// <summary>
/// Removing either source leaves the other at its own fixed level
// </summary>
#[test]
fn disconnecting_sources_never_normalizes_the_remaining_stereo_signal() {
    let stereo = block(2, 2);
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::new(0.5).unwrap(), 2);
    let first = [1.0, -1.0, 0.5, 0.0];
    let second = [1.0, 1.0, -1.0, 0.5];
    let mut output = [9.0; 4];

    mix(
        stereo,
        Some((&mut a, &first)),
        Some((&mut b, &second)),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, [0.75, -0.25, 0.0, 0.125]);
    mix(stereo, Some((&mut a, &first)), None, &mut output).unwrap();
    assert_eq!(output, [0.5, -0.5, 0.25, 0.0]);

    a.set_muted(true);
    mix(stereo, None, Some((&mut b, &second)), &mut output).unwrap();
    assert_eq!(output, [0.25, 0.25, -0.25, 0.125]);
    mix(stereo, None, None, &mut output).unwrap();
    assert_eq!(output, [0.0; 4]);
    assert_eq!(a.effective_gain(), Gain::UNITY);
    assert_eq!(b.effective_gain().get(), 0.5);
}

// <summary>
/// A four-frame mute and unmute each take one step per stereo pair
// </summary>
#[test]
fn applies_each_fade_step_to_both_channels() {
    let mut a = source(1, Gain::UNITY, 4);
    let input = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
    let mut output = [f32::NAN; 8];
    a.set_muted(true);
    mix(block(2, 4), Some((&mut a, &input)), None, &mut output).unwrap();
    assert_eq!(
        output,
        [0.375, -0.375, 0.25, -0.25, 0.125, -0.125, 0.0, 0.0]
    );
    assert_eq!(a.effective_gain(), Gain::SILENCE);

    a.set_muted(false);
    mix(block(2, 4), Some((&mut a, &input)), None, &mut output).unwrap();
    assert_eq!(
        output,
        [0.125, -0.125, 0.25, -0.25, 0.375, -0.375, 0.5, -0.5]
    );
    assert_eq!(a.effective_gain(), Gain::UNITY);
}

// <summary>
/// Isolated channels expose each ramp and a third channel carries their sum
// </summary>
#[test]
fn advances_different_ramps_independently_across_three_channels() {
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::SILENCE, 2);
    a.set_muted(true);
    b.set_gain(Gain::UNITY);
    let mut output = [0.0; 3];
    for expected in [
        [0.375, -0.25, 0.5],
        [0.25, -0.5, 0.5],
        [0.125, -0.5, 0.375],
        [0.0, -0.5, 0.25],
    ] {
        mix(
            block(3, 1),
            Some((&mut a, &[1.0, 0.0, 1.0])),
            Some((&mut b, &[0.0, -1.0, 0.5])),
            &mut output,
        )
        .unwrap();
        assert_eq!(output, expected);
    }
}

// <summary>
/// A changed volume interrupts mute while repeated requests preserve both ramps
// </summary>
#[test]
fn retargets_a_fade_without_changing_the_other_source() {
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::UNITY, 4);
    let mut output = [0.0];
    for expected in [0.625, 0.5] {
        a.set_muted(true);
        mix(
            block(1, 1),
            Some((&mut a, &[1.0])),
            Some((&mut b, &[0.5])),
            &mut output,
        )
        .unwrap();
        assert_eq!(output, [expected]);
    }

    // B contributes 0.25 while A ramps from 0.5 to 0.25 over four new frames.
    for expected in [0.46875, 0.4375, 0.40625, 0.375] {
        a.set_gain(Gain::new(0.25).unwrap());
        assert!(!a.is_muted());
        mix(
            block(1, 1),
            Some((&mut a, &[1.0])),
            Some((&mut b, &[0.5])),
            &mut output,
        )
        .unwrap();
        assert_eq!(output, [expected]);
        assert_eq!(b.effective_gain(), Gain::UNITY);
    }
}

// <summary>
/// Short and partial stereo inputs use the same complete prefix and keep time
// </summary>
#[test]
fn advances_through_underruns_and_resumes_at_the_current_gain() {
    for samples in [&[1.0, -1.0][..], &[1.0, -1.0, 9.0]] {
        let mut a = source(1, Gain::SILENCE, 4);
        let mut b = source(2, Gain::UNITY, 4);
        a.set_gain(Gain::UNITY);
        let mut output = [f32::NAN; 4];
        mix(
            block(2, 2),
            Some((&mut a, samples)),
            Some((&mut b, &[0.0, 1.0, -0.5, 0.5])),
            &mut output,
        )
        .unwrap();
        assert_eq!(output, [0.125, 0.375, -0.25, 0.25]);
        assert_eq!(a.effective_gain().get(), 0.5);

        let mut frame = [7.0; 2];
        mix(block(2, 1), Some((&mut a, &[])), None, &mut frame).unwrap();
        assert_eq!(frame, [0.0; 2]);
        assert_eq!(a.effective_gain().get(), 0.75);
        mix(block(2, 1), Some((&mut a, &[1.0, -1.0])), None, &mut frame).unwrap();
        assert_eq!(frame, [0.5, -0.5]);
    }
}

// <summary>
/// An incomplete second input cannot leak any channel of the partial frame
// </summary>
#[test]
fn keeps_complete_multichannel_frames_and_silences_only_the_missing_frame() {
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::UNITY, 4);
    let mut output = [f32::NAN; 6];
    mix(
        block(3, 2),
        Some((&mut a, &[1.0, 0.0, -1.0, -0.5, 1.0, 0.5])),
        Some((&mut b, &[0.5, -0.5, 1.0, 9.0, 9.0])),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, [0.75, -0.25, 0.0, -0.25, 0.5, 0.25]);
}

// <summary>
/// The caller can supply the untouched suffix of an oversized input next
// </summary>
#[test]
fn consumes_only_the_requested_prefix() {
    let stereo = block(2, 2);
    let samples = [1.0, -1.0, 0.5, -0.5, -1.0, 1.0, 1.0, 0.0];
    let mut b = source(2, Gain::SILENCE, 4);
    b.set_gain(Gain::UNITY);
    let mut output = [0.0; 4];
    mix(stereo, None, Some((&mut b, &samples)), &mut output).unwrap();
    assert_eq!(output, [0.125, -0.125, 0.125, -0.125]);
    assert_eq!(b.effective_gain().get(), 0.5);

    let tail = &samples[stereo.samples().0..];
    mix(stereo, None, Some((&mut b, tail)), &mut output).unwrap();
    assert_eq!(output, [-0.375, 0.375, 0.5, 0.0]);
    assert_eq!(b.effective_gain(), Gain::UNITY);
}

// <summary>
/// Non-finite samples leave adjacent channels, the other source and gain progress intact
// </summary>
#[test]
fn sanitizes_each_sample_independently_during_a_ramp() {
    let mut a = source(1, Gain::SILENCE, 4);
    let mut b = source(2, Gain::UNITY, 4);
    a.set_gain(Gain::UNITY);
    let first = [
        f32::NAN,
        1.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.5,
        -1.0,
        1.0,
        f32::NAN,
    ];
    let second = [
        1.0,
        0.0,
        -1.0,
        0.5,
        f32::INFINITY,
        f32::NAN,
        f32::NEG_INFINITY,
        f32::NAN,
    ];
    let mut output = [f32::NAN; 8];
    mix(
        block(2, 4),
        Some((&mut a, &first)),
        Some((&mut b, &second)),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, [0.5, 0.125, -0.5, 0.25, 0.1875, -0.375, 0.5, 0.0]);
    assert_eq!(a.effective_gain(), Gain::UNITY);
}

// <summary>
/// Peak protection applies to the sum after cancellation and before rounding to f32
// </summary>
#[test]
fn clamps_only_the_final_sum_for_finite_extremes() {
    let mut a = source(1, Gain::UNITY, 1);
    let mut b = source(2, Gain::UNITY, 1);
    let tiny = f32::from_bits(1);
    for (first, second, expected) in [
        (f32::MAX, f32::MAX, 1.0),
        (f32::MIN, f32::MIN, -1.0),
        (f32::MAX, f32::MIN, 0.0),
        (2.0, -1.0, 0.5),
        (-2.0, 1.0, -0.5),
        (tiny, tiny, tiny),
        (-tiny, -tiny, -tiny),
    ] {
        let mut output = [f32::NAN];
        mix(
            block(1, 1),
            Some((&mut a, &[first])),
            Some((&mut b, &[second])),
            &mut output,
        )
        .unwrap();
        assert!(output[0].is_finite() && (-1.0..=1.0).contains(&output[0]));
        assert_eq!(output, [expected]);
    }
}

// <summary>
/// Large opposing contributions preserve a small residual at non-unity gain
// </summary>
#[test]
fn preserves_residual_signal_before_final_clamping() {
    let mut a = source(1, Gain::new(0.75).unwrap(), 1);
    let mut b = source(2, Gain::UNITY, 1);
    let mut output = [f32::NAN];
    mix(
        block(1, 1),
        Some((&mut a, &[16_000_002.0_f32])),
        Some((&mut b, &[-12_000_002.0_f32])),
        &mut output,
    )
    .unwrap();
    // Rounding 6_000_000.75 to f32 makes it cancel -6_000_001.0 exactly.
    // Clipping the contributions to 1.0 and -1.0 also erases the residual.
    assert_eq!(output, [-0.25_f32]);
}

// <summary>
/// Every invalid output is cleared in full without consuming either transition
// </summary>
#[test]
fn rejects_wrong_output_lengths_before_touching_sources() {
    let mut a = source(1, Gain::UNITY, 4);
    let mut b = source(2, Gain::SILENCE, 4);
    a.set_muted(true);
    b.set_gain(Gain::UNITY);
    let first = [1.0, 0.0, 1.0, 0.0];
    let second = [0.0, 1.0, 0.0, 1.0];
    for (len, error) in [
        (0, FormatError::SampleCountMismatch),
        (2, FormatError::SampleCountMismatch),
        (6, FormatError::SampleCountMismatch),
        (3, FormatError::IncompleteFrame),
        (5, FormatError::IncompleteFrame),
    ] {
        let mut storage = [f32::NAN; 7];
        let (output, guard) = storage.split_at_mut(len);
        let result = mix(
            block(2, 2),
            Some((&mut a, &first)),
            Some((&mut b, &second)),
            output,
        );
        assert_eq!(result, Err(error));
        assert!(output.iter().all(|&sample| sample == 0.0));
        assert!(guard.iter().all(|sample| sample.is_nan()));
        assert!(a.is_muted() && !b.is_muted());
        assert_eq!(a.configured_gain(), Gain::UNITY);
        assert_eq!(b.configured_gain(), Gain::UNITY);
        assert_eq!(a.effective_gain(), Gain::UNITY);
        assert_eq!(b.effective_gain(), Gain::SILENCE);
    }

    let mut output = [9.0; 4];
    mix(
        block(2, 2),
        Some((&mut a, &first)),
        Some((&mut b, &second)),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, [0.375, 0.125, 0.25, 0.25]);
}

// <summary>
/// Even dimensions exceeding the allocation limit require only the supplied storage
// </summary>
#[test]
fn clears_a_small_slice_for_the_largest_representable_block() {
    let largest = block(1, usize::MAX / size_of::<f32>());
    let mut output = [9.0; 3];
    assert_eq!(
        mix(largest, None, None, &mut output),
        Err(FormatError::SampleCountMismatch)
    );
    assert_eq!(output, [0.0; 3]);
}

// <summary>
/// Renders the same two ramps in mono and returns sample bits and final gains by source
// </summary>
fn render(block_frames: usize, swap: bool) -> ([u32; 7], Gain, Gain) {
    let mut a = source(1, Gain::UNITY, 9);
    let mut b = source(2, Gain::SILENCE, 5);
    a.set_muted(true);
    b.set_gain(Gain::new(0.7).unwrap());
    let first = [1.0, -0.5, 0.3, 0.0, -1.0, 0.25, 0.4];
    let second = [0.2, 0.0, -1.0, 0.5, 0.75, f32::NAN, -0.8];
    let mut output = [f32::NAN; 7];
    for ((out, samples_a), samples_b) in output
        .chunks_mut(block_frames)
        .zip(first.chunks(block_frames))
        .zip(second.chunks(block_frames))
    {
        let input_a = Some((&mut a, samples_a));
        let input_b = Some((&mut b, samples_b));
        let mono = block(1, out.len());
        if swap {
            mix(mono, input_b, input_a, out).unwrap();
        } else {
            mix(mono, input_a, input_b, out).unwrap();
        }
    }
    (
        output.map(f32::to_bits),
        a.effective_gain(),
        b.effective_gain(),
    )
}

// <summary>
/// Repetition, slot order and block boundaries preserve every sample and both gains
// </summary>
#[test]
fn repeats_the_same_mix_across_slot_orders_and_block_sizes() {
    let expected = render(7, false);
    for frames in 1..=7 {
        assert_eq!(render(frames, false), expected);
        assert_eq!(render(frames, true), expected);
    }
}
