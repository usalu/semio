//! 🖌️ Laws of the lowpoly paint tool: a press-drag-release is ONE `ToolTransaction` holding ONE `apply-paint-stroke`
//! whose dabs grew tick by tick — nothing reaches the document mid-stroke, the release commits one edit and one history
//! row stamped with the paint tool's `TransactionRef` and labelled from the leaf; a host abort leaves zero trace; a
//! click is a one-shot of one dab; the UV canvas strokes through the same tool; the eyedropper only samples.

extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{act, app, committed_edits, dispatch, LowpolyApp};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;
use semio_plugin::PluginApp;

fn pixels(a: &LowpolyApp) -> Vec<u8> {
    a.snapshot().expect("projection").objects[0].paint_layers[0].materialized_pixels(256).expect("canonical paint layer")
}

fn at(object_id: &str, u: f32, phase: Option<&str>) -> LowpolyCommand {
    LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: Some(object_id.into()), u: Some(u), v: Some(0.5), x: None, y: None, phase: phase.map(str::to_string), reason: None })
}

/// 🧾️ The newest applied document row of the session history.
async fn last_row(a: &mut LowpolyApp) -> semio_framework::kernel::HistoryEntry {
    a.0.history_snapshot().await.expect("history snapshot").upserts.into_iter().filter(|entry| entry.kind == "mutation" && entry.applied).last().expect("a document row")
}

#[semio_framework_async_macros::async_test]
async fn add_paint_layer_emits_operation() {
    let mut a = app().await;
    let before = a.snapshot().expect("projection").objects[0].paint_layers.len();
    dispatch(&mut a, LowpolyCommand::AddPaintLayer(semio_s_artifact_lowpoly_lowpoly_commands::paint::add_paint_layer::AddPaintLayer { object_id: None, name: Some("Detail".into()) })).await;
    assert_eq!(a.snapshot().expect("projection").objects[0].paint_layers.len(), before + 1);
}

/// 🖌️ Two streamed dabs and a release are ONE edit of ONE stroke leaf with both dabs, stamped with the paint tool's
/// transaction and labelled from the leaf; undo restores the exact pre-stroke pixels and redo repaints them.
#[semio_framework_async_macros::async_test]
async fn a_paint_stroke_is_one_edit_of_one_stroke_leaf() {
    let mut a = app().await;
    let object_id = a.snapshot().expect("projection").objects[0].id.clone();
    let before = pixels(&a);
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, at(&object_id, 0.5, Some("stream"))).await;
    dispatch(&mut a, at(&object_id, 0.52, Some("stream"))).await;
    assert_eq!(pixels(&a), before, "mid-stroke ticks commit nothing to the document");
    assert_eq!(committed_edits(&mut a).await, edits_before, "mid-stroke ticks are no edits");
    dispatch(&mut a, LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: None, u: None, v: None, x: None, y: None, phase: Some("commit".into()), reason: None })).await;
    let painted = pixels(&a);
    assert_ne!(painted, before, "the stroke changed pixels");
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "the whole stroke commits as one document edit");
    let row = last_row(&mut a).await;
    let transaction = row.transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert_eq!(transaction.tool, "s.lowpoly.lowpoly@1/*#editor#paint", "the paint tool authored it");
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), format!("Paint a stroke of 2 dabs on layer 0 of \"{object_id}\""));
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(pixels(&a), before, "undo restores the exact pre-stroke pixels");
    act(&mut a, "redo", serde_json::json!({})).await;
    assert_eq!(pixels(&a), painted, "redo repaints the stroke");
}

/// 🧯️ A host abort drops the open stroke with zero trace: no edit, and the next click paints only its own dab.
#[semio_framework_async_macros::async_test]
async fn an_aborted_stroke_leaves_zero_trace() {
    let mut a = app().await;
    let object_id = a.snapshot().expect("projection").objects[0].id.clone();
    let before = pixels(&a);
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, at(&object_id, 0.3, Some("stream"))).await;
    dispatch(&mut a, at(&object_id, 0.35, Some("stream"))).await;
    dispatch(&mut a, LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: None, u: None, v: None, x: None, y: None, phase: Some("abort".into()), reason: Some("blur".into()) })).await;
    assert_eq!(pixels(&a), before, "an aborted stroke paints nothing");
    assert_eq!(committed_edits(&mut a).await, edits_before, "an aborted stroke is no edit");
    dispatch(&mut a, at(&object_id, 0.7, None)).await;
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "a click is one one-shot edit");
    let row = last_row(&mut a).await;
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), format!("Paint a stroke of 1 dab on layer 0 of \"{object_id}\""), "the aborted dabs never reach a later gesture");
}

/// 🖼️ The UV canvas strokes through the same tool: a press opens the stroke, a move adds its samples, the release
/// commits ONE edit; a move with no open stroke leaves nothing.
#[semio_framework_async_macros::async_test]
async fn a_uv_canvas_stroke_is_one_edit_and_a_stray_move_is_nothing() {
    let mut a = app().await;
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, LowpolyCommand::CanvasPointerMove(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_move::CanvasPointerMove { object_id: None, u: None, v: None, x: Some(10.0), y: Some(10.0), samples: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "a move without a press is nothing");
    dispatch(&mut a, LowpolyCommand::CanvasPointerDown(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_down::CanvasPointerDown { object_id: None, u: None, v: None, x: Some(0.0), y: Some(0.0) })).await;
    dispatch(&mut a, LowpolyCommand::CanvasPointerMove(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_move::CanvasPointerMove { object_id: None, u: None, v: None, x: Some(20.0), y: Some(0.0), samples: Some(vec![[10.0, 0.0], [20.0, 0.0]]) })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "mid-stroke canvas moves are no edits");
    dispatch(&mut a, LowpolyCommand::CanvasPointerUp(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_up::CanvasPointerUp { cancelled: Some(false), shift: None, ctrl: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "the release commits one edit");
    let row = last_row(&mut a).await;
    assert!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string().starts_with("Paint a stroke of 3 dabs"), "the press dab and both samples: {:?}", row.label);
}

#[semio_framework_async_macros::async_test]
async fn eyedropper_updates_paint_color_without_operations() {
    let mut a = app().await;
    let before = a.snapshot().expect("projection");
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, LowpolyCommand::PaintSample(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_sample::PaintSample { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None })).await;
    assert_eq!(a.snapshot().expect("projection"), before, "sampling a colour edits nothing");
    assert_eq!(committed_edits(&mut a).await, edits_before, "sampling a colour commits no document edit");
}

fn paint_context(transient: semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyTransient) -> semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<semio_s_artifact_lowpoly_lowpoly_editor::LowpolyPlayApp>> {
    semio_plugin::app::ArtifactOwnedToolJobContext::new(7, None, [17; 32], 0, 0, semio_plugin::app::ArtifactOwnedToolJobSnapshots {
        children: std::sync::Arc::new(semio_plugin::ChildContentView::EMPTY),
        draft: std::sync::Arc::new(semio_plugin::NoDraft::default()),
        transient: std::sync::Arc::new(transient),
        window_config: None,
        window_transient: None,
    })
}

#[semio_framework_async_macros::async_test]
async fn terminal_paint_phase_settles_after_switching_to_eyedropper() {
    use semio_plugin::retained_command::ArtifactCommandWorkStep;
    use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
    use semio_s_artifact_lowpoly_lowpoly_editor::lowpoly_paint_step;
    use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::{LowpolyTransient, LowpolyTransientMutation};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/terminal.json")).unwrap();
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot();
    let point = [(fixture["point"][0].as_f64().unwrap() as f32, fixture["point"][1].as_f64().unwrap() as f32)];
    let operation = semio_plugin::AppOperationContext { app_instance_id: 7, parent_document_id: "paint-terminal-test".into(), operation_id: 11, generation: 13, canonical_base_revision: [17; 32], retained: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance, authoring_seed: "paint-terminal-test".into() };
    for case in fixture["cases"].as_array().unwrap() {
        let brush = LowpolyConfig { paint_utility: fixture["initialUtility"].as_str().unwrap().into(), ..Default::default() };
        let started = lowpoly_paint_step(Some("stream"), None, None, &point, true, false, &snapshot, &brush, &paint_context(LowpolyTransient::default()), &operation).unwrap();
        let ArtifactCommandWorkStep::CompleteWithEphemeral { emit, mut ephemeral } = started else { panic!("press opens a retained gesture") };
        assert!(emit.artifact_mutations.is_empty());
        let LowpolyTransientMutation::Snapshot { transient } = ephemeral.transient.remove(0);
        assert!(transient.paint("").is_some());
        let sampled = LowpolyConfig { paint_utility: fixture["terminalUtility"].as_str().unwrap().into(), ..brush };
        let terminal = lowpoly_paint_step(case["phase"].as_str(), case["reason"].as_str(), None, &point, false, false, &snapshot, &sampled, &paint_context(transient), &operation).unwrap();
        let ArtifactCommandWorkStep::CompleteWithEphemeral { emit, mut ephemeral } = terminal else { panic!("terminal phase closes the retained gesture") };
        let LowpolyTransientMutation::Snapshot { transient } = ephemeral.transient.remove(0);
        assert!(transient.paint("").is_none());
        assert_eq!(emit.artifact_mutations.len(), case["mutations"].as_u64().unwrap() as usize);
        assert_eq!(emit.config_mutations.len(), case["samples"].as_u64().unwrap() as usize);
        if let Some(semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation::ApplyPaintStroke(stroke)) = emit.artifact_mutations.first() {
            assert_eq!(stroke.points.len(), 1, "terminal eyedropper coordinates do not add a brush dab");
        }
    }
}

fn layer_op(op: &str, index: u32, value: Option<&str>) -> LowpolyCommand {
    LowpolyCommand::PaintLayer(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_layer::PaintLayer { object_id: None, op: op.into(), index: Some(index), value_json: value.map(str::to_string) })
}

fn stack(a: &LowpolyApp) -> Vec<(String, String, f32)> {
    a.snapshot().expect("projection").objects[0].paint_layers.iter().map(|layer| (layer.name.clone(), layer.blend_mode.clone(), layer.opacity)).collect()
}

/// 🗂️ The layer stack is edited through `paintLayer`: duplicate, rename, blend, opacity, move, merge and delete.
#[semio_framework_async_macros::async_test]
async fn the_layer_stack_is_editable() {
    let mut a = app().await;
    let base = stack(&a)[0].0.clone();
    dispatch(&mut a, layer_op("duplicate", 0, None)).await;
    dispatch(&mut a, layer_op("rename", 1, Some("\"Shade\""))).await;
    dispatch(&mut a, layer_op("blend", 1, Some("\"multiply\""))).await;
    dispatch(&mut a, layer_op("opacity", 1, Some("0.5"))).await;
    assert_eq!(stack(&a)[1], ("Shade".to_string(), "multiply".to_string(), 0.5));
    dispatch(&mut a, layer_op("move", 1, Some("0"))).await;
    assert_eq!(stack(&a)[0].0, "Shade");
    assert_eq!(stack(&a)[1].0, base);
    dispatch(&mut a, layer_op("mergeDown", 1, None)).await;
    assert_eq!(stack(&a).len(), 1);
    dispatch(&mut a, layer_op("duplicate", 0, None)).await;
    dispatch(&mut a, layer_op("delete", 1, None)).await;
    assert_eq!(stack(&a).len(), 1);
}

/// 🗂️ Duplicate and move are their own mutations: one edit each, the copy directly above its source, undone exactly.
#[semio_framework_async_macros::async_test]
async fn duplicating_and_moving_a_layer_are_one_edit_each_and_undo_exactly() {
    let layer_op = |op: &str, index: u32, value: Option<&str>| LowpolyCommand::PaintLayer(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_layer::PaintLayer { object_id: None, op: op.into(), index: Some(index), value_json: value.map(str::to_string) });
    let names = |a: &LowpolyApp| a.snapshot().expect("projection").objects[0].paint_layers.iter().map(|layer| layer.name.clone()).collect::<Vec<_>>();
    let mut a = app().await;
    let original = names(&a);
    let edits = committed_edits(&mut a).await;
    dispatch(&mut a, layer_op("duplicate", 0, None)).await;
    let copied = names(&a);
    assert_eq!(copied[1], format!("{} 2", original[0]));
    assert_eq!(committed_edits(&mut a).await, edits + 1);
    dispatch(&mut a, layer_op("move", 1, Some("0"))).await;
    assert_eq!(names(&a)[0], copied[1]);
    assert_eq!(committed_edits(&mut a).await, edits + 2);
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(names(&a), copied);
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(names(&a), original);
}

/// 🫳️ A layer row dropped before or after another one lands on that side of it, as one `reorder-paint-layer`; a drop beside
/// itself changes nothing. The arguments are the host's: the dragged row's payload, the target row and the edge.
#[semio_framework_async_macros::async_test]
async fn a_dropped_layer_row_lands_beside_the_target() {
    let names = |a: &LowpolyApp| a.snapshot().expect("projection").objects[0].paint_layers.iter().map(|layer| layer.name.clone()).collect::<Vec<_>>();
    let mut a = app().await;
    for name in ["B", "C"] {
        dispatch(&mut a, LowpolyCommand::AddPaintLayer(semio_s_artifact_lowpoly_lowpoly_commands::paint::add_paint_layer::AddPaintLayer { object_id: None, name: Some(name.into()) })).await;
    }
    let first = names(&a)[0].clone();
    for (index, target, position, expected) in [(0, 2, "after", ["B", "C", first.as_str()]), (2, 0, "before", [first.as_str(), "B", "C"]), (2, 0, "after", [first.as_str(), "C", "B"]), (1, 2, "before", [first.as_str(), "C", "B"])] {
        act(&mut a, "paintLayer", serde_json::json!({ "op": "drop", "index": index, "targetId": format!("lowpoly-layer:{target}"), "dropPosition": position })).await;
        assert_eq!(names(&a), expected, "drag {index} {position} {target}");
    }
}
