//! ⏳️ Laws of the bounded motion stage on the language-neutral moving-object fixture, rendered here.

use super::step_ceiling::admit_step;
use super::*;
use remodeling_camera::Distortion;
use remodeling_feature::Keypoint;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3;
use serde_json::Value;

const FIXTURE: &str = include_str!("../🧫️fixtures/🛤️moving-object/🔣️.json");

struct Scene {
    width: u32,
    height: u32,
    frames: Vec<Vec<u8>>,
    seeds: Vec<Keypoint>,
    cameras: Vec<(CameraPose, Intrinsics)>,
    timestamps: Vec<f64>,
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|k| number(&value[k]))
}

/// 🖼️ Each point is a saddle of four Gaussian blobs on flat grey, a corner KLT can hold.
fn scene(fixture: &Value) -> Scene {
    let (width, height) = (number(&fixture["image"]["width"]) as u32, number(&fixture["image"]["height"]) as u32);
    let k = &fixture["intrinsics"];
    let intrinsics = Intrinsics { fx: number(&k["fx"]), fy: number(&k["fy"]), cx: number(&k["cx"]), cy: number(&k["cy"]), skew: 0.0, distortion: Distortion::None };
    let step = triple(&fixture["cameraStep"]);
    let interval = number(&fixture["frameIntervalMs"]);
    let mut scene = Scene { width, height, frames: Vec::new(), seeds: Vec::new(), cameras: Vec::new(), timestamps: Vec::new() };
    for frame in 0..number(&fixture["frames"]) as usize {
        let centre: [f64; 3] = std::array::from_fn(|axis| step[axis] * frame as f64);
        let pose = CameraPose(Se3 { r: So3::exp([0.0; 3]), t: centre.map(|value| -value) });
        let mut grey = vec![0.5f64; (width * height) as usize];
        for point in fixture["points"].as_array().expect("points") {
            let (start, velocity) = (triple(&point["start"]), triple(&point["velocity"]));
            let world: [f64; 3] = std::array::from_fn(|axis| start[axis] + velocity[axis] * interval / 1000.0 * frame as f64);
            let [u, v] = remodeling_camera::reproject(&intrinsics, &pose, world).expect("visible point");
            if frame == 0 {
                scene.seeds.push(Keypoint { x: u as f32, y: v as f32, octave: 0, angle: 0.0, response: 1.0 - scene.seeds.len() as f32 * 0.01 });
            }
            for y in (v as i64 - 12).max(0)..(v as i64 + 13).min(i64::from(height)) {
                for x in (u as i64 - 12).max(0)..(u as i64 + 13).min(i64::from(width)) {
                    let (dx, dy) = (x as f64 - u, y as f64 - v);
                    let blob = |sx: f64, sy: f64| (-((dx - 4.0 * sx).powi(2) + (dy - 4.0 * sy).powi(2)) / 18.0).exp();
                    grey[(y * i64::from(width) + x) as usize] += 0.45 * (blob(1.0, 1.0) + blob(-1.0, -1.0) - blob(1.0, -1.0) - blob(-1.0, 1.0));
                }
            }
        }
        scene.frames.push(grey.iter().flat_map(|value| [(value.clamp(0.0, 1.0) * 255.0).round() as u8; 3].into_iter().chain([255])).collect());
        scene.cameras.push((pose, intrinsics));
        scene.timestamps.push(interval * frame as f64);
    }
    scene
}

fn config(fixture: &Value) -> MotionConfig {
    let config = &fixture["config"];
    MotionConfig { max_tracks: number(&config["maxTracks"]) as usize, window_px: number(&config["windowPx"]) as u32, min_quality: number(&config["minQuality"]) as f32, min_length: number(&config["minLength"]) as usize, static_threshold_px: number(&config["staticThresholdPx"]) }
}

fn views(scene: &Scene) -> Vec<MotionView<'_>> {
    (0..scene.frames.len()).map(|frame| MotionView { stream: 0, frame: frame as u32, timestamp_ms: scene.timestamps[frame], width: scene.width, height: scene.height, rgba: &scene.frames[frame], seeds: if frame == 0 { &scene.seeds } else { &[] }, camera: Some(scene.cameras[frame]) }).collect()
}

#[test]
fn the_stage_separates_the_moving_point_and_agrees_with_the_mathjs_oracle() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    let scene = scene(&fixture);
    let views = views(&scene);
    let mut preparation = MotionPreparation::new(config(&fixture));
    let (mut frames, mut previous) = (0, 0);
    loop {
        let started = std::time::Instant::now();
        let progress = preparation.advance(&views);
        admit_step(started.elapsed(), format_args!("motion unit"));
        let (completed, total) = preparation.progress(views.len());
        assert!(completed >= previous && completed <= total, "progress is monotone and bounded");
        previous = completed;
        match progress {
            MotionProgress::Working => {}
            MotionProgress::FrameTracked { .. } => frames += 1,
            MotionProgress::Complete => break,
        }
    }
    let expected = &fixture["expected"];
    let tracks = preparation.tracks();
    let moving: Vec<&MotionTrack> = tracks.iter().filter(|track| track.moving).collect();
    assert_eq!(frames, views.len(), "every frame reports");
    assert_eq!(tracks.len() as f64, number(&expected["tracks"]), "{tracks:?}");
    assert_eq!(moving.len() as f64, number(&expected["moving"]), "{tracks:?}");
    assert_eq!(f64::from(moving[0].length), number(&expected["length"]));
    assert_eq!(moving[0].id, 0, "the moving point is the first seed");
    let speed = number(&expected["meanSpeed"]);
    assert!((moving[0].mean_speed - speed).abs() < 0.1 * speed, "speed {} against the oracle's {speed}", moving[0].mean_speed);
    assert!(tracks.iter().filter(|track| !track.moving).all(|track| track.mean_speed == 0.0 && track.samples.is_empty()));
    let path = expected["movingPath"].as_array().expect("the oracle's path");
    assert_eq!((moving[0].stream, moving[0].extent, moving[0].samples.len()), (0, [scene.width, scene.height], path.len()));
    for (frame, (sample, pixel)) in moving[0].samples.iter().zip(path).enumerate() {
        assert_eq!(sample.frame as usize, frame);
        let off = f64::from(sample.pixel[0] - number(&pixel[0]) as f32).hypot(f64::from(sample.pixel[1] - number(&pixel[1]) as f32));
        assert!(off < number(&fixture["pathTolerancePx"]), "frame {frame}: {:?} against {pixel}", sample.pixel);
        assert!(sample.position.is_some(), "frame {frame} is triangulated over its window");
    }
}

#[test]
fn the_document_parameters_bound_the_tracks() {
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture parses");
    let scene = scene(&fixture);
    let views = views(&scene);
    let run = |config: MotionConfig| {
        let mut preparation = MotionPreparation::new(config);
        while preparation.advance(&views) != MotionProgress::Complete {}
        preparation.tracks().len()
    };
    let base = config(&fixture);
    assert_eq!(run(MotionConfig { max_tracks: 3, ..base }), 3);
    assert_eq!(run(MotionConfig { min_length: 13, ..base }), 0);
    assert!(run(MotionConfig { min_quality: 0.5, ..base }) < run(base));
}
