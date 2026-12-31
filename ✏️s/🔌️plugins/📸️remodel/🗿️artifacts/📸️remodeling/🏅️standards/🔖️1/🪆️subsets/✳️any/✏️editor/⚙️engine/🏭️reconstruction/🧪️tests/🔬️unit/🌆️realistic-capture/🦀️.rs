//! 🌆️ Deterministic realistic captures with ground truth, run through the engine with its default parameters as the
//! product imports them, and measured. Scenes and bounds: `🧫️fixtures/🌆️realistic-captures.json`.
//!
//! Select with `REALISTIC_SCENES=a,b`, stop with `REALISTIC_UNTIL=poses|dense|done`, shrink the photos with
//! `REALISTIC_SCALE=0.5`, tune with `REALISTIC_PARAMS='{"targetFeatureCount":1500}'`, write files with `REALISTIC_OUT=dir`.

use super::*;
use semio_framework_value_testing_allocator::observe_retirement_allocations;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams;
use serde_json::{json, Value};
use std::time::Instant;

#[path = "🧱️scene/🦀️.rs"]
mod scene;
#[path = "📷️path/🦀️.rs"]
mod camera_path;
#[path = "🖼️effects/🦀️.rs"]
mod photo_effects;
#[path = "📏️measures/🦀️.rs"]
mod measures;

use camera_path::{look, path, phone, Camera};
use photo_effects::{blur, develop, render, Effects, Lens};
use scene::{length, normalize, sub, Body, Light, Material, Scene, Shape, V};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🌆️realistic-captures.json");
const TAU: f64 = std::f64::consts::TAU;
/// 📱️ Milliseconds between two sampled frames of the phone video.
const PHONE_FRAME_MS: f64 = 200.0;
/// 📱️ Read-out of a rolling shutter and exposure time of the phone, in sampled frames (20 ms each).
const PHONE_READOUT: f64 = 0.1;

fn number(value: &Value, key: &str, default: f64) -> f64 {
    value[key].as_f64().unwrap_or(default)
}

fn vector(value: &Value, key: &str, default: V) -> V {
    value[key].as_array().map_or(default, |entries| std::array::from_fn(|k| entries.get(k).and_then(Value::as_f64).unwrap_or(default[k])))
}

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn light(spec: &Value) -> Light {
    let value = &spec["light"];
    Light { direction: vector(value, "direction", [0.4, 0.85, 0.35]), ambient: number(value, "ambient", 0.55), diffuse: number(value, "diffuse", 0.5), shadows: value["shadows"].as_bool().unwrap_or(false) }
}

/// 📸️ One rendered capture: the stored files as the import leaves them, with everything true about them.
struct Capture {
    scene: Scene,
    cameras: Vec<Camera>,
    files: Vec<Vec<u8>>,
    frame_ms: f64,
    stored: (u32, u32),
    intrinsics: remodeling_camera::Intrinsics,
}

/// 📥️ What the product stores of a rendered picture: a JPEG, reduced to the import's long edge when larger.
fn import(picture: remodeling_image::ImageRgba8, quality: u8, long_edge: u32) -> (Vec<u8>, u32, u32) {
    let pixels = remodeling_image::MAX_STILL_PIXELS as usize;
    let target = remodeling_image::fitted_size(picture.width, picture.height, long_edge, pixels);
    if target != (picture.width, picture.height) {
        return remodeling_image::encode_jpeg_within(remodeling_image::resize_area(&picture, target.0, target.1), remodeling_image::MAX_JPEG_COMPRESSED_BYTES);
    }
    let photo = remodeling_image::prepare_photo(remodeling_image::encode_jpeg(&picture, quality), "image/jpeg", long_edge, pixels).expect("a rendered photo is imported");
    (photo.bytes, photo.width, photo.height)
}

fn capture(spec: &Value, shrink: f64, long_edge: u32) -> Capture {
    let seed = spec["seed"].as_u64().expect("seed");
    let count = spec["photos"].as_u64().expect("photos") as usize;
    let size = vector(spec, "size", [1600.0, 1200.0, 0.0]);
    let (width, height) = ((size[0] * shrink).round() as u32, (size[1] * shrink).round() as u32);
    let object = spec["object"].as_str().expect("object");
    let route = &spec["path"];
    let kind = route["kind"].as_str().expect("path kind");
    let focal = number(spec, "focalRatio", 0.82) * f64::from(width.max(height));
    let bend = &spec["distortion"];
    let distortion = if bend.is_null() { remodeling_camera::Distortion::None } else { remodeling_camera::Distortion::BrownConrady { k1: number(bend, "k1", 0.0), k2: number(bend, "k2", 0.0), k3: 0.0, p1: 0.0, p2: 0.0 } };
    let intrinsics = remodeling_camera::Intrinsics { fx: focal, fy: focal, cx: f64::from(width) / 2.0, cy: f64::from(height) / 2.0, skew: 0.0, distortion };
    let effects = Effects::parse(&spec["effects"]);
    let scene = scene::build(object, seed, light(spec));
    let cameras = path(route, seed, count);
    let lens = Lens::new(intrinsics, width, height);
    let samples = if width * height > 4_000_000 { 1 } else { 2 };
    let cube = (kind == "markerCube").then(|| super::synthetic_scene::orbiting_cube_frames(count, width, 1.0, number(route, "radius", 3.2)).0);
    let mut cube = cube.map(Vec::into_iter);
    let (mut files, mut stored) = (Vec::with_capacity(count), (width, height));
    for index in 0..count {
        let mut motion = effects.shake(seed, index, f64::from(width) / 1600.0);
        let mut picture = if let Some(frames) = cube.as_mut() {
            frames.next().expect("a cube frame")
        } else if kind == "phoneWalk" {
            let at = |time: f64| phone(route, seed, time);
            let aim = vector(route, "target", [0.0, 0.55, 0.0]);
            let seen = |camera: Camera| intrinsics.project(camera.to_camera(aim));
            if let (Some(before), Some(after)) = (seen(at(index as f64 - PHONE_READOUT / 2.0)), seen(at(index as f64 + PHONE_READOUT / 2.0))) {
                motion = [after[0] - before[0], after[1] - before[1]];
            }
            render(&scene, &lens, |row| at(index as f64 + (row as f64 / f64::from(height) - 0.5) * PHONE_READOUT), samples)
        } else if object == "mixed" {
            let own = scene::build(object, seed + 1 + index as u64, light(spec));
            render(&own, &lens, |_| cameras[index], samples)
        } else {
            render(&scene, &lens, |_| cameras[index], samples)
        };
        if motion != [0.0; 2] {
            picture = blur(&picture, motion);
        }
        if cube.is_none() {
            develop(&mut picture, &effects, seed, index);
        }
        let (bytes, stored_width, stored_height) = import(picture, effects.jpeg_quality, long_edge);
        stored = (stored_width, stored_height);
        files.push(bytes);
    }
    let factor = f64::from(stored.0) / f64::from(width);
    let truth = remodeling_camera::Intrinsics { fx: focal * factor, fy: focal * factor, cx: f64::from(stored.0) / 2.0, cy: f64::from(stored.1) / 2.0, ..intrinsics };
    Capture { scene, cameras, files, frame_ms: if kind == "phoneWalk" { PHONE_FRAME_MS } else { 500.0 }, stored, intrinsics: truth }
}

/// 📐️ Longest edge of the depth maps and masks a capture device would record.
const PRIOR_LONG_EDGE: f64 = 256.0;

/// 🎯️ The rotation of a camera-to-world matrix, given as its world-to-camera rows, as a quaternion `w, x, y, z`.
fn camera_to_world_quaternion(rows: [V; 3]) -> [f64; 4] {
    let m: [[f64; 3]; 3] = std::array::from_fn(|row| std::array::from_fn(|column| rows[column][row]));
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = 2.0 * (trace + 1.0).sqrt();
        return [s / 4.0, (m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s];
    }
    let i = (0..3).max_by(|&a, &b| m[a][a].total_cmp(&m[b][b])).expect("three axes");
    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
    let s = 2.0 * (1.0 + m[i][i] - m[j][j] - m[k][k]).sqrt();
    let mut q = [(m[k][j] - m[j][k]) / s, 0.0, 0.0, 0.0];
    q[i + 1] = s / 4.0;
    q[j + 1] = (m[j][i] + m[i][j]) / s;
    q[k + 1] = (m[k][i] + m[i][k]) / s;
    q
}

/// 🧷️ The true pose, depth and object mask of photo `index`, for those the environment's `REALISTIC_PRIORS` names
/// (`poses`, `depth`, `masks`).
fn true_priors(capture: &Capture, index: usize, wanted: &str) -> FramePriors {
    let camera = capture.cameras[index];
    let shrink = PRIOR_LONG_EDGE / f64::from(capture.stored.0.max(capture.stored.1));
    let (width, height) = ((f64::from(capture.stored.0) * shrink).round() as u32, (f64::from(capture.stored.1) * shrink).round() as u32);
    let factor = f64::from(width) / f64::from(capture.stored.0);
    let truth = capture.intrinsics;
    let intrinsics = remodeling_camera::Intrinsics { fx: truth.fx * factor, fy: truth.fy * factor, cx: truth.cx * factor, cy: truth.cy * factor, ..truth };
    let lens = Lens::new(intrinsics, width, height);
    let (mut depth, mut keep) = (Vec::new(), Vec::new());
    if wanted.contains("depth") || wanted.contains("masks") {
        for row in 0..height {
            for column in 0..width {
                let ray = lens.ray(f64::from(column) + 0.5, f64::from(row) + 0.5);
                let world: V = std::array::from_fn(|k| (0..3).map(|axis| camera.rows[axis][k] * ray[axis]).sum());
                let hit = capture.scene.trace(camera.centre, normalize(world));
                depth.push(hit.as_ref().map_or(0.0, |hit| (hit.t / length(ray)) as f32));
                keep.push(u8::from(hit.is_some_and(|hit| hit.body.is_some_and(|body| capture.scene.bodies[body].target))));
            }
        }
    }
    FramePriors {
        pose: wanted.contains("poses").then(|| PosePrior { centre: camera.centre, rotation_wxyz: Some(camera_to_world_quaternion(camera.rows)), centre_fixed: true, rotation_fixed: true, centre_sigma: None, rotation_sigma_deg: None }),
        depth: wanted.contains("depth").then(|| DepthPrior { width, height, depth, confidence: None }),
        mask: wanted.contains("masks").then(|| FrameMask { width, height, keep }),
    }
}

/// 🎚️ Overrides a handful of engine parameters for tuning runs.
fn overridden(params: &mut EngineParams, long_edge: &mut u32, overrides: &Value) {
    for (key, value) in overrides.as_object().into_iter().flatten() {
        let real = value.as_f64().unwrap_or_else(|| f64::from(u8::from(value.as_bool().unwrap_or(false))));
        match key.as_str() {
            "downscaleLongEdgePx" => *long_edge = real as u32,
            "minSharpness" => params.ingest.min_sharpness = real as f32,
            "assumedFocalRatio" => params.assumed_focal_ratio = real,
            "targetFeatureCount" => params.target_feature_count = real as usize,
            "matchRatio" => params.match_ratio = real as f32,
            "sequentialWindow" => params.sequential_window = real as usize,
            "maxPairsPerFrame" => params.max_pairs_per_frame = real as usize,
            "ransacThresholdPx" => params.sfm.ransac_threshold_px = real,
            "minTrackLength" => params.sfm.min_track_length = real as usize,
            "denseSourceViews" => params.dense_source_views = real as usize,
            "maxDenseCameras" => params.max_dense_cameras = real as usize,
            "denseMaxPoints" => params.dense_max_points = real as usize,
            "denseIterations" => params.dense.iterations = real as _,
            "denseWindowRadius" => params.dense.window_radius = real as _,
            "tsdfVoxelSize" => params.tsdf_voxel_size = real,
            "tsdfTruncation" => params.tsdf_truncation = real,
            "textureEnabled" => params.texture_enabled = real != 0.0,
            "atlasSize" => params.mesh.atlas_size = real as u32,
            other => panic!("unknown parameter override {other}"),
        }
    }
}

/// 🏁️ Where a measured run stops.
#[derive(Clone, Copy, PartialEq)]
enum Until {
    Poses,
    Dense,
    Done,
}

/// 🧾️ What the engine made of a capture and what it cost.
#[derive(Default)]
struct Outcome {
    accepted: usize,
    cameras: Vec<(usize, Camera)>,
    intrinsics: Option<remodeling_camera::Intrinsics>,
    sparse: usize,
    dense: usize,
    mesh: Option<semio_framework_mesh_engine::MeshData>,
    failure: Option<String>,
    stages: Vec<(String, f64, f64)>,
    units: u64,
    over_8_ms: u64,
    over_16_ms: u64,
    longest_ms: f64,
    peak_bytes: isize,
}

/// 🧮️ Runs `operation` and adds what it requested and released to `held`.
fn counted<T>(held: &mut isize, operation: impl FnOnce() -> T) -> T {
    let (result, (requested, released)) = observe_retirement_allocations(operation);
    *held += requested as isize - released as isize;
    result
}

fn decode(bytes: &[u8]) -> remodeling_image::ImageRgba8 {
    remodeling_image::decode_jpeg(bytes).expect("the stored photo decodes")
}

fn run(capture: &Capture, params: &EngineParams, until: Until, outcome: &mut Outcome) {
    let mut held = 0;
    let mut engine = counted(&mut held, || {
        let mut engine = ReconstructionEngine::new(params);
        engine.enable_frame_reload(FRAME_RESIDENT_BYTES);
        engine
    });
    for (index, bytes) in capture.files.iter().enumerate() {
        let picture = counted(&mut held, || decode(bytes));
        let sharpness = sharpness_score(&picture);
        counted(&mut held, || engine.push_frame_with_sharpness(index as u32, picture, index as f64 * capture.frame_ms, sharpness, FrameCapture::default()));
    }
    if let Some(wanted) = std::env::var("REALISTIC_PRIORS").ok().filter(|value| !value.is_empty()) {
        for index in 0..capture.files.len() {
            let priors = true_priors(capture, index, &wanted);
            let entity = FrameCapture::entity(0, index as u32);
            let taken = counted(&mut held, || engine.set_priors(entity, priors));
            assert!(matches!(taken, Ok(()) | Err(PriorError::UnknownFrame)), "{taken:?}");
        }
    }
    outcome.accepted = engine.accepted_frame_count();
    outcome.peak_bytes = held;
    let (mut stage, mut entered, mut slowest) = (engine.stage(), Instant::now(), 0.0f64);
    loop {
        if (until == Until::Poses && engine.stage() == EngineStage::DenseStereo) || (until == Until::Dense && engine.stage() == EngineStage::ExtractingSurface) {
            break;
        }
        if let Some(slot) = engine.missing_frame() {
            let index = engine.frames[slot].index as usize;
            assert!(counted(&mut held, || engine.supply_frame(slot, decode(&capture.files[index]))), "a released frame is taken back");
        }
        let turn = Instant::now();
        let status = counted(&mut held, || engine.advance(1));
        let spent = turn.elapsed().as_secs_f64() * 1e3;
        outcome.units += 1;
        outcome.over_8_ms += u64::from(spent >= 8.0);
        outcome.over_16_ms += u64::from(spent >= 16.0);
        outcome.longest_ms = outcome.longest_ms.max(spent);
        outcome.peak_bytes = outcome.peak_bytes.max(held);
        slowest = slowest.max(spent);
        let over = !matches!(status, EngineStatus::Working { .. });
        if engine.stage() != stage || over {
            outcome.stages.push((format!("{stage:?}"), entered.elapsed().as_secs_f64(), slowest));
            (stage, entered, slowest) = (engine.stage(), Instant::now(), 0.0);
        }
        if let EngineStatus::Failed(message) = status {
            outcome.failure = Some(message);
        }
        if over {
            break;
        }
    }
    if let Some(reconstruction) = &engine.reconstruction {
        for &(slot, pose) in &reconstruction.cameras {
            let cols = pose.0.r.0.cols;
            let rows = std::array::from_fn(|row| std::array::from_fn(|column| cols[column][row]));
            outcome.cameras.push((engine.frames[slot].index as usize, Camera { centre: pose.0.inverse().act([0.0; 3]), rows }));
        }
        outcome.cameras.sort_by_key(|entry| entry.0);
        outcome.intrinsics = reconstruction.intrinsics.values().next().copied();
        outcome.sparse = reconstruction.points.len();
    }
    outcome.dense = engine.dense_positions().len();
    outcome.mesh = engine.take_mesh();
}

/// 🔺️ The engine mesh carried into the true frame, with its atlas decoded.
fn aligned(mesh: &semio_framework_mesh_engine::MeshData, alignment: &measures::Alignment) -> measures::Mesh {
    let texture = mesh.paint_texture_base64.as_ref().map(|text| decode(&base64_codec::base64_standard_decode(text).expect("texture base64")));
    measures::Mesh {
        positions: mesh.positions.chunks_exact(3).map(|p| alignment.apply([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])).collect(),
        uvs: mesh.uvs.chunks_exact(2).map(|uv| [f64::from(uv[0]), f64::from(uv[1])]).collect(),
        triangles: mesh.indices.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect(),
        texture,
    }
}

fn distortion_of(intrinsics: &remodeling_camera::Intrinsics) -> [f64; 2] {
    match intrinsics.distortion {
        remodeling_camera::Distortion::BrownConrady { k1, k2, .. } | remodeling_camera::Distortion::FisheyeEquidistant { k1, k2, .. } => [k1, k2],
        remodeling_camera::Distortion::None => [0.0, 0.0],
    }
}

/// 📏️ Renders, runs and measures one scene; writes its files into `out` when given.
fn measured(spec: &Value, shrink: f64, overrides: &Value, until: Until, out: Option<&std::path::Path>) -> Value {
    let name = spec["name"].as_str().expect("name").to_string();
    let document = ReconstructionParams::default();
    let mut params = semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::build_engine_params(&document);
    let mut long_edge = document.ingest.downscale_long_edge_px;
    overridden(&mut params, &mut long_edge, overrides);
    let started = Instant::now();
    let capture = capture(spec, shrink, long_edge);
    let render_seconds = started.elapsed().as_secs_f64();
    let mut outcome = Outcome::default();
    if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&capture, &params, until, &mut outcome))) {
        let text = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_string()));
        outcome.failure = Some(format!("panic: {}", text.unwrap_or_default()));
    }
    let (low, high) = capture.scene.target_bounds();
    let extent = (0..3).map(|k| high[k] - low[k]).fold(0.0, f64::max);
    let missing: Vec<usize> = (0..capture.files.len()).filter(|index| !outcome.cameras.iter().any(|entry| entry.0 == *index)).collect();
    let mut report = json!({
        "scene": name,
        "photos": capture.files.len(),
        "size": [capture.stored.0, capture.stored.1],
        "accepted": outcome.accepted,
        "camerasPlaced": outcome.cameras.len(),
        "camerasMissing": missing,
        "sparsePoints": outcome.sparse,
        "densePoints": outcome.dense,
        "renderSeconds": render_seconds,
        "failure": outcome.failure,
        "stages": outcome.stages.iter().map(|(stage, seconds, longest)| json!({ "stage": stage, "seconds": seconds, "longestMs": longest })).collect::<Vec<_>>(),
        "units": outcome.units,
        "unitsOver8Ms": outcome.over_8_ms,
        "unitsOver16Ms": outcome.over_16_ms,
        "longestUnitMs": outcome.longest_ms,
        "peakEngineMiB": outcome.peak_bytes as f64 / 1_048_576.0,
        "hasMesh": outcome.mesh.is_some(),
    });
    if let Some(estimate) = outcome.intrinsics {
        report["focalErrorPercent"] = json!(100.0 * (estimate.fx / capture.intrinsics.fx - 1.0));
        report["distortion"] = json!(distortion_of(&estimate));
        report["trueDistortion"] = json!(distortion_of(&capture.intrinsics));
    }
    let pairs: Vec<(Camera, Camera)> = outcome.cameras.iter().map(|&(index, camera)| (camera, capture.cameras[index])).collect();
    let alignment = measures::align(&pairs);
    if let Some(alignment) = &alignment {
        let errors = measures::camera_errors(alignment, &pairs);
        let mut angles: Vec<f64> = errors.iter().map(|error| error.0).collect();
        angles.sort_by(f64::total_cmp);
        report["rotationMedianDeg"] = json!(angles[angles.len() / 2]);
        report["rotationMaxDeg"] = json!(angles[angles.len() - 1]);
        report["centreRmseShare"] = json!((errors.iter().map(|error| error.1 * error.1).sum::<f64>() / errors.len() as f64).sqrt() / extent);
    }
    let mesh = outcome.mesh.as_ref().zip(alignment.as_ref()).map(|(mesh, alignment)| aligned(mesh, alignment));
    let mut sheet = None;
    if let Some(mesh) = &mesh {
        let topology = measures::topology(mesh);
        let surface = measures::surface(mesh, &capture.scene, &capture.cameras, &capture.intrinsics, capture.stored, extent);
        report["vertices"] = json!(topology.vertices);
        report["triangles"] = json!(topology.triangles);
        report["components"] = json!(topology.components);
        report["boundaryEdges"] = json!(topology.boundary_edges);
        report["nonManifoldEdges"] = json!(topology.non_manifold_edges);
        report["holes"] = json!(topology.holes);
        report["surfaceMedianShare"] = json!(surface.error_median);
        report["surfaceP90Share"] = json!(surface.error_p90);
        report["completeness"] = json!(surface.completeness);
        report["truthSamples"] = json!(surface.truth_samples);
        report["spuriousShare"] = json!(surface.spurious_share);
        if let Some(texture) = measures::texture(mesh, &topology, &capture.scene, extent) {
            report["colourError"] = json!(texture.colour_error);
            report["seamContrast"] = json!(texture.seam_contrast);
            report["insideContrast"] = json!(texture.inside_contrast);
            report["untexturedShare"] = json!(texture.untextured_share);
        }
        let (views, sharpness) = measures::compare(mesh, &capture.scene, &capture.cameras, extent);
        report["sharpnessRatio"] = json!(sharpness);
        sheet = Some(views);
    }
    if let Some(folder) = out {
        std::fs::create_dir_all(folder).expect("output folder");
        let write = |file: String, bytes: &[u8]| std::fs::write(folder.join(file), bytes).expect("output file");
        write(format!("{name}.json"), report.to_string().as_bytes());
        for (label, index) in [("first", 0), ("middle", capture.files.len() / 2)] {
            write(format!("{name}-photo-{label}.png"), &remodeling_image::encode_png(&decode(&capture.files[index])).expect("photo png"));
        }
        if let Some(mesh) = &mesh {
            write(format!("{name}-mesh.obj"), measures::obj(mesh).as_bytes());
            if let Some(texture) = &mesh.texture {
                write(format!("{name}-atlas.png"), &remodeling_image::encode_png(texture).expect("atlas png"));
            }
        }
        if let Some(sheet) = &sheet {
            write(format!("{name}-views.png"), &remodeling_image::encode_png(sheet).expect("views png"));
        }
    }
    report
}

/// 📂️ Reconstructs the JPEG photos of `REALISTIC_PHOTOS` in name order and writes the mesh and atlas into `REALISTIC_OUT`.
#[test]
#[ignore = "reconstructs a folder of photos on demand in an optimised build"]
fn reconstructs_the_photos_of_a_folder() {
    let folder = std::env::var("REALISTIC_PHOTOS").expect("REALISTIC_PHOTOS names a folder");
    let out = std::path::PathBuf::from(std::env::var("REALISTIC_OUT").expect("REALISTIC_OUT names a folder"));
    let mut names: Vec<_> = std::fs::read_dir(folder).expect("photo folder").map(|entry| entry.expect("entry").path()).filter(|path| path.extension().is_some_and(|extension| extension == "jpg")).collect();
    names.sort();
    let files: Vec<Vec<u8>> = names.iter().map(|path| std::fs::read(path).expect("photo")).collect();
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::{apply_preset, presets};
    let mut document = ReconstructionParams::default();
    if let Ok(id) = std::env::var("REMODEL_PRESET") {
        document = apply_preset(&document, presets().iter().find(|preset| preset.id == id).expect("a preset")).expect("the preset applies");
    }
    let params = semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::build_engine_params(&document);
    let capture = Capture { scene: scene::build("statue", 7, light(&Value::Null)), cameras: Vec::new(), files, frame_ms: 500.0, stored: (0, 0), intrinsics: remodeling_camera::Intrinsics { fx: 1.0, fy: 1.0, cx: 0.0, cy: 0.0, skew: 0.0, distortion: remodeling_camera::Distortion::None } };
    let mut outcome = Outcome::default();
    run(&capture, &params, Until::Done, &mut outcome);
    let unmoved = measures::Alignment { scale: 1.0, rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], translation: [0.0; 3] };
    let mesh = aligned(outcome.mesh.as_ref().expect("a mesh"), &unmoved);
    std::fs::create_dir_all(&out).expect("output folder");
    std::fs::write(out.join("mesh.obj"), measures::obj(&mesh)).expect("mesh");
    std::fs::write(out.join("atlas.png"), remodeling_image::encode_png(mesh.texture.as_ref().expect("a texture")).expect("atlas png")).expect("atlas");
    let cameras: Vec<Value> = outcome.cameras.iter().map(|(index, camera)| json!({ "photo": index, "centre": camera.centre, "rows": camera.rows })).collect();
    let fx = outcome.intrinsics.expect("intrinsics").fx;
    std::fs::write(out.join("cameras.json"), json!({ "fx": fx, "cameras": cameras }).to_string()).expect("cameras");
    for (stage, seconds, _) in &outcome.stages {
        eprintln!("[folder] {stage} {seconds:.2} s");
    }
}

/// ⚖️ The fixture bounds a report misses.
fn violations(spec: &Value, report: &Value) -> Vec<String> {
    let bounds = &spec["bounds"];
    let mut missed = Vec::new();
    if bounds["failure"].as_bool() == Some(true) {
        if report["failure"].as_str().is_none_or(str::is_empty) || report["hasMesh"] == json!(true) {
            missed.push("a clear failure was expected".to_string());
        }
        return missed;
    }
    if let Some(message) = report["failure"].as_str() {
        missed.push(format!("failed: {message}"));
    }
    if report["hasMesh"] != json!(true) {
        missed.push("no mesh".to_string());
    }
    let share = number(report, "camerasPlaced", 0.0) / number(report, "accepted", 0.0).max(1.0);
    let mut bound = |key: &str, value: Option<f64>, at_least: bool| {
        let Some(limit) = bounds[key].as_f64() else { return };
        if !value.is_some_and(|value| if at_least { value >= limit } else { value <= limit }) {
            missed.push(format!("{key}: {value:?} against {limit}"));
        }
    };
    bound("minAccepted", report["accepted"].as_f64(), true);
    bound("cameraShare", Some(share), true);
    bound("rotationMaxDeg", report["rotationMaxDeg"].as_f64(), false);
    bound("surfaceP90Share", report["surfaceP90Share"].as_f64(), false);
    bound("completeness", report["completeness"].as_f64(), true);
    bound("components", report["components"].as_f64(), false);
    bound("spuriousShare", report["spuriousShare"].as_f64(), false);
    missed
}

/// 🚦️ Runs the scenes the environment selects and hands each report to `seen`.
fn selected(mut seen: impl FnMut(&Value, &Value)) {
    let setting = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let wanted = setting("REALISTIC_SCENES");
    let shrink: f64 = setting("REALISTIC_SCALE").map_or(1.0, |value| value.parse().expect("REALISTIC_SCALE is a number"));
    let overrides: Value = setting("REALISTIC_PARAMS").map_or(Value::Null, |value| serde_json::from_str(&value).expect("REALISTIC_PARAMS is JSON"));
    let until = match setting("REALISTIC_UNTIL").as_deref() {
        Some("poses") => Until::Poses,
        Some("dense") => Until::Dense,
        Some("done") | None => Until::Done,
        Some(other) => panic!("unknown REALISTIC_UNTIL {other}"),
    };
    let out = setting("REALISTIC_OUT").map(std::path::PathBuf::from);
    let fixture = fixture();
    for spec in fixture["scenes"].as_array().expect("scenes") {
        let name = spec["name"].as_str().expect("name");
        if wanted.as_ref().is_some_and(|list| !list.split(',').any(|entry| entry.trim() == name)) {
            continue;
        }
        let report = measured(spec, shrink, &overrides, until, out.as_deref());
        eprintln!("[realistic] {report}");
        seen(spec, &report);
    }
}

#[test]
#[ignore = "measures the realistic captures on demand in an optimised build"]
fn measures_the_realistic_captures() {
    selected(|_, _| {});
}

#[test]
#[ignore = "the bounds the finished reconstruction must meet, run on demand in an optimised build"]
fn every_realistic_capture_meets_its_bounds() {
    let mut missed = Vec::new();
    selected(|spec, report| {
        missed.extend(violations(spec, report).into_iter().map(|violation| format!("{}: {violation}", spec["name"].as_str().unwrap_or_default())));
    });
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
fn rendering_a_scene_twice_gives_the_same_pixels() {
    let fixture = fixture();
    for name in ["textured-statue", "blur-jpeg-lens"] {
        let spec = fixture["scenes"].as_array().expect("scenes").iter().find(|spec| spec["name"] == name).expect("scene");
        let mut pair = spec.clone();
        pair["photos"] = json!(2);
        let (once, again) = (capture(&pair, 0.04, 1_600), capture(&pair, 0.04, 1_600));
        assert_eq!(once.files, again.files, "{name}");
        assert_ne!(once.files[0], once.files[1], "{name}: two viewpoints differ");
    }
}

#[test]
fn every_scene_of_the_fixture_has_cameras_that_see_its_target() {
    for spec in fixture()["scenes"].as_array().expect("scenes") {
        let seed = spec["seed"].as_u64().expect("seed");
        let count = spec["photos"].as_u64().expect("photos") as usize;
        let cameras = path(&spec["path"], seed, count);
        assert_eq!(cameras.len(), count, "{}", spec["name"]);
        let scene = scene::build(spec["object"].as_str().expect("object"), seed, light(spec));
        for camera in &cameras {
            for axis in 0..3 {
                assert!((length(camera.rows[axis]) - 1.0).abs() < 1e-9, "{}: unit axes", spec["name"]);
            }
            let forward = scene::cross(camera.rows[0], camera.rows[1]);
            assert!(length(sub(forward, camera.rows[2])) < 1e-9, "{}: a proper rotation", spec["name"]);
            assert!(scene.surface(camera.centre).0 > 0.05, "{}: no camera inside a surface", spec["name"]);
        }
    }
}

#[test]
fn the_ground_truth_projects_a_surface_point_onto_the_pixel_that_shows_it() {
    let bend = remodeling_camera::Distortion::BrownConrady { k1: -0.12, k2: 0.02, k3: 0.0, p1: 0.0, p2: 0.0 };
    let intrinsics = remodeling_camera::Intrinsics { fx: 131.2, fy: 131.2, cx: 80.0, cy: 60.0, skew: 0.0, distortion: bend };
    let lens = Lens::new(intrinsics, 160, 120);
    let scene = scene::build("statue", 7, Light { direction: [0.4, 0.8, 0.3], ambient: 0.6, diffuse: 0.4, shadows: false });
    let camera = look([0.9, 1.1, 1.9], [0.0, 0.55, 0.0], 0.05);
    let mut hits = 0;
    for y in (3..120).step_by(13) {
        for x in (3..160).step_by(11) {
            let pixel = [f64::from(x) + 0.5, f64::from(y) + 0.5];
            let ray = lens.ray(pixel[0], pixel[1]);
            let Some(hit) = scene.trace(camera.centre, normalize(camera.to_world_direction(ray))) else { continue };
            let seen = intrinsics.project(camera.to_camera(hit.point)).expect("in front");
            assert!((seen[0] - pixel[0]).abs() < 0.02 && (seen[1] - pixel[1]).abs() < 0.02, "{pixel:?} lands on {seen:?}");
            assert!(scene.surface(hit.point).0 < 1e-3, "the hit lies on a surface");
            hits += 1;
        }
    }
    assert!(hits > 100, "{hits}");
}

#[test]
fn alignment_recovers_a_known_similarity() {
    let truth: Vec<Camera> = path(&json!({ "kind": "ring", "radius": 2.0, "height": 1.1, "heightSwing": 0.3 }), 5, 12);
    let line: Vec<Camera> = path(&json!({ "kind": "sideways", "from": -2.0, "to": 2.0, "heightSwing": 0.0 }), 5, 8);
    let turn = measures::best_rotation([([1.0, 0.0, 0.0], [0.0, 0.6, 0.8]), ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]), ([0.0, 0.0, 1.0], [0.0, -0.8, 0.6])].into_iter());
    for cameras in [truth, line] {
        let known = measures::Alignment { scale: 0.37, rotation: turn, translation: [1.5, -2.0, 0.25] };
        let pairs: Vec<(Camera, Camera)> = cameras.iter().map(|&camera| (camera, Camera { centre: known.apply(camera.centre), rows: camera.rows.map(|axis| known.rotate(axis)) })).collect();
        let found = measures::align(&pairs).expect("aligned");
        assert!((found.scale - 0.37).abs() < 1e-9, "{}", found.scale);
        for (angle, distance) in measures::camera_errors(&found, &pairs) {
            assert!(angle < 1e-4 && distance < 1e-6, "{angle} {distance}");
        }
    }
}

#[test]
fn rays_and_projections_match_the_three_js_oracle_fixture() {
    let oracle = &fixture()["oracle"];
    let triple = |value: &Value| vector(&json!({ "v": value }), "v", [0.0; 3]);
    for case in oracle["shapes"].as_array().expect("shapes") {
        let centre = triple(&case["centre"]);
        let shape = match case["kind"].as_str().expect("kind") {
            "sphere" => Shape::Sphere { centre, radius: number(case, "radius", 0.0) },
            "box" => Shape::Block { centre, half: triple(&case["half"]), round: 0.0, yaw: 0.0 },
            "cylinder" => Shape::Cylinder { centre, radius: number(case, "radius", 0.0), half_height: number(case, "halfHeight", 0.0), round: 0.0 },
            "torus" => Shape::Torus { centre, major: number(case, "major", 0.0), minor: number(case, "minor", 0.0), upright: false },
            other => panic!("unknown oracle shape {other}"),
        };
        let scene = Scene { bodies: vec![Body::new(vec![shape], 0.0, Material::Ceramic, true)], room: None, room_material: Material::Room, light: Light { direction: [0.0, 1.0, 0.0], ambient: 1.0, diffuse: 0.0, shadows: false }, backdrop: [0.0; 3], seed: 1 };
        for ray in case["rays"].as_array().expect("rays") {
            let hit = scene.trace(triple(&ray["origin"]), normalize(triple(&ray["direction"]))).map(|hit| hit.t);
            match (ray["distance"].as_f64(), hit) {
                (Some(expected), Some(found)) => assert!((expected - found).abs() < 1e-3, "{case}: {ray}: {found}"),
                (None, None) => {}
                _ => panic!("{case}: {ray}: {hit:?}"),
            }
        }
    }
    let projection = &oracle["projection"];
    let [fx, fy, cx, cy] = ["fx", "fy", "cx", "cy"].map(|key| number(projection, key, 0.0));
    let intrinsics = remodeling_camera::Intrinsics { fx, fy, cx, cy, skew: 0.0, distortion: remodeling_camera::Distortion::BrownConrady { k1: number(projection, "k1", 0.0), k2: number(projection, "k2", 0.0), k3: 0.0, p1: 0.0, p2: 0.0 } };
    let camera = look(triple(&projection["centre"]), triple(&projection["target"]), 0.0);
    for case in projection["points"].as_array().expect("points") {
        let found = intrinsics.project(camera.to_camera(triple(&case["point"]))).expect("in front");
        assert!((found[0] - number(&case["pixel"], "x", f64::NAN)).abs() < 1e-6 && (found[1] - number(&case["pixel"], "y", f64::NAN)).abs() < 1e-6, "{case}: {found:?}");
    }
}
