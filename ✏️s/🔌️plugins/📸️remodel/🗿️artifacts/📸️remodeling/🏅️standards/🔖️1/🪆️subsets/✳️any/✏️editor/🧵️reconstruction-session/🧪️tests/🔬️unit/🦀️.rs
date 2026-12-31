use super::*;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::add_stream_frame::add_stream_frame;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_asset::create_asset;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_data_url;
use semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::frames;
use semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::FRAME_MIME;
use semio_framework_job::{StepBudget, OriginalJobFixtureCaller, OriginalJobReturnOrigin, OriginalJobReturn, InteractiveStage};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_tool_run::{ToolRunId, ToolRunTick, ToolRunTraceOp};
use std::time::{Duration, Instant};

include!("../🤝️job-driver/🦀️.rs");

#[semio_framework_async_macros::async_test]
async fn a_surface_without_triangles_is_a_problem_of_the_run_and_not_a_plain_success() {
    let mut job = fresh_run(imported_document("checker").await);
    job.observations.push(semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::EngineObservation::MeshExtracted { vertices: 0, triangles: 0 });
    job.observe().expect("observations retain their camera source");
    assert!(job.mesh_empty, "an empty surface is remembered until the run settles");
    for reason in [ReconstructionRunReason::MeshEmpty, ReconstructionRunReason::ResultWithoutMesh] {
        assert_ne!(reason.verdict(), ReconstructionRunReason::ResultReady.verdict(), "{} must not read as success", reason.id());
    }
    job.finish();
    assert!(matches!(job.owed.back(), Some(Owed::Fault)) && !job.owed.iter().any(|owed| matches!(owed, Owed::Complete)), "a run without a mesh never completes");
}

#[test]
fn bounded_resize_matches_shared_fixture_and_image_oracle() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📐️resize.json")).unwrap();
    for row in case["extents"].as_array().unwrap() {
        let values: Vec<u32> = row.as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
        assert_eq!(frame_extent(values[0], values[1], values[2]), [values[3], values[4]]);
    }
    let width = case["width"].as_u64().unwrap() as u32;
    let height = case["height"].as_u64().unwrap() as u32;
    let pixels: Vec<u8> = serde_json::from_value(case["pixels"].clone()).unwrap();
    let expected: Vec<u8> = serde_json::from_value(case["expected"].clone()).unwrap();
    let [target_width, target_height] = frame_extent(width, height, case["longEdge"].as_u64().unwrap() as u32);
    let reference = image::RgbaImage::from_raw(width, height, pixels.clone()).unwrap();
    let oracle = image::imageops::resize(&reference, target_width, target_height, image::imageops::FilterType::Triangle);
    let mut job = semio_framework_pixels::editing::PixelEditJob::new(semio_framework_pixels::RasterImage { width, height, pixels }, semio_framework_pixels::editing::PixelOperation::Resize { width: target_width, height: target_height, bilinear: true }, None).unwrap();
    while !job.advance_bounded(1, 4).unwrap().done {}
    assert_eq!(job.result().unwrap().pixels, expected);
    assert_eq!(oracle.into_raw(), expected);
}

#[semio_framework_async_macros::async_test]
async fn ingest_binds_the_source_calibration_and_keeps_duplicate_frame_indices_distinct() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraCalibration, ImageAsset, MediaKind, VideoSource};
    use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation;

    let mut document = Arc::unwrap_or_clone(imported_document("checker").await);
    document.params.ingest.min_sharpness = 0.0;
    document.params.ingest.downscale_long_edge_px = 16;
    document.streams[0].frames.truncate(1);
    document.streams[0].camera_id = Some("left".into());
    let mut right = document.streams[0].clone();
    right.id = "right-stream".into();
    right.camera_id = Some("right".into());
    right.kind = MediaKind::Video;
    right.sync_offset_ms = -10.0;
    right.source = Some(VideoSource { width: 640, height: 320, ..VideoSource::default() });
    right.frames[0].asset_id = "right-frame-0".into();
    document.streams.push(right);

    let data_url = checker_data_url(32, 16, 3).await;
    let (_, data) = data_url.split_once(',').expect("checker data URL");
    document = apply_remodeling_mutation(&document, &create_asset("right-frame-0".into(), ImageAsset { mime: "image/png".into(), data: data.into(), width: 32, height: 16 })).expect("right frame asset");
    document.calibration.cameras = vec![
        CameraCalibration { id: "right".into(), model: "fisheye".into(), fx: 18.0, fy: 21.0, cx: 17.0, cy: 7.0, skew: -0.5, distortion: [0.0625, 0.0, 0.0, 0.25, 0.0], ..CameraCalibration::default() },
        CameraCalibration { id: "left".into(), model: "brownConrady".into(), fx: 25.0, fy: 22.0, cx: 11.0, cy: 13.0, skew: 0.25, distortion: [0.03125, 0.0, 0.0, 0.125, -0.25], ..CameraCalibration::default() },
    ];

    let fixed_fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📍️frame-priors.json")).unwrap();
    for (row, asset) in fixed_fixture["cases"].as_array().unwrap().iter().zip(["checker-frame-0", "right-frame-0"]) {
        let v = row["position"].as_array().unwrap();
        let position = [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()];
        document.frame_priors.push(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FramePrior { asset_id: asset.into(), pose: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraPose { position, position_fixed: true, ..Default::default() }), ..Default::default() });
    }

    assert_eq!(run_job::requested_fixed_centres(&document), 2);
    let inputs = reconstruction_inputs(&document);
    let mut changed = document.clone();
    changed.streams[0].camera_id = Some("right".into());
    assert_ne!(reconstruction_inputs(&changed), inputs);
    changed.streams[0].camera_id = Some("left".into());
    changed.streams[1].sync_offset_ms = 0.0;
    assert_ne!(reconstruction_inputs(&changed), inputs);

    let mut job = fresh_run(Arc::new(document));
    let mut verdicts = Vec::new();
    for _ in 0..1_000 {
        if let Some(verdict) = job.ingest().expect("ingest step") {
            verdicts.push(verdict);
        }
        if !job.ingesting() {
            break;
        }
    }
    assert_eq!(verdicts, vec![(0, 0, 0, ReconstructionRunReason::FrameAccepted), (1 << 32, 0, 0, ReconstructionRunReason::FrameAccepted)]);
    let engine = job.engine.as_mut().expect("reconstruction engine");
    for row in fixed_fixture["cases"].as_array().unwrap() {
        let v = row["position"].as_array().unwrap();
        let expected = [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()];
        assert_eq!(engine.prior_for_entity(row["entity"].as_u64().unwrap()).unwrap().pose.unwrap().centre, expected);
    }
    assert_eq!(engine.fixed_centre_count(), 2);
    engine.start().expect("mixed-size captures");
    let [right, left] = engine.frames.as_slice() else { panic!("two accepted frames") };
    assert_eq!((right.image.width, right.image.height, right.capture.stream, right.timestamp_ms), (16, 8, 1, -10.0));
    assert_eq!((left.image.width, left.image.height, left.capture.stream, left.timestamp_ms), (16, 16, 0, 0.0));
    let right_intrinsics = right.capture.intrinsics.expect("right calibration");
    let left_intrinsics = left.capture.intrinsics.expect("left calibration");
    assert_eq!([right_intrinsics.fx, right_intrinsics.fy, right_intrinsics.cx, right_intrinsics.cy, right_intrinsics.skew], [9.0, 10.5, 8.0, 3.0, -0.25]);
    let scale = 16.0 / 24.0;
    assert_eq!([left_intrinsics.fx, left_intrinsics.fy, left_intrinsics.cx, left_intrinsics.cy, left_intrinsics.skew], [25.0 * scale, 22.0 * scale, 11.0 * scale - 0.5, 13.0 * scale - 0.5, 0.25 * scale]);
    assert_eq!(right_intrinsics.project([0.0, 0.0, 1.0]), Some([8.0, 3.0]));
    assert_eq!(left_intrinsics.project([0.0, 0.0, 1.0]), Some([11.0 * scale - 0.5, 13.0 * scale - 0.5]));
}

/// 🔬️ Recomputes one match candidate's verdict with `bitvec` Hamming distances over the descriptor words.
fn oracle_match_verdict(descriptors: &[Vec<[u64; 4]>], frame_a: usize, frame_b: usize, query: usize, ratio: f32, mutual: bool) -> Option<ReconstructionRunReason> {
    use bitvec::{order::Lsb0, view::BitView};
    let distance = |left: &[u64; 4], right: &[u64; 4]| {
        let difference: [u64; 4] = std::array::from_fn(|word| left[word] ^ right[word]);
        difference.view_bits::<Lsb0>().count_ones() as u32
    };
    let (a, b) = (&descriptors[frame_a], &descriptors[frame_b]);
    let mut best = (u32::MAX, usize::MAX);
    let mut second = u32::MAX;
    for (candidate, descriptor) in b.iter().enumerate() {
        let value = distance(&a[query], descriptor);
        if value < best.0 {
            second = best.0;
            best = (value, candidate);
        } else if value < second {
            second = value;
        }
    }
    if best.1 == usize::MAX {
        return None;
    }
    if !(second == u32::MAX || (best.0 as f32) < ratio * second as f32) {
        return Some(ReconstructionRunReason::MatchAmbiguous);
    }
    if !mutual {
        return Some(ReconstructionRunReason::MatchAccepted);
    }
    let mut reverse = (u32::MAX, usize::MAX);
    for (candidate, descriptor) in a.iter().enumerate() {
        let value = distance(&b[best.1], descriptor);
        if value < reverse.0 {
            reverse = (value, candidate);
        }
    }
    Some(if reverse.1 == query { ReconstructionRunReason::MatchAccepted } else { ReconstructionRunReason::MatchAsymmetric })
}

async fn check_match_verdicts_against_bitvec(document: &str) {
    let mut job = fresh_run(imported_document(document).await);
    let mut sequence = RunDriver::new(never);
    let mut mirror = Mirror::default();
    let matching_finished = (0..10_000_000).any(|_| match turn(&mut job, whole_turns(), &mut sequence) {
        Turn::Tick(tick) => {
            mirror.fold(tick);
            mirror.stages.last().is_some_and(|stage| *stage > ReconstructionRunStage::Matching.index())
        }
        Turn::Checkpoint(_) | Turn::Yield => false,
        Turn::Complete | Turn::Fault | Turn::Cancelled => panic!("the orbit settled before publishing its matching results"),
    });
    assert!(matching_finished, "the full orbit published all matching decisions");
    let engine = job.engine.as_ref().expect("the engine stays resident until close");
    let descriptors: Vec<Vec<[u64; 4]>> = engine.descriptors_per_frame.iter().map(|frame| frame.iter().map(|descriptor| descriptor.0).collect()).collect();
    let mut decisive = [0usize; 3];
    for &(frame_a, frame_b) in &engine.match_pairs {
        for query in 0..descriptors[frame_a].len() {
            let expected = oracle_match_verdict(&descriptors, frame_a, frame_b, query, engine.params.match_ratio, engine.params.match_mutual);
            let traced = mirror.resident.get(&match_trace_key(frame_a, frame_b, query as u32)).map(|(_, reason, _)| ReconstructionRunReason::from_code(*reason).expect("run reason"));
            assert_eq!(traced, expected, "pair {frame_a}-{frame_b} query {query}");
            match expected {
                Some(ReconstructionRunReason::MatchAccepted) => decisive[0] += 1,
                Some(ReconstructionRunReason::MatchAmbiguous) => decisive[1] += 1,
                Some(_) => decisive[2] += 1,
                None => {}
            }
        }
    }
    assert!(decisive.iter().all(|count| *count > 0), "the oracle saw accepted, ratio-rejected and cross-check-rejected candidates: {decisive:?}");
    sequence.close_job(&mut job);
}

#[semio_framework_async_macros::async_test]
async fn every_traced_match_verdict_agrees_with_the_bitvec_hamming_oracle() {
    check_match_verdicts_against_bitvec("synthetic-orbit").await;
}

#[semio_framework_async_macros::async_test]
async fn short_orbit_match_verdicts_agree_with_the_bitvec_hamming_oracle() {
    check_match_verdicts_against_bitvec("orbit-short").await;
}

#[semio_framework_async_macros::async_test]
async fn a_silent_ingest_advance_spends_its_original_work_unit() {
    let law = &fixture()["silentAdvance"];
    let mut scene = RemodelingSnapshot::default();
    scene.streams.clear();
    let mut job = fresh_run(Arc::new(scene));
    job.owed.clear();
    let mut driver = RunDriver::new(never);
    for _ in 0..4096 {
        if !job.ingesting() { break; }
        assert!(step_once(&mut job, budget(law["fuelPerStep"].as_u64().unwrap(), u64::MAX), &mut driver).is_none());
    }
    assert!(!job.ingesting(), "the silent ingest unit ran");
    assert_eq!(job.decisions, law["expectedDecisions"].as_u64().unwrap());
    assert_eq!(format!("{:?}", job.engine.as_ref().unwrap().stage()), law["expectedEngineStage"].as_str().unwrap(), "one funded silent unit cannot also run the engine");
    driver.close_job(&mut job);
}

#[semio_framework_async_macros::async_test]
async fn every_bounded_unit_stays_under_the_interactive_ceiling_on_every_example() {
    let law = &fixture()["interactive"];
    let ceiling = Duration::from_micros(law["ceilingUs"].as_u64().expect("ceiling"));
    let target = Duration::from_micros(law["targetUs"].as_u64().expect("target"));
    assert_eq!(ceiling, Duration::from_micros(semio_framework_job::INTERACTIVE_STEP_CEILING_US), "the fixture ceiling is the framework's interactive step ceiling");
    for name in law["unitDocuments"].as_array().expect("unit documents").iter().map(|entry| entry.as_str().expect("document")) {
        let document = imported_document(name).await;
        let mut best: Vec<(Duration, &'static str)> = Vec::new();
        let mut labels: Vec<Option<String>> = Vec::new();
        for run in 0..law["coldRuns"].as_u64().expect("cold runs") as usize {
            let mut job = fresh_run(Arc::clone(&document));
            let mut sequence = RunDriver::new(unit_clock);
            for index in 0.. {
                let stage = job.stage.id();
                let unit = job.engine.as_ref().map(|engine| engine.unit_label());
                let started = Instant::now();
                let deadline = if job.outbox.kind().is_none() && job.owed.is_empty() { 0 } else { u64::MAX };
                let outcome = step_once(&mut job, budget(semio_framework_job::INTERACTIVE_LANE_FUEL, deadline), &mut sequence);
                let elapsed = started.elapsed();
                if run == 0 {
                    best.push((elapsed, stage));
                    labels.push(unit);
                } else {
                    assert!(index < best.len(), "{name}: cold run {run} took more units than the recorded run");
                    best[index].0 = best[index].0.min(elapsed);
                }
                if matches!(outcome, Some(Turn::Complete | Turn::Fault)) {
                    assert_eq!(index + 1, best.len(), "{name}: every cold run slices into the same units");
                    break;
                }
            }
            sequence.close_job(&mut job);
        }
        let (worst, stage) = best.iter().copied().max_by_key(|(elapsed, _)| *elapsed).expect("units");
        let over_target = best.iter().filter(|(elapsed, _)| *elapsed >= target).count();
        let over_ceiling = best.iter().filter(|(elapsed, _)| *elapsed >= ceiling).count();
        let (mut sustained, mut sustained_end, mut run) = (0u32, 0usize, 0u32);
        for (index, (elapsed, _)) in best.iter().enumerate() {
            run = if *elapsed >= ceiling { run + 1 } else { 0 };
            if run > sustained {
                sustained = run;
                sustained_end = index;
            }
        }
        let window: Vec<String> = (sustained_end.saturating_sub(sustained as usize).saturating_add(1)..=sustained_end).map(|index| format!("{:?} {}", best[index].0, labels[index].clone().unwrap_or_default())).collect();
        assert!(
            sustained < semio_framework_job::SUSTAINED_OVERRUN_QUARANTINE_STEPS,
            "{name}: {sustained} consecutive bounded units overran the {ceiling:?} ceiling, a sustained overrun the watchdog quarantines (worst {worst:?} in stage {stage}; {over_ceiling} over the ceiling and {over_target} over the {target:?} target of {} units); the window: {window:#?}",
            best.len()
        );
    }
}

const RUN_ENDS: &str = include_str!("../🧠️run-ends/🧫️fixtures/🔣️.json");

thread_local! { static RESIDENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn resident_memory() -> Option<usize> { Some(RESIDENT.with(std::cell::Cell::get)) }

/// 🌡️ Puts `job` on a guest of `law["grantBytes"]` whose linear memory holds `law["residentBytes"]`.
fn weigh(job: &mut ReconstructionRunJob, law: &serde_json::Value) {
    semio_framework_trace::grant_guest_linear_memory(law["grantBytes"].as_u64());
    RESIDENT.with(|bytes| bytes.set(law["residentBytes"].as_u64().expect("resident bytes") as usize));
    job.memory = resident_memory;
}

fn assert_last_step(mirror: &Mirror, law: &serde_json::Value, name: &str) {
    let (kind, reason, args) = mirror.steps.last().expect("a last step");
    assert_eq!((step_kind_id(*kind), reason_id(*reason)), ("danger", law["reason"].as_str().expect("reason")), "{name}");
    assert_eq!(args, &law["args"].as_array().expect("args").iter().map(|value| value.as_u64().expect("arg")).collect::<Vec<_>>(), "{name}");
}

#[semio_framework_async_macros::async_test]
async fn a_run_ends_at_the_refusal_share_of_its_memory_grant() {
    let fixture: serde_json::Value = serde_json::from_str(RUN_ENDS).expect("run ends fixture");
    let document = imported_document(fixture["document"].as_str().expect("document")).await;
    for case in fixture["ceiling"]["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mut job = fresh_run(Arc::clone(&document));
        weigh(&mut job, case);
        let mirror = run_to_end(&mut job, whole_turns());
        let refused = mirror.steps.iter().any(|step| reason_id(step.1) == fixture["ceiling"]["reason"]);
        assert_eq!(refused, case["refused"].as_bool().expect("refused"), "{name}");
        if refused {
            assert!(mirror.faulted, "{name}");
            assert!(mirror.ops.is_empty(), "{name}: a refused run publishes nothing");
            assert_last_step(&mirror, &serde_json::json!({ "reason": fixture["ceiling"]["reason"], "args": case["args"] }), name);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_resumed_run_that_ends_during_its_replay_still_says_why() {
    let fixture: serde_json::Value = serde_json::from_str(RUN_ENDS).expect("run ends fixture");
    let law = &fixture["replay"];
    let document = imported_document(fixture["document"].as_str().expect("document")).await;
    let checkpoint = ReconstructionRunCheckpoint { base_revision: identity().base_revision, inputs: reconstruction_inputs(&document), decisions: law["checkpointDecisions"].as_u64().expect("decisions"), provisional_ops: 0 };
    let mut job = ReconstructionRunJob::new(identity(), document, Some(&checkpoint.encode()), 0);
    weigh(&mut job, law);
    let mirror = run_to_end(&mut job, whole_turns());
    assert!(mirror.faulted);
    assert_last_step(&mirror, law, "replay");
}

#[semio_framework_async_macros::async_test]
async fn a_run_that_cannot_read_a_released_photo_again_says_in_which_stage_it_failed() {
    let fixture: serde_json::Value = serde_json::from_str(RUN_ENDS).expect("run ends fixture");
    let document = imported_document(fixture["document"].as_str().expect("document")).await;
    let mut job = fresh_run(Arc::clone(&document));
    job.engine.as_mut().expect("engine").enable_frame_reload(0);
    let mut mirror = Mirror::default();
    let mut sequence = RunDriver::new(never);
    let mut emptied = false;
    for _ in 0..1_000_000 {
        if !emptied && !job.ingesting() {
            let mut scene = (*document).clone();
            scene.streams.clear();
            job.scene = Some(Arc::new(scene));
            emptied = true;
        }
        match turn(&mut job, budget(1, u64::MAX), &mut sequence) {
            Turn::Tick(tick) => mirror.fold(tick),
            Turn::Checkpoint(_) | Turn::Yield => {}
            Turn::Fault => break,
            Turn::Complete | Turn::Cancelled => panic!("the run settled without a fault"),
        }
    }
    sequence.close_job(&mut job);
    assert_last_step(&mirror, &fixture["lostFrame"], "lost frame");
}

/// 🐘️ A backing buffer is freed whole, so a run that retains one larger than a turn's release page closes only when its driver funds the quoted demand.
#[semio_framework_async_macros::async_test]
async fn a_run_retaining_a_backing_larger_than_a_release_page_closes() {
    let mut job = fresh_run(imported_document("checker").await);
    job.observations.reserve_exact(FUNDED_GRANT.maximum_release_bytes / std::mem::size_of::<EngineObservation>() + 1);
    RunDriver::new(never).close_job(&mut job);
}

#[semio_framework_async_macros::async_test]
async fn cancellation_stops_publication_and_retires_the_run_with_its_original_caller() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️cancel.json")).expect("cancel fixture");
    let mut job = fresh_run(imported_document(law["document"].as_str().expect("document")).await);
    let mut driver = RunDriver::new(never);
    let wanted = law["decisionsBeforeCancel"].as_u64().expect("decisions");
    for _ in 0..100_000 {
        if job.decisions >= wanted { break; }
        let _ = step_once(&mut job, budget(1, u64::MAX), &mut driver);
    }
    assert_eq!(job.decisions, wanted);
    driver.caller.as_ref().expect("original caller").cancel().cancel_now();
    let mut cancelled = false;
    for _ in 0..law["turnsAfterCancel"].as_u64().expect("cancel turns") {
        match step_once(&mut job, budget(1, u64::MAX), &mut driver) {
            None => {}
            Some(Turn::Cancelled) => { cancelled = true; break; }
            Some(_) => panic!("cancelled caller publishes no further work"),
        }
    }
    assert!(cancelled, "the original caller receives cancellation");
    assert_eq!(job.decisions, law["decisionsAfterCancel"].as_u64().expect("unchanged decisions"));
    driver.close_job(&mut job);
    assert_eq!(job.scene.is_some(), law["sceneRetainedAfterClose"].as_bool().expect("scene retired"));
    assert_eq!(job.engine.is_some(), law["engineRetainedAfterClose"].as_bool().expect("engine retired"));
    assert!(job.observations.is_empty());
    assert!(job.owed.is_empty());
}

#[path = "../🎯️accuracy/🦀️.rs"]
mod accuracy;

#[test]
fn provisional_view_uniform_sampling_matches_boundary_fixture() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🛰️provisional-view/🔢️sampling.json")).expect("sampling fixture");
    for row in law["cases"].as_array().expect("sampling cases") {
        let count = row["inputCount"].as_u64().unwrap() as usize;
        let expected = row["outputCount"].as_u64().unwrap() as usize;
        let mut view = ProvisionalView::default();
        if row["kind"] == "points" {
            view.points = (0..count).map(|index| (index, [index as f64, 0.0, 0.0])).collect();
        } else {
            view.cameras = (0..count).map(|index| (index, ProvisionalCamera { entity: index as u64, source_row: index, rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [index as f32, 0.0, 0.0] })).collect();
        }
        let observed: Vec<usize> = if row["kind"] == "points" {
            let RemodelingMutation::ReplaceSparse(sparse) = view.points_mutation() else { panic!("a cloud") };
            sparse.sparse.unwrap().points.to_f32_vec().chunks_exact(3).map(|point| point[0] as usize).collect()
        } else {
            view.camera_samples().map(|pose| pose.translation[0] as usize).collect()
        };
        assert_eq!(observed.len(), expected, "{row}");
        assert!(observed.windows(2).all(|pair| pair[0] < pair[1]), "{row}");
        for probe in row["probes"].as_array().unwrap() {
            assert_eq!(observed[probe["output"].as_u64().unwrap() as usize], probe["input"].as_u64().unwrap() as usize, "{row}");
        }
    }
    let mut view = ProvisionalView::default();
    view.points.insert(0, [f64::NAN, f64::INFINITY, f64::NEG_INFINITY]);
    let RemodelingMutation::ReplaceSparse(sparse) = view.points_mutation() else { panic!("a cloud") };
    let point = sparse.sparse.unwrap().points.to_f32_vec();
    assert!(point[0].is_nan() && point[1] == f32::INFINITY && point[2] == f32::NEG_INFINITY);
}

#[test]
fn provisional_camera_cursor_matches_the_shared_uniform_sample_one_turn_at_a_time() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🛰️provisional-view/🔢️sampling.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    for row in law["cases"].as_array().unwrap().iter().filter(|row| row["kind"] == "cameras") {
        let count = row["inputCount"].as_u64().unwrap() as usize;
        let mut view = ProvisionalView::default();
        view.cameras = (0..count).map(|index| (index, ProvisionalCamera { entity: index as u64, source_row: index, rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [index as f32, 0.0, 0.0] })).collect();
        let mut cursor = CameraSampleCursor::new(&view); let mut selected = None; let mut observed = Vec::new();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), grant, || Some(1), u64::MAX, 1 << 30);
        let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
        caller.turn(grant, |cx| { let (turn, _) = cx.with_original_effect(denied, |_, effect| cursor.advance(&view, &mut selected, effect))?.expect("denied turn"); assert_eq!(turn.work, 0); assert!(selected.is_none()); Ok(()) }).unwrap();
        for _ in 0..=count {
            let mut complete = false;
            caller.turn(grant, |cx| {
                let (turn, work) = cx.with_original_effect(grant, |_, effect| cursor.advance(&view, &mut selected, effect))?.expect("sample turn");
                let (step, progress) = turn.result?; cx.consume_retained(progress)?; cx.consume_work(work);
                complete = step == CameraSampleStep::Complete; Ok(())
            }).unwrap();
            if let Some(camera) = selected.take() { observed.push(camera.entity as usize); }
            if complete { break; }
        }
        assert_eq!(observed.len(), row["outputCount"].as_u64().unwrap() as usize);
        for probe in row["probes"].as_array().unwrap() { assert_eq!(observed[probe["output"].as_u64().unwrap() as usize], probe["input"].as_u64().unwrap() as usize); }
        caller.retire(grant);
    }
}

#[test]
fn a_provisional_view_is_published_rarely_and_stays_bounded() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🛰️provisional-view/🔣️.json")).expect("provisional view fixture");
    let pose = |index: usize| ProvisionalCamera { entity: index as u64, source_row: index, rotation_wxyz: [1.0, 0.0, 0.0, 0.0], translation: [index as f32, 0.0, 0.0] };
    let mut view = ProvisionalView::default();
    for step in law["steps"].as_array().expect("steps") {
        view.cameras = (0..step["cameras"].as_u64().expect("cameras") as usize).map(|index| (index, pose(index))).collect();
        assert_eq!(view.due(step["dense"] == true), step["due"] == true, "{step}");
    }
    view.cameras = (0..1_000).map(|index| (index, pose(index))).collect();
    view.points = (0..100_000).map(|index| (index, [index as f64, 0.0, 0.0])).collect();
    let RemodelingMutation::ReplaceSparse(sparse) = view.points_mutation() else { panic!("a cloud") };
    assert!((PROVISIONAL_POINTS_MAX / 2..=PROVISIONAL_POINTS_MAX).contains(&(sparse.sparse.expect("cloud").points.to_f32_vec().len() / 3)));
    assert!((PROVISIONAL_CAMERAS_MAX / 2..=PROVISIONAL_CAMERAS_MAX).contains(&view.camera_samples().count()));
}

#[test]
fn a_run_that_places_fewer_than_half_of_its_photos_warns() {
    for (placed, frames, warns) in [(36, 36, false), (18, 36, false), (17, 36, true), (5, 36, true), (2, 3, false), (1, 3, true)] {
        assert_eq!(too_few_placed(placed, frames), warns, "{placed} of {frames}");
    }
    assert_eq!(ReconstructionRunReason::FewCamerasPlaced.verdict(), ToolRunVerdict::Warning);
}

thread_local! { static STEPPING_CLOCK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

fn stepping_clock() -> Option<u64> {
    Some(STEPPING_CLOCK.with(|clock| { clock.set(clock.get() + 100); clock.get() }))
}

/// 📣️ A preview ends the host's back-to-back driving of the job, so a running stage publishes at most one per interval of
/// job clock, besides full ticks, stage changes and the trace owed before a checkpoint; the steps between yield quietly.
#[semio_framework_async_macros::async_test]
async fn a_run_publishes_a_bounded_number_of_previews_per_second() {
    let mut job = fresh_run(imported_document("orbit-short").await);
    let mut driver = RunDriver::new(stepping_clock);
    let (mut partial, mut full, mut checkpoints, mut stages) = (0u64, 0u64, 0u64, std::collections::BTreeSet::new());
    loop {
        let deadline = stepping_clock().expect("clock") + 2_000;
        match step_once(&mut job, budget(semio_framework_job::INTERACTIVE_LANE_FUEL, deadline), &mut driver) {
            Some(Turn::Tick(tick)) if tick.encode().expect("tick encodes").len() >= TICK_FLUSH_BYTES => full += 1,
            Some(Turn::Tick(_)) => partial += 1,
            Some(Turn::Checkpoint(_)) => checkpoints += 1,
            Some(Turn::Complete | Turn::Fault) => break,
            _ => {}
        }
        stages.insert(job.engine.as_deref().map(|engine| format!("{:?}", engine.stage())));
    }
    let intervals = stepping_clock().expect("clock") / PREVIEW_INTERVAL_US;
    driver.close_job(&mut job);
    let bound = intervals + checkpoints + 2 * stages.len() as u64 + 2;
    assert!(partial <= bound, "{partial} previews short of a full tick in {intervals} intervals, with {full} full ticks, {checkpoints} checkpoints and {} stages", stages.len());
}

#[test]
fn frame_prior_ingestion_distinguishes_streams_and_invalidates_checkpoint() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraPose, FramePrior};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📍️frame-priors.json")).unwrap();
    let mut scene = RemodelingSnapshot::default();
    scene.params.ingest.frame_sample_stride = 1;
    let original = reconstruction_inputs(&scene);
    let params = build_engine_params(&scene.params);
    let mut engine = ReconstructionEngine::new(&params);
    let (_, bytes) = frames().next().unwrap();
    let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image(FRAME_MIME, bytes).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let asset = row["asset"].as_str().unwrap();
        let stream = row["stream"].as_u64().unwrap() as u32;
        let index = row["index"].as_u64().unwrap() as u32;
        let v = row["position"].as_array().unwrap();
        let position = [v[0].as_f64().unwrap(),v[1].as_f64().unwrap(),v[2].as_f64().unwrap()];
        scene.frame_priors.push(FramePrior { asset_id: asset.into(), pose: Some(CameraPose { position, position_fixed: true, ..Default::default() }), ..Default::default() });
        let capture = FrameCapture { stream, ..Default::default() };
        let accepted = engine.push_frame_with_sharpness(index, image.clone(), 0.0, 1.0, capture);
        assert_eq!(accepted, FrameAcceptance::Accepted);
        run_job::apply_frame_prior(&mut engine, &scene, stream, index, asset, accepted).unwrap();
        let entity = row["entity"].as_u64().unwrap();
        assert_eq!(FrameCapture::entity(stream,index), entity);
        let pose = engine.prior_for_entity(entity).unwrap().pose.unwrap();
        assert_eq!(pose.centre, position);
        assert!(pose.centre_fixed && !pose.rotation_fixed);
    }
    assert_ne!(original, reconstruction_inputs(&scene));
    assert_eq!(engine.unsupported_fixed_rotations(), fixture["unsupportedPartial"].as_bool().unwrap());
    run_job::apply_frame_prior(&mut engine, &scene, 2, 0, "left", FrameAcceptance::RejectedStill).unwrap();
    assert!(engine.prior_for_entity(FrameCapture::entity(2, 0)).is_none());
    let mut fixed_rotation = engine.prior_for_entity(0).unwrap().clone();
    let pose = fixed_rotation.pose.as_mut().unwrap();
    pose.rotation_fixed = true;
    pose.rotation_wxyz = Some([1.0,0.0,0.0,0.0]);
    engine.set_priors(0, fixed_rotation).unwrap();
    assert!(engine.unsupported_fixed_rotations());
}

