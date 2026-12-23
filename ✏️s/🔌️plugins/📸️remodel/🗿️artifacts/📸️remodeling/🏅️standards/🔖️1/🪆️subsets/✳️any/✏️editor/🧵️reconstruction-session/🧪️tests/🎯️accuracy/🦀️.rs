//! 🎯️ Accuracy of one full reconstruction run over the `synthetic-orbit` example against its ground truth: the run job the
//! product drives, measured after a similarity alignment against bounds derived from the image resolution. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::Distortion;
use semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::GROUND_TRUTH_JSON;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{umeyama, Quatd, Sim3, So3};
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{EngineStage, ReconstructionEngine};

const ACCURACY_FIXTURE: &str = include_str!("../🧫️fixtures/🎯️accuracy.json");

/// ⏱️ Wall time and requested heap of one engine stage on the job thread.
#[derive(Clone, Default)]
struct StageCost {
    stage: String,
    turns: usize,
    seconds: f64,
    longest_turn_ms: f64,
    peak_live_bytes: i64,
}

/// 🧊️ The engine products the run publishes from, copied while the engine still holds them.
struct Products {
    cameras: Vec<(usize, [f64; 4], [f64; 3], [f64; 6])>,
    points: Vec<[f64; 3]>,
    observations: Vec<(usize, usize, [f64; 2])>,
    dense: Vec<[f64; 3]>,
    positions: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
    squared_error_sum: f64,
    observation_count: usize,
}

fn products(engine: &ReconstructionEngine) -> Products {
    let reconstruction = engine.reconstruction.as_ref().expect("a captured engine keeps its reconstruction");
    let mesh = engine.mesh_data.clone().unwrap_or_default();
    let quality = engine.terminal_quality_chunk(0, usize::MAX);
    Products {
        cameras: reconstruction
            .cameras
            .iter()
            .map(|(frame, pose)| {
                let world_to_camera = pose.0.r.to_quat();
                let k = reconstruction.intrinsics[frame];
                let (k1, k2) = match k.distortion {
                    Distortion::BrownConrady { k1, k2, .. } => (k1, k2),
                    _ => (0.0, 0.0),
                };
                (*frame, [world_to_camera.w, world_to_camera.x, world_to_camera.y, world_to_camera.z], pose.0.t, [k.fx, k.fy, k.cx, k.cy, k1, k2])
            })
            .collect(),
        points: reconstruction.points.clone(),
        observations: engine.observations.clone(),
        dense: engine.dense_positions().to_vec(),
        positions: mesh.positions.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]).collect(),
        triangles: mesh.indices.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect(),
        squared_error_sum: quality.squared_error_sum,
        observation_count: quality.observation_count,
    }
}

fn stage_name(engine: Option<&ReconstructionEngine>) -> String {
    match engine.map(ReconstructionEngine::stage) {
        Some(EngineStage::Idle) => "Ingest".to_string(),
        Some(EngineStage::Done) | None => "Products".to_string(),
        Some(stage) => format!("{stage:?}"),
    }
}

/// 🧭️ Camera errors against the ground truth after the similarity alignment of the camera centres.
struct Poses {
    sim: Sim3,
    rotation_errors: Vec<f64>,
    centre_errors: Vec<f64>,
    centre_rmse: f64,
}

fn poses(run: &Products, truth: &serde_json::Value) -> Poses {
    let number = |node: &serde_json::Value| node.as_f64().expect("number");
    let extrinsics = truth["extrinsics"].as_array().expect("extrinsics");
    let centres: Vec<[f64; 3]> = run.cameras.iter().map(|(_, q, t, _)| So3::from_quat(Quatd { w: q[0], x: q[1], y: q[2], z: q[3] }).inverse().act([-t[0], -t[1], -t[2]])).collect();
    let expected: Vec<[f64; 3]> = run.cameras.iter().map(|(frame, ..)| [0, 1, 2].map(|axis| number(&extrinsics[*frame]["cameraCenterM"][axis]))).collect();
    let sim = umeyama(&centres, &expected, true).unwrap_or_else(|| panic!("{} registered cameras admit no similarity onto the truth orbit", run.cameras.len()));
    let rotation_errors: Vec<f64> = run
        .cameras
        .iter()
        .map(|(frame, q, ..)| {
            let q_truth = &extrinsics[*frame]["rotationWxyzCameraToWorld"];
            let expected = So3::from_quat(Quatd { w: number(&q_truth[0]), x: number(&q_truth[1]), y: number(&q_truth[2]), z: number(&q_truth[3]) });
            let aligned = sim.r.semio_compose_rs(&So3::from_quat(Quatd { w: q[0], x: q[1], y: q[2], z: q[3] }).inverse());
            norm(expected.inverse().semio_compose_rs(&aligned).log()).to_degrees()
        })
        .collect();
    let centre_errors: Vec<f64> = centres.iter().zip(&expected).map(|(centre, truth)| norm(sub(sim.act(*centre), *truth))).collect();
    let centre_rmse = (centre_errors.iter().map(|e| e * e).sum::<f64>() / centre_errors.len() as f64).sqrt();
    Poses { sim, rotation_errors, centre_errors, centre_rmse }
}

/// ▶️ [`run_to_end`] with every turn timed and its requested heap attributed to the engine stage it started in. The settled job is
/// returned open, so every measure is printed before its retirement is exercised.
fn run_measured(job: &mut ReconstructionRunJob, mut reconstructed: impl FnMut(&Products)) -> (Vec<StageCost>, Products, bool, RunDriver) {
    let budget = fixture_budget("synthetic-orbit");
    let mut driver = RunDriver::new(never);
    let mut costs: Vec<StageCost> = Vec::new();
    let mut captured = None;
    let mut live: i64 = 0;
    for _ in 0..10_000_000 {
        let stage = stage_name(job.engine.as_deref());
        let started = Instant::now();
        let (turn, requested, released) = semio_framework_trace_memory_testing::observe_backing(|| try_turn(job, budget, &mut driver));
        let elapsed = started.elapsed().as_secs_f64();
        let cost = match costs.iter().position(|cost| cost.stage == stage) {
            Some(index) => &mut costs[index],
            None => {
                eprintln!("[accuracy] stage {stage} entered, live heap {:.1} MiB", live as f64 / 1_048_576.0);
                costs.push(StageCost { stage, ..StageCost::default() });
                costs.last_mut().expect("just pushed")
            }
        };
        live += requested as i64 - released as i64;
        cost.turns += 1;
        cost.seconds += elapsed;
        cost.longest_turn_ms = cost.longest_turn_ms.max(elapsed * 1000.0);
        cost.peak_live_bytes = cost.peak_live_bytes.max(live);
        if captured.is_none() {
            captured = job.engine.as_deref().filter(|engine| matches!(engine.stage(), EngineStage::Done | EngineStage::Failed) && engine.reconstruction.is_some()).map(products);
            if let Some(products) = &captured {
                reconstructed(products);
            }
        }
        match turn.expect("every turn has an outcome") {
            Turn::Tick(_) | Turn::Checkpoint(_) | Turn::Yield => {}
            terminal @ (Turn::Complete | Turn::Fault) => {
                return (costs, captured.expect("the engine ended with a reconstruction"), matches!(terminal, Turn::Complete), driver);
            }
            Turn::Cancelled => panic!("the reconstruction run was unexpectedly cancelled"),
        }
    }
    panic!("the reconstruction run did not settle")
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn along(a: [f64; 3], direction: [f64; 3], t: f64) -> [f64; 3] {
    [a[0] + direction[0] * t, a[1] + direction[1] * t, a[2] + direction[2] * t]
}

/// 📐️ Distance from `p` to the surface of the origin-centred cube.
fn cube_distance(p: [f64; 3], half: f64) -> f64 {
    let outside = norm(p.map(|c| (c.abs() - half).max(0.0)));
    if outside > 0.0 {
        return outside;
    }
    p.iter().map(|c| half - c.abs()).fold(f64::INFINITY, f64::min)
}

/// 📐️ Distance from `p` to triangle `abc` (Ericson, Real-Time Collision Detection 5.1.5).
fn triangle_distance(p: [f64; 3], [a, b, c]: [[f64; 3]; 3]) -> f64 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return norm(ap);
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return norm(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return norm(sub(p, along(a, ab, d1 / (d1 - d3))));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return norm(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return norm(sub(p, along(a, ac, d2 / (d2 - d6))));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        return norm(sub(p, along(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)))));
    }
    let denominator = va + vb + vc;
    norm(sub(p, along(along(a, ab, vb / denominator), ac, vc / denominator)))
}

fn quantile(values: &mut [f64], q: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(((values.len() as f64 - 1.0) * q).round() as usize).copied().unwrap_or(f64::INFINITY)
}

/// 📐️ Points spread over one triangle at about the given spacing.
fn triangle_samples([a, b, c]: [[f64; 3]; 3], spacing: f64) -> impl Iterator<Item = [f64; 3]> {
    let steps = (norm(sub(b, a)).max(norm(sub(c, a))).max(norm(sub(c, b))) / spacing).ceil().max(1.0) as usize;
    (0..steps).flat_map(move |i| (0..steps - i).map(move |j| along(along(a, sub(b, a), (i as f64 + 1.0 / 3.0) / steps as f64), sub(c, a), (j as f64 + 1.0 / 3.0) / steps as f64)))
}

/// 🎯️ Runs `scene` to completion, prints every measure with its stage costs and asserts all bounds of the fixture together.
fn assert_accuracy(profile: &str, scene: Arc<RemodelingSnapshot>) {
    let law: serde_json::Value = serde_json::from_str(ACCURACY_FIXTURE).expect("accuracy fixture");
    let truth: serde_json::Value = serde_json::from_str(GROUND_TRUTH_JSON).expect("ground truth");
    let number = |node: &serde_json::Value| node.as_f64().expect("number");
    let half = number(&law["cube"]["halfExtent"]);
    let spacing = number(&law["truthSampleSpacing"]);

    let mut job = fresh_run(scene);
    let (costs, run, completed, mut driver) = run_measured(&mut job, |run| {
        let mut camera = poses(run, &truth);
        eprintln!(
            "[accuracy {profile}] engine done: {} cameras, rotation median {:.3} / max {:.3} deg, centre RMSE {:.4} / max {:.4}, reprojection RMS {:.3} px, focal {:.1} px",
            run.cameras.len(),
            quantile(&mut camera.rotation_errors, 0.5),
            quantile(&mut camera.rotation_errors, 1.0),
            camera.centre_rmse,
            quantile(&mut camera.centre_errors, 1.0),
            (run.squared_error_sum / run.observation_count.max(1) as f64).sqrt(),
            run.cameras.first().map_or(0.0, |camera| camera.3[0])
        );
    });
    println!("[accuracy {profile}] run ended {}", if completed { "complete" } else { "faulted" });
    for cost in &costs {
        println!("[accuracy {profile}] stage {:<17} {:>9.2} s  {:>9} turns  longest {:>8.1} ms  peak live heap {:>8.1} MiB", cost.stage, cost.seconds, cost.turns, cost.longest_turn_ms, cost.peak_live_bytes as f64 / 1_048_576.0);
    }

    let Poses { sim, mut rotation_errors, mut centre_errors, centre_rmse } = poses(&run, &truth);
    let reprojection_rms = (run.squared_error_sum / run.observation_count.max(1) as f64).sqrt();

    let mut sparse: Vec<f64> = run.points.iter().map(|p| cube_distance(sim.act(*p), half)).collect();
    let mut dense: Vec<f64> = run.dense.iter().map(|p| cube_distance(sim.act(*p), half)).collect();
    let vertices: Vec<[f64; 3]> = run.positions.iter().map(|p| sim.act(*p)).collect();
    let corners = |t: &[usize; 3]| [vertices[t[0]], vertices[t[1]], vertices[t[2]]];
    let mut mesh: Vec<f64> = run.triangles.iter().flat_map(|t| triangle_samples(corners(t), spacing)).map(|p| cube_distance(p, half)).collect();

    let radius = number(&law["thresholds"]["meshCompletenessRadius"]);
    let steps = (2.0 * half / spacing).round() as usize;
    let (mut surface_samples, mut covered) = (0usize, 0usize);
    for (axis, side) in [(0, 1.0), (0, -1.0), (1, 1.0), (2, 1.0), (2, -1.0)] {
        for i in 0..steps {
            for j in 0..steps {
                let mut p = [0.0; 3];
                p[axis] = side * half;
                p[(axis + 1) % 3] = -half + (i as f64 + 0.5) * spacing;
                p[(axis + 2) % 3] = -half + (j as f64 + 0.5) * spacing;
                surface_samples += 1;
                covered += usize::from(run.triangles.iter().any(|t| triangle_distance(p, corners(t)) <= radius));
            }
        }
    }
    let completeness = covered as f64 / surface_samples as f64;

    let mut edges = std::collections::BTreeMap::<(usize, usize), (usize, i64)>::new();
    let mut first_at = std::collections::HashMap::new();
    let welded: Vec<usize> = run.positions.iter().enumerate().map(|(index, position)| *first_at.entry(position.map(|value| value.to_bits())).or_insert(index)).collect();
    for t in &run.triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])].map(|(a, b)| (welded[a], welded[b])) {
            let edge = edges.entry((a.min(b), a.max(b))).or_default();
            edge.0 += 1;
            edge.1 += if a < b { 1 } else { -1 };
        }
    }
    let boundary = edges.values().filter(|(uses, _)| *uses == 1).count();
    let non_manifold = edges.values().filter(|(uses, winding)| *uses > 2 || (*uses == 2 && *winding != 0)).count();

    let measured = [
        ("registeredCameras", run.cameras.len() as f64, true),
        ("maxRotationErrorDeg", quantile(&mut rotation_errors, 1.0), false),
        ("maxCentreRmse", centre_rmse, false),
        ("maxReprojectionRmsPx", reprojection_rms, false),
        ("sparseSurfaceMedian", quantile(&mut sparse, 0.5), false),
        ("sparseSurfaceP90", quantile(&mut sparse, 0.9), false),
        ("denseSurfaceMedian", quantile(&mut dense, 0.5), false),
        ("denseSurfaceP90", quantile(&mut dense, 0.9), false),
        ("meshSurfaceMedian", quantile(&mut mesh, 0.5), false),
        ("meshSurfaceP90", quantile(&mut mesh, 0.9), false),
        ("meshMinCompleteness", completeness, true),
        ("meshBoundaryEdges", boundary as f64, false),
        ("meshNonManifoldEdges", non_manifold as f64, false),
    ];
    println!(
        "[accuracy {profile}] {} cameras, {} sparse points, {} observations, {} dense points, {} mesh vertices, {} triangles; rotation median {:.3} deg, centre max {:.4}",
        run.cameras.len(), run.points.len(), run.observation_count, run.dense.len(), run.positions.len(), run.triangles.len(), quantile(&mut rotation_errors, 0.5), quantile(&mut centre_errors, 1.0)
    );
    let mut misses = Vec::new();
    for (name, value, at_least) in measured {
        let bound = number(&law["thresholds"][name]);
        let met = if at_least { value >= bound } else { value <= bound };
        println!("[accuracy {profile}] {name:<22} {value:>10.4}  bound {bound:>8.4}  {}", if met { "met" } else { "MISSED" });
        if !met {
            misses.push(format!("{name} {value:.4} (bound {bound})"));
        }
    }

    if let Ok(path) = std::env::var("REMODEL_ACCURACY_DUMP") {
        let path = format!("{path}.{profile}.json");
        let dump = serde_json::json!({
            "cameras": run.cameras.iter().map(|(frame, q, t, k)| serde_json::json!({ "frame": frame, "rotationWxyzWorldToCamera": q, "translation": t, "intrinsics": k })).collect::<Vec<_>>(),
            "points": run.points,
            "observations": run.observations.iter().map(|(camera, point, pixel)| serde_json::json!([camera, point, pixel[0], pixel[1]])).collect::<Vec<_>>(),
            "dense": run.dense,
            "positions": run.positions,
            "triangles": run.triangles,
            "measured": measured.iter().map(|(name, value, _)| ((*name).to_string(), serde_json::json!(value))).collect::<serde_json::Map<_, _>>(),
            "stages": costs.iter().map(|cost| serde_json::json!({ "stage": cost.stage, "seconds": cost.seconds, "turns": cost.turns, "longestTurnMs": cost.longest_turn_ms, "peakLiveBytes": cost.peak_live_bytes })).collect::<Vec<_>>(),
        });
        std::fs::write(path, dump.to_string()).expect("accuracy dump");
    }
    driver.close_job(&mut job);
    assert!(completed, "{profile}: the run must complete");
    assert!(misses.is_empty(), "{profile}: the reconstruction misses its resolution bounds: {misses:?}");
}

#[semio_framework_async_macros::async_test]
async fn the_full_run_meets_the_resolution_bounds_against_ground_truth() {
    assert_accuracy("example", imported_document("synthetic-orbit").await);
}

/// 📥️ The photos a user imports into a new document: default parameters and no calibration.
#[semio_framework_async_macros::async_test]
async fn a_default_parameter_run_meets_the_resolution_bounds_against_ground_truth() {
    let mut scene = (*imported_document("synthetic-orbit").await).clone();
    let fresh = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    scene.params = fresh.params.clone();
    scene.calibration = fresh.calibration.clone();
    for stream in &mut scene.streams {
        stream.camera_id = None;
    }
    assert_accuracy("default", Arc::new(scene));
}

/// 🕰️ Microseconds of wall time; the unit laws' clock only moves when they move it, so no deadline on it ever expires.
fn wall_clock() -> Option<u64> {
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    Some(ORIGIN.get_or_init(Instant::now).elapsed().as_micros() as u64)
}

/// ⏱️ The interactive law of a turn: in a short run whose steps are given the fixture's target slice, at most the fixture's
/// share of the run's target slices are turns that take the ceiling or longer, and no turn takes the hard ceiling or longer.
/// The share counts slices of run time, not turns, so bundling quiet work into fewer turns neither tightens nor loosens it.
/// The full orbit runs without a deadline, so its turn lengths say nothing about this.
#[semio_framework_async_macros::async_test]
async fn the_turns_of_a_short_run_keep_the_interactive_ceiling() {
    let law = &fixture()["interactive"];
    let target = law["targetUs"].as_u64().expect("target");
    let ceiling = std::time::Duration::from_micros(law["ceilingUs"].as_u64().expect("ceiling"));
    let hard_ceiling = std::time::Duration::from_micros(law["hardCeilingUs"].as_u64().expect("hard ceiling"));
    let over_per_mille = u128::from(law["overCeilingPerMille"].as_u64().expect("share of slices over the ceiling"));
    let mut job = fresh_run(imported_document("orbit-short").await);
    let mut driver = RunDriver::new(wall_clock);
    let (mut spent, mut turns, mut longest, mut over) = (std::time::Duration::ZERO, 0usize, std::time::Duration::ZERO, std::collections::BTreeMap::<String, (usize, std::time::Duration)>::new());
    loop {
        let stage = stage_name(job.engine.as_deref());
        let deadline = wall_clock().expect("wall clock") + target;
        let started = Instant::now();
        let outcome = step_once(&mut job, budget(semio_framework_job::INTERACTIVE_LANE_FUEL, deadline), &mut driver);
        let elapsed = started.elapsed();
        turns += 1;
        spent += elapsed;
        longest = longest.max(elapsed);
        if elapsed >= ceiling {
            let entry = over.entry(stage).or_default();
            entry.0 += 1;
            entry.1 = entry.1.max(elapsed);
        }
        if matches!(outcome, Some(Turn::Complete | Turn::Fault)) {
            break;
        }
    }
    println!("[accuracy turns] {turns} turns over {spent:?}, longest {longest:?}, over {ceiling:?}: {over:?}");
    driver.close_job(&mut job);
    let late: usize = over.values().map(|(count, _)| count).sum();
    let slices = spent.as_micros() / u128::from(target);
    assert!(late as u128 * 1000 <= slices * over_per_mille, "{late} turns in {slices} target slices ({turns} turns) took {ceiling:?} or longer, per stage (count, worst): {over:?}");
    assert!(longest < hard_ceiling, "a turn took {longest:?}, per stage over {ceiling:?} (count, worst): {over:?}");
}
