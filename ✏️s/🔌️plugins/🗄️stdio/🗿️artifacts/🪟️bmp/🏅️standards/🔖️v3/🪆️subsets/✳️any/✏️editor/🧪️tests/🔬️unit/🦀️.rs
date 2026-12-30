use crate::editor::bmp::modes::edit::windows::main;
use crate::standards::v_v3::subsets::any::schema::mutations::BmpMutation;
use crate::standards::v_v3::subsets::any::schema::snapshot::BmpSnapshot;
use crate::BMP_DIALECT;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::Editor;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::NoConfig;
use semio_s_artifact_stdio_contract::editing;
use crate::editor::bmp::{bmp_editor_command_from_action};
use crate::editor::bmp::*;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_bmp_editor();
    assert_eq!(def.role, semio_framework::AppRole::Editor);
    assert_eq!(def.dialect, BMP_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<BmpEditor as ArtifactEditor>::DIALECT, BMP_DIALECT);
}

fn number(value: u64) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(value))
}

fn direct_command() -> BmpEditCommand {
    bmp_editor_command_from_action(
        paint_region::DIRECT_ACTION_ID,
        Some(&semio_framework_value::DslValue::object([
            ("x".into(), number(1)),
            ("y".into(), number(0)),
            ("width".into(), number(1)),
            ("height".into(), number(2)),
            ("red".into(), number(9)),
            ("green".into(), number(8)),
            ("blue".into(), number(7)),
            ("alpha".into(), number(6)),
        ])),
    )
    .expect("typed direct BMP paint action")
}

fn direct_snapshot() -> BmpSnapshot {
    crate::standards::v_v3::subsets::any::io::decode_bmp(include_bytes!("../../../🧪️tests/🧫️fixtures/🧬️canonical-byte-authority/direct-rgb24-padding-gap-trailer.bmp")).unwrap()
}

fn drive(command: &BmpEditCommand, snapshot: &BmpSnapshot, tool_id: &'static str) -> Vec<BmpMutation> {
    let reader=std::sync::Arc::new(snapshot.clone());let snapshot=reader.as_ref();
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let interaction = protocol::InteractionState::default();
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "bmp-paint-test".into(), operation_id: 2, generation: 3, canonical_base_revision: [4; 32], authoring_seed: "bmp-paint-test".into(), retained: semio_s_artifact_stdio_contract::editing::ample_close_grant() };
    let mut work = paint_region::PaintRegionWork::new(tool_id);
    assert_eq!(work.extent(command, snapshot, &interaction, None), paint_region::CAPACITY.rows_for_items(1));
    let mut sequence = 0;
    for _ in 0..paint_region::MAXIMUM_INTERACTIVE_ROWS as usize + 2 {
        let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); let mut cx =
            semio_framework_job::StepContext::new(semio_framework_job::OperationId(2), semio_framework_job::Generation(3), semio_framework_job::StepBudget::new(1, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut step_progress);
        match work.step(&ArtifactCommandInputs { command, snapshot, snapshot_owner: Some(&reader), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation) }, &mut cx).expect("BMP paint work step") {
            ArtifactCommandWorkStep::Progress { preview, .. } => assert!(std::str::from_utf8(preview).expect("localized progress").contains("de")),
            ArtifactCommandWorkStep::Complete(emit) => {work.begin_close();for _ in 0..10000{if matches!(close_work(&mut work).expect("original fixture close turn"),semio_framework_job::InteractiveJobCloseStep::Complete{..}){assert!(work.terminal_is_empty());return emit.artifact_mutations;}}panic!("BMP paint retained result did not close");},
            ArtifactCommandWorkStep::Pending { .. } | ArtifactCommandWorkStep::CompleteGenesis | ArtifactCommandWorkStep::Replay { .. } | ArtifactCommandWorkStep::CompleteWithEphemeral { .. } | ArtifactCommandWorkStep::CompleteDownload { .. } => panic!("unexpected BMP paint work step"),
        }
    }
    panic!("BMP paint work did not complete")
}

#[test]
fn initial_bitmap_is_immediately_paintable_and_reopens() {
    let snapshot = <BmpEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let layout = crate::standards::v_v3::subsets::any::io::bmp_layout(&snapshot).expect("initial BMP layout");
    assert_eq!((layout.width, layout.height, layout.profile), (1, 1, crate::standards::v_v3::subsets::any::schema::snapshot::BmpProfile::DirectRgb24));
    assert_eq!(crate::standards::v_v3::subsets::any::schema::operations::bmp_rgba8_preview(&snapshot).unwrap(), [255, 255, 255, 255]);
    assert_eq!(crate::standards::v_v3::subsets::any::io::decode_bmp(&crate::standards::v_v3::subsets::any::io::encode_bmp(&snapshot).unwrap()).unwrap(), snapshot);
}

#[test]
fn natural_file_route_preserves_bmp_v3_bytes_and_opens_a_fresh_snapshot_event() {
    let codec = <BmpEditor as ArtifactEditor>::natural_file_codec().expect("BMP natural codec");
    assert_eq!((codec.format_kind, codec.extension, codec.media_type, codec.binary), ("s.stdio.bmp@v3", ".bmp", "image/bmp", true));
    let source = include_bytes!("../../../🧪️tests/🧫️fixtures/🧬️canonical-byte-authority/direct-rgb24-padding-gap-trailer.bmp");
    let current = <BmpEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let imported = <BmpEditor as ArtifactEditor>::decode_natural_file(source).expect("BMP natural import");
    let exported = <BmpEditor as ArtifactEditor>::encode_natural_file(&imported).expect("BMP natural export");
    assert_eq!(crate::standards::v_v3::subsets::any::io::decode_bmp(&exported).unwrap(),imported,"precise BMP samples and metadata remain owned exactly");
    let independent = semio_s_artifact_stdio_bmp_test_oracle::standards::v_v3::subsets::any::oracle_identity_round_trip(&exported).expect("image crate reopens BMP export");
    let independent = crate::standards::v_v3::subsets::any::io::decode_bmp(&independent).expect("independent BMP output reopens");
    assert_eq!(crate::standards::v_v3::subsets::any::schema::operations::bmp_rgba8_preview(&independent).unwrap(), crate::standards::v_v3::subsets::any::schema::operations::bmp_rgba8_preview(&imported).unwrap());
    assert_eq!(current, <BmpEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), "opening does not replace the selected owner before publication");
}

#[semio_framework_async_macros::async_test]
async fn image_window_exposes_bilingual_profile_specific_paint_controls() {
    let definition = create_bmp_editor();
    let indexed = definition.commands.iter().find(|command| command.id == paint_region::INDEXED_ACTION_ID).expect("indexed BMP command");
    let direct = definition.commands.iter().find(|command| command.id == paint_region::DIRECT_ACTION_ID).expect("direct BMP command");
    assert_eq!((indexed.args.len(), direct.args.len()), (5, 8));
    assert_eq!(indexed.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    assert_eq!(direct.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    assert!(indexed.args.iter().chain(&direct.args).all(|argument| argument.required && matches!(argument.schema, semio_plugin::ArgSchema::Number { integer: true, .. })));
    assert_eq!(indexed.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Paint Indexed Region");
    assert_eq!(indexed.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "Indexbereich malen");
    assert_eq!(direct.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Paint Direct Region");
    assert_eq!(direct.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "Direktfarbbereich malen");
}

#[test]
fn retained_direct_paint_captures_revision_and_preserves_unaddressed_bytes() {
    use protocol::{ColdMutation, Mutation, MutationDiff};
    let before = direct_snapshot();
    let mutations = drive(&direct_command(), &before, paint_region::DIRECT_ACTION_ID);
    assert_eq!(mutations.len(), 1);
    let BmpMutation::PaintDirectRegion(payload) = &mutations[0] else { panic!("typed direct paint intent publication") };
    assert_eq!(payload.revision,crate::schema::operations::bmp_revision(&before));
    let after = protocol::apply_diff_cold(mutations[0].diff(&before).diff(), &before).expect("apply direct paint");
    assert_eq!(after.image.opaque_gap,before.image.opaque_gap);assert_eq!(after.image.opaque_trailer,before.image.opaque_trailer);
    let layout = crate::standards::v_v3::subsets::any::io::bmp_layout(&before).unwrap();
    for row in 0..2 {
        let sample = layout.data_offset + row * layout.row_stride + 3;
        assert_eq!(&crate::standards::v_v3::subsets::any::io::encode_bmp(&after).unwrap()[sample..sample + 3], &[7, 8, 9]);
    }
    assert_eq!(&crate::standards::v_v3::subsets::any::io::encode_bmp(&after).unwrap()[54..57], &[0xde, 0xad, 0xbe]);
    assert_eq!(&crate::standards::v_v3::subsets::any::io::encode_bmp(&after).unwrap()[crate::standards::v_v3::subsets::any::io::encode_bmp(&after).unwrap().len() - 4..], &[0xfe, 0xed, 0xfa, 0xce]);
}

#[test]
fn retained_indexed_paint_keeps_duplicate_color_indices_distinct() {
    use protocol::{ColdMutation, Mutation, MutationDiff};
    let before = crate::standards::v_v3::subsets::any::io::decode_bmp(include_bytes!("../../../🧪️tests/🧫️fixtures/🧬️canonical-byte-authority/indexed-rgb1-duplicate-palette.bmp")).unwrap();
    let command =
        bmp_editor_command_from_action(paint_region::INDEXED_ACTION_ID, Some(&semio_framework_value::DslValue::object([("x".into(), number(0)), ("y".into(), number(0)), ("width".into(), number(1)), ("height".into(), number(1)), ("paletteIndex".into(), number(1))])))
            .unwrap();
    let preview = crate::standards::v_v3::subsets::any::schema::operations::bmp_rgba8_preview(&before).unwrap();
    let mutations = drive(&command, &before, paint_region::INDEXED_ACTION_ID);
    let after = protocol::apply_diff_cold(mutations[0].diff(&before).diff(), &before).unwrap();
    assert_eq!(crate::standards::v_v3::subsets::any::schema::operations::bmp_rgba8_preview(&after).unwrap(), preview);
    assert_ne!(crate::standards::v_v3::subsets::any::io::encode_bmp(&after).unwrap(), crate::standards::v_v3::subsets::any::io::encode_bmp(&before).unwrap(), "the equal-color palette entry remains a distinct authored index");
}

#[test]
fn cancelled_retained_paint_discards_revision_without_publication() {
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
    let reader=std::sync::Arc::new(direct_snapshot());let snapshot=reader.as_ref();
    let command = direct_command();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let interaction = protocol::InteractionState::default();
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "bmp-paint-cancel".into(), operation_id: 2, generation: 3, canonical_base_revision: [4; 32], authoring_seed: "bmp-paint-cancel".into(), retained: semio_s_artifact_stdio_contract::editing::ample_close_grant() };
    let mut work = paint_region::PaintRegionWork::new(paint_region::DIRECT_ACTION_ID);
    let input = ArtifactCommandInputs { command: &command, snapshot, snapshot_owner: Some(&reader), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation) };
    let mut sequence = 0;
    let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(2), semio_framework_job::Generation(3), semio_framework_job::StepBudget::new(1, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut step_progress);
    assert!(matches!(work.step(&input, &mut cx).unwrap(), ArtifactCommandWorkStep::Progress { stage: "bmp-paint-region-copy", .. }));
    let mut step_progress = semio_framework_value::retained_clone::RetainedCloneProgress::default(); let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(2), semio_framework_job::Generation(3), semio_framework_job::StepBudget::new(1, u64::MAX, semio_s_artifact_stdio_contract::testing::unbounded_grant()), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut step_progress);
    assert!(matches!(work.step(&input, &mut cx).unwrap(), ArtifactCommandWorkStep::Progress { stage: "bmp-paint-region-copy", .. }));
    work.begin_close();
    assert!(matches!(close_work(&mut work).expect("original fixture close turn"),semio_framework_job::InteractiveJobCloseStep::Complete{..}));
    for _ in 0..100_000 {if work.terminal_is_empty() {break;}close_work(&mut work).expect("original fixture close turn");}
    assert!(work.terminal_is_empty());
    assert_eq!(snapshot, &direct_snapshot());
}

semio_plugin::history_edit_acceptance_law!("stdio", crate::editor::bmp::BmpEditor, || semio_plugin::App { definition: crate::editor::bmp::create_bmp_editor(), examples: Vec::new() }, "../../🏅️standards/🔖️v3/🪆️subsets/✳️any");

fn close_work(work: &mut paint_region::PaintRegionWork) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let step = semio_plugin::retained_command::ArtifactCommandWork::<semio_plugin::EditorApp<BmpEditor>>::close_step(work, scope.cx());
    scope.retire();
    step
}

#[test]
fn schema_declares_the_bmp_native_codec_and_the_runtime_binds_it() {
    let factories = crate::native_codecs();
    assert_eq!(factories.iter().map(|factory| factory.id).collect::<Vec<_>>(), ["stdio.native.bmp.v1"]);
    crate::definition().expect("the schema-declared BMP native codec binds to its factory, schema, extension and pack hash");
}

#[test]
fn paint_verbs_are_whole_artifact_commands_and_the_window_declares_none() {
    let definition = create_bmp_editor();
    for id in [paint_region::INDEXED_ACTION_ID, paint_region::DIRECT_ACTION_ID] {
        let command = definition.commands.iter().find(|command| command.id == id).expect("paint verb is an app command");
        assert_eq!((command.kind, command.category.as_str()), (semio_plugin::ActionKind::Mutation, "document"));
        assert!(!definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter())).any(|action| action.id == id), "{id} is never an action");
    }
}

#[test]
fn natural_file_decode_refuses_truncated_bmp_bytes_and_round_trips_whole_files() {
    let snapshot = direct_snapshot();
    let bytes = <BmpEditor as ArtifactEditor>::encode_natural_file(&snapshot).expect("BMP natural bytes");
    assert_eq!(<BmpEditor as ArtifactEditor>::decode_natural_file(&bytes).expect("natural bytes reopen"), snapshot);
    for length in [0, 2, 14, 30, bytes.len() / 2] {
        assert!(<BmpEditor as ArtifactEditor>::decode_natural_file(&bytes[..length]).is_err(), "truncated at {length}");
    }
}

#[test]
fn demo_example_bitmap_is_a_real_bmp_that_decodes_to_the_demo_document() {
    let bytes = include_bytes!("../../../📚️examples/🎬️demo/🖼️assets/🧪️example/🖼️.bmp");
    let decoded = crate::standards::v_v3::subsets::any::io::decode_bmp(bytes).expect("the example bitmap is a valid BMP");
    let demo = <BmpSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).expect("demo fixture must parse");
    assert_eq!(decoded, demo);
}

#[test]
fn details_palette_gestures_raise_typed_palette_mutations() {
    use crate::schema::mutations::{InsertPaletteEntry, RemovePaletteEntry, SetPaletteEntry};
    use semio_framework_value::{DslValue, Number};
    let snapshot = crate::standards::v_v3::subsets::any::io::decode_bmp(include_bytes!("../../../🧪️tests/🧫️fixtures/🧬️canonical-byte-authority/indexed-rgb4-duplicate-palette.bmp")).unwrap();
    let length = snapshot.image.palette.len();
    let special = |event: editing::SnapshotEditEvent| <BmpEditor as editing::SnapshotEditingEditor>::snapshot_edit_special(&event, &snapshot).expect("palette gesture is admitted").expect("palette gesture is typed");
    let entry = snapshot.image.palette[0];
    assert_eq!(
        special(editing::SnapshotEditEvent::SetValue { path: "/image/palette/0/g".into(), value: DslValue::Number(Number::UInt(77)) }),
        vec![BmpMutation::SetPaletteEntry(SetPaletteEntry { index: 0, red: entry.r, green: 77, blue: entry.b, reserved: entry.reserved })]
    );
    let object = DslValue::object([("r".into(), DslValue::Number(Number::UInt(1))), ("g".into(), DslValue::Number(Number::UInt(2))), ("b".into(), DslValue::Number(Number::UInt(3)))]);
    let appended = special(editing::SnapshotEditEvent::InsertValue { path: "/image/palette/-".into(), value: object });
    assert!(matches!(&appended[..], [BmpMutation::InsertPaletteEntry(InsertPaletteEntry { index, red: 1, green: 2, blue: 3, reserved: 0, .. })] if *index as usize == length));
    assert_eq!(special(editing::SnapshotEditEvent::RemoveValue { path: "/image/palette/3".into() }), vec![BmpMutation::RemovePaletteEntry(RemovePaletteEntry { index: 3, colors_used: (length - 1) as u32 })]);
    assert!(<BmpEditor as editing::SnapshotEditingEditor>::snapshot_edit_special(&editing::SnapshotEditEvent::SetValue { path: "/image/palette/0/g".into(), value: DslValue::String("x".into()) }, &snapshot).is_err());
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<BmpEditor>>(create_bmp_editor).await;
}
