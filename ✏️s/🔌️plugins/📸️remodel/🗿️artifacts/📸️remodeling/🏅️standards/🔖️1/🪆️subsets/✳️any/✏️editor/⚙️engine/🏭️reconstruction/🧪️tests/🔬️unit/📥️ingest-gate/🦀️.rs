//! 📥️ Frame ingest tests of the staged reconstruction engine: the blur gate, the stride and frame cap and the video push counts with the flat and checker frame fixtures. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video as remodeling_video;

// #region 🔖️TestFixtures
/// 🎨️ Flat mid-gray `w x h` frame with zero gradient energy — a stand-in for a heavily blurred/
/// defocused capture, deliberately below any sensible relative-sharpness threshold.
fn flat_frame(w: u32, h: u32) -> remodeling_image::ImageRgba8 {
    let mut img = remodeling_image::ImageRgba8::new(w, h);
    for px in img.data.chunks_mut(4) {
        px[0] = 128;
        px[1] = 128;
        px[2] = 128;
        px[3] = 255;
    }
    img
}

/// 🏁️ High-contrast `cell`-pixel checkerboard — strong Scharr gradient energy everywhere, a stand-in
/// for a crisp, well-focused frame.
pub(super) fn checker_frame(w: u32, h: u32, cell: u32) -> remodeling_image::ImageRgba8 {
    let mut img = remodeling_image::ImageRgba8::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let on = ((x / cell.max(1)) + (y / cell.max(1))).is_multiple_of(2);
            let v = if on { 235u8 } else { 20u8 };
            let idx = ((y * w + x) * 4) as usize;
            img.data[idx] = v;
            img.data[idx + 1] = v;
            img.data[idx + 2] = v;
            img.data[idx + 3] = 255;
        }
    }
    img
}

/// 🖼️ Smooth textured frame whose content sits `shift` pixels to the left, at the given contrast.
fn textured_frame(w: u32, h: u32, shift: u32, contrast: f64) -> remodeling_image::ImageRgba8 {
    let cell = |x: u32, y: u32| f64::from((x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) >> 24);
    let mut img = remodeling_image::ImageRgba8::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (f64::from(x + shift) / 12.0, f64::from(y) / 12.0);
            let (column, row, a, b) = (u as u32, v as u32, u.fract(), v.fract());
            let value = (cell(column, row) * (1.0 - a) + cell(column + 1, row) * a) * (1.0 - b) + (cell(column, row + 1) * (1.0 - a) + cell(column + 1, row + 1) * a) * b;
            let value = (128.0 + (value - 128.0) * contrast).round().clamp(0.0, 255.0) as u8;
            let idx = ((y * w + x) * 4) as usize;
            img.data[idx..idx + 4].copy_from_slice(&[value, value, value, 255]);
        }
    }
    img
}
// #endregion 🔖️TestFixtures

// #region 🔖️InputTests
/// 🌓️ A photo two stops darker stays, a blurred one goes, whatever their order. Scores: `🧫️fixtures/🌓️exposure-sharpness.json`.
#[test]
fn the_blur_gate_tells_dark_photos_from_blurred_ones() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🌓️exposure-sharpness.json")).expect("fixture");
    let side = fixture["side"].as_u64().expect("side") as u32;
    let mut source = FrameSource::new(IngestParams { skip_still_frames: false, ..IngestParams::default() });
    for (index, photo) in fixture["photos"].as_array().expect("photos").iter().enumerate() {
        let (gain, blur) = (photo["gain"].as_f64().expect("gain"), photo["blur"].as_u64().expect("blur") as i64);
        let value = |x: i64, y: i64| (40 + (x.rem_euclid(i64::from(side)) * 7 + y.rem_euclid(i64::from(side)) * 13) % 11 * 16) as f64;
        let mut image = remodeling_image::ImageRgba8::new(side, side);
        for (pixel, rgba) in image.data.chunks_exact_mut(4).enumerate() {
            let (x, y) = ((pixel as u32 % side) as i64, (pixel as u32 / side) as i64);
            let sum: f64 = (-blur..=blur).flat_map(|dy| (-blur..=blur).map(move |dx| (dx, dy))).map(|(dx, dy)| value(x + dx, y + dy)).sum();
            let level = (gain * sum / ((2 * blur + 1) * (2 * blur + 1)) as f64).round() as u8;
            rgba.copy_from_slice(&[level, level, level, 255]);
        }
        let score = f64::from(sharpness_score(&image));
        let expected = photo["sharpness"].as_f64().expect("sharpness");
        assert!((score - expected).abs() <= 1e-3 * expected.max(1e-3), "photo {index}: {score} against {expected}");
        let accepted = source.push_frame(index as u32, image, index as f64) == FrameAcceptance::Accepted;
        assert_eq!(accepted, photo["accepted"].as_bool().expect("accepted"), "photo {index}");
    }
}

#[test]
fn push_frame_blur_gate_rejects_planted_blurred_frame() {
    let mut source = FrameSource::new(IngestParams::default());
    let mut outcomes = Vec::new();
    for i in 0..10u32 {
        let img = if i == 5 { flat_frame(32, 32) } else { checker_frame(32, 32, 4) };
        outcomes.push(source.push_frame(i, img, f64::from(i) * 33.3));
    }
    assert_eq!(outcomes[5], FrameAcceptance::RejectedBlur, "planted flat frame at index 5 must be rejected as blur, got {:?}", outcomes[5]);
    for (i, outcome) in outcomes.iter().enumerate() {
        if i != 5 {
            assert_eq!(*outcome, FrameAcceptance::Accepted, "sharp frame at index {i} should be accepted, got {outcome:?}");
        }
    }
    assert_eq!(source.accepted_count(), 9);
}

#[test]
fn push_frame_stride_and_max_frames_sample() {
    let mut source = FrameSource::new(IngestParams { stride: 2, max_frames: 3, min_sharpness: 0.0, rolling_window: 15, skip_still_frames: false });
    let mut accepted = 0;
    for i in 0..10u32 {
        if source.push_frame(i, checker_frame(16, 16, 4), f64::from(i)) == FrameAcceptance::Accepted {
            accepted += 1;
        }
    }
    assert_eq!(accepted, 3, "stride 2 + max_frames 3 should accept exactly 3 of 10 offered frames");
    assert_eq!(source.accepted_count(), 3);
}

#[test]
fn push_video_blur_gate_reports_counts() {
    let frames: Vec<Vec<u8>> = (0..9u32)
        .map(|i| {
            let img = if i == 4 { flat_frame(24, 24) } else { checker_frame(24, 24, 3) };
            remodeling_image::encode_jpeg(&img, 90)
        })
        .collect();
    let bytes = remodeling_video::container_providers::mp4::write_mjpeg(&frames, 10.0);
    let mut source = FrameSource::new(IngestParams { skip_still_frames: false, ..IngestParams::default() });
    let opts = remodeling_video::VideoIngestOptions { stride: 1, max_frames: 0, max_long_edge_px: 0 };
    let report = source.push_video(&bytes, &opts).expect("mjpeg mp4 push_video should succeed");
    assert_eq!(report.frames_extracted, 9);
    assert_eq!(report.frames_accepted, 8);
    assert_eq!(report.frames_rejected_blur, 1);
    assert_eq!(report.frames_rejected_sampling, 0);
    assert_eq!(source.accepted_count(), 8);
}
// #endregion 🔖️InputTests

// #region 🔖️StillFrames
const STILL_FRAMES: &str = include_str!("../../🧫️fixtures/🧍️still-frames.json");

#[test]
fn only_frames_that_moved_against_the_last_kept_one_enter() {
    let fixture: serde_json::Value = serde_json::from_str(STILL_FRAMES).expect("fixture");
    let (width, height) = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    for case in fixture["cases"].as_array().unwrap() {
        let mut source = FrameSource::new(IngestParams::default());
        for (index, shift) in case["shifts"].as_array().unwrap().iter().enumerate() {
            source.accept_with_sharpness(index as u32, textured_frame(width, height, shift.as_u64().unwrap() as u32, 1.0), index as f64, FrameCapture::default(), true, 1.0);
        }
        let kept: Vec<u64> = source.frames().iter().map(|frame| u64::from(frame.index)).collect();
        let expected: Vec<u64> = case["kept"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap()).collect();
        assert_eq!(kept, expected, "{}", case["name"]);
    }
}

#[test]
fn the_sharper_of_two_still_frames_stays() {
    let mut source = FrameSource::new(IngestParams::default());
    assert_eq!(source.push_frame(0, textured_frame(640, 480, 0, 0.7), 0.0), FrameAcceptance::Accepted);
    assert_eq!(source.push_frame(1, textured_frame(640, 480, 0, 1.0), 1.0), FrameAcceptance::ReplacedStill { slot: 0, replaced: 0 });
    assert_eq!(source.push_frame(2, textured_frame(640, 480, 0, 0.8), 2.0), FrameAcceptance::RejectedStill);
    assert_eq!(source.frames().iter().map(|frame| frame.index).collect::<Vec<_>>(), [1]);
}

#[test]
fn a_motion_run_keeps_still_frames_and_a_reconstruction_does_not() {
    for (motion, kept) in [(None, 1), (Some(MotionConfig { max_tracks: 8, window_px: 15, min_quality: 0.1, min_length: 2, static_threshold_px: 2.0 }), 3)] {
        let mut engine = ReconstructionEngine::new(&EngineParams { motion, ..EngineParams::default() });
        for index in 0..3 {
            engine.push_frame(index, textured_frame(640, 480, 0, 1.0), f64::from(index));
        }
        assert_eq!(engine.accepted_frame_count(), kept);
    }
}
// #endregion 🔖️StillFrames
