//! 🧪️ Public reconstruction session laws exercised through the original job protocol.

use semio_os_kernel as protocol;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, InteractiveStage, JobOutcomeDescriptor, JobOutcomeView, OriginalJobFixtureCaller, OriginalJobReturn, OriginalJobReturnOrigin, StepBudget, StepContext};
use semio_framework_tool_run::{JobKindId, ToolRunId, ToolRunIdentity, ToolRunProgress, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunTick, ToolRunTraceKind, ToolRunTraceOp, ToolRunTraceSubject, ToolRunVerdict};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_data_url;
use semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::{frames, FRAME_MIME};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{INSPECTION_MIME, POINT_QUALITY_ASSET_ID};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MeshSource, RemodelingContentDigest, RemodelingSnapshot, TrackClass, REMODELING_DURABLE_CHUNK_RAW_BYTES};
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::create_gcp::create_gcp;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::{add_stream_frame::add_stream_frame, create_asset::create_asset};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::*;
use semio_ui_locale::LocalizedLabel;
use std::sync::Arc;

include!("../🤝️job-driver/🦀️.rs");

const RUN_SCHEMA: &str = include_str!("../../🔣️.json");

fn schema_table() -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(RUN_SCHEMA).expect("run schema parses")["x-semio-toolRun"].clone()
}

fn label_of(entry: &serde_json::Value) -> LocalizedLabel {
    LocalizedLabel::native(entry["en"].as_str().expect("en label"), entry["de"].as_str().expect("de label"))
}

/// 🧭️ Receives the largest actual full-orbit operation through the original cursor and Source.
#[semio_framework_async_macros::async_test]
async fn full_orbit_largest_original_wire_receives_with_monotone_body_progress() {
    use protocol::{OpBinary, OpBinaryReceiving, OpBinaryReceivingCursor};
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetirementDemand};
    let mut job = fresh_run(imported_document("synthetic-orbit").await);
    let mut mirror = run_to_end(&mut job, fixture_budget("synthetic-orbit"));
    assert!(mirror.completed && !mirror.faulted);
    let (tick, source) = mirror.largest_wire.take().expect("full orbit publishes an original operation");
    let source_address = source.as_ptr();
    let expected = RemodelingMutation::decode_op(&source).expect("independent operation decoder");
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(92), semio_framework_job::Generation(1), SOURCE_STOCK, never, u64::MAX, 1_000_000_000);
    caller.admit_return_table();
    let mut decoder = caller.admitted_decoder();
    let mut receiver: Option<<RemodelingMutation as OpBinaryReceiving>::Receiving> = None;
    let mut actual = None;
    let mut position = 0;
    let mut advances = 0usize;
    let mut attempts = 0usize;
    let limit = source.len().saturating_mul(512).saturating_add(100_000);
    while actual.is_none() {
        attempts += 1;
        assert_eq!(source.as_ptr(), source_address, "the original row remains the receiver source");
        assert!(attempts <= limit, "original operation stalled at byte {position} of {}", source.len());
        let mut performed = 0u128;
        caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| {
            let demand = match receiver.as_ref() {
                Some(cursor) if cursor.is_ready() => RetirementDemand { depth: 1, ..Default::default() },
                Some(cursor) => cursor.demands(&source, 4096)?,
                None => RetirementDemand { depth: 1, ..Default::default() },
            };
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(()); }
            let mut out = None;
            let mut turn = None;
            if !cx.with_native_receiving_work(&mut out, demand, |native, offered, maximum| {
                turn = Some(match receiver.as_mut() {
                    None => {
                        let admitted = RemodelingMutation::admit_receiving(&source, (0, source.len()), offered);
                        RetainedWorkOutcome { result: admitted.result.map(|value| match value { Some((cursor, progress)) => { receiver = Some(cursor); progress }, None => Default::default() }), work: admitted.work }
                    },
                    Some(cursor) if cursor.is_ready() => cursor.take_into(&mut actual, offered),
                    Some(cursor) if cursor.step_work_demand(&source, 4096)? <= maximum => {
                        let turn = cursor.step(&source, native, 4096, offered);
                        RetainedWorkOutcome { result: turn.result.map_err(|error| error.primary.or(error.quote_refusal).or(error.allocation_refusal).unwrap_or_else(|| ValueError::invariant("original operation receiving refused"))), work: turn.work }
                    },
                    Some(_) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                });
                Ok(())
            })? { return Ok(()); }
            out.take().expect("original native receiving outcome").into_result()?;
            let turn = turn.expect("original receiving callback ran");
            performed = turn.work;
            semio_framework_job::receive_original_receiving_work(cx, RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work })?;
            Ok(())
        }).expect("funded original cursor turn");
        if let Some((_, next, _)) = receiver.as_ref().and_then(|cursor| cursor.diagnostic_progress()) {
            assert!(next >= position, "original Body offset moved backwards");
            if next > position { assert!(performed > 0, "advancing input records Work"); advances += 1; position = next; }
        }
    }
    assert_eq!(actual.as_ref(), Some(&expected));
    assert!(position > 0 && advances > 1, "original Body must advance on multiple funded turns");
    eprintln!("full orbit largest original row tick={tick} bytes={} position={position} advancing_turns={advances} total_turns={attempts}", source.len());
    let mut receiver = receiver.expect("original receiver");
    for _ in 0..limit {
        if receiver.terminal_is_empty() { break; }
        caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| {
            let demand = receiver.close_demands(4096)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| receiver.close_step(effect))?;
            Ok(())
        })).expect("original cursor retirement");
    }
    assert!(receiver.terminal_is_empty(), "original cursor retired");
    let mut retired = semio_framework_value::retirement::controlled::ControlledRetirement::retain(actual.take().expect("received mutation"));
    for _ in 0..limit {
        if retired.terminal_is_empty() { break; }
        caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| {
            let demand = retired.next_demand(4096)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| retired.step(4096, effect))?;
            Ok(())
        })).expect("original mutation retirement");
    }
    assert!(retired.terminal_is_empty(), "received mutation retired");
    for _ in 0..limit {
        if decoder.terminal_is_empty() { break; }
        caller.bare_turn(grant, |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).expect("original decoder retirement");
    }
    assert!(decoder.terminal_is_empty(), "original decoder retired");
    caller.retire(grant);
}

#[test]
fn the_run_definition_matches_its_source_of_record_table() {
    let table = schema_table();
    let definition = reconstruction_run_definition();
    definition.validate().expect("the run definition is valid");
    assert_eq!(table["mutating"], definition.mutating);
    assert_eq!(table["rebase"], "revalidate");
    assert_eq!(definition.rebase, ToolRunRebasePolicy::Revalidate);
    assert_eq!(table["reconfigure"], "resume");
    assert_eq!(definition.reconfigure, ToolRunReconfigurePolicy::Resume);
    assert_eq!(table["trace"], "instance3d");
    assert_eq!(definition.trace, ToolRunTraceKind::Instance3d);
    assert_eq!(definition.unit, label_of(&table["unit"]));
    assert_eq!(table["runJob"], RECONSTRUCTION_RUN_JOB_KIND);
    assert_eq!(table["revalidateJob"], RECONSTRUCTION_REVALIDATE_JOB_KIND);
    assert_eq!(definition.revalidate_job.as_ref().map(JobKindId::as_str), Some(RECONSTRUCTION_REVALIDATE_JOB_KIND));
    assert_eq!(table["traceMeshLane"], serde_json::json!(RECONSTRUCTION_TRACE_MESH_LANE));
    let stages = table["stages"].as_array().expect("stages");
    assert_eq!(stages.len(), definition.stages.len());
    for (entry, stage) in stages.iter().zip(&definition.stages) {
        assert_eq!(entry["id"], stage.id.as_str());
        assert_eq!(label_of(entry), stage.label);
    }
    let counters = table["counters"].as_array().expect("counters");
    assert_eq!(counters.len(), definition.counters.len());
    for (entry, counter) in counters.iter().zip(&definition.counters) {
        assert_eq!(entry["id"], counter.id.as_str());
        assert_eq!(label_of(entry), counter.label);
    }
    let reasons = table["reasons"].as_array().expect("reasons");
    assert_eq!(reasons.len(), definition.reasons.len());
    for (entry, reason) in reasons.iter().zip(&definition.reasons) {
        assert_eq!(entry["code"], reason.code);
        assert_eq!(entry["id"], reason.id.as_str());
        assert_eq!(entry["verdict"], verdict_id(reason.verdict));
        assert_eq!(label_of(entry), reason.template);
        let placeholders = (0..4).filter(|index| entry["en"].as_str().unwrap().contains(&format!("{{{index}}}"))).count();
        assert_eq!(entry["args"].as_array().expect("args").len(), placeholders, "reason {} names every template argument", reason.id);
    }
    assert_eq!(table["checkpoint"]["bytes"], ReconstructionRunCheckpoint::BYTES);
}

/// ⚖️ LAW: a trace row has no arguments, and none of the reasons it may carry shows a placeholder or a bracket for it.
#[test]
fn every_traced_reason_reads_complete_without_arguments() {
    for reason in RECONSTRUCTION_TRACED_REASONS {
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let text = semio_framework_tool_run::tool_run_format(reason.template().resolve(semio_ui_locale::Terminology::Native, locale), |_| None);
            assert!(!text.is_empty() && !text.contains(['{', '}', '[', ']']), "{reason:?} {locale:?}: {text}");
        }
    }
}

#[test]
fn the_checkpoint_round_trips_its_little_endian_layout_and_refuses_other_lengths() {
    let mut inputs = RemodelingContentDigest::default();
    inputs.record(b"frames, params and calibration");
    let checkpoint = ReconstructionRunCheckpoint { base_revision: [3; 32], inputs, decisions: 0x0102_0304_0506_0708, provisional_ops: 0x0a0b_0c0d };
    let bytes = checkpoint.encode();
    assert_eq!(bytes.len(), 84);
    assert_eq!(&bytes[72..80], &0x0102_0304_0506_0708u64.to_le_bytes());
    assert_eq!(ReconstructionRunCheckpoint::decode(&bytes), Some(checkpoint));
    assert_eq!(ReconstructionRunCheckpoint::decode(&bytes[..83]), None);
}

/// 📣️ A finished run leaves its notice, and its cameras read back as a COLMAP model that sees the points.
#[semio_framework_async_macros::async_test]
async fn a_finished_run_is_announced_and_its_colmap_model_sees_the_sparse_points() {
    use semio_ui_locale::{AppLabels, Locale, Terminology};
    let document = imported_document("orbit-short").await;
    let mut job = fresh_run(document.clone());
    let mirror = run_to_end(&mut job, fixture_budget("orbit-short"));
    assert!(mirror.completed);
    let labels = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels::labels(Locale::En, Terminology::Native);
    let notice = announce_run_end(identity().id, ToolRunState::Complete, labels).expect("a notice");
    assert!(notice.starts_with("Reconstruction finished"), "{notice}");
    let mut scene = Arc::unwrap_or_clone(document);
    for op in &mirror.ops {
        scene = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, op).expect("run op applies");
    }
    let (cameras, images) = colmap_views(&scene, |position, rotation| (position, rotation)).expect("COLMAP model");
    let numbers = |line: &str| line.split_whitespace().filter_map(|word| word.parse::<f64>().ok()).collect::<Vec<_>>();
    let lenses: Vec<Vec<f64>> = cameras.lines().filter(|line| !line.starts_with('#')).map(numbers).collect();
    let views: Vec<Vec<f64>> = images.lines().filter(|line| !line.starts_with('#') && !line.is_empty()).map(|line| numbers(line.rsplit_once(' ').expect("name").0)).collect();
    let trajectory = scene.results.trajectory.as_ref().expect("trajectory");
    assert_eq!(views.len(), trajectory.poses.len());
    let points = scene.results.sparse.as_ref().expect("sparse").points.to_f32_vec_from(&scene.durable_artifacts);
    let mut inside = 0usize;
    for view in &views {
        let [_, w, x, y, z, tx, ty, tz, camera] = view[..] else { panic!("{view:?}") };
        let rows = [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)], [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)], [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)]];
        let [_, width, height, fx, fy, cx, cy] = lenses[camera as usize - 1][..7] else { panic!("{lenses:?}") };
        inside += points.chunks_exact(3).filter(|point| {
            let seen: [f64; 3] = std::array::from_fn(|row| (0..3).map(|axis| rows[row][axis] * f64::from(point[axis])).sum::<f64>() + [tx, ty, tz][row]);
            let (u, v) = (fx * seen[0] / seen[2] + cx, fy * seen[1] / seen[2] + cy);
            seen[2] > 0.0 && (0.0..width).contains(&u) && (0.0..height).contains(&v)
        }).count();
    }
    let share = inside as f64 / (views.len() * points.len() / 3) as f64;
    assert!(share > 0.6, "only {share} of the sparse points project into the cameras");
}

#[semio_framework_async_macros::async_test]
async fn a_single_photo_fails_with_a_reason_that_names_the_frame_count() {
    let mut document = Arc::unwrap_or_clone(imported_document("checker").await);
    document.streams[0].frames.truncate(1);
    let mut job = fresh_run(Arc::new(document));
    let mirror = run_to_end(&mut job, whole_turns());
    assert!(mirror.faulted);
    let (_, reason, args) = mirror.steps.last().expect("a last step");
    assert_eq!((*reason, args.as_slice()), (ReconstructionRunReason::TooFewFrames.code(), &[1u64][..]));
}

#[semio_framework_async_macros::async_test]
async fn the_run_matches_the_language_neutral_fixture() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let document = case["document"].as_str().expect("document");
        let mut job = fresh_run(imported_document(document).await);
        let mirror = run_to_end(&mut job, fixture_budget(document));
        assert_eq!(if mirror.completed { "complete" } else if mirror.faulted { "faulted" } else { "open" }, case["final"], "{document}: final outcome");
        let prefix: Vec<String> = mirror.verdicts.iter().map(|(_, verdict, reason)| format!("{}:{}", verdict_id(*verdict), reason_id(*reason))).collect();
        let expected_prefix: Vec<&str> = case["verdictPrefix"].as_array().expect("prefix").iter().map(|entry| entry.as_str().expect("verdict")).collect();
        assert_eq!(&prefix[..expected_prefix.len()], expected_prefix.as_slice(), "{document}: verdict prefix");
        let expected_verdicts = case["verdicts"].as_u64().expect("verdicts");
        if mirror.verdicts.len() as u64 != expected_verdicts {
            let reasons = |mirror: &Mirror| {
                let mut counts = std::collections::BTreeMap::new();
                for (_, _, reason) in &mirror.verdicts { *counts.entry(reason_id(*reason)).or_insert(0usize) += 1; }
                counts
            };
            let whole = run_to_end(&mut fresh_run(imported_document(document).await), whole_turns());
            let counters: Vec<_> = ReconstructionRunCounter::ALL.iter().map(|counter| (counter.id(), mirror.counter(*counter))).collect();
            eprintln!("{document}: one-unit reasons {:?}; whole-turn reasons {:?}; counters {:?}", reasons(&mirror), reasons(&whole), counters);
            assert_eq!(mirror.verdicts, whole.verdicts, "{document}: work slicing must preserve every traced decision");
        }
        assert_eq!(mirror.verdicts.len() as u64, expected_verdicts, "{document}: every evaluated element is traced once");
        for counter in ReconstructionRunCounter::ALL {
            assert_eq!(mirror.counter(counter), case["counters"][counter.id()].as_u64().expect("counter"), "{document}: counter {}", counter.id());
        }
        let stages: Vec<&str> = mirror.stages.iter().map(|stage| ReconstructionRunStage::ALL[usize::from(*stage)].id()).collect();
        let expected_stages: Vec<&str> = case["stagesVisited"].as_array().expect("stages").iter().map(|entry| entry.as_str().expect("stage")).collect();
        assert_eq!(stages, expected_stages, "{document}: stages visited");
        let appends = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::AppendContent(_))).count() as u64;
        let commits = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::CommitReconstruction(_))).count() as u64;
        let quality: Vec<_> = mirror.ops.iter().filter_map(|op| match op {
            RemodelingMutation::AppendContent(append) if append.mime.as_deref() == Some(INSPECTION_MIME) => Some(append),
            _ => None,
        }).collect();
        assert_eq!(quality.len() as u64, case["qualityAppendOps"].as_u64().expect("quality appends"), "{document}: quality append ops");
        assert_eq!(appends - quality.len() as u64, case["appendContentOps"].as_u64().expect("base appends"), "{document}: non-quality append ops");
        if let Some(first) = quality.first() {
            let mut chunks = 0u64;
            let mut bytes = Vec::new();
            for append in &quality {
                assert_eq!(append.content_id, first.content_id, "{document}: one quality content owner");
                assert_eq!(append.first, chunks, "{document}: contiguous quality leaves");
                assert!(!append.chunks.is_empty() && append.chunks.len() <= 16, "{document}: bounded quality operation");
                for leaf in &append.chunks {
                    assert!(!leaf.0.is_empty() && leaf.0.len() <= REMODELING_DURABLE_CHUNK_RAW_BYTES, "{document}: bounded quality leaf");
                    bytes.extend_from_slice(&leaf.0);
                }
                chunks += append.chunks.len() as u64;
            }
            let value: serde_json::Value = serde_json::from_slice(&bytes).expect("quality JSON");
            let points = case["counters"]["sparsePoints"].as_u64().expect("sparse count") as usize;
            assert_eq!(value["count"].as_u64(), Some(points as u64), "{document}: quality covers sparse cloud");
            let errors = base64_codec::base64_standard_decode(value["reprojectionErrorPx"].as_str().expect("errors")).expect("error bytes");
            let views = base64_codec::base64_standard_decode(value["viewCount"].as_str().expect("views")).expect("view bytes");
            assert_eq!((errors.len(), views.len()), (points * 4, points * 2));
            assert!(errors.chunks_exact(4).all(|row| { let value = f32::from_le_bytes(row.try_into().unwrap()); value.is_finite() && value >= 0.0 }));
            assert!(views.chunks_exact(2).all(|row| u16::from_le_bytes(row.try_into().unwrap()) > 0));
            let commit = mirror.ops.iter().find_map(|op| match op { RemodelingMutation::CommitReconstruction(commit) => Some(commit), _ => None }).expect("quality commit");
            assert!(commit.assets.iter().any(|asset| asset.id == POINT_QUALITY_ASSET_ID && asset.content_id.as_deref() == Some(first.content_id.as_str())), "{document}: committed quality owner");
        }
        assert_eq!(commits, case["commitReconstructionOps"].as_u64().expect("commits"), "{document}: commit ops");
        assert!(mirror.ops.iter().all(|op| matches!(op, RemodelingMutation::AppendContent(_) | RemodelingMutation::ReplaceSparse(_) | RemodelingMutation::ReplaceTrajectory(_) | RemodelingMutation::ReplaceDense(_) | RemodelingMutation::UpdatePlacement(_) | RemodelingMutation::CommitReconstruction(_))), "{document}: a run only appends content, shows its provisional view and dense cloud, stands the result upright and commits it");
        let upright = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::UpdatePlacement(_))).count();
        assert!(upright <= usize::from(commits == 1), "{document}: at most one placement, and only with a commit");
        assert!(commits == 0 || matches!(mirror.ops.last(), Some(RemodelingMutation::CommitReconstruction(_))), "{document}: the commit is the last provisional op");
        if let Some(RemodelingMutation::CommitReconstruction(commit)) = mirror.ops.last() {
            let expected = case["registeredFrameRatio"].as_f64().expect("registered frame ratio");
            let ratio = f64::from(commit.qc.as_ref().expect("published quality report").registered_frame_ratio);
            let counters = &case["counters"];
            let registered = counters["cameras"].as_f64().expect("registered cameras");
            let accepted = counters["framesAccepted"].as_f64().expect("accepted frames");
            assert_eq!(expected, registered / accepted, "{document}: fixture registration ratio");
            assert_eq!(ratio, expected, "{document}: published registration ratio");
        }
        let (kind, reason, args) = mirror.steps.last().expect("a last step");
        assert_eq!(step_kind_id(*kind), case["lastStep"]["kind"], "{document}: last step kind");
        assert_eq!(reason_id(*reason), case["lastStep"]["reason"], "{document}: last step reason");
        let mut expected_args = case["lastStep"]["args"].as_array().expect("last step args").clone();
        if !quality.is_empty() && *reason == ReconstructionRunReason::ResultReady.code() {
            expected_args[0] = serde_json::json!(expected_args[0].as_u64().expect("operation count") + quality.len() as u64);
        }
        assert_eq!(serde_json::json!(args), serde_json::Value::Array(expected_args), "{document}: last step args");
        for (_, (verdict, reason, _)) in &mirror.resident {
            assert_eq!(ReconstructionRunReason::from_code(*reason).map(ReconstructionRunReason::verdict), Some(*verdict), "{document}: every record carries its reason's declared verdict");
        }
        assert!(mirror.resident.values().filter(|(_, reason, _)| *reason == ReconstructionRunReason::PointsTriangulated.code() || *reason == ReconstructionRunReason::CameraRegistered.code()).all(|(_, _, subject)| matches!(subject, ToolRunTraceSubject::Instance3d { .. })), "{document}: cameras and points appear as instance3d records");
        let _ = job;
    }
}

/// 🧾️ Prints every fixture case's recorded quantities as JSON (`[fixture-actual] {...}`), for
/// re-recording `🧫️fixtures/🔣️.json` after an intended pipeline change. Run explicitly.
#[semio_framework_async_macros::async_test]
#[ignore = "prints the run fixture's actual values for re-recording, run explicitly"]
async fn prints_the_run_fixture_actuals() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let document = case["document"].as_str().expect("document");
        let mut job = fresh_run(imported_document(document).await);
        let mirror = run_to_end(&mut job, fixture_budget(document));
        let counters: serde_json::Map<String, serde_json::Value> = ReconstructionRunCounter::ALL.iter().map(|counter| (counter.id().to_string(), serde_json::json!(mirror.counter(*counter)))).collect();
        let stages: Vec<&str> = mirror.stages.iter().map(|stage| ReconstructionRunStage::ALL[usize::from(*stage)].id()).collect();
        let appends = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::AppendContent(_))).count();
        let commits = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::CommitReconstruction(_))).count();
        let (kind, reason, args) = mirror.steps.last().expect("a last step");
        println!(
            "[fixture-actual] {}",
            serde_json::json!({ "document": document, "final": if mirror.completed { "complete" } else if mirror.faulted { "faulted" } else { "open" }, "verdicts": mirror.verdicts.len(), "counters": counters, "stagesVisited": stages, "appendContentOps": appends, "commitReconstructionOps": commits, "lastStep": { "kind": step_kind_id(*kind), "reason": reason_id(*reason), "args": args } })
        );
        let _ = job;
    }
}

#[semio_framework_async_macros::async_test]
async fn a_single_unit_of_fuel_preserves_visible_evidence() {
    let law = &fixture()["fuel"];
    let mut job = fresh_run(imported_document(law["document"].as_str().expect("document")).await);
    let mirror = run_to_end(&mut job, budget(law["fuelPerStep"].as_u64().expect("fuel"), u64::MAX));
    assert_eq!(mirror.evidence_ticks, mirror.ticks, "every tick of a single-unit step shows at least one trace record, step or provisional op");
    let whole = run_to_end(&mut fresh_run(imported_document(law["document"].as_str().expect("document")).await), whole_turns());
    assert_eq!((mirror.completed, mirror.faulted), (whole.completed, whole.faulted), "slicing by fuel never changes how the run ends");
    assert_eq!(mirror.verdicts, whole.verdicts, "slicing by fuel never changes the decisions");
    assert_eq!(mirror.ops, whole.ops, "slicing by fuel never changes the provisional result");
}

#[semio_framework_async_macros::async_test]
async fn a_resumed_run_replays_silently_to_its_checkpoint_and_ends_with_the_same_result() {
    let law = &fixture()["resume"];
    let document = imported_document(law["document"].as_str().expect("document")).await;
    let whole = run_to_end(&mut fresh_run(Arc::clone(&document)), whole_turns());
    let wanted = law["checkpointIndex"].as_u64().expect("checkpoint index") as usize;
    let mut first = fresh_run(Arc::clone(&document));
    let mut mirror = Mirror::default();
    let mut sequence = RunDriver::new(never);
    let checkpoint = loop {
        match turn(&mut first, whole_turns(), &mut sequence) {
            Turn::Tick(tick) => mirror.fold(tick),
            Turn::Checkpoint(bytes) => {
                mirror.checkpoints.push(bytes.clone());
                if mirror.checkpoints.len() > wanted {
                    break bytes;
                }
            }
            Turn::Complete | Turn::Fault | Turn::Cancelled => panic!("the run settled before checkpoint {wanted}"),
            Turn::Yield => {}
        }
    };
    sequence.close_job(&mut first);
    drop(sequence);
    let mut sequence = RunDriver::new(never);
    let decoded = ReconstructionRunCheckpoint::decode(&checkpoint).expect("checkpoint decodes");
    assert!(decoded.decisions > 0);
    let steps_before = mirror.steps.len();
    let mut resumed = ReconstructionRunJob::new(identity(), Arc::clone(&document), Some(&checkpoint), mirror.ops.len() as u32);
    loop {
        match turn(&mut resumed, whole_turns(), &mut sequence) {
            Turn::Tick(tick) => mirror.fold(tick),
            Turn::Checkpoint(_) | Turn::Yield => {}
            Turn::Complete => break,
            Turn::Fault | Turn::Cancelled => panic!("the resumed run faulted or was cancelled"),
        }
    }
    sequence.close_job(&mut resumed);
    assert_eq!(reason_id(mirror.steps[steps_before].1), law["firstResumedStep"], "the resumed job emits nothing before it is live again");
    assert_eq!(mirror.ops, whole.ops, "the resumed run publishes exactly the uninterrupted provisional result");
    assert_eq!(mirror.resident.keys().collect::<Vec<_>>(), whole.resident.keys().collect::<Vec<_>>(), "the resumed trace holds exactly the uninterrupted records");
    for counter in ReconstructionRunCounter::ALL {
        assert_eq!(mirror.counter(counter), whole.counter(counter), "counter {}", counter.id());
    }
}

#[semio_framework_async_macros::async_test]
async fn the_revalidate_job_keeps_the_result_on_an_unchanged_head_and_withdraws_it_when_inputs_changed() {
    let law = &fixture()["revalidation"];
    let document = imported_document(law["document"].as_str().expect("revalidation example")).await;
    let mut run = fresh_run(Arc::clone(&document));
    let whole = run_to_end(&mut run, whole_turns());
    let checkpoint = whole.checkpoints.last().expect("a final checkpoint").clone();
    let provisional = whole.ops.len() as u32;
    let mut unrelated = (*document).clone();
    unrelated.id.push_str("-renamed");
    let added_gcp = Arc::new(semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&document, &create_gcp(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::GroundControlPoint { id: "gcp-1".into(), name: "Corner".into(), world_position: [0.0, 0.0, 0.0], observations: Vec::new() })).expect("gcp applies"));
    let changed = Arc::new(semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&document, &semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_ingest_params::update_ingest_params(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::IngestParams { frame_sample_stride: 2, ..document.params.ingest.clone() })).expect("params apply"));
    for (edit, head) in [("documentIdentity", Arc::new(unrelated)), ("groundControlPresence", added_gcp), ("ingestStride", changed)] {
        let withdrawn = law["withdrawn"][edit].as_bool().expect("revalidation verdict");
        let mut job = ReconstructionRevalidateJob::new(identity(), head, Some(&checkpoint), provisional);
        let mut sequence = RunDriver::new(never);
        let Turn::Tick(tick) = turn(&mut job, whole_turns(), &mut sequence) else { panic!("revalidation reports one tick") };
        assert_eq!(tick.retract_to, withdrawn.then_some(0), "withdrawn = {withdrawn}");
        assert_eq!(tick.steps.iter().any(|step| step.reason == ReconstructionRunReason::InputsChanged.code() && step.kind == ToolRunStepKind::Danger), withdrawn);
        assert!(matches!(turn(&mut job, whole_turns(), &mut sequence), Turn::Complete));
        sequence.close_job(&mut job);
    }
}

/// 🌫️ The Model window fills during the dense stage, and everything it shows last lies where the published result lies.
#[semio_framework_async_macros::async_test]
async fn the_preview_fills_with_dense_points_in_the_frame_of_the_result() {
    let document = imported_document("orbit-short").await;
    let mirror = run_to_end(&mut fresh_run(Arc::clone(&document)), whole_turns());
    let mut current = (*document).clone();
    for op in &mirror.ops {
        current = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&current, op).expect("provisional op applies");
    }
    let triples = |values: Vec<f32>| values.chunks_exact(3).map(|point| [point[0], point[1], point[2]]).collect::<Vec<_>>();
    let near = |point: &[f32; 3], cloud: &[[f32; 3]], tolerance: f32| cloud.iter().any(|other| (0..3).map(|axis| (point[axis] - other[axis]).powi(2)).sum::<f32>() <= tolerance * tolerance);
    let shown: Vec<Vec<[f32; 3]>> = mirror.ops.iter().filter_map(|op| match op { RemodelingMutation::ReplaceDense(dense) => dense.dense.as_ref().map(|cloud| triples(cloud.positions.to_f32_vec())).filter(|points| !points.is_empty()), _ => None }).collect();
    assert!(shown.len() >= 2 && shown.windows(2).all(|pair| pair[1].len() >= pair[0].len()), "the dense preview grows: {:?}", shown.iter().map(Vec::len).collect::<Vec<_>>());
    let last = shown.last().expect("a dense preview");
    assert!(!last.is_empty() && last.len() <= 8_192);
    let dense = triples(current.results.dense.as_ref().expect("dense cloud").positions.to_f32_vec_from(&current.durable_artifacts));
    let close = last.iter().step_by(last.len().div_ceil(200).max(1)).filter(|point| near(point, &dense, 0.1)).count();
    assert!(close * 10 >= last.len().min(200) * 7, "{close} preview points lie on the published cloud");
    assert_eq!(mirror.counter(ReconstructionRunCounter::DensePoints), dense.len() as u64);
    let sparse = triples(current.results.sparse.as_ref().expect("sparse cloud").points.to_f32_vec_from(&current.durable_artifacts));
    let preview = mirror.ops.iter().rev().find_map(|op| match op { RemodelingMutation::ReplaceSparse(sparse) => sparse.sparse.as_ref().map(|cloud| triples(cloud.points.to_f32_vec())).filter(|points| !points.is_empty()), _ => None }).expect("a sparse preview");
    assert!(preview.len() == sparse.len() && preview.iter().all(|point| near(point, &sparse, 1e-4)), "the sparse preview is the published sparse cloud: {} of {}", preview.len(), sparse.len());
    let published = &current.results.trajectory.as_ref().expect("trajectory").poses;
    assert!(!published.is_empty());
    assert!(published.iter().all(|pose| document.reconstructed_capture(pose).is_some()),
        "each final camera retains its exact original frame");
    let paths: Vec<_> = mirror.ops.iter().filter_map(|op| match op {
        RemodelingMutation::ReplaceTrajectory(path) => path.trajectory.as_ref(),
        _ => None,
    }).collect();
    for pose in paths.iter().flat_map(|path| &path.poses) {
        assert!(document.reconstructed_capture(pose).is_some(),
            "a live camera preview retains its exact original frame");
    }
    let path = paths.last().expect("a path preview");
    assert!(!path.poses.is_empty());
    assert!(path.poses.iter().all(|pose| published.iter().any(|other|
        other.camera_id == pose.camera_id && other.capture == pose.capture
            && (0..3).all(|axis| (other.translation[axis] - pose.translation[axis]).abs() < 1e-4)
    )), "the previewed cameras are the published ones");
}

#[semio_framework_async_macros::async_test]
async fn the_provisional_result_applies_onto_its_base_and_its_inverse_restores_the_base() {
    let document = imported_document("orbit-short").await;
    let mirror = run_to_end(&mut fresh_run(Arc::clone(&document)), whole_turns());
    let mut inverses = Vec::new();
    let mut current = (*document).clone();
    for op in &mirror.ops {
        let outcome = <RemodelingMutation as protocol::ColdMutation<RemodelingSnapshot>>::diff(op, &current);
        assert!(outcome.messages().iter().all(|message| message.level != semio_framework_diagnostic::Severity::Error), "every provisional op applies onto the overlay it was planned against: {:?}", outcome.messages());
        inverses.push(semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::inverse_remodeling_mutation(&current, op).expect("valid retained mutation inverse fixture"));
        current = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&current, op).expect("provisional op applies");
    }
    assert!(mirror.ops.iter().any(|op| matches!(op, RemodelingMutation::ReplaceSparse(_))) && mirror.ops.iter().any(|op| matches!(op, RemodelingMutation::ReplaceTrajectory(_))), "the run publishes its sparse cloud and camera path before the result");
    assert_ne!(current.results.mesh.source, MeshSource::Placeholder, "the committed result replaces the placeholder mesh");
    assert_ne!(current.placement, Default::default(), "a finished run stands its result upright");
    assert!(current.results.trajectory.as_ref().expect("trajectory").poses.iter().all(|pose| current.placement.world(pose.translation.map(f64::from))[2] > 0.0), "every camera of the orbit is above the ground, z = 0");
    let cloud = current.results.sparse.as_ref().expect("sparse cloud");
    let colours = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::sparse_cloud_colours(&current).expect("a colour per sparse point");
    assert_eq!(colours.len(), cloud.points.to_f32_vec_from(&current.durable_artifacts).len());
    assert!(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh(&current.durable_artifacts, &current.results.mesh.mesh).is_some(), "the committed mesh handle resolves from the appended content");
    for steps in inverses.into_iter().rev() {
        for step in steps {
            current = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&current, &step).expect("inverse step applies");
        }
    }
    assert_eq!(current, *document, "undoing the run's single edit restores its base byte for byte");
}

#[semio_framework_async_macros::async_test]
async fn an_enabled_motion_stage_adds_only_its_tracks_and_paths_to_the_same_reconstruction() {
    let law = &fixture()["motion"];
    let document = imported_document(law["document"].as_str().expect("motion example")).await;
    let params = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MotionParams { enabled: true, ..document.params.motion.clone() };
    let enabled = Arc::new(semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&document, &semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_motion_params::update_motion_params(params.clone())).expect("params apply"));
    let without = run_to_end(&mut fresh_run(Arc::clone(&document)), budget(64, u64::MAX));
    let with = run_to_end(&mut fresh_run(Arc::clone(&enabled)), budget(64, u64::MAX));
    assert!(with.completed);
    let (last, rest) = with.ops.split_last().expect("provisional ops");
    let paths = |op: &&RemodelingMutation| matches!(op, RemodelingMutation::AppendContent(append) if append.mime.as_deref() == Some(semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::MOTION_PATHS_MIME));
    assert!(rest.iter().any(|op| paths(&op)) && !without.ops.iter().any(|op| paths(&op)), "a moving run publishes the paths of its tracks");
    let mut bound = 0;
    let others: Vec<RemodelingMutation> = rest.iter().filter(|op| !paths(op)).cloned().map(|mut op| {
        if let RemodelingMutation::CommitReconstruction(commit) = &mut op {
            let before = commit.assets.len();
            commit.assets.retain(|asset| asset.id != semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::MOTION_PATHS_ASSET_ID);
            bound += before - commit.assets.len();
        }
        op
    }).collect();
    assert_eq!(bound, 1, "the finalizing operation binds the paths once");
    for (index, (moving, still)) in others.iter().zip(&without.ops).enumerate() {
        assert!(moving == still, "beside its tracks and their paths the motion stage changes nothing the run publishes, but operation {index} is {:.600} with motion and {:.600} without", format!("{moving:?}"), format!("{still:?}"));
    }
    assert_eq!(others.len(), without.ops.len(), "beside its tracks and their paths the motion stage publishes no further operation");
    assert!(matches!(last, RemodelingMutation::ReplaceTracks(replace) if !replace.tracks.is_empty() && replace.tracks.len() <= params.max_tracks as usize && replace.tracks.iter().all(|track| track.length >= params.min_track_length_frames)), "{last:?}");
    let reported = |mirror: &Mirror, reason: ReconstructionRunReason| mirror.steps.iter().filter(|(_, code, _)| *code == reason.code()).count() as u64;
    assert_eq!(reported(&with, ReconstructionRunReason::MotionFrameTracked), with.counter(ReconstructionRunCounter::FramesAccepted), "every frame reports its tracked points");
    assert_eq!(reported(&with, ReconstructionRunReason::MotionTracksClassified), 1);
    assert_eq!(reported(&without, ReconstructionRunReason::MotionFrameTracked), 0);
    assert!(with.stages.contains(&ReconstructionRunStage::Motion.index()) && !without.stages.contains(&ReconstructionRunStage::Motion.index()));
}

/// 🟥️ Side of the textured square composited into the orbit frames, in frame pixels.
const PATCH_SIDE: u32 = 40;

/// 📍️ Where the composited square's top-left corner is in frame `index` of a `width` by `height` frame.
fn patch_origin(index: u32, width: u32, height: u32) -> [u32; 2] {
    [width / 8 + index * (width / 64), height / 8 + index * (height / 96)]
}

/// 🎞️ `orbit-short` with motion tracking on and a square of blocky noise that crosses the frames on its own.
async fn moving_patch_document() -> Arc<RemodelingSnapshot> {
    use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation;
    let mut scene = <RemodelingSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::PRIMARY_TEXT).expect("synthetic-orbit document parses");
    for stream in &mut scene.streams {
        stream.frames.truncate(ORBIT_SHORT_FRAMES);
    }
    let motion = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MotionParams { enabled: true, max_tracks: 256, track_window_px: 15, min_track_quality: 0.05, min_track_length_frames: 5 };
    scene.params.motion = motion;
    for (index, (asset_id, bytes)) in frames().take(ORBIT_SHORT_FRAMES).enumerate() {
        let mut image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image(FRAME_MIME, bytes).expect("frame decodes");
        let [left, top] = patch_origin(index as u32, image.width, image.height);
        for y in 0..PATCH_SIDE {
            for x in 0..PATCH_SIDE {
                let shade = if (((x / 5) * 37 + (y / 5) * 91 + (x / 5) * (y / 5) * 13) % 7) < 3 { 255 } else { 0 };
                let at = (((top + y) * image.width + left + x) * 4) as usize;
                image.data[at..at + 4].copy_from_slice(&[shade, shade, shade, 255]);
            }
        }
        let png = semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::encode_png(&image).expect("frame encodes");
        let asset = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset { mime: FRAME_MIME.into(), data: base64_codec::base64_standard_encode(&png), width: image.width, height: image.height };
        scene = apply_remodeling_mutation(&scene, &create_asset((*asset_id).into(), asset)).expect("patched frame applies");
    }
    Arc::new(scene)
}

#[semio_framework_async_macros::async_test]
async fn the_tracks_of_a_moving_object_are_in_the_finalized_document_and_follow_its_path() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::motion_paths;
    let document = moving_patch_document().await;
    let mirror = run_to_end(&mut fresh_run(Arc::clone(&document)), whole_turns());
    assert!(mirror.completed, "the run completes");
    let mut finalized = (*document).clone();
    for op in &mirror.ops {
        finalized = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&finalized, op).expect("provisional op applies");
    }
    assert!(finalized.results.tracks.iter().any(|track| track.class == TrackClass::Moving), "{:?}", finalized.results.tracks);
    let paths = motion_paths(&finalized);
    let (width, height) = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset_dimensions(&finalized, &finalized.streams[0].frames[0].asset_id).expect("frame size");
    let follows_the_patch = |path: &&semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::MotionPath| {
        let offsets: Vec<[f64; 2]> = path.samples.iter().map(|sample| {
            let pixel = path.scaled(sample, width, height);
            let origin = patch_origin(sample.frame_index, width, height);
            [pixel[0] - f64::from(origin[0]), pixel[1] - f64::from(origin[1])]
        }).collect();
        let first = offsets[0];
        let side = f64::from(PATCH_SIDE);
        (-2.0..side + 2.0).contains(&first[0]) && (-2.0..side + 2.0).contains(&first[1]) && offsets.iter().all(|offset| (offset[0] - first[0]).hypot(offset[1] - first[1]) < 1.5)
    };
    let followers = paths.iter().filter(follows_the_patch).count();
    assert!(followers >= 1, "no moving track follows the patch: {paths:?}");
}

/// 🔭️ A run that starts from an unlocked focal length that is right or 20 % too long states in the document what it
/// measured, with its uncertainty, within 2.5 % of the true focal length. The two starts do not end at the same value:
/// which matches survive registration depends on the focal length the run starts from.
#[semio_framework_async_macros::async_test]
async fn the_lens_a_run_measured_is_in_the_finalized_document() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::lens_estimates;
    let imported = imported_document("synthetic-orbit").await;
    let truth = imported.calibration.cameras[0].fx;
    let measured = [1.0, 1.2].map(|start| {
        let mut document = (*imported).clone();
        for camera in &mut document.calibration.cameras {
            (camera.fx, camera.fy, camera.distortion, camera.locked) = (truth * start, truth * start, [0.0; 5], false);
        }
        let document = Arc::new(document);
        let mirror = run_to_end(&mut fresh_run(Arc::clone(&document)), whole_turns());
        assert!(mirror.completed, "the run completes");
        let mut finalized = (*document).clone();
        for op in &mirror.ops {
            finalized = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&finalized, op).expect("provisional op applies");
        }
        let lenses = lens_estimates(&finalized);
        let [lens] = lenses.as_slice() else { panic!("one lens, got {lenses:?}") };
        println!("measured focal {:.2} ± {:.2} of {truth} from start {start}, radial {:?}, rms {:.3}, {} cameras", lens.focal[0], lens.focal_sigma, lens.radial, lens.rms_px, lens.cameras);
        assert!(lens.focal_sigma > 0.0 && lens.focal_sigma < 0.02 * truth && lens.cameras >= 20, "{lens:?}");
        lens.focal[0]
    });
    assert!(measured.iter().all(|focal| (focal - truth).abs() <= 0.025 * truth), "{measured:?} of {truth}");
}

#[semio_framework_async_macros::async_test]
async fn a_fixed_centre_dropped_by_sampling_refuses_the_run() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraPose, FramePrior};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📍️frame-priors.json")).unwrap();
    let row = &fixture["dropped"];
    let mut scene = Arc::unwrap_or_clone(imported_document("checker").await);
    scene.params.ingest.frame_sample_stride = row["stride"].as_u64().unwrap() as u32;
    scene.params.ingest.min_sharpness = 0.0;
    scene.frame_priors.push(FramePrior { asset_id: row["asset"].as_str().unwrap().into(), pose: Some(CameraPose { position: [1.0,2.0,3.0], position_fixed: true, ..Default::default() }), ..Default::default() });
    let mut job = fresh_run(Arc::new(scene));
    let mirror = run_to_end(&mut job, whole_turns());
    assert!(mirror.faulted);
    let (_, reason, _) = mirror.steps.last().unwrap();
    assert_eq!(ReconstructionRunReason::from_code(*reason).unwrap().id(), row["reason"].as_str().unwrap());
}

/// 🖨️ Prints every fixture case of `🧫️fixtures/🔣️.json` as the current engine produces it, to
/// re-record the language-neutral fixture after an engine change. Run the ignored case in the
/// `reconstruction` integration target with output capture disabled.
#[semio_framework_async_macros::async_test]
#[ignore = "re-records the run fixture cases; run explicitly"]
async fn print_run_fixture_cases() {
    for document in ["synthetic-orbit", "checker", "orbit-short"] {
        let mut job = fresh_run(imported_document(document).await);
        let mirror = run_to_end(&mut job, fixture_budget(document));
        let prefix: Vec<String> = mirror.verdicts.iter().take(24).map(|(_, verdict, reason)| format!("{}:{}", verdict_id(*verdict), reason_id(*reason))).collect();
        let counters: serde_json::Map<String, serde_json::Value> = ReconstructionRunCounter::ALL.iter().map(|counter| (counter.id().to_string(), serde_json::json!(mirror.counter(*counter)))).collect();
        let stages: Vec<&str> = mirror.stages.iter().map(|stage| ReconstructionRunStage::ALL[usize::from(*stage)].id()).collect();
        let appends = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::AppendContent(_))).count();
        let commits = mirror.ops.iter().filter(|op| matches!(op, RemodelingMutation::CommitReconstruction(_))).count();
        let (kind, reason, args) = mirror.steps.last().expect("a last step");
        let case = serde_json::json!({
            "document": document,
            "final": if mirror.completed { "complete" } else if mirror.faulted { "faulted" } else { "open" },
            "verdictPrefix": prefix,
            "verdicts": mirror.verdicts.len(),
            "counters": counters,
            "stagesVisited": stages,
            "appendContentOps": appends,
            "commitReconstructionOps": commits,
            "lastStep": { "kind": step_kind_id(*kind), "reason": reason_id(*reason), "args": args },
            "checkpoints": mirror.checkpoints.len(),
        });
        eprintln!("[FIXTURE] {}", serde_json::to_string_pretty(&case).expect("case json"));
    }
}

/// 🧹️ Closes a run as soon as it shows each stage, and once more after it ended.
#[semio_framework_async_macros::async_test]
async fn a_run_closes_after_every_stage_and_after_completion() {
    let document = imported_document("checker").await;
    for boundary in (0..=ReconstructionRunStage::Products.index()).map(Some).chain([None]) {
        let mut job = fresh_run(Arc::clone(&document));
        let mut driver = RunDriver::new(never);
        let mut mirror = Mirror::default();
        loop {
            match turn(&mut job, whole_turns(), &mut driver) {
                Turn::Tick(tick) => {
                    mirror.fold(tick);
                    if boundary.is_some_and(|stage| mirror.stages.last().is_some_and(|seen| *seen >= stage)) { break; }
                }
                Turn::Complete | Turn::Fault => break,
                Turn::Checkpoint(_) | Turn::Yield => {}
                Turn::Cancelled => panic!("the run was cancelled by nobody"),
            }
        }
        println!("[close] boundary {boundary:?}");
        driver.close_job(&mut job);
    }
}

static CANCEL_DURING_TURN: std::sync::Mutex<Option<semio_framework_job::CancelToken>> = std::sync::Mutex::new(None);
static CLOCK_READS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn cancelling_clock() -> Option<u64> {
    if let Some(token) = CANCEL_DURING_TURN.lock().expect("token slot").as_ref() {
        if CLOCK_READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 2 {
            token.cancel_now();
        }
    }
    Some(0)
}

#[semio_framework_async_macros::async_test]
async fn a_cancel_that_arrives_during_a_turn_stops_that_turn() {
    let mut job = fresh_run(imported_document("checker").await);
    let mut driver = RunDriver::new(cancelling_clock);
    *CANCEL_DURING_TURN.lock().expect("token slot") = Some(driver.caller.as_ref().expect("original caller").cancel().clone());
    let turn = try_turn(&mut job, whole_turns(), &mut driver).expect("the turn has an outcome");
    assert!(CLOCK_READS.load(std::sync::atomic::Ordering::SeqCst) > 2, "the cancel arrived during the turn");
    assert!(matches!(turn, Turn::Cancelled), "the turn ran on after its cancel");
    CANCEL_DURING_TURN.lock().expect("token slot").take();
    driver.close_job(&mut job);
}

#[semio_framework_async_macros::async_test]
async fn cancellation_after_a_quality_append_stops_before_commit_and_retires_the_run() {
    let mut job = fresh_run(imported_document("orbit-short").await);
    let mut driver = RunDriver::new(never);
    let mut mirror = Mirror::default();
    let mut published = false;
    for _ in 0..10_000_000 {
        match step_once(&mut job, whole_turns(), &mut driver) {
            Some(Turn::Tick(tick)) => {
                mirror.fold(tick);
                published = mirror.ops.iter().any(|op| matches!(op, RemodelingMutation::AppendContent(append) if append.mime.as_deref() == Some(INSPECTION_MIME)));
                if published { break; }
            }
            Some(Turn::Complete | Turn::Fault | Turn::Cancelled) => panic!("run settled before quality publication"),
            _ => {}
        }
    }
    assert!(published, "the short orbit emitted a quality append");
    assert!(!mirror.ops.iter().any(|op| matches!(op, RemodelingMutation::CommitReconstruction(_))));
    driver.caller.as_ref().expect("original caller").cancel().cancel_now();
    let mut cancelled = false;
    for _ in 0..8 {
        match step_once(&mut job, budget(1, u64::MAX), &mut driver) {
            Some(Turn::Cancelled) => { cancelled = true; break; }
            Some(Turn::Tick(_)) => panic!("cancelled run published another operation"),
            Some(Turn::Complete | Turn::Fault) => panic!("cancelled run settled differently"),
            _ => {}
        }
    }
    assert!(cancelled, "the original caller receives cancellation");
    driver.close_job(&mut job);
    assert!(job.terminal_is_empty());
}

/// ⏰️ A host clock that moves on with every reading, so that steps reach the panel without waiting for a preview.
fn ticking() -> Option<u64> {
    thread_local!(static NOW: std::cell::Cell<u64> = const { std::cell::Cell::new(0) });
    Some(NOW.with(|now| now.replace(now.get() + 1_000_000)))
}

#[semio_framework_async_macros::async_test]
async fn bundle_adjustment_reports_iteration_and_error_and_cancels_within_bounded_turns() {
    let mut job = fresh_run(imported_document("synthetic-orbit").await);
    let mut driver = RunDriver::new(ticking);
    let mut mirror = Mirror::default();
    let reports = |mirror: &Mirror| mirror.steps.iter().filter(|(_, reason, _)| *reason == ReconstructionRunReason::BundleIteration.code()).count();
    for _ in 0..1_000_000 {
        if reports(&mirror) >= 2 {
            break;
        }
        if let Some(Turn::Tick(tick)) = try_turn(&mut job, whole_turns(), &mut driver) {
            mirror.fold(tick);
        }
    }
    assert!(reports(&mirror) >= 2, "the run panel receives bundle iterations");
    let progress = mirror.last.as_ref().expect("progress");
    assert_eq!(progress.stage, ReconstructionRunStage::Bundle.index());
    assert!(progress.total.is_some_and(|total| progress.completed > 0 && progress.completed < total), "bundle progress {}/{:?}", progress.completed, progress.total);
    driver.caller.as_ref().expect("original caller").cancel().cancel_now();
    let cancelled = (0..8).any(|_| matches!(step_once(&mut job, budget(8, u64::MAX), &mut driver), Some(Turn::Cancelled)));
    assert!(cancelled, "the adjustment stops within a few turns of the cancel");
    driver.close_job(&mut job);
    assert!(job.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn duplicate_frame_indices_fail_before_reconstruction_ingests_any_photo() {
    let mut scene = Arc::unwrap_or_clone(imported_document("checker").await);
    let stream = &mut scene.streams[0];
    let repeated = stream.frames[0].index;
    stream.frames.last_mut().expect("last fixture photo").index = repeated;
    let run = run_to_end(&mut fresh_run(Arc::new(scene)), whole_turns());
    assert!(run.faulted);
    assert_eq!(run.counter(ReconstructionRunCounter::FramesAccepted), 0);
    assert!(run.ops.is_empty());
    assert_eq!(run.steps.last().map(|(_, code, _)| *code), Some(ReconstructionRunReason::DuplicateFrameIndices.code()));
}

/// 🖼️ Four identical flat photos of the largest still the importers keep.
fn largest_still_document() -> Arc<RemodelingSnapshot> {
    use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation;
    let (width, height) = (3_200u32, 2_400u32);
    assert_eq!(u64::from(width) * u64::from(height), semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::MAX_STILL_PIXELS);
    let image = semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::ImageRgba8 { width, height, data: vec![128; width as usize * height as usize * 4] };
    let png = semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::encode_png(&image).expect("photo encodes");
    let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    scene = apply_remodeling_mutation(&scene, &semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_ingest_params::update_ingest_params(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::IngestParams { frame_sample_stride: 1, downscale_long_edge_px: 0, ..scene.params.ingest.clone() })).expect("photos keep their size");
    for index in 0..4u32 {
        let asset_id = format!("large-frame-{index}");
        let frame = FrameRef { index, timestamp_ms: f64::from(index) * 500.0, asset_id: asset_id.clone() };
        let stream = if index == 0 {
            semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_stream::create_stream(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream { id: "large".into(), name: "large".into(), kind: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 2.0, frames: vec![frame], source: None })
        } else {
            add_stream_frame("large".into(), frame, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind::ImageSequence)
        };
        for mutation in [create_asset(asset_id, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(&png), width, height }), stream] {
            scene = apply_remodeling_mutation(&scene, &mutation).expect("photo import applies");
        }
    }
    Arc::new(scene)
}

#[semio_framework_async_macros::async_test]
async fn a_run_holding_the_largest_photos_is_cancelled_and_closed() {
    let mut job = fresh_run(largest_still_document());
    let mut driver = RunDriver::new(never);
    let examined = |job: &ReconstructionRunJob| {
        let counters = job.counters();
        counters[ReconstructionRunCounter::FramesAccepted.index() as usize]
            + counters[ReconstructionRunCounter::FramesRejected.index() as usize]
    };
    for _ in 0..1_000_000 {
        if examined(&job) >= 2 {
            break;
        }
        let _ = step_once(&mut job, budget(64, u64::MAX), &mut driver);
    }
    assert!(examined(&job) >= 2, "the run examined at least two maximum-sized photos");
    for _ in 0..64 {
        let _ = step_once(&mut job, budget(1, u64::MAX), &mut driver);
    }
    driver.caller.as_ref().expect("original caller").cancel().cancel_now();
    let cancelled = (0..8).any(|_| matches!(step_once(&mut job, budget(1, u64::MAX), &mut driver), Some(Turn::Cancelled)));
    assert!(cancelled, "the run stops within a few turns of the cancel");
    driver.close_job(&mut job);
}
