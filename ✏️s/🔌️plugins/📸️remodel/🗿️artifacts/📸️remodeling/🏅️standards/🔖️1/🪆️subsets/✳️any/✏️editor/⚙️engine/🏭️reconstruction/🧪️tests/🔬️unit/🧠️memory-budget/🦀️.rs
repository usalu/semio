//! 🧠️ Memory budget of the staged reconstruction engine: the bytes its calls request and release on this thread, counted by the
//! allocator of the test binary and read after every unit. See [`super`].

use super::uncalibrated_orbit::photographed;
use super::*;
use semio_framework_value_testing_allocator::observe_retirement_allocations;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;

const ENGINE_PEAK_BYTES: isize = 200 * 1024 * 1024;

/// 🧮️ Runs `operation` and adds what it requested and released to `held`.
fn counted<T>(held: &mut isize, operation: impl FnOnce() -> T) -> T {
    let (result, (requested, released)) = observe_retirement_allocations(operation);
    *held += requested as isize - released as isize;
    result
}

/// 🧠️ Runs a capture through the engine and returns the most bytes it held between two units, printing that peak and the
/// bytes kept of every stage.
fn engine_peak(count_of_frames: usize, (width, height): (u32, u32)) -> isize {
    let pictures: Vec<remodeling_image::ImageRgba8> = (0..count_of_frames).map(|index| photographed(index, count_of_frames, width, height)).collect();
    let mebibytes = |bytes: isize| bytes as f64 / 1048576.0;
    let mut held = 0;
    let mut engine = counted(&mut held, || {
        let mut engine = ReconstructionEngine::new(&crate::editor::remodeling::engine::build_engine_params(&Default::default()));
        engine.enable_frame_reload(FRAME_RESIDENT_BYTES);
        engine
    });
    for (index, picture) in pictures.iter().enumerate() {
        counted(&mut held, || engine.push_frame_with_sharpness(index as u32, picture.clone(), index as f64 * 500.0, sharpness_score(picture), FrameCapture::default()));
    }
    let (mut highest, mut peak) = (held, held);
    let mut last = engine.stage();
    loop {
        if let Some(slot) = engine.missing_frame() {
            let picture = engine.frames[slot].index as usize;
            assert!(counted(&mut held, || engine.supply_frame(slot, pictures[picture].clone())));
            peak = peak.max(held);
        }
        let status = counted(&mut held, || engine.advance(1));
        peak = peak.max(held);
        if engine.stage() != last {
            highest = highest.max(peak);
            eprintln!("[MEMORY] {count_of_frames}x{width}x{height} {last:?}: peak {:.1} MiB, kept {:.1} MiB", mebibytes(peak), mebibytes(held));
            peak = held;
            last = engine.stage();
        }
        match status {
            EngineStatus::Working { .. } => {}
            EngineStatus::Done => break,
            EngineStatus::Failed(message) => panic!("engine failed: {message}"),
        }
    }
    highest
}

#[test]
#[ignore = "a capture of realistic size, run on demand in an optimised build"]
fn thirty_photos_of_1600_by_1200_stay_within_the_memory_budget() {
    let peak = engine_peak(30, (1_600, 1_200));
    assert!(peak <= ENGINE_PEAK_BYTES, "engine peak {} MiB", peak >> 20);
}

#[test]
#[ignore = "a capture of realistic size, run on demand in an optimised build"]
fn sixty_frames_of_1920_by_1080_stay_within_the_memory_budget() {
    let peak = engine_peak(60, (1_920, 1_080));
    assert!(peak <= ENGINE_PEAK_BYTES, "engine peak {} MiB", peak >> 20);
}
