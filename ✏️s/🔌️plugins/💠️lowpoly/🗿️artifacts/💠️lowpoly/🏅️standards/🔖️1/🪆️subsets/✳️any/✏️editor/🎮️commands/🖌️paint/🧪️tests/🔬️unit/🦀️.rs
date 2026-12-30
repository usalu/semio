//! 🖌️ Laws of the lowpoly paint tool: a press-drag-release is ONE `ToolTransaction` holding ONE `apply-paint-stroke`
//! whose dabs grew tick by tick — nothing reaches the document mid-stroke, the release commits one edit and one history
//! row stamped with the paint tool's `TransactionRef` and labelled from the leaf; a host abort leaves zero trace; a
//! click is a one-shot of one dab; the UV canvas strokes through the same tool; the eyedropper only samples.

#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{act, act_in_view, action_meta, app, command, committed_edits, dispatch, dispatch_with_tool, LowpolyApp};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;
use semio_plugin::PluginApp;

fn pixels(a: &LowpolyApp) -> Vec<u8> {
    a.snapshot().expect("projection").objects[0].paint_layers[0].materialized_pixels(256).expect("canonical paint layer")
}

fn at(object_id: &str, u: f32, phase: Option<&str>) -> LowpolyCommand {
    LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: Some(object_id.into()), u: Some(u), v: Some(0.5), x: None, y: None, samples: None, phase: phase.map(str::to_string), reason: None })
}

#[semio_framework_async_macros::async_test]
async fn dabs_sent_together_paint_what_they_paint_one_by_one() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧺️batched-dabs/🔣️.json")).expect("dabs");
    let samples: Vec<[f32; 2]> = serde_json::from_value(case["samples"].clone()).expect("samples");
    let mut painted = Vec::new();
    for batches in [vec![samples.clone()], samples.iter().map(|sample| vec![*sample]).collect::<Vec<_>>()] {
        let mut a = app().await;
        let object_id = a.snapshot().expect("projection").objects[0].id.clone();
        let blank = pixels(&a);
        let stroke = |samples: Option<Vec<[f32; 2]>>, phase: &str| LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: Some(object_id.clone()), u: None, v: None, x: None, y: None, samples, phase: Some(phase.into()), reason: None });
        for batch in batches {
            dispatch_with_tool(&mut a, stroke(Some(batch), "stream"), "brush").await;
        }
        dispatch_with_tool(&mut a, stroke(None, "commit"), "brush").await;
        assert_ne!(pixels(&a), blank);
        assert_eq!(last_row(&mut a).await.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), case["label"].as_str().expect("label"));
        painted.push(pixels(&a));
    }
    assert!(painted[0] == painted[1], "a batch and single dabs paint the same texels");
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
    dispatch_with_tool(&mut a, at(&object_id, 0.5, Some("stream")), "brush").await;
    dispatch_with_tool(&mut a, at(&object_id, 0.52, Some("stream")), "brush").await;
    assert_eq!(pixels(&a), before, "mid-stroke ticks commit nothing to the document");
    assert_eq!(committed_edits(&mut a).await, edits_before, "mid-stroke ticks are no edits");
    dispatch_with_tool(&mut a, LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: None, u: None, v: None, x: None, y: None, samples: None, phase: Some("commit".into()), reason: None }), "brush").await;
    let painted = pixels(&a);
    assert_ne!(painted, before, "the stroke changed pixels");
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "the whole stroke commits as one document edit");
    let row = last_row(&mut a).await;
    let transaction = row.transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert_eq!(transaction.tool, "s.lowpoly.lowpoly@1/*#editor#paint", "the paint tool authored it");
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), "Paint a stroke of 2 dabs on layer 0");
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
    dispatch_with_tool(&mut a, at(&object_id, 0.3, Some("stream")), "brush").await;
    dispatch_with_tool(&mut a, at(&object_id, 0.35, Some("stream")), "brush").await;
    dispatch_with_tool(&mut a, LowpolyCommand::PaintAt(semio_s_artifact_lowpoly_lowpoly_commands::paint::paint_at::PaintAt { object_id: None, u: None, v: None, x: None, y: None, samples: None, phase: Some("abort".into()), reason: Some("blur".into()) }), "brush").await;
    assert_eq!(pixels(&a), before, "an aborted stroke paints nothing");
    assert_eq!(committed_edits(&mut a).await, edits_before, "an aborted stroke is no edit");
    dispatch_with_tool(&mut a, at(&object_id, 0.7, None), "brush").await;
    assert_eq!(committed_edits(&mut a).await, edits_before + 1, "a click is one one-shot edit");
    let row = last_row(&mut a).await;
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string(), "Paint a stroke of 1 dab on layer 0", "the aborted dabs never reach a later gesture");
}

/// 🖼️ The UV canvas strokes through the same tool: a press opens the stroke, a move adds its samples, the release
/// commits ONE edit; a move or release with no open stroke leaves nothing.
#[semio_framework_async_macros::async_test]
async fn a_uv_canvas_stroke_is_one_edit_and_a_stray_move_is_nothing() {
    let mut a = app().await;
    let edits_before = committed_edits(&mut a).await;
    dispatch(&mut a, LowpolyCommand::CanvasPointerMove(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_move::CanvasPointerMove { object_id: None, u: None, v: None, x: Some(10.0), y: Some(10.0), samples: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "a move without a press is nothing");
    dispatch(&mut a, LowpolyCommand::CanvasPointerDown(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_down::CanvasPointerDown { object_id: None, u: None, v: None, x: Some(0.0), y: Some(0.0), shift: None })).await;
    dispatch(&mut a, LowpolyCommand::CanvasPointerUp(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_up::CanvasPointerUp { cancelled: Some(false), shift: None, ctrl: None })).await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "a press without an active tool is nothing");
    dispatch_with_tool(&mut a, LowpolyCommand::CanvasPointerDown(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_down::CanvasPointerDown { object_id: None, u: None, v: None, x: Some(0.0), y: Some(0.0), shift: None }), "brush").await;
    dispatch_with_tool(&mut a, LowpolyCommand::CanvasPointerMove(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_move::CanvasPointerMove { object_id: None, u: None, v: None, x: Some(20.0), y: Some(0.0), samples: Some(vec![[10.0, 0.0], [20.0, 0.0]]) }), "brush").await;
    assert_eq!(committed_edits(&mut a).await, edits_before, "mid-stroke canvas moves are no edits");
    dispatch_with_tool(&mut a, LowpolyCommand::CanvasPointerUp(semio_s_artifact_lowpoly_lowpoly_commands::paint::canvas_pointer_up::CanvasPointerUp { cancelled: Some(false), shift: None, ctrl: None }), "brush").await;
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

fn paint_context(transient: semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyTransient, tool: &str) -> semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<semio_s_artifact_lowpoly_lowpoly_editor::LowpolyPlayApp>> {
    let mut context = semio_plugin::app::ArtifactOwnedToolJobContext::new(7, None, [17; 32], 0, 0, semio_plugin::app::ArtifactOwnedToolJobSnapshots {
        children: std::sync::Arc::new(semio_plugin::ChildContentView::EMPTY),
        draft: std::sync::Arc::new(semio_plugin::NoDraft::default()),
        transient: std::sync::Arc::new(transient),
        window_config: None,
        window_transient: None,
    });
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.active_tool_id = Some(tool.into());
    context.view_state = Some(std::sync::Arc::new(view));
    context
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
        let config = LowpolyConfig::default();
        let context = paint_context(LowpolyTransient::default(), fixture["initialTool"].as_str().unwrap());
        let started = lowpoly_paint_step(Some("stream"), None, None, &point, true, false, &snapshot, &config, &context, &operation).unwrap();
        assert!(context.forfeit_unissued());
        let ArtifactCommandWorkStep::CompleteWithEphemeral { emit, mut ephemeral } = started else { panic!("press opens a retained gesture") };
        assert!(emit.artifact_mutations.is_empty());
        let LowpolyTransientMutation::Snapshot { transient } = ephemeral.transient.remove(0);
        assert!(transient.paint("").is_some());
        let context = paint_context(transient, fixture["terminalTool"].as_str().unwrap());
        let terminal = lowpoly_paint_step(case["phase"].as_str(), case["reason"].as_str(), None, &point, false, false, &snapshot, &config, &context, &operation).unwrap();
        assert!(context.forfeit_unissued());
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
        command(&mut a, "paintLayer", serde_json::json!({ "op": "drop", "index": index, "targetId": format!("lowpoly-layer:{target}"), "dropPosition": position })).await;
        assert_eq!(names(&a), expected, "drag {index} {position} {target}");
    }
}

async fn fill_bucket(app: &mut LowpolyApp) {
    let mut meta = action_meta();
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_tool_id = Some("fill".into());
    act_in_view(app, "fillBucket", serde_json::json!({ "u": 0.5, "v": 0.5 }), &meta).await;
}

/// 🎨️ `paintColor` takes a hex code into the tool setting without an edit, and the next fill uses it.
#[semio_framework_async_macros::async_test]
async fn a_hex_code_chooses_the_paint_colour() {
    let mut a = app().await;
    let edits = committed_edits(&mut a).await;
    command(&mut a, "paintColor", serde_json::json!({ "value": "#1E88E5" })).await;
    assert_eq!(committed_edits(&mut a).await, edits);
    fill_bucket(&mut a).await;
    assert!(pixels(&a).chunks_exact(4).any(|pixel| pixel == [30, 136, 229, 255]));
}

/// 🔲️ `resizePaintTexture` is one edit that resamples the object's layers, undone exactly; an unoffered side is no edit.
#[semio_framework_async_macros::async_test]
async fn resizing_the_texture_is_one_undoable_edit() {
    let mut a = app().await;
    fill_bucket(&mut a).await;
    let before = a.snapshot().expect("projection").objects[0].clone();
    let edits = committed_edits(&mut a).await;
    command(&mut a, "resizePaintTexture", serde_json::json!({ "value": "128" })).await;
    let resized = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!(resized.texture_side(), 128);
    assert!(resized.paint_layers.iter().all(|layer| layer.pixels.is_empty() || layer.pixels.len() == 128 * 128 * 4));
    assert_eq!(committed_edits(&mut a).await, edits + 1);
    act(&mut a, "undo", serde_json::json!({})).await;
    assert_eq!(a.snapshot().expect("projection").objects[0].paint_layers, before.paint_layers);
}

/// ⌨️ Brush size keys and the Shift line against the independent Python oracle's cases (`🧫️fixtures/brush.json`).
#[test]
fn brush_size_keys_and_straight_lines_match_the_oracle() {
    use semio_s_artifact_lowpoly_lowpoly_commands::paint::{stepped_brush_size, straight_line};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/brush.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap() as f32;
    for case in fixture["sizes"].as_array().unwrap() {
        assert_eq!(stepped_brush_size(number(&case["size"]), case["steps"].as_i64().unwrap() as i32), number(&case["expected"]), "{case}");
    }
    for case in fixture["lines"].as_array().unwrap() {
        let point = |value: &serde_json::Value| (number(&value[0]), number(&value[1]));
        let held = straight_line(point(&case["from"]), point(&case["to"]));
        let expected = case["expected"].as_array().unwrap();
        assert_eq!(held.len(), expected.len(), "{case}");
        assert!(held.iter().zip(expected).all(|(left, right)| { let right = point(right); (left.0 - right.0).abs() < 1e-5 && (left.1 - right.1).abs() < 1e-5 }), "{case}");
    }
}

/// 🖼️ A PNG opened through the shell becomes a new top layer holding the pixels the Pillow oracle places, as one edit.
#[semio_framework_async_macros::async_test]
async fn an_imported_png_is_a_new_layer_fitted_into_the_texture() {
    use base64_codec::base64_standard_decode;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧬️schema/🎨️texture/🧪️tests/📏️resample/🔣️.json")).unwrap();
    let case = fixture["place"].as_array().unwrap().iter().find(|case| case["side"] == 64).unwrap();
    let mut a = app().await;
    command(&mut a, "resizePaintTexture", serde_json::json!({ "value": "64" })).await;
    let (layers, edits) = (a.snapshot().expect("projection").objects[0].paint_layers.len(), committed_edits(&mut a).await);
    command(&mut a, "importPaintTexture", serde_json::json!({ "name": "stamp.png", "payload": format!("data:image/png;base64,{}", case["png"].as_str().unwrap()) })).await;
    let object = a.snapshot().expect("projection").objects[0].clone();
    assert_eq!(object.paint_layers.len(), layers + 1);
    assert_eq!(object.paint_layers[layers].name, "stamp");
    assert_eq!(object.paint_layers[layers].pixels, base64_standard_decode(case["expected"].as_str().unwrap().as_bytes()).unwrap());
    assert_eq!(committed_edits(&mut a).await, edits + 1);
}

/// 📤️ The exported PNG holds the layers composed over white, as the Pillow oracle flattens them.
#[semio_framework_async_macros::async_test]
async fn an_exported_texture_is_the_composed_png() {
    use base64_codec::base64_standard_decode;
    use semio_s_artifact_lowpoly_lowpoly_commands::paint::export_paint_texture::texture_file;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧬️schema/🎨️texture/🧪️tests/📏️resample/🔣️.json")).unwrap();
    let case = fixture["place"].as_array().unwrap().iter().find(|case| case["side"] == 64).unwrap();
    let decoded = |key: &str| base64_standard_decode(case[key].as_str().unwrap().as_bytes()).unwrap();
    let a = app().await;
    let mut object = a.snapshot().expect("projection").objects[0].clone();
    object.texture_size = Some(64);
    object.paint_layers.truncate(1);
    object.paint_layers[0].pixels = decoded("expected");
    let file = texture_file(&object).expect("png");
    assert!(file.name.ends_with(".png"));
    let image = semio_framework_pixels::decode_png(&file.bytes).expect("a readable png");
    assert_eq!((image.width, image.height), (64, 64));
    assert!(image.pixels.iter().zip(decoded("flattened")).all(|(held, expected)| held.abs_diff(expected) <= 1));
}

/// ⌨️ Each paint utility has its own Shift chord.
#[test]
fn every_paint_tool_has_its_own_keys() {
    let bindings = semio_s_artifact_lowpoly_lowpoly_editor::create_lowpoly_app().keybindings;
    for (keys, utility) in [("shift+b", "brush"), ("shift+e", "eraser"), ("shift+i", "eyedropper"), ("shift+k", "fill")] {
        let bound: Vec<_> = bindings.iter().filter(|binding| binding.keys == keys).map(|binding| format!("{} {:?}", binding.action.action, binding.action.args)).collect();
        assert_eq!(bound.len(), 1, "{keys}");
        assert!(bound[0].contains("setActiveTool") && bound[0].contains(utility), "{keys}: {bound:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn no_selected_tool_does_not_open_a_paint_gesture() {
    let mut a = app().await;
    let object = a.snapshot().expect("projection").objects[0].id.clone();
    let before = pixels(&a);
    let edits = committed_edits(&mut a).await;
    dispatch(&mut a, at(&object, 0.3, Some("stream"))).await;
    dispatch(&mut a, at(&object, 0.4, Some("commit"))).await;
    assert_eq!(pixels(&a), before);
    assert_eq!(committed_edits(&mut a).await, edits);
}
