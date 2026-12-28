//! 🌊️ The streamed brush gesture end to end through the registry-backed app and its retained route: stream ticks carry
//! new samples into the Composite window's paint tool and never touch the document or its history; the release commits
//! ONE row stamped with the paint tool's `TransactionRef` holding ONE leaf of every sample, exactly the one-shot stroke of
//! the same samples; a host fact ends an open stroke with zero trace, and a late tick of a closed press is dropped.

use semio_s_artifact_raster_raster_editor::config::RasterConfig;
use crate::fill_tool_transactions::{blank_layer, document_rows, retire};
use crate::unit_tests::context::{app, dispatch, history, raster_view_state, RasterAppFixture};
use semio_s_artifact_raster_raster_editor::*;
use semio_s_artifact_raster_raster_editor::commands::paint_stroke::{paint_stroke_leaf, PaintStroke, RASTER_PAINT_TOOL_ID};
use semio_s_artifact_raster_raster_mutations::text::apply_raster_mutation;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint;
use semio_plugin::PluginApp;

fn press(layer: &str, phase: Option<&str>, gesture: &str, xs: &[f64], ys: &[f64]) -> RasterCommand {
    RasterCommand::PaintStroke(PaintStroke { ps: None, layer_id: layer.into(), tool: "brush".into(), xs: xs.to_vec(), ys: ys.to_vec(), phase: phase.map(str::to_string), reason: None, press: Some(gesture.into()) })
}

/// 📨️ The host forwarding `kind` for the Composite test window.
async fn host_event(app: &mut RasterAppFixture, kind: &str) {
    let under = semio_plugin::ActionMeta { view_state: Some(semio_plugin::artifact_app_laws::receive_view_fixture(raster_view_state(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock())), ..semio_plugin::artifact_app_laws::meta("local") };
    let window = raster_view_state().window_id.expect("the composite test window");
    let args = semio_framework_value::DslValue::from(&serde_json::json!({ "windowId": window, "kind": kind }));
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::HOST_EVENT_ACTION_ID, Some(args.clone()), &under, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("hostEvent {kind}: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.unwrap_or_else(|fault| panic!("hostEvent {kind} settles: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("hostEvent {kind} answer settles: {fault:?}"));
}

#[semio_framework_async_macros::async_test]
async fn a_streamed_stroke_is_one_row_holding_every_sample_and_its_ticks_never_touch_the_document() {
    let mut app = app().await;
    let layer = blank_layer(&mut app).await;
    let base = app.snapshot().expect("the base the stroke lands on");
    let rows_before = document_rows(&mut app).await.len();
    dispatch(&mut app, press(&layer, Some("stream"), "press-1", &[0.5, 1.5], &[0.5, 0.5])).await;
    dispatch(&mut app, press(&layer, Some("stream"), "press-1", &[2.5], &[1.5])).await;
    assert_eq!(document_rows(&mut app).await.len(), rows_before, "stream ticks are never history");
    let streaming = app.snapshot().expect("the committed head while streaming");
    assert_eq!(streaming, base, "a tick never touches the committed document");
    dispatch(&mut app, press(&layer, Some("commit"), "press-1", &[3.5], &[2.5])).await;
    let rows = document_rows(&mut app).await;
    assert_eq!(rows.len(), rows_before + 1, "the stroke is ONE row");
    let row = rows.last().expect("the stroke row");
    assert_eq!(row.transaction.as_ref().map(|transaction| transaction.tool.as_str()), Some(RASTER_PAINT_TOOL_ID));
    assert_eq!(row.mutations.len(), 1);
    let once = paint_stroke_leaf(&PaintStroke { ps: None, layer_id: layer.clone(), tool: "brush".into(), xs: vec![0.5, 1.5, 2.5, 3.5], ys: vec![0.5, 0.5, 1.5, 2.5], phase: None, reason: None, press: None }, &base, &RasterConfig::default()).expect("the whole stroke paints");
    let fresh = apply_raster_mutation(&base, &once).expect("the one-shot stroke applies on its base");
    let head = app.snapshot().expect("the committed head");
    assert_eq!(head, fresh, "the streamed stroke is the one-shot stroke of every streamed sample");
    dispatch(&mut app, press(&layer, Some("stream"), "press-1", &[0.5], &[2.5])).await;
    dispatch(&mut app, press(&layer, Some("commit"), "press-1", &[1.5], &[2.5])).await;
    assert_eq!(document_rows(&mut app).await.len(), rows_before + 1, "a late tick of the committed press is dropped");
    for snapshot in [base, streaming, fresh, head] {
        retire(snapshot);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_host_fact_ends_the_open_stroke_with_zero_trace() {
    let mut app = app().await;
    let layer = blank_layer(&mut app).await;
    let base = app.snapshot().expect("the base");
    let rows_before = document_rows(&mut app).await.len();
    dispatch(&mut app, press(&layer, Some("stream"), "press-2", &[0.5, 1.5], &[0.5, 0.5])).await;
    host_event(&mut app, "blur").await;
    dispatch(&mut app, press(&layer, Some("commit"), "press-2", &[2.5], &[0.5])).await;
    assert_eq!(document_rows(&mut app).await.len(), rows_before, "the blurred stroke and its late release leave no row");
    let head = app.snapshot().expect("the head");
    assert_eq!(head, base, "the blurred stroke leaves the document untouched");
    dispatch(&mut app, press(&layer, Some("stream"), "press-3", &[0.5], &[0.5])).await;
    dispatch(&mut app, press(&layer, Some("commit"), "press-3", &[1.5], &[0.5])).await;
    assert_eq!(document_rows(&mut app).await.len(), rows_before + 1, "the next press paints again");
    for snapshot in [base, head] {
        retire(snapshot);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_base_move_without_a_composite_window_leaves_no_stroke_or_fault() {
    let mut app = app().await;
    let base = app.snapshot().expect("the base");
    let rows = document_rows(&mut app).await.len();
    let command = RasterCommand::PaintStroke(PaintStroke { phase: Some("refresh".into()), reason: Some("baseMoved".into()), ..Default::default() });
    let meta = semio_plugin::artifact_app_laws::meta("local");
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, raster_mounted_owner_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("base move admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("base move settles without a window");
    let head = app.snapshot().expect("the head");
    assert_eq!(head, base);
    assert_eq!(document_rows(&mut app).await.len(), rows);
    retire(base);
    retire(head);
}

/// 🐍️ Sample `index` of the shared long-stroke serpentine, 64 pixels wide.
fn serpentine(index: usize) -> (f64, f64) {
    let (row, column) = (index / 64, index % 64);
    ((if row % 2 == 0 { column } else { 63 - column }) as f64 + 0.5, row as f64 + 0.5)
}

/// 🌊️ Streams the serpentine samples `range` of the press `gesture` as one tick of `phase`.
async fn serpentine_tick(app: &mut RasterAppFixture, layer: &str, phase: &str, gesture: &str, range: std::ops::Range<usize>) {
    let (xs, ys): (Vec<f64>, Vec<f64>) = range.map(serpentine).unzip();
    dispatch(app, press(layer, Some(phase), gesture, &xs, &ys)).await;
}

#[semio_framework_async_macros::async_test]
async fn a_stroke_past_the_chunk_size_is_one_leaf_holding_every_sample() {
    let mut app = app().await;
    let layer = blank_layer(&mut app).await;
    let base = app.snapshot().expect("the base");
    let rows_before = document_rows(&mut app).await.len();
    serpentine_tick(&mut app, &layer, "stream", "press-long", 0..1000).await;
    serpentine_tick(&mut app, &layer, "stream", "press-long", 1000..2090).await;
    serpentine_tick(&mut app, &layer, "commit", "press-long", 2090..2100).await;
    let rows = document_rows(&mut app).await;
    assert_eq!(rows.len(), rows_before + 1, "the long stroke is ONE row");
    assert_eq!(rows.last().expect("the stroke row").mutations.len(), 1, "one leaf");
    let (xs, ys): (Vec<f64>, Vec<f64>) = (0..2048).map(serpentine).unzip();
    let mut whole = paint_stroke_leaf(&PaintStroke { ps: None, layer_id: layer.clone(), tool: "brush".into(), xs, ys, phase: None, reason: None, press: None }, &base, &RasterConfig::default()).expect("a leaf paints");
    let RasterMutation::PaintStroke(leaf) = &mut whole else { unreachable!() };
    leaf.points.extend((2048..2100).map(|index| { let (x, y) = serpentine(index); RasterStrokePoint { pressure: 255, x, y } }));
    let expected = apply_raster_mutation(&base, &whole).expect("the leaf applies");
    let head = app.snapshot().expect("the committed head");
    assert_eq!(head, expected, "every sample is painted");
    history(&mut app, "undo").await;
    let undone = app.snapshot().expect("the undone head");
    assert_eq!(undone, base, "one undo takes the whole stroke back");
    for snapshot in [base, expected, head, undone] {
        retire(snapshot);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_cancel_of_a_long_stroke_leaves_zero_trace() {
    let mut app = app().await;
    let layer = blank_layer(&mut app).await;
    let base = app.snapshot().expect("the base");
    let rows_before = document_rows(&mut app).await.len();
    serpentine_tick(&mut app, &layer, "stream", "press-long", 0..1000).await;
    serpentine_tick(&mut app, &layer, "stream", "press-long", 1000..2090).await;
    host_event(&mut app, "blur").await;
    let head = app.snapshot().expect("the head");
    assert_eq!(head, base);
    assert_eq!(document_rows(&mut app).await.len(), rows_before);
    for snapshot in [base, head] {
        retire(snapshot);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_document_takes_other_edits_and_a_keyboard_stamp_while_a_long_stroke_is_open() {
    let mut app = app().await;
    let layer = blank_layer(&mut app).await;
    serpentine_tick(&mut app, &layer, "stream", "press-long", 0..1000).await;
    serpentine_tick(&mut app, &layer, "stream", "press-long", 1000..2090).await;
    let rows_before = document_rows(&mut app).await.len();
    let other = blank_layer(&mut app).await;
    let after_edit = document_rows(&mut app).await.len();
    assert!(after_edit > rows_before, "another edit is not held back by the open stroke");
    dispatch(&mut app, RasterCommand::PaintStroke(PaintStroke { ps: None, layer_id: other.clone(), tool: "brush".into(), xs: vec![0.5], ys: vec![0.5], phase: None, reason: None, press: None })).await;
    assert_eq!(document_rows(&mut app).await.len(), after_edit + 1, "a keyboard stamp commits mid-stroke");
}
