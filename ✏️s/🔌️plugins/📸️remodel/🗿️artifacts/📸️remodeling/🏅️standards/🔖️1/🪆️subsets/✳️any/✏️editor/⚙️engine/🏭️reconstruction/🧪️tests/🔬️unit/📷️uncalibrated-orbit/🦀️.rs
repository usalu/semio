//! 📷️ The `synthetic-orbit` photos as a user imports them: document default parameters and no camera calibration. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;

const FIXTURE: &str = include_str!("../../🧫️fixtures/📷️uncalibrated-orbit.json");

fn extent(positions: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for point in positions {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    [high[0] - low[0], high[1] - low[1], high[2] - low[2]]
}

/// 🖼️ A photo of the orbit.
fn photo(index: usize) -> remodeling_image::ImageRgba8 {
    let (_, bytes) = semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames().nth(index).expect("photo of the orbit");
    semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image("image/png", bytes).expect("decodes")
}

/// 🌾️ One pixel's sensor noise in grey levels, roughly normal with a deviation of two.
fn sensor_grain(noise: &mut geometry::random::Rng) -> f64 {
    ((0..3).map(|_| noise.next_f64()).sum::<f64>() - 1.5) * 4.0
}

/// 🧵️ Value noise in `-1..1` on a lattice of the given spacing.
fn value_noise(u: f64, v: f64, spacing: f64, salt: u64) -> f64 {
    let (x, y) = (u / spacing, v / spacing);
    let (x0, y0) = (x.floor(), y.floor());
    let at = |dx: i64, dy: i64| {
        let mut hash = salt ^ ((x0 as i64 + dx) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((y0 as i64 + dy) as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        hash = (hash ^ (hash >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((hash >> 32) as f64 / f64::from(u32::MAX)) * 2.0 - 1.0
    };
    let (tx, ty) = (x - x0, y - y0);
    (at(0, 0) * (1.0 - tx) + at(1, 0) * tx) * (1.0 - ty) + (at(0, 1) * (1.0 - tx) + at(1, 1) * tx) * ty
}

/// 🪵️ Colour of a surface point: blotches of several sizes, down to a few pixels of the photo, as a real surface has.
fn surface_colour(u: f64, v: f64, surface: u64) -> [f64; 3] {
    let detail = 0.40 * value_noise(u, v, 0.22, surface) + 0.30 * value_noise(u, v, 0.07, surface + 1) + 0.20 * value_noise(u, v, 0.025, surface + 2) + 0.15 * value_noise(u, v, 0.01, surface + 3);
    let tint = [[150.0, 90.0, 70.0], [80.0, 100.0, 150.0], [90.0, 140.0, 90.0], [150.0, 140.0, 80.0], [140.0, 90.0, 140.0], [90.0, 140.0, 145.0], [125.0, 120.0, 110.0]][(surface % 7) as usize];
    tint.map(|channel| channel * (1.0 + 1.1 * detail))
}

/// 📸️ Photo `index` of `count` around a textured block on a textured floor, as a phone takes it: perspective rays, a slight blur, a few percent of exposure change and sensor noise. No camera data comes with it.
pub(super) fn photographed(index: usize, count: usize, width: u32, height: u32) -> remodeling_image::ImageRgba8 {
    photographed_through(index, count, width, height, 0.85 * f64::from(width))
}

/// 🔎️ [`photographed`] through a lens of `focal` pixels.
pub(super) fn photographed_through(index: usize, count: usize, width: u32, height: u32, focal: f64) -> remodeling_image::ImageRgba8 {
    let angle = std::f64::consts::TAU * index as f64 / count as f64;
    let eye = [4.2 * angle.cos(), 1.9, 4.2 * angle.sin()];
    let pose = super::synthetic_scene::look_at_pose(eye, [0.0, 0.0, 0.0]).0.inverse();
    let exposure = 1.0 + 0.05 * (index as f64 * 2.4).sin();
    let origin = pose.act([0.0, 0.0, 0.0]);
    let (columns, rows) = (width as usize, height as usize);
    let mut sharp = vec![[0.0f64; 3]; columns * rows];
    for y in 0..rows {
        for x in 0..columns {
            let ahead = pose.act([(x as f64 + 0.5 - f64::from(width) / 2.0) / focal, (y as f64 + 0.5 - f64::from(height) / 2.0) / focal, 1.0]);
            let ray = [ahead[0] - origin[0], ahead[1] - origin[1], ahead[2] - origin[2]];
            let (mut near, mut far, mut face) = (f64::NEG_INFINITY, f64::INFINITY, 0usize);
            for axis in 0..3 {
                let (a, b) = ((-1.0 - origin[axis]) / ray[axis], (1.0 - origin[axis]) / ray[axis]);
                if a.min(b) > near {
                    (near, face) = (a.min(b), axis * 2 + usize::from(a > b));
                }
                far = far.min(a.max(b));
            }
            let floor = (-1.0 - origin[1]) / ray[1];
            let hit = |t: f64| [origin[0] + t * ray[0], origin[1] + t * ray[1], origin[2] + t * ray[2]];
            sharp[y * columns + x] = if near <= far && near > 0.0 {
                let p = hit(near);
                let axis = face / 2;
                surface_colour(p[(axis + 1) % 3], p[(axis + 2) % 3], face as u64)
            } else if floor > 0.0 && hit(floor)[0].hypot(hit(floor)[2]) < 7.0 {
                surface_colour(hit(floor)[0], hit(floor)[2], 6)
            } else {
                [120.0, 130.0, 150.0]
            };
        }
    }
    let mut noise = geometry::random::Rng::from_seed(0x9407_0000 + index as u64);
    let mut data = Vec::with_capacity(columns * rows * 4);
    for y in 0..rows {
        for x in 0..columns {
            let grain = sensor_grain(&mut noise);
            for channel in 0..3 {
                let mut value = 0.0;
                for (dy, wy) in [0.25, 0.5, 0.25].iter().enumerate() {
                    for (dx, wx) in [0.25, 0.5, 0.25].iter().enumerate() {
                        value += wx * wy * sharp[(y + dy).saturating_sub(1).min(rows - 1) * columns + (x + dx).saturating_sub(1).min(columns - 1)][channel];
                    }
                }
                data.push((value * exposure + grain).round().clamp(0.0, 255.0) as u8);
            }
            data.push(255);
        }
    }
    remodeling_image::ImageRgba8 { width, height, data }
}

/// 🧠️ Resident memory of this test process in MiB, as the operating system counts it.
fn resident_mib() -> f64 {
    let output = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output();
    output.ok().and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse::<f64>().ok()).map_or(0.0, |kib| kib / 1024.0)
}

#[test]
fn uncalibrated_orbit_photos_with_default_parameters_yield_a_mesh_of_the_cube() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let frames = fixture["frames"].as_u64().expect("frames") as usize;
    reconstruct(frames, (320, 240), photo, fixture["residentFrames"].as_u64().expect("resident frames") as usize);
}

#[test]
#[ignore = "a capture of realistic size, run on demand in an optimised build"]
fn thirty_photographed_1600_by_1200_views_reconstruct_within_the_resident_budget() {
    reconstruct(30, (1_600, 1_200), |index| photographed(index, 30, 1_600, 1_200), FRAME_RESIDENT_BYTES / (1_600 * 1_200 * 4));
}

fn reconstruct(frames: usize, (width, height): (u32, u32), photo: impl Fn(usize) -> remodeling_image::ImageRgba8, resident: usize) {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let expected = |name: &str| fixture["expected"][name].as_f64().expect("expected number");
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let mut engine = ReconstructionEngine::new(&params);
    engine.enable_frame_reload(resident * width as usize * height as usize * 4);
    let mut reloads = 0usize;
    for index in 0..frames {
        let image = photo(index);
        let sharpness = sharpness_score(&image);
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, sharpness, FrameCapture::default());
    }
    let started = std::time::Instant::now();
    let mut last = engine.stage();
    let mut longest = 0.0f64;
    let (mut advances, mut peak) = (0u64, resident_mib());
    let mut stage_started = std::time::Instant::now();
    loop {
        if let Some(slot) = engine.missing_frame() {
            assert!(engine.supply_frame(slot, photo(engine.frames[slot].index as usize)), "a released frame is taken back");
            reloads += 1;
        }
        let turn = std::time::Instant::now();
        let status = engine.advance(1);
        longest = longest.max(turn.elapsed().as_secs_f64() * 1000.0);
        advances += 1;
        if advances % 512 == 0 || engine.stage() != last {
            peak = peak.max(resident_mib());
        }
        if engine.stage() != last {
            eprintln!("[SCALE] {last:?}: {:.1}s, longest advance {longest:.1} ms, peak resident {peak:.0} MiB, total {:.1}s", stage_started.elapsed().as_secs_f64(), started.elapsed().as_secs_f64());
            longest = 0.0;
            stage_started = std::time::Instant::now();
            last = engine.stage();
        }
        match status {
            EngineStatus::Working { .. } => {}
            EngineStatus::Done => break,
            EngineStatus::Failed(message) => panic!("engine failed: {message}"),
        }
    }
    let sparse = engine.sparse_preview_bounded(usize::MAX, usize::MAX);
    let dense = engine.dense_positions().len();
    let mesh = engine.take_mesh().expect("a finished engine holds its mesh");
    let triangles = mesh.indices.len() / 3;
    let reconstruction = engine.reconstruction.as_ref().expect("reconstruction");
    let sparse_extent = extent(sparse.packed_points.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]));
    let mesh_extent = extent(mesh.positions.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]));
    let mut edges = std::collections::HashMap::new();
    for triangle in mesh.indices.chunks_exact(3) {
        for side in 0..3 {
            let (a, b) = (triangle[side], triangle[(side + 1) % 3]);
            *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
        }
    }
    let open = edges.values().filter(|&&uses| uses == 1).count();
    eprintln!("[SCALE] frames {frames} at {width}x{height}: cameras {} sparse {} dense {dense} vertices {} triangles {triangles} open edges {open} reloads {reloads} sparse extent {sparse_extent:?} mesh extent {mesh_extent:?}", sparse.camera_poses.len(), sparse.packed_points.len() / 3, mesh.positions.len() / 3);
    assert!(resident >= frames || reloads > 0, "frames beyond the resident ones are read again when a stage needs them");
    assert!(dense as f64 >= expected("minDensePoints"), "only {dense} dense points");
    assert!(triangles as f64 >= expected("minTriangles"), "only {triangles} triangles");
    for axis in 0..3 {
        let ratio = mesh_extent[axis] / sparse_extent[axis];
        assert!(ratio >= expected("minExtentOverSparseExtent") && ratio <= expected("maxExtentOverSparseExtent"), "axis {axis}: mesh extent {} against sparse extent {}", mesh_extent[axis], sparse_extent[axis]);
    }
}

/// 🔭️ The capture of [`photographed`] at one size, taken as far as the cameras: how many were placed, the sparse points, and how far the step from one camera to the next strays from the median step, as a share of it (the photos were taken at equal steps).
fn placed(frames: usize, width: u32, height: u32) -> (usize, usize, f64) {
    let params = crate::editor::remodeling::engine::build_engine_params(&Default::default());
    let mut engine = ReconstructionEngine::new(&params);
    for index in 0..frames {
        let image = photographed(index, frames, width, height);
        let sharpness = sharpness_score(&image);
        engine.push_frame_with_sharpness(index as u32, image, index as f64 * 500.0, sharpness, FrameCapture::default());
    }
    while engine.stage() != EngineStage::DenseStereo {
        assert!(matches!(engine.advance(1), EngineStatus::Working { .. }), "the cameras of {width}x{height} photos are placed");
    }
    let mut cameras = engine.reconstruction.as_ref().expect("reconstruction").cameras.clone();
    cameras.sort_by_key(|&(frame, _)| frame);
    let centres: Vec<[f64; 3]> = cameras.iter().map(|(_, pose)| pose.0.inverse().act([0.0; 3])).collect();
    let steps: Vec<f64> = cameras.windows(2).zip(centres.windows(2)).filter(|(pair, _)| pair[1].0 == pair[0].0 + 1).map(|(_, pair)| (0..3).map(|axis| (pair[1][axis] - pair[0][axis]).powi(2)).sum::<f64>().sqrt()).collect();
    let mut ordered = steps.clone();
    ordered.sort_by(f64::total_cmp);
    let median = ordered[ordered.len() / 2];
    let strays = steps.iter().map(|step| (step - median).abs() / median).fold(0.0f64, f64::max);
    (cameras.len(), engine.sparse_preview_bounded(usize::MAX, usize::MAX).packed_points.len() / 3, strays)
}

#[test]
fn photos_of_more_pixels_place_the_cameras_at_least_as_well() {
    let small = placed(30, 320, 240);
    let large = placed(30, 1_600, 1_200);
    eprintln!("[SCALE] cameras, sparse points and worst step deviation at 320x240 {small:?}, at 1600x1200 {large:?}");
    assert!(small.0 >= 29, "{small:?}");
    assert_eq!(large.0, 30, "{large:?}");
    assert!(large.1 >= small.1, "{large:?} against {small:?}");
    assert!(large.2 <= small.2.max(0.5), "{large:?} against {small:?}");
}

#[test]
fn doubled_photos_and_a_standstill_leave_the_frames_of_the_orbit_unchanged() {
    const COUNT: usize = 24;
    const STANDSTILL_FRAMES: usize = 60;
    let pictures: Vec<remodeling_image::ImageRgba8> = (0..COUNT).map(|index| photographed(index, COUNT, 640, 480)).collect();
    let kept = |order: &[usize]| {
        let mut engine = ReconstructionEngine::new(&EngineParams::default());
        for (position, &picture) in order.iter().enumerate() {
            engine.push_frame(position as u32, pictures[picture].clone(), position as f64);
        }
        engine.frame_source().frames().iter().map(|frame| order[frame.index as usize]).collect::<Vec<_>>()
    };
    let plain: Vec<usize> = (0..COUNT).collect();
    let doubled: Vec<usize> = plain.iter().flat_map(|&index| [index, index]).collect();
    let paused: Vec<usize> = plain.iter().flat_map(|&index| std::iter::repeat_n(index, if index == COUNT / 2 { STANDSTILL_FRAMES } else { 1 })).collect();
    assert_eq!(kept(&plain), plain, "every step of the orbit moves");
    assert_eq!(kept(&doubled), plain);
    assert_eq!(kept(&paused), plain);
}
