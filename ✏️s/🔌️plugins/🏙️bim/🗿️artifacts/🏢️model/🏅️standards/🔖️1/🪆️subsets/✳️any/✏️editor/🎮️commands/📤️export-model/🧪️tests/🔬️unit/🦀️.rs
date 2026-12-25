use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::io::export::gltf;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::Note;
use semio_s_artifact_bim_model_svg::standards::v1::subsets::any::io::export::svg;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::kernel::MEDIA_EXPORT_BASE64_ENCODING;
use semio_plugin::Effect;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_bim::editor::bim::{BimCommand, BimModelApp};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::StagedExport;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Analysis;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
#[allow(unused_imports)]
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, EditorApp, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
#[allow(unused_imports)]
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::{notice_of, report, ExportJob, Output, Advance, stem, encode, FORMATS, handle, ExportModel};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{ctx, demo, empty_instance, run};
use semio_framework::RetainedCloneGrant;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use protocol::Inference;

const CLOSE_STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 20,
    maximum_copy_bytes: 1 << 26,
    maximum_capacity_bytes: 1 << 26,
    maximum_release_bytes: 1 << 26,
    maximum_depth: 128,
};
const CLOSE_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_copy_bytes: 1 << 16, ..CLOSE_STOCK };

fn close_projection(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..(1 << 18) {
        if owner.close_terminal_is_empty().expect("inference state") {
            return;
        }
        caller.retirement_turn(CLOSE_GRANT, |cx| Ok(owner.close_inference_step(cx, CLOSE_GRANT)))
            .expect("funded inference retirement").expect("the projection closes");
    }
    panic!("the inference owner did not retire, next demand {:?}", owner.inference_retirement_demands(CLOSE_GRANT.maximum_copy_bytes));
}

fn finished(job: &mut ExportJob, snapshot: &ModelSnapshot) -> (Output, Vec<&'static str>) {
    let mut stages = Vec::new();
    for _ in 0..10_000 {
        match job.advance_cold(snapshot, 3).expect("a step") {
            Advance::Progress(stage) => stages.push(stage),
            Advance::Done(output) => return (output, stages),
        }
    }
    panic!("the job never finished");
}

fn fresh(snapshot: &ModelSnapshot) -> ModelInference {
    ModelInference::infer(snapshot).expect("infers")
}

#[semio_framework_async_macros::async_test]
async fn the_mounted_work_cancels_and_retires_between_ifc_families() {
    use semio_framework_job::RevisionId;
    use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
    use semio_plugin::{AppOperationContext, AppRenderOperationContext, ChildContentView, HistoryView, MountedOwnerPolicyV1};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::ModelExportWork;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_view_inference;

    let snapshot = demo();
    let owner = empty_instance();
    let history = HistoryView::empty();
    let grant = RetainedCloneGrant {
        maximum_items: 1 << 16,
        maximum_copy_bytes: 1 << 24,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 24,
        maximum_depth: 128,
    };
    let operation = AppOperationContext {
        app_instance_id: 1,
        parent_document_id: "bim-model".into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [7; 32],
        retained: grant,
        authoring_seed: String::new(),
    };
    let render = AppRenderOperationContext {
        app_instance_id: operation.app_instance_id,
        base_revision: RevisionId(1),
        canonical_base_revision: operation.canonical_base_revision,
        generation: Generation(operation.generation),
        mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
    };
    let doc = ArtifactView::with_render_context(&snapshot, &history, ChildContentView::EMPTY, render, "bim-test", None).await
        .with_committed_render_snapshot(true);
    with_view_inference(Some(&owner), &doc, |_| ());

    let command = BimCommand::ExportModel(ExportModel { format: "ifc4".into(), locale: None, pressed: None });
    let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
        command: &command,
        snapshot: &snapshot,
        snapshot_owner: None,
        snapshot_read: ArtifactCommandSnapshotRead { original: None, operation: &operation, source: None },
        config: &BimConfig::default(),
        history: &history,
        interaction: &protocol::InteractionState::default(),
        hover: &Default::default(),
        context: None,
        operation: &operation,
    };
    let mut work = ModelExportWork::new("exportModel", owner.clone());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
    let mut stages = Vec::new();
    for _ in 0..64 {
        let step = caller.turn(grant, |cx| work.step(&input, cx)).expect("funded export turn");
        let ArtifactCommandWorkStep::Progress { stage, .. } = step else { panic!("the export must first report progress") };
        if stage != "bim-export-infer" {
            stages.push(stage);
        }
        if stages.len() == 2 {
            break;
        }
    }
    assert_eq!(stages, ifc::STAGES[..2].iter().map(|(family, _)| *family).collect::<Vec<_>>());
    assert!(!work.terminal_is_empty());
    caller.cancel().cancel().await;
    let cancelled = caller.turn(grant, |cx| Ok(work.step(&input, cx))).expect("cancellation inspection");
    assert!(cancelled.is_err(), "cancellation must never produce a download");
    work.begin_close();
    for _ in 0..(1 << 18) {
        if work.terminal_is_empty() {
            break;
        }
        caller.retirement_turn(CLOSE_GRANT, |cx| work.close_step(cx)).expect("funded writer retirement");
    }
    assert!(work.terminal_is_empty(), "the partially written IFC graph must retire");
    close_projection(&owner, &mut caller);
    caller.retire(CLOSE_STOCK);
}

#[semio_framework_async_macros::async_test]
async fn rectangular_columns_from_a_cold_mounted_operation_match_both_full_ifc_graphs() {
    use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::ModelExportWork;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Phase, Point2, Profile, Slope, TopConstraint};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Column, ColumnType, GridLine};

    let source = demo();
    let mut snapshot = ModelSnapshot { project: source.project, sites: source.sites, buildings: source.buildings, storeys: source.storeys, ..ModelSnapshot::default() };
    let mut basement = snapshot.storeys["st-ground"].clone();
    basement.name = "Basement".into();
    basement.level = -1;
    basement.height = 2.6;
    snapshot.grids.cold_insert("grid-a".into(), GridLine {
        building: basement.building.clone(), label: "A".into(), start: Point2 { x: 2.0, y: 0.0 }, end: Point2 { x: 2.0, y: 5.0 },
    });
    snapshot.storeys.cold_insert("st-basement".into(), basement);
    snapshot.column_types.cold_insert("ct".into(), ColumnType {
        name: "Rectangular concrete".into(), profile: Profile::Rectangle { width: 0.35, depth: 0.5 }, material: String::new(),
    });
    for (id, storey, top) in [
        ("col-ground", "st-ground", TopConstraint::StoreyTop { offset: -0.3 }),
        ("col-basement", "st-basement", TopConstraint::Storey { storey: "st-ground".into(), offset: 0.2 }),
    ] {
        snapshot.columns.cold_insert(id.into(), Column {
            name: id.into(), storey: storey.into(), column_type: "ct".into(),
            position: Point2 { x: 2.1, y: 3.2 }, rotation: 0.4, tilt: None, base_offset: 0.1, top, phase: Phase::New,
        });
    }
    let owner = empty_instance();
    let empty_projection = owner.inference_retirement_demands(CLOSE_GRANT.maximum_copy_bytes).expect("fresh inference registry");
    let grant = RetainedCloneGrant { maximum_items: 1 << 12, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    for (n, (format, cancel_at)) in [("ifc2x3", None), ("ifc4", None), ("ifc4", Some("bim-export-storey-levels")), ("ifc4", Some("frames")), ("ifc4", Some("structure"))].into_iter().enumerate() {
        let operation_id = 41 + n as u64;
        let operation = AppOperationContext {
            app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id, generation: 1,
            canonical_base_revision: [7; 32], retained: grant, authoring_seed: String::new(),
        };
        let command = BimCommand::ExportModel(ExportModel { format: format.into(), locale: None, pressed: None });
        let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
            command: &command, snapshot: &snapshot, snapshot_owner: None,
            snapshot_read: ArtifactCommandSnapshotRead { original: None, operation: &operation, source: None },
            config: &BimConfig::default(), history: &HistoryView::empty(), interaction: &protocol::InteractionState::default(),
            hover: &Default::default(), context: None, operation: &operation,
        };
        let mut work = ModelExportWork::new("exportModel", owner.clone());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation_id), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
        let denied = RetainedCloneGrant { maximum_copy_bytes: 1, maximum_capacity_bytes: 0, ..grant };
        let denied = caller.turn(denied, |cx| work.step(&input, cx)).expect("small grant is pending");
        assert!(matches!(denied, ArtifactCommandWorkStep::Pending { stage: "bim-export-column-plan", .. }));
        assert!(work.terminal_is_empty());
        let mut effects = None;
        let mut planned = 0;
        let mut frames = 0;
        let mut structure = 0;
        for _ in 0..2048 {
            match caller.turn(grant, |cx| work.step(&input, cx)).expect("funded spatial IFC turn") {
                ArtifactCommandWorkStep::Progress { stage, .. } => {
                    planned += usize::from(stage == "bim-export-storey-levels");
                    frames += usize::from(stage == "frames");
                    structure += usize::from(stage == "structure");
                    if cancel_at == Some(stage) && (stage != "bim-export-storey-levels" || planned == snapshot.storeys.len() + 4) {
                        caller.cancel().cancel().await;
                        let stopped = caller.turn(grant, |cx| Ok(work.step(&input, cx))).expect("inspect cancellation");
                        assert!(stopped.is_err());
                        break;
                    }
                }
                ArtifactCommandWorkStep::Pending { .. } => (),
                ArtifactCommandWorkStep::Complete(output) => { effects = Some(output.effects); break; }
                _ => panic!("unexpected spatial IFC publication"),
            }
        }
        assert!(planned >= snapshot.storeys.len());
        if cancel_at.is_some() {
            assert!(effects.is_none());
        } else {
            assert_eq!(frames, snapshot.columns.len());
            assert_eq!(structure, if format == "ifc4" { snapshot.columns.len() } else { 1 });
            let effects = effects.expect("spatial IFC publishes a download");
            let [Effect::DownloadMediaExport { data, .. }, Effect::Notify { .. }] = effects.as_slice() else { panic!("one spatial IFC download and its notice") };
            let expected = encode(format, &snapshot, &fresh(&snapshot)).expect("the full IFC computation");
            assert_eq!(*data, expected.data);
            assert!(data.contains("IFCBUILDINGSTOREY"));
            assert!(data.contains("IFCGRIDAXIS"));
            assert_eq!(data.matches("IFCCOLUMN(").count(), snapshot.columns.len());
            assert!(data.contains("IFCEXTRUDEDAREASOLID"));
            if format == "ifc4" {
                assert_eq!(data.matches("IFCSTRUCTURALCURVEMEMBER(").count(), snapshot.columns.len());
            }
        }
        work.begin_close();
        let mut retired_items = 0;
        for _ in 0..(1 << 18) {
            if work.terminal_is_empty() { break; }
            retired_items += caller.retirement_turn(CLOSE_GRANT, |cx| {
                let before = cx.retained_progress();
                let reserved_before = cx.reserved_return_progress();
                let step = work.close_step(cx)?;
                let posted = cx.fresh_retained_progress_since(before, reserved_before)?;
                assert_eq!(step.progress(), posted, "the spatial IFC close receipt must match its original owner effects");
                Ok(posted.copied_items)
            }).expect("spatial IFC closes under funding");
        }
        assert!(retired_items > 0, "spatial IFC must retire its original work for {format} {cancel_at:?}");
        assert!(work.terminal_is_empty(), "spatial IFC did not retire, next demand {:?}", work.next_close_release_byte_demand());
        caller.retire(CLOSE_STOCK);
    }
    assert_eq!(owner.inference_retirement_demands(CLOSE_GRANT.maximum_copy_bytes).expect("inference registry after cold exports"), empty_projection);
    snapshot.columns.get_mut("col-ground").expect("the ground column").tilt = Some(Slope { direction: 0.0, angle: 0.1 });
    let command = BimCommand::ExportModel(ExportModel { format: "ifc4".into(), locale: None, pressed: None });
    let operation = AppOperationContext {
        app_instance_id: 1, parent_document_id: "bim-model".into(), operation_id: 46, generation: 1,
        canonical_base_revision: [8; 32], retained: grant, authoring_seed: String::new(),
    };
    let input = ArtifactCommandInputs::<EditorApp<BimModelApp>> {
        command: &command, snapshot: &snapshot, snapshot_owner: None,
        snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation),
        config: &BimConfig::default(), history: &HistoryView::empty(), interaction: &protocol::InteractionState::default(),
        hover: &Default::default(), context: None, operation: &operation,
    };
    let mut work = ModelExportWork::new("exportModel", owner.clone());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(46), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
    let refusal = (0..128).find_map(|_| {
        match caller.turn(grant, |cx| Ok(work.step(&input, cx))).expect("funded IFC turn") {
            Err(failure) => Some(failure),
            Ok(ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. }) => None,
            Ok(_) => panic!("tilted column should require committed inference"),
        }
    }).expect("a cold tilted column should produce a refusal");
    assert!(refusal.primary_value().is_some_and(|error| error.message.contains("a tilted axis")));
    assert!(work.terminal_is_empty());
    close_projection(&owner, &mut caller);
    caller.retire(CLOSE_STOCK);
    assert!(owner.inference_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_file_stem_is_the_project_name_with_dashes_for_everything_but_letters_and_digits() {
    assert_eq!(stem("Demo House: ground & first"), "Demo-House-ground-first");
    assert_eq!(stem("  Büro  "), "Büro");
    assert_eq!(stem("***"), "model");
}

#[semio_framework_async_macros::async_test]
async fn every_format_is_written_from_the_inference_exactly_like_its_serializer_does() {
    let snapshot = demo();
    let inferred = fresh(&snapshot);
    let ifc_bytes = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::export_ifc2x3(&snapshot).expect("the ifc").0;
    let ifc = encode("ifc2x3", &snapshot, &inferred).expect("ifc");
    assert_eq!((ifc.mime_type, ifc.encoding), ("application/x-step", None));
    assert_eq!(ifc.data.as_bytes(), ifc_bytes.as_slice());
    let glb = encode("glb", &snapshot, &inferred).expect("glb");
    assert_eq!(glb.encoding, Some(MEDIA_EXPORT_BASE64_ENCODING));
    assert_eq!(glb.data, semio_framework_io_base64::base64_standard_encode(&gltf::export_glb(&snapshot).expect("the glb").0));
    assert_eq!(encode("svg", &snapshot, &inferred).expect("svg").data, svg::export_svg(&snapshot).expect("the svg"));
    assert_eq!(encode("csv", &snapshot, &inferred).expect("csv").data, semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::export::csv::report_csv(&snapshot, &inferred));
    assert_eq!(ifc.filename, format!("{}.ifc", stem(&snapshot.project.name)));
}

#[semio_framework_async_macros::async_test]
async fn the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_for_every_format() {
    let boxed = semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::decode_model_snapshot_json(include_str!("../../../../../🧪️tests/🧫️fixtures/💡️inferences/🌡️energy-envelope/🏠️box/📸️snapshot/🔣️.json")).expect("the thermal box decodes");
    for &format in FORMATS {
        let snapshot = if format == "gbxml" || format == "energy" { boxed.clone() } else { demo() };
        let inferred = fresh(&snapshot);
        let mut job = ExportJob::new(format.into(), None);
        let (output, stages) = finished(&mut job, &snapshot);
        assert_eq!(output, encode(format, &snapshot, &inferred).expect("the file"), "{format}: the stepped job writes the one-shot file");
        assert_eq!(stages.first(), Some(&"bim-export-infer"));
        assert!(stages.iter().filter(|stage| **stage == "bim-export-infer").count() >= 2, "{format}: three nodes a step need several steps: {stages:?}");
        assert_eq!(stages.last(), Some(&"bim-export-encode"));
        assert_eq!(job.fraction(), 1.0);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_progress_of_a_job_never_decreases() {
    let snapshot = demo();
    let mut job = ExportJob::new("csv".into(), None);
    let mut seen = vec![job.fraction()];
    loop {
        match job.advance_cold(&snapshot, 3).expect("a step") {
            Advance::Progress(_) => seen.push(job.fraction()),
            Advance::Done(_) => break,
        }
    }
    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]), "{seen:?}");
    assert_eq!(seen.first(), Some(&0.0));
    assert_eq!(seen.last(), Some(&1.0));
}

#[semio_framework_async_macros::async_test]
async fn a_cancelled_job_keeps_the_finished_nodes_and_the_next_job_finishes_the_rest() {
    let instance = empty_instance();
    let snapshot = demo();
    let mut cancelled = ExportJob::new("ifc2x3".into(), Some(&instance));
    cancelled.advance_cold(&snapshot, 3).expect("opens");
    cancelled.advance_cold(&snapshot, 3).expect("infers a little");
    assert!(cancelled.fraction() > 0.0 && cancelled.fraction() < 1.0);
    cancelled.cancel_cold(&snapshot);
    let report = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::report(Some(&instance));
    assert!(report.cancelled && report.computed > 0, "{report:?}");
    let mut next = ExportJob::new("ifc2x3".into(), Some(&instance));
    let (output, _) = finished(&mut next, &snapshot);
    assert_eq!(output, encode("ifc2x3", &snapshot, &fresh(&snapshot)).expect("the file"));
    let rest = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::report(Some(&instance));
    assert!(rest.reused >= report.computed, "the nodes the cancelled job finished were not computed again: {rest:?}");
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(2), Generation(1), CLOSE_STOCK, || Some(1), 1000, 1 << 24);
    close_projection(&instance, &mut caller);
    caller.retire(CLOSE_STOCK);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_format_is_a_refusal_before_any_work() {
    let instance = empty_instance();
    let snapshot = demo();
    let mut job = ExportJob::new("doc".into(), Some(&instance));
    assert_eq!(job.advance_cold(&snapshot, 3).expect_err("refused").code.0, "bim.export.format-unknown");
    assert_eq!(encode("doc", &snapshot, &fresh(&snapshot)).expect_err("refused").code.0, "bim.export.format-unknown");
}

#[semio_framework_async_macros::async_test]
async fn the_command_downloads_the_file_of_the_one_shot_path() {
    let snapshot = demo();
    let mut context = ctx(&[]);
    let emit = run(&snapshot, |doc, cfg| handle(&ExportModel { format: "svg".into(), locale: None, pressed: Some(true) }, doc, cfg, &mut context)).expect("exports");
    assert!(emit.artifact_mutations.is_empty(), "an export never touches the document");
    let expected = encode("svg", &snapshot, &fresh(&snapshot)).expect("the file");
    match emit.effects.as_slice() {
        [Effect::DownloadMediaExport { filename, mime_type, data, encoding: None }, Effect::Notify { message }] if message.contains("linework") => assert_eq!((filename.as_str(), mime_type.as_str(), data.as_str()), (expected.filename.as_str(), expected.mime_type, expected.data.as_str())),
        other => panic!("one plain download, got {other:?}"),
    }
    let refused = run(&snapshot, |doc, cfg| handle(&ExportModel { format: "doc".into(), locale: None, pressed: None }, doc, cfg, &mut context));
    assert_eq!(refused.err().map(|error| error.code.0.to_string()), Some("bim.export.format-unknown".to_string()));
}

#[test]
fn every_advertised_export_kind_is_reachable_from_the_editor_and_every_lossy_format_says_so_in_both_languages() {
    let kind = |format: &str| match format {
        "ifc2x3" | "ifc4" | "ifc4x3" => Some("stdio.ifc"),
        "gbxml" => Some("stdio.xml"),
        "glb" => Some("stdio.gltf"),
        "energy" => None,
        other => Some(match other {
            "svg" => "stdio.svg",
            "dxf" => "stdio.dxf",
            "dwg" => "stdio.dwg",
            "csv" => "stdio.csv",
            "xlsx" => "stdio.xlsx",
            "bcf" => "stdio.bcf",
            "json" => "stdio.json",
            _ => panic!("{other} maps to no kind"),
        }),
    };
    let mut reachable: std::collections::BTreeSet<&str> = FORMATS.iter().filter_map(|format| kind(format)).collect();
    reachable.insert("stdio.pdf");
    assert_eq!(reachable, semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_EXPORT_STDIO_KINDS.iter().copied().collect());
    for &format in FORMATS {
        let (english, german) = (notice_of(format, None), notice_of(format, Some("de")));
        assert_eq!(english.is_none(), format == "json", "{format}");
        assert!(english.is_none() || english != german, "{format}");
    }
}

#[test]
fn a_file_with_notes_is_reported_by_its_name_and_one_line_per_group_in_the_language_asked() {
    let notes = [Note::skipped("wall", "w1", "footprint-collapses"), Note::skipped("wall", "w2", "footprint-collapses")];
    assert_eq!(report("house.ifc", &[], None), None);
    assert_eq!(report("house.ifc", &notes, None).as_deref(), Some("house.ifc\nwall w1, w2: its footprint collapses (×2)"));
    assert!(report("house.ifc", &notes, Some("de")).is_some_and(|text| text.starts_with("house.ifc\nWand w1, w2: ")));
}

#[test]
fn a_file_of_a_state_nobody_holds_an_analysis_of_is_refused_in_words_and_other_failures_stay() {
    use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary};
    use semio_plugin::__value::{ValueError, ValueRefusalKind};
    use semio_s_artifact_bim_model_bim::editor::bim::commands::export_model::outdated;
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::PROJECTION_UNAVAILABLE;
    let refused = outdated(OriginalTurnFailure::from(ValueError::literal(ValueRefusalKind::UnsupportedOwner, PROJECTION_UNAVAILABLE)));
    assert!(matches!(&refused.primary, OriginalTurnPrimary::Fault(fault) if fault.code.0 == "bim.export.outdated"), "{:?}", refused.primary);
    let other = outdated(OriginalTurnFailure::from(ValueError::invariant("sheet export command changed")));
    assert_eq!(other.primary.message(), "sheet export command changed");
}
