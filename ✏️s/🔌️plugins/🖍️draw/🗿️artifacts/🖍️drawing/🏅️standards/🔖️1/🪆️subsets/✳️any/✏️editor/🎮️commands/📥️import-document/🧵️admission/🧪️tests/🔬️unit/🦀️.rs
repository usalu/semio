//! 🧪️ A document import ends within few worker turns: the registered work quantum, not one chunk, ends a step.
use semio_framework::ToolJobFactory as _;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin::NoConfig;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_s_artifact_draw_drawing_editor::DrawingCommand;
use semio_s_artifact_draw_drawing_editor::import_job::{App, DrawingImportCommandJobFactory, Work};
use semio_s_artifact_draw_drawing_editor_commands::import_document::ImportDocument;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

fn extract(command: &dyn std::any::Any) -> Option<&ImportDocument> {
    match command.downcast_ref::<DrawingCommand>()? { DrawingCommand::ImportDocument(payload) => Some(payload), _ => None }
}

#[test]
fn a_drawing_of_two_thousand_shapes_imports_within_few_registered_work_quanta() {
    let shapes: String = (0..2000).map(|at| format!(r##"<rect x="{}" y="{}" width="4" height="4" fill="#123456"/>"##, at % 100 * 5, at / 100 * 5)).collect();
    let command = DrawingCommand::ImportDocument(ImportDocument { payload: format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="500" height="100">{shapes}</svg>"#), name: Some("Plan.svg".into()) });
    let snapshot = DrawingSnapshot::default();
    let config = NoConfig {}; let history = semio_plugin::HistoryView::empty(); let interaction = protocol::InteractionState::default(); let hover = semio_plugin::app::InteractionHoverState::new();
    let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "plans".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation, authoring_seed: "plans".into() };
    let input = ArtifactCommandInputs::<App> { command: &command, snapshot: &snapshot, snapshot_owner: None, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
    let quantum = DrawingImportCommandJobFactory::new("s.draw.drawing@1/*#editor").execution_contract().max_work_units_per_step;
    let ample = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 29, maximum_capacity_bytes: 1 << 29, maximum_release_bytes: 1 << 29, maximum_depth: 128 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), RetainedCloneGrant { maximum_copy_bytes: 1 << 31, ..ample }, || Some(0), u64::MAX, 1 << 30);
    let mut work = Work::new(extract);
    let (mut turns, mut completed) = (0, false);
    while !completed && turns < 8 {
        turns += 1;
        caller.turn(ample, |cx| cx.with_original_work_loan(quantum, u64::MAX, |cx| { completed = matches!(work.step(&input, cx)?, ArtifactCommandWorkStep::Complete(_)); Ok(()) })).unwrap();
    }
    assert!(completed, "2000 shapes still import after {turns} work quanta of {quantum} units");
    ArtifactCommandWork::<App>::begin_close(&mut work);
    caller.retire_exact();
}
