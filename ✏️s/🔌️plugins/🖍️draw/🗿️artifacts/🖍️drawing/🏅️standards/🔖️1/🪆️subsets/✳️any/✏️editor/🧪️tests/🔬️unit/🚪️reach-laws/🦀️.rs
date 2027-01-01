//! 🚪️ Drawing user functions reached through the app: every command dispatched on its own, as the host sends it, the
//! effects the host answers relayed, and the outcome read from the document.

use super::*;
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN;
use semio_s_artifact_draw_drawing_editor_interaction::panels::{catalogue, layers, properties};
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::{selection_actions::{menu_groups, SelectionActionEligibility}, DRAWING_PLAY_BODY_PROPERTIES};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, DrawingImageBody, PathSegment};

const SIZE: [f64; 2] = [800.0, 600.0];

#[derive(Clone, Copy, Default)]
struct Held {
    shift: bool,
    alt: bool,
    ctrl: bool,
    space: bool,
}

const PLAIN: Held = Held { shift: false, alt: false, ctrl: false, space: false };
const CTRL: Held = Held { shift: false, alt: false, ctrl: true, space: false };
const ALT: Held = Held { shift: false, alt: true, ctrl: true, space: false };

fn screen([x, y]: [f64; 2]) -> [f64; 2] {
    [x + SIZE[0] / 2.0, y + SIZE[1] / 2.0]
}

/// 🧑‍🎨️ One canvas window of a mounted drawing, driven like the host drives it.
struct Board {
    app: DrawingAppFixture,
    meta: semio_plugin::ActionMeta,
    effects: Vec<Effect>,
}

impl Board {
    async fn open(document: DrawingSnapshot) -> Board {
        let (mut app, meta) = inline_selection_app().await;
        load_drawing_fixture(&mut app, &document).await;
        let mut board = Board { app, meta, effects: Vec::new() };
        board.arm("selectDirect");
        board.send(DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } })).await;
        board
    }

    fn arm(&mut self, utility: &str) {
        let view = std::sync::Arc::make_mut(self.meta.view_state.as_mut().expect("canvas view"));
        let authoring = semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&utility);
        view.active_utility_id = (!authoring).then(|| utility.into());
        view.active_tool_id = authoring.then(|| utility.into());
    }

    async fn send(&mut self, command: DrawingCommand) {
        let (_, receipt) = settled(&mut self.app, command, &self.meta).await;
        self.answer(receipt.effects).await;
    }

    async fn answer(&mut self, effects: Vec<Effect>) {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let mut open: std::collections::VecDeque<Effect> = effects.into();
        for _ in 0..512 {
            let Some(effect) = open.pop_front() else { return };
            self.effects.push(effect.clone());
            let (action, args) = match effect {
                Effect::SetActiveUtility { utility_id, .. } => {
                    self.arm(&utility_id);
                    continue;
                }
                Effect::SetActiveTool { tool_id } => {
                    std::sync::Arc::make_mut(self.meta.view_state.as_mut().expect("canvas view")).active_tool_id = (!tool_id.is_empty()).then_some(tool_id);
                    continue;
                }
                Effect::DispatchAction { action, args, .. } if action == "erasePaths" || action == "canvasPointerDown" => (action, args),
                Effect::ReplayShellCommand { action_id, args, .. } if action_id == "erasePaths" || action_id == "canvasPointerDown" => (action_id, args),
                _ => continue,
            };
            settle_drawing_geometry(&mut self.app, self.meta.view_state.as_deref()).await;
            let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut self.app.0, &action, args, &self.meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), self.app.1.cx(), close.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
            semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut self.app.0, admitted, self.app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} settles: {fault:?}"));
            let receipt = artifact_laws::settle_registered_typed_operation(&mut self.app.0, self.meta.instance_id, close, &mut semio_plugin::artifact_app_laws::fixture_identity(), self.app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} publishes: {fault:?}"));
            open.extend(receipt.effects);
        }
        panic!("the host's answers do not end");
    }

    /// 🎛️ One action exactly as a panel sends it: its name and its arguments, resolved by the editor's own bridge.
    async fn invoke(&mut self, action: &str, args: Vec<(&str, DslValue)>) {
        self.try_invoke(action, args).await.unwrap_or_else(|refusal| panic!("{refusal}"));
    }

    async fn try_invoke(&mut self, action: &str, args: Vec<(&str, DslValue)>) -> Result<(), String> {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let args = DslValue::object(args.into_iter().map(|(key, value)| (key.to_string(), value)));
        settle_drawing_geometry(&mut self.app, self.meta.view_state.as_deref()).await;
        if DrawingCommand::TOOL_JOB_IDS.contains(&action) {
            let command = args_bridge::command_from_action(action, Some(&args)).map_err(|fault| format!("{action}: {fault:?}"))?;
            semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut self.app.0, &command, &self.meta, close, &mut semio_plugin::artifact_app_laws::fixture_identity(), self.app.1.cx()).await.map_err(|fault| format!("{action}: {fault:?}"))?;
        } else {
            let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut self.app.0, action, Some(args), &self.meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), self.app.1.cx(), close.close).await.map_err(|fault| format!("{action}: {fault:?}"))?;
            semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut self.app.0, admitted, self.app.1.cx()).await.map_err(|fault| format!("{action} settles: {fault:?}"))?;
        }
        let receipt = artifact_laws::settle_registered_typed_operation(&mut self.app.0, self.meta.instance_id, close, &mut semio_plugin::artifact_app_laws::fixture_identity(), self.app.1.cx()).await.map_err(|fault| format!("{action} publishes: {fault:?}"))?;
        self.answer(receipt.effects).await;
        Ok(())
    }

    async fn down(&mut self, at: [f64; 2], held: Held) {
        self.press(at, None, held).await;
    }

    async fn press(&mut self, at: [f64; 2], pressure: Option<f64>, held: Held) {
        let [x, y] = screen(at);
        self.send(DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure, x, y, width: SIZE[0], height: SIZE[1], shift: held.shift, alt: held.alt, ctrl: held.ctrl, ..Default::default() })).await;
    }

    async fn moved(&mut self, path: &[[f64; 2]], pressure: Option<f64>, held: Held) {
        let samples: Vec<[f64; 2]> = path.iter().map(|&point| screen(point)).collect();
        let [x, y] = *samples.last().expect("a move has a sample");
        let pressures = pressure.map_or_else(Vec::new, |pressure| vec![pressure; samples.len()]);
        self.send(DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure, pressures, ctrl: held.ctrl, meta: false, space: held.space, shift: held.shift, alt: held.alt, x, y, width: SIZE[0], height: SIZE[1], samples })).await;
    }

    async fn up(&mut self, at: [f64; 2], held: Held) {
        let [x, y] = screen(at);
        self.send(DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: held.alt, x, y, width: SIZE[0], height: SIZE[1], shift: held.shift, ctrl: held.ctrl, meta: false, cancelled: false })).await;
    }

    async fn click(&mut self, at: [f64; 2], held: Held) {
        self.down(at, held).await;
        self.up(at, held).await;
    }

    async fn drag(&mut self, from: [f64; 2], to: [f64; 2], held: Held) {
        self.down(from, held).await;
        turn_then_render(&mut self.app, &self.meta, 8).await;
        self.moved(&[to], None, held).await;
        self.up(to, held).await;
    }

    async fn enter(&mut self) {
        self.send(DrawingCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {})).await;
    }

    async fn escape(&mut self) {
        self.send(DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {})).await;
    }

    fn document(&self) -> DrawingSnapshot {
        self.app.snapshot().expect("materialize projection")
    }

    fn layer(&self, at: usize) -> DrawingLayerNode {
        self.document().layers.iter().nth(at).expect("the layer").clone()
    }

    fn segments(&self, at: usize) -> Vec<PathSegment> {
        let DrawingLayerNode::Path(path) = self.layer(at) else { panic!("a path layer") };
        path.segments.iter().cloned().collect()
    }

    async fn text_field(&mut self) -> Option<serde_json::Value> {
        let view = self.meta.view_state.clone().expect("canvas view");
        let scene = canvas_scene(rendered_drawing_canvas(&mut self.app, None, &view).await.expect("the canvas renders"));
        let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
        records.iter().find(|record| record["role"] == "meta").and_then(|record| record.get("textEdit").cloned())
    }
}

fn identity(name: &str) -> semio_s_artifact_draw_drawing_model::identity::DrawingIdentity {
    semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity")
}

fn path(name: &str, points: &[[f64; 2]], closed: bool) -> DrawingLayerNode {
    let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(at, &to)| if at == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect();
    if closed {
        segments.push(PathSegment::Close);
    }
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity(name), name, segments.into());
    let attributes = &mut layer_base_mut(&mut layer).attributes;
    if closed {
        attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] });
    } else {
        attributes.stroke = Some(semio_s_artifact_draw_drawing_model::StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 2.0, cap: semio_s_artifact_draw_drawing_model::stroke::StrokeCap::Butt, join: semio_s_artifact_draw_drawing_model::stroke::StrokeJoin::Miter, dash: None, paint: None, miter_limit: None, dash_offset: None, align: None, start_arrow: None, end_arrow: None });
    }
    layer
}

fn square(name: &str, x: f64, y: f64, size: f64) -> DrawingLayerNode {
    path(name, &[[x, y], [x + size, y], [x + size, y + size], [x, y + size]], true)
}

fn drawing(layers: Vec<DrawingLayerNode>) -> DrawingSnapshot {
    DrawingSnapshot { id: "reach".into(), layers: layers.into(), ..Default::default() }
}

fn end(segment: &PathSegment) -> Option<[f64; 2]> {
    match *segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Cubic { to, .. } => Some(to),
        _ => None,
    }
}

fn near(actual: &[f64], expected: &[f64], what: &str) {
    assert!(actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-6), "{what}: {actual:?} is not {expected:?}");
}

#[semio_framework_async_macros::async_test]
async fn a_first_brush_stroke_draws_one_outline_and_a_lighter_one_is_thinner() {
    let mut heights = Vec::new();
    for pressure in [1.0, 0.25] {
        let mut board = Board::open(drawing(Vec::new())).await;
        board.arm("brush");
        board.press([0.0, 0.0], Some(pressure), PLAIN).await;
        board.moved(&[[40.0, 0.0], [80.0, 0.0], [120.0, 0.0]], Some(pressure), PLAIN).await;
        board.up([160.0, 0.0], PLAIN).await;
        assert_eq!(board.document().layers.len(), 1, "{pressure}");
        let rows: Vec<f64> = board.segments(0).iter().filter_map(end).map(|to| to[1]).collect();
        heights.push(rows.iter().copied().fold(f64::MIN, f64::max) - rows.iter().copied().fold(f64::MAX, f64::min));
    }
    assert!(heights[1] < heights[0] && heights[1] > 0.0, "{heights:?}");
}

#[semio_framework_async_macros::async_test]
async fn an_eraser_stroke_changes_the_path_under_it() {
    let mut board = Board::open(drawing(vec![square("Target", 0.0, 0.0, 100.0)])).await;
    let before = board.document();
    board.arm("eraser");
    board.down([-30.0, 50.0], PLAIN).await;
    board.moved(&[[20.0, 50.0], [80.0, 50.0], [130.0, 50.0]], None, PLAIN).await;
    board.up([130.0, 50.0], PLAIN).await;
    assert_ne!(board.document(), before);
}

#[semio_framework_async_macros::async_test]
async fn a_pencil_stroke_snaps_to_objects_unless_ctrl_is_held_and_the_pencil_stays() {
    let mut board = Board::open(drawing(vec![square("Target", 100.0, 100.0, 100.0)])).await;
    board.arm("pencil");
    for (row, (held, press, start)) in [(PLAIN, [102.0, 101.0], [100.0, 100.0]), (CTRL, [102.0, 101.0], [102.0, 101.0]), (PLAIN, [202.0, 101.0], [200.0, 100.0])].into_iter().enumerate() {
        board.down(press, held).await;
        turn_then_render(&mut board.app, &board.meta, 8).await;
        board.moved(&[[150.0, 40.0], [260.0, 60.0]], None, held).await;
        board.up([300.0, 40.0], held).await;
        assert_eq!(board.document().layers.len(), row + 2, "one layer per stroke");
        let first = board.segments(row + 1).first().and_then(end).expect("a start");
        near(&first, &start, &format!("stroke {row}"));
    }
    assert!(!board.effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })), "the pencil stays armed");
}

#[semio_framework_async_macros::async_test]
async fn shape_drags_with_shift_and_alt_draw_the_fixture_box() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/✍️tool-gestures/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    for case in fixture["cases"].as_array().unwrap() {
        let (name, utility) = (case["name"].as_str().unwrap(), case["utility"].as_str().unwrap());
        let held = Held { shift: case["shift"].as_bool().unwrap(), alt: case["alt"].as_bool().unwrap(), ..PLAIN };
        let (from, to) = (point(&case["corners"][0]), point(&case["corners"][1]));
        let mut board = Board::open(drawing(Vec::new())).await;
        board.send(DrawingCommand::SetSnapObjects(set_snap_objects::SetSnapObjects { pressed: Some(false) })).await;
        board.arm(utility);
        board.drag(point(&case["start"]), point(&case["end"]), held).await;
        assert_eq!(board.document().layers.len(), 1, "{name}");
        let (x, y, width, height) = (from[0].min(to[0]), from[1].min(to[1]), (to[0] - from[0]).abs(), (to[1] - from[1]).abs());
        match &board.layer(0) {
            DrawingLayerNode::Shape(shape) => match utility {
                "shapeRect" => { let rect = shape.rect.as_ref().expect(name); near(&[rect.x, rect.y, rect.width, rect.height], &[x, y, width, height], name); }
                "shapeEllipse" => { let ellipse = shape.ellipse.as_ref().expect(name); near(&[ellipse.cx, ellipse.cy, ellipse.rx, ellipse.ry], &[x + width / 2.0, y + height / 2.0, width / 2.0, height / 2.0], name); }
                _ => { let line = shape.line.as_ref().expect(name); near(&[line.x1, line.y1, line.x2, line.y2], &[from[0], from[1], to[0], to[1]], name); }
            },
            _ => {
                let expected = semio_s_artifact_draw_drawing_geometry::generators::generator_segments(utility, from, to, Default::default()).expect(name);
                assert_eq!(board.segments(0).len(), expected.len(), "{name}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn space_moves_the_shape_being_drawn_and_releasing_it_resizes_again() {
    let mut board = Board::open(drawing(Vec::new())).await;
    board.arm("shapeRect");
    board.down([0.0, 0.0], CTRL).await;
    board.moved(&[[40.0, 30.0]], None, CTRL).await;
    board.moved(&[[50.0, 50.0]], None, Held { space: true, ..CTRL }).await;
    board.moved(&[[70.0, 60.0]], None, CTRL).await;
    board.up([70.0, 60.0], CTRL).await;
    let layer = board.layer(0);
    let DrawingLayerNode::Shape(shape) = &layer else { panic!("a shape") };
    let rect = shape.rect.as_ref().expect("a rectangle");
    near(&[rect.x, rect.y, rect.width, rect.height], &[10.0, 20.0, 60.0, 40.0], "moved while drawn");
}

#[semio_framework_async_macros::async_test]
async fn a_moved_and_a_resized_layer_snap_to_a_neighbour_unless_ctrl_is_held() {
    for (name, from, held, place, scale) in [
        ("move", [20.0, 20.0], PLAIN, 60.0, 1.0),
        ("move with ctrl", [20.0, 20.0], CTRL, 57.0, 1.0),
        ("resize", [40.0, 20.0], PLAIN, 0.0, 2.5),
    ] {
        let mut board = Board::open(drawing(vec![square("A", 0.0, 0.0, 40.0), square("B", 100.0, 0.0, 40.0)])).await;
        board.click([20.0, 20.0], PLAIN).await;
        board.down(from, PLAIN).await;
        turn_then_render(&mut board.app, &board.meta, 8).await;
        let to = [from[0] + 57.0, from[1]];
        board.moved(&[to], None, held).await;
        board.up(to, held).await;
        let transform = layer_base(&board.layer(0)).transform.clone();
        near(&[transform.x, transform.scale_x], &[place, scale], name);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_dragged_node_snaps_to_an_anchor_of_another_layer() {
    let mut board = Board::open(drawing(vec![path("Line", &[[0.0, 0.0], [40.0, 0.0]], false), square("B", 100.0, 200.0, 40.0)])).await;
    board.click([20.0, 0.0], PLAIN).await;
    board.arm("editNodes");
    board.drag([40.0, 0.0], [97.0, 50.0], PLAIN).await;
    near(&board.segments(0).get(1).and_then(end).expect("the dragged anchor"), &[100.0, 50.0], "node");
}

#[semio_framework_async_macros::async_test]
async fn a_lasso_selects_what_it_encloses_however_the_host_batches_the_moves() {
    let loop_points = [[60.0, -20.0], [60.0, 60.0], [-20.0, 60.0], [-20.0, -20.0]];
    for batched in [false, true] {
        let mut board = Board::open(drawing(vec![square("A", 0.0, 0.0, 40.0), square("B", 100.0, 0.0, 40.0)])).await;
        let inside = layer_id(&board.layer(0)).to_string();
        board.arm("selectLasso");
        board.down([-20.0, -20.0], PLAIN).await;
        if batched {
            board.moved(&loop_points, None, PLAIN).await;
        } else {
            for point in loop_points {
                board.moved(&[point], None, PLAIN).await;
            }
        }
        board.up([-20.0, -20.0], PLAIN).await;
        assert_eq!(selected_strokes(&board.app).await, vec![inside], "batched: {batched}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_cropped_picture_commits_the_fixture_frame_and_escape_leaves_it_alone() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/✂️crop-canvas/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for commit in [true, false] {
        let mut base = semio_s_artifact_draw_drawing_model::default_layer_base(identity("Photo"), "Photo");
        base.transform.x = number(&fixture["frame"]["x"]);
        base.transform.y = number(&fixture["frame"]["y"]);
        let photo = DrawingLayerNode::Image(DrawingImageBody { base, image_key: "photo".into(), width: number(&fixture["frame"]["width"]), height: number(&fixture["frame"]["height"]), crop: None });
        let mut document = drawing(vec![photo]);
        let [width, height]: [u32; 2] = serde_json::from_value(fixture["asset"].clone()).unwrap();
        document.assets.insert(PagedUtf8::from("photo"), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(width, height, vec![[0, 0, 0, 255]; (width * height) as usize]).unwrap());
        let mut board = Board::open(document).await;
        board.click([60.0, 45.0], PLAIN).await;
        let before = board.document();
        board.enter().await;
        for drag in fixture["drags"].as_array().unwrap() {
            let [from, to]: [[f64; 2]; 2] = [serde_json::from_value(drag["from"].clone()).unwrap(), serde_json::from_value(drag["to"].clone()).unwrap()];
            board.drag(from, to, PLAIN).await;
            assert_eq!(board.document(), before, "{}: an open crop writes nothing", drag["name"]);
        }
        if !commit {
            board.escape().await;
            assert_eq!(board.document(), before, "escape");
            continue;
        }
        board.enter().await;
        let layer = board.layer(0);
        let DrawingLayerNode::Image(image) = &layer else { panic!("an image") };
        let committed = &fixture["committed"];
        assert_eq!(image.crop.map(|crop| crop.rectangle()), Some(serde_json::from_value(committed["crop"].clone()).unwrap()));
        near(&[image.width, image.height, image.base.transform.x, image.base.transform.y], &[number(&committed["width"]), number(&committed["height"]), number(&committed["x"]), number(&committed["y"])], "crop");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_pen_continues_closes_and_takes_back_an_anchor() {
    let open = path("Open", &[[0.0, 0.0], [100.0, 0.0]], false);
    let mut board = Board::open(drawing(vec![open])).await;
    board.click([50.0, 0.0], PLAIN).await;
    board.arm("pen");
    board.click([100.0, 0.0], CTRL).await;
    board.click([100.0, 100.0], CTRL).await;
    board.enter().await;
    assert_eq!((board.document().layers.len(), board.segments(0).len()), (1, 3), "continued");

    for (name, clicks, backspace_after, ends) in [
        ("closed on the first anchor", vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 0.0]], None, vec![Some([0.0, 0.0]), Some([100.0, 0.0]), Some([100.0, 100.0]), Some([0.0, 0.0]), None]),
        ("one anchor taken back", vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]], Some(2), vec![Some([0.0, 0.0]), Some([100.0, 0.0]), Some([0.0, 100.0])]),
    ] {
        let mut board = Board::open(drawing(Vec::new())).await;
        board.arm("pen");
        for (at, point) in clicks.iter().enumerate() {
            board.click(*point, CTRL).await;
            if backspace_after == Some(at) {
                board.send(DrawingCommand::CanvasDraftBackspace(canvas_draft_backspace::CanvasDraftBackspace {})).await;
            }
        }
        if backspace_after.is_some() {
            board.enter().await;
        }
        assert_eq!(board.document().layers.len(), 1, "{name}");
        assert_eq!(board.segments(0).iter().map(end).collect::<Vec<_>>(), ends, "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_pen_adds_removes_and_converts_anchors_of_the_selected_path() {
    for (name, at, held, segments, curved) in [("add", [50.0, 0.0], CTRL, 4, false), ("remove", [100.0, 0.0], CTRL, 2, false), ("convert", [100.0, 0.0], ALT, 3, true)] {
        let mut board = Board::open(drawing(vec![path("Edited", &[[0.0, 0.0], [100.0, 0.0], [100.0, 80.0]], false)])).await;
        board.click([30.0, 0.0], PLAIN).await;
        board.arm("pen");
        board.click(at, held).await;
        let drawn = board.segments(0);
        assert_eq!((board.document().layers.len(), drawn.len(), drawn.iter().any(|segment| matches!(segment, PathSegment::Cubic { .. }))), (1, segments, curved), "{name}");
    }
}

#[semio_framework_async_macros::async_test]
async fn enter_opens_a_selected_text_commits_it_and_a_refused_value_keeps_the_field() {
    let mut board = Board::open(drawing(Vec::new())).await;
    board.arm("text");
    board.click([0.0, 0.0], PLAIN).await;
    let draft = board.text_field().await.expect("a click opens a field");
    board.send(DrawingCommand::TextEditCommit(semio_s_artifact_draw_drawing_editor_commands::text_edit_commit::TextEditCommit { id: draft["id"].as_str().unwrap().into(), value: "Hello world".into() })).await;
    board.arm("selectDirect");
    board.click([12.0, 0.0], PLAIN).await;
    board.enter().await;
    let field = board.text_field().await.expect("Enter opens the selected text");
    assert_eq!(field["value"], "Hello world");
    let before = board.document();
    let refused = DrawingCommand::TextEditCommit(semio_s_artifact_draw_drawing_editor_commands::text_edit_commit::TextEditCommit { id: field["id"].as_str().unwrap().into(), value: "a".repeat(semio_s_artifact_draw_drawing_scene::text::DRAFT_TEXT_BYTES + 1).into() });
    let command_id = refused.command_id();
    let dispatched = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut board.app.0, &refused, &board.meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), board.app.1.cx()).await;
    let published = artifact_laws::settle_registered_typed_operation(&mut board.app.0, board.meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), board.app.1.cx()).await;
    assert!(dispatched.is_err() || published.is_err(), "{command_id}: an oversize value is refused");
    assert_eq!(board.document(), before);
    assert!(board.text_field().await.is_some(), "the field stays open");
}

#[semio_framework_async_macros::async_test]
async fn a_trace_press_on_a_picture_adds_one_layer() {
    let mut base = semio_s_artifact_draw_drawing_model::default_layer_base(identity("Photo"), "Photo");
    base.transform.x = -50.0;
    base.transform.y = -50.0;
    let mut document = drawing(vec![DrawingLayerNode::Image(DrawingImageBody { base, image_key: "photo".into(), width: 100.0, height: 100.0, crop: None })]);
    let pixels = (0..32 * 32).map(|at| if (8..24).contains(&(at % 32)) && (8..24).contains(&(at / 32)) { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
    document.assets.insert(PagedUtf8::from("photo"), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(32, 32, pixels).unwrap());
    let mut board = Board::open(document).await;
    board.arm("trace");
    board.click([0.0, 0.0], PLAIN).await;
    assert_eq!(board.document().layers.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn a_double_click_on_a_selected_path_arms_edit_nodes() {
    let mut board = Board::open(drawing(vec![path("Line", &[[0.0, 0.0], [100.0, 0.0]], false)])).await;
    board.click([50.0, 0.0], PLAIN).await;
    let [x, y] = screen([50.0, 0.0]);
    board.send(DrawingCommand::CanvasDoubleClick(canvas_double_click::CanvasDoubleClick { x, y, width: SIZE[0], height: SIZE[1] })).await;
    assert!(board.effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "editNodes")), "{:?}", board.effects);
}


/// 〰️ Law: a stroke in a rotated, mirrored and unequally scaled layer is hit where it is painted, by a click, a frame and a
/// lasso: the half width is transformed with the line, and what a frame or lasso holds whole includes that width.
#[semio_framework_async_macros::async_test]
async fn a_stroke_in_a_turned_mirrored_and_stretched_layer_is_hit_where_it_is_painted() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/〰️painted-edge/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let pair = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let points: Vec<[f64; 2]> = fixture["points"].as_array().unwrap().iter().map(pair).collect();
    let placed = &fixture["transform"];
    let transform = semio_s_artifact_draw_drawing_model::DrawingTransform { x: number(&placed["x"]), y: number(&placed["y"]), rotation: number(&placed["rotation"]), scale_x: number(&placed["scaleX"]), scale_y: number(&placed["scaleY"]), shear: 0.0 };
    let matrix = semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&transform);
    let world = |[x, y]: [f64; 2]| [matrix[0] * x + matrix[2] * y + matrix[4], matrix[1] * x + matrix[3] * y + matrix[5]];
    let mut layer = path("Turned", &points, false);
    let base = layer_base_mut(&mut layer);
    base.transform = transform.clone();
    base.attributes.stroke.as_mut().expect("a stroked path").width = number(&fixture["width"]);
    let id = layer_id(&layer).to_string();
    let document = drawing(vec![layer]);

    for click in fixture["clicks"].as_array().unwrap() {
        let mut board = Board::open(document.clone()).await;
        let at = world(pair(&click["at"]));
        board.gesture(at, 16.0, &[at]).await;
        assert_eq!(selected_strokes(&board.app).await, if click["taken"] == true { vec![id.clone()] } else { Vec::new() }, "click {}", click["at"]);
    }

    let corners: Vec<[f64; 2]> = fixture["outline"].as_array().unwrap().iter().map(|corner| world(pair(corner))).collect();
    let [left, top, right, bottom] = corners.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[l, t, r, b], &[x, y]| [l.min(x), t.min(y), r.max(x), b.max(y)]);
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0];
    let holds = [left - 4.0, top - 4.0, right + 4.0, bottom + 4.0];
    for (name, [l, t, r, b], taken) in [("holds", holds, true), ("cuts the left edge", [left + 3.0, holds[1], holds[2], holds[3]], false), ("cuts the lower edge", [holds[0], holds[1], holds[2], bottom - 3.0], false)] {
        let expected = if taken { vec![id.clone()] } else { Vec::new() };
        let mut framed = Board::open(document.clone()).await;
        framed.gesture(middle, 4.0, &[[l, t], [r, b]]).await;
        assert_eq!(selected_strokes(&framed.app).await, expected, "frame that {name}");
        let mut roped = Board::open(document.clone()).await;
        roped.arm("selectLasso");
        roped.gesture(middle, 4.0, &[[l, t], [r, t], [r, b], [l, b], [l, t]]).await;
        assert_eq!(selected_strokes(&roped.app).await, expected, "lasso that {name}");
    }
}

impl Board {
    /// 👆️ One press at the first world point, a move to each further one and the release at the last, seen by a camera at
    /// `camera` with `zoom`.
    async fn gesture(&mut self, camera: [f64; 2], zoom: f64, path: &[[f64; 2]]) {
        self.send(DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: camera[0], y: camera[1], zoom } })).await;
        let seen = |[x, y]: [f64; 2]| [(x - camera[0]) * zoom + SIZE[0] / 2.0, (y - camera[1]) * zoom + SIZE[1] / 2.0];
        let [x, y] = seen(path[0]);
        self.send(DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: SIZE[0], height: SIZE[1], ..Default::default() })).await;
        for &point in &path[1..] {
            let [x, y] = seen(point);
            self.send(DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y, width: SIZE[0], height: SIZE[1], samples: Vec::new() })).await;
        }
        let [x, y] = seen(path[path.len() - 1]);
        self.send(DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: SIZE[0], height: SIZE[1], shift: false, ctrl: false, meta: false, cancelled: false })).await;
    }
}

fn word(value: &str) -> DslValue {
    DslValue::String(value.into())
}


// 🧾️ What the interface offers, read from what it is built from: the panels it renders, the context menu's groups and
// the manifest's keys and tools. No list of rows is kept here, only the reasoned exceptions.

/// 🪪️ Actions the framework owns: offered by the drawing, handled outside it.
const FRAMEWORK_ACTIONS: [(&str, &str); 9] = [
    ("setActiveUtility", "the host arms the tool a key names"),
    ("interactionSelect", "the framework's selection machine"),
    ("undo", "the framework's history"),
    ("redo", "the framework's history"),
    ("copy", "the framework's clipboard"),
    ("cut", "the framework's clipboard"),
    ("paste", "the framework's clipboard"),
    ("selectAll", "the framework's selection machine"),
    ("clearSelection", "the framework's selection machine"),
];

/// 🤫️ Offered rows that rightly leave the document and the panel as they are.
const UNSEEN_ACTIONS: [(&str, &str); 5] = [
    ("importImage", "the host asks for a file"),
    ("exportDocument", "the host saves a file"),
    ("canvasCommitDraft", "opens a draft on the canvas"),
    ("canvasEscape", "drops a draft or a preview"),
    ("previewPathOperation", "draws a preview on the canvas"),
];

/// 🫥️ Rows that rightly change nothing on these specimens.
const UNSEEN_ROWS: [(&str, &str); 4] = [
    ("editSelection:unlockAll", "nothing is locked"),
    ("editSelection:showAll", "nothing is hidden"),
    ("patchLayers:imageKey", "takes the key of a picture the drawing holds"),
    ("dropOnLayerTree:", "the host fills in what was dragged where"),
];

/// ⌨️ Fields that take one particular kind of text.
const TYPED_ROWS: [(&str, &str); 5] = [
    ("editSelection:spaceHorizontal", "5"),
    ("editSelection:spaceVertical", "5"),
    ("editSelection:find", "A"),
    ("editSelection:searchLayers", "A"),
    ("patchLayers:strokeDash", "4 2"),
];

const CLIPBOARD_ROWS: [&str; 9] = ["copy", "cut", "paste", "pasteInPlace", "pasteInFront", "pasteBehind", "copyAsSvg", "copyAsPng", "replaceImage"];

#[derive(Clone, Debug)]
struct Offer {
    source: String,
    action: String,
    args: serde_json::Map<String, serde_json::Value>,
    component: serde_json::Value,
    selection: Vec<String>,
}

impl Offer {
    /// 🔖️ One row of the interface, whatever the selection that shows it.
    fn row(&self) -> String {
        let named = ["operation", "field", "dimension", "command", "axis", "mode"].iter().filter_map(|key| self.args.get(*key).and_then(serde_json::Value::as_str)).collect::<Vec<_>>().join(".");
        let edit = self.args.get("edit").and_then(|edit| edit.get("kind")).and_then(serde_json::Value::as_str).unwrap_or_default();
        format!("{}:{named}{edit}", self.action)
    }
}

fn member<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    match value {
        serde_json::Value::Object(map) => map.get(key).or_else(|| map.values().find_map(|inner| member(inner, key))),
        serde_json::Value::Array(items) => items.iter().find_map(|inner| member(inner, key)),
        _ => None,
    }
}

fn strings(value: &serde_json::Value, key: Option<&str>, out: &mut std::collections::BTreeSet<String>) {
    match value {
        serde_json::Value::Object(map) => match key {
            Some(key) => {
                if let Some(found) = map.get(key).and_then(serde_json::Value::as_str) {
                    out.insert(found.into());
                }
                map.values().for_each(|inner| strings(inner, Some(key), out));
            }
            None => map.values().for_each(|inner| strings(inner, None, out)),
        },
        serde_json::Value::Array(items) => items.iter().for_each(|inner| strings(inner, key, out)),
        serde_json::Value::String(text) if key.is_none() => {
            out.insert(text.clone());
        }
        _ => {}
    }
}

/// 🗃️ One layer of every kind, so that every section of the inspector has something to show.
fn specimens() -> (DrawingSnapshot, Vec<Vec<String>>) {
    let mut layers = vec![square("A", 0.0, 0.0, 40.0), square("B", 100.0, 0.0, 40.0), path("Line", &[[0.0, 100.0], [100.0, 100.0], [100.0, 160.0]], false)];
    layers.push(semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity("Rect"), "Rect"));
    layers.push(semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("Text"), "Text"));
    layers.push(semio_s_artifact_draw_drawing_model::create_drawing_image_layer(identity("Photo"), "Photo", "photo"));
    layers.push(semio_s_artifact_draw_drawing_model::create_drawing_trace_layer(identity("Trace"), "Trace", "photo"));
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity("Group"), "Group");
    if let DrawingLayerNode::Group(body) = &mut group {
        body.children.push(square("Child", 200.0, 0.0, 40.0));
    }
    layers.push(group);
    let mut selections: Vec<Vec<String>> = vec![Vec::new(), vec![layer_id(&layers[1]).to_string()]];
    selections.extend(layers.iter().map(|layer| vec![layer_id(layer).to_string()]));
    selections.push(layers.iter().take(3).map(|layer| layer_id(layer).to_string()).collect());
    let mut document = drawing(layers);
    document.assets.insert(PagedUtf8::from("photo"), semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(8, 8, vec![[0, 0, 0, 255]; 64]).unwrap());
    (document, selections)
}

fn inspector_json(document: &DrawingSnapshot, ids: &[String], settings: &[String]) -> Vec<serde_json::Value> {
    let labels = &DrawingPlayLabels::NATIVE_EN;
    let mut opened = std::collections::BTreeSet::new();
    let mut panels = Vec::new();
    for _ in 0..3 {
        panels.clear();
        for body in [DRAWING_PLAY_BODY_PROPERTIES, DRAWING_PLAY_BODY_LAYERS, DRAWING_PLAY_BODY_CATALOGUE] {
            let view = ViewModel {
                tree_viewport_rows: Some(128),
                tree_windows: opened.iter().map(|key: &String| semio_plugin::TreeWindowRequest { body_key: body.into(), node_key: key.as_str().into(), open: Some(true), offset: 0, rows: 128 }).collect(),
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            };
            let windows = semio_plugin::TreeWindows::for_body(&view, body);
            let tree = match body {
                DRAWING_PLAY_BODY_PROPERTIES => properties::render_with_preview(document, ids, &[], settings, None, &Default::default(), None, labels, &windows),
                DRAWING_PLAY_BODY_LAYERS => layers::render(document, labels, &windows, settings.iter().find_map(|setting| setting.strip_prefix(layers::FIND)).unwrap_or_default()),
                _ => catalogue::render(document, labels, &windows),
            };
            let json = artifact_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree.expect("the panel renders"))).expect("the panel projects");
            panels.push(serde_json::from_str::<serde_json::Value>(&json).unwrap());
        }
        panels.iter().for_each(|panel| strings(panel, Some("key"), &mut opened));
    }
    panels
}

fn bound(node: &serde_json::Value, selection: &[String], out: &mut Vec<Offer>) {
    if let Some(bindings) = node["bindings"].as_array() {
        for binding in bindings {
            if let Some(action) = binding["action"]["name"].as_str() {
                out.push(Offer { source: node["key"].as_str().unwrap_or_default().into(), action: action.into(), args: binding["args"].as_object().cloned().unwrap_or_default(), component: node["component"].clone(), selection: selection.to_vec() });
            }
        }
    }
    match node {
        serde_json::Value::Object(map) => map.iter().filter(|(key, _)| key.as_str() != "bindings").for_each(|(_, inner)| bound(inner, selection, out)),
        serde_json::Value::Array(items) => items.iter().for_each(|inner| bound(inner, selection, out)),
        _ => {}
    }
}

fn offers() -> Vec<Offer> {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let (document, selections) = specimens();
    let mut out = Vec::new();
    for selection in &selections {
        inspector_json(&document, selection, &[]).iter().for_each(|panel| bound(panel, selection, &mut out));
        let selected = semio_s_artifact_draw_drawing_model::selected_drawing_layers(&document, selection);
        let eligibility = SelectionActionEligibility::from_selection(&document, &selected, selection);
        for operation in menu_groups(&eligibility, true).into_iter().flatten().filter(|operation| !CLIPBOARD_ROWS.contains(operation)) {
            let args = serde_json::json!({ "operation": operation }).as_object().cloned().unwrap();
            out.push(Offer { source: "context menu".into(), action: "editSelection".into(), args, component: serde_json::Value::Null, selection: selection.clone() });
        }
    }
    let definition = serde_json::to_value(create_drawing_app()).expect("the manifest serialises");
    for binding in definition["keybindings"].as_array().expect("the manifest lists its keys") {
        let action = binding["action"]["action"].as_str().expect("a key names an action");
        out.push(Offer { source: format!("key {}", binding["keys"]), action: action.into(), args: binding["action"]["args"].as_object().cloned().unwrap_or_default(), component: serde_json::Value::Null, selection: Vec::new() });
    }
    out
}

#[test]
fn everything_offered_is_declared_and_has_a_mounted_handler() {
    let definition = serde_json::to_value(create_drawing_app()).expect("the manifest serialises");
    let mut declared = std::collections::BTreeSet::new();
    strings(&definition["actions"], Some("id"), &mut declared);
    strings(&definition["commands"], Some("id"), &mut declared);
    let choices = |action: &str, argument: &str| {
        let mut out = std::collections::BTreeSet::new();
        for entry in definition["commands"].as_array().into_iter().flatten().chain(definition["actions"].as_array().into_iter().flatten()).filter(|entry| entry["id"] == action) {
            for declared in entry["args"].as_array().into_iter().flatten().filter(|declared| declared["id"] == argument) {
                strings(&declared["schema"], Some("value"), &mut out);
            }
        }
        out
    };
    let mut faults = std::collections::BTreeSet::new();
    let offered = offers();
    assert!(offered.len() > 100, "the collector sees the interface: {}", offered.len());
    for offer in &offered {
        let action = offer.action.as_str();
        if FRAMEWORK_ACTIONS.iter().any(|(name, _)| *name == action) {
            continue;
        }
        if !DrawingCommand::TOOL_JOB_IDS.contains(&action) {
            faults.insert(format!("{action}: no mounted handler ({})", offer.source));
        }
        if !declared.contains(action) {
            faults.insert(format!("{action}: not declared in the manifest ({})", offer.source));
        }
        for (argument, value) in &offer.args {
            let allowed = choices(action, argument);
            if let Some(value) = value.as_str().filter(|value| !allowed.is_empty() && !allowed.contains(*value)) {
                faults.insert(format!("{action}: {argument} '{value}' is not one the manifest allows ({})", offer.source));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn every_tool_is_declared_offered_and_known_alike() {
    let definition = serde_json::to_value(create_drawing_app()).expect("the manifest serialises");
    let mut declared = std::collections::BTreeSet::new();
    strings(&definition["utilities"], Some("id"), &mut declared);
    let mut shown = std::collections::BTreeSet::new();
    for window in definition["windowKinds"].as_array().expect("window kinds") {
        strings(&window["utilities"], None, &mut shown);
    }
    let known: std::collections::BTreeSet<String> = semio_s_artifact_draw_drawing_model::DRAWING_UTILITY_IDS.iter().map(|id| id.to_string()).collect();
    assert_eq!(declared, shown, "declared tools and the tools the canvas shows");
    assert_eq!(declared, known, "declared tools and the tools the editor knows");
}

fn dsl(value: &serde_json::Value) -> DslValue {
    match value {
        serde_json::Value::Null => DslValue::Null,
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        serde_json::Value::Number(number) => DslValue::float(number.as_f64().unwrap()),
        serde_json::Value::String(text) => DslValue::String(text.clone().into()),
        serde_json::Value::Array(items) => DslValue::Array(items.iter().map(dsl).collect()),
        serde_json::Value::Object(map) => DslValue::object(map.iter().map(|(key, value)| (key.clone(), dsl(value)))),
    }
}

/// ✍️ A value other than the one the control shows, of the kind the control takes; `None` for a plain button.
fn changed(component: &serde_json::Value) -> Option<String> {
    if let Some(on) = member(component, "on").and_then(serde_json::Value::as_bool) {
        return Some((!on).to_string());
    }
    let shown = member(component, "value").and_then(serde_json::Value::as_str)?;
    if let Some(items) = member(component, "items").and_then(serde_json::Value::as_array) {
        return items.iter().filter_map(|item| item["value"].as_str()).find(|item| *item != shown).map(str::to_string);
    }
    let kind = member(component, "kind").and_then(serde_json::Value::as_str).unwrap_or_default();
    if kind == "color" {
        return Some(if shown == "#336699" { "#993366".into() } else { "#336699".into() });
    }
    match shown.parse::<f64>() {
        Ok(number) => {
            let up = number + if member(component, "max").and_then(serde_json::Value::as_f64) == Some(1.0) { -0.25 } else if number == 1.0 { -0.25 } else { 1.0 };
            Some(if up < member(component, "min").and_then(serde_json::Value::as_f64).unwrap_or(f64::MIN) { (number + 0.25).to_string() } else { up.to_string() })
        }
        Err(_) => Some("A".into()),
    }
}

impl Board {
    /// 👀️ What a person can tell apart afterwards: the document, and what the selection and the panel settings hold.
    async fn seen(&mut self) -> (DrawingSnapshot, Vec<Vec<String>>) {
        let state = self.app.interaction_state().await;
        let held = [DRAWING_INTERACTION_DOMAIN, DRAWING_OPTION_DOMAIN].iter().map(|domain| state.selection.get(*domain).map(|selection| selection.ids.clone()).unwrap_or_default()).collect();
        (self.document(), held)
    }
}

#[semio_framework_async_macros::async_test]
async fn every_value_a_panel_writes_is_read_again() {
    let (document, _) = specimens();
    let mut rows = std::collections::BTreeMap::new();
    for offer in offers().into_iter().filter(|offer| !offer.source.starts_with("key ") && offer.source != "context menu") {
        rows.entry(offer.row()).or_insert(offer);
    }
    let mut faults = Vec::new();
    for (row, offer) in rows {
        let action = offer.action.as_str();
        if UNSEEN_ROWS.iter().any(|(name, _)| *name == row) {
            continue;
        }
        if UNSEEN_ACTIONS.iter().chain(FRAMEWORK_ACTIONS.iter()).any(|(name, _)| *name == action) || !DrawingCommand::TOOL_JOB_IDS.contains(&action) {
            continue;
        }
        let mut board = Board::open(document.clone()).await;
        let targets = offer.selection.iter().map(|id| serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": id })).collect::<Vec<_>>();
        board.invoke("interactionSelect", vec![("domainId", word(DRAWING_INTERACTION_DOMAIN)), ("targets", word(&serde_json::Value::Array(targets).to_string())), ("merge", word("replace")), ("method", word("pick"))]).await;
        let before = board.seen().await;
        board.effects.clear();
        let mut args: Vec<(&str, DslValue)> = offer.args.iter().map(|(key, value)| (key.as_str(), dsl(value))).collect();
        let typed = match TYPED_ROWS.iter().find(|(name, _)| *name == row) {
            Some((_, text)) => Some(text.to_string()),
            None if row == "editSelection:renameLayer" => offer.args.get("value").and_then(serde_json::Value::as_str).map(|name| format!("{name} 2")),
            None => changed(&offer.component).filter(|_| !offer.args.contains_key("value")),
        };
        if let Some(value) = typed {
            args.retain(|(key, _)| *key != "value");
            args.push(("value", word(&value)));
        }
        if let Err(refusal) = board.try_invoke(action, args).await {
            faults.push(format!("{row} ({}): {refusal}", offer.source));
            continue;
        }
        let after = board.seen().await;
        let asked_the_host = board.effects.iter().any(|effect| matches!(effect, Effect::DispatchAction { .. } | Effect::SetActiveUtility { .. }));
        let settings_are_shown = before.1[1] != after.1[1] && {
            let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
            inspector_json(&after.0, &offer.selection, &before.1[1]) != inspector_json(&after.0, &offer.selection, &after.1[1])
        };
        if before.0 == after.0 && before.1[0] == after.1[0] && !settings_are_shown && !asked_the_host {
            faults.push(format!("{row} ({})", offer.source));
        }
    }
    assert!(faults.is_empty(), "written and read by nobody: {faults:#?}");
}
