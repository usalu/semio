use super::*;
use crate::editor::dwg_ac1024::commands::{run, DwgEditorCommand};
use semio_s_artifact_stdio_contract::apply_mutation;
use semio_s_artifact_stdio_dwg_examples::examples::demo;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;

struct Canvas {
    snapshot: DwgSnapshot,
    session: DwgSession,
    selection: Vec<u64>,
    steps: usize,
}

impl Canvas {
    fn new() -> Self {
        Self { snapshot: demo::snapshot(), session: DwgSession { camera: [0.0, 0.0, 1.0], osnap: false, ..DwgSession::default() }, selection: Vec::new(), steps: 0 }
    }

    fn send(&mut self, tool: &str, action: &str, args: &str) -> Result<DwgOutcome, DwgEditorFault> {
        let command = DwgEditorCommand { action: action.into(), payload: args.into() };
        let outcome = run(&self.snapshot, &self.selection, &mut self.session, Some(tool), &command)?;
        if !outcome.mutations.is_empty() { self.steps += 1; }
        for mutation in &outcome.mutations { apply_mutation(&mut self.snapshot, mutation); }
        if let Some((merge, handles)) = &outcome.selection {
            match merge {
                DwgMerge::Replace => self.selection = handles.clone(),
                DwgMerge::Additive => self.selection.extend(handles.iter().copied()),
                DwgMerge::Toggle => for handle in handles {
                    match self.selection.iter().position(|chosen| chosen == handle) {
                        Some(at) => { self.selection.remove(at); }
                        None => self.selection.push(*handle),
                    }
                },
            }
        }
        Ok(outcome)
    }

    fn at(&self, point: [f64; 2], extra: &str) -> String {
        let at = crate::viewer::dwg_ac1024::canvas::to_canvas(crate::viewer::dwg_ac1024::canvas::scene(&self.snapshot, 0).origin(), point);
        format!("{{\"worldX\":{},\"worldY\":{}{extra}}}", at[0], at[1])
    }

    fn click(&mut self, tool: &str, point: [f64; 2], extra: &str) -> DwgOutcome {
        let args = self.at(point, extra);
        self.send(tool, "canvasPointerDown", &args).expect("press");
        self.send(tool, "canvasPointerUp", &args).expect("release")
    }

    fn drag(&mut self, tool: &str, from: [f64; 2], to: [f64; 2]) -> DwgOutcome {
        let (press, release) = (self.at(from, ""), self.at(to, ""));
        self.send(tool, "canvasPointerDown", &press).expect("press");
        self.send(tool, "canvasPointerMove", &release).expect("move");
        self.send(tool, "canvasPointerUp", &release).expect("release")
    }

    fn entities(&self) -> usize {
        self.snapshot.drawing.entities().len()
    }
}

fn readout(canvas: &Canvas) -> String {
    crate::editor::dwg_ac1024::labels::readout(semio_ui_locale::Locale::En, &canvas.session.measure, &canvas.session.measured)
}

#[test]
fn two_clicks_of_the_line_tool_add_one_line_as_one_step_and_chain() {
    let mut canvas = Canvas::new();
    let before = canvas.entities();
    assert!(canvas.click("line", [700.0, 0.0], "").mutations.is_empty());
    assert!(!canvas.click("line", [800.0, 50.0], "").mutations.is_empty());
    assert_eq!((canvas.entities(), canvas.steps, canvas.session.points.len()), (before + 1, 1, 1));
    canvas.click("line", [800.0, 150.0], "");
    assert_eq!((canvas.entities(), canvas.steps), (before + 2, 2));
    canvas.send("line", "canvasEscape", "").unwrap();
    assert!(canvas.session.points.is_empty());
}

#[test]
fn typed_coordinates_draw_a_rectangle_and_a_circle() {
    let mut canvas = Canvas::new();
    let before = canvas.entities();
    canvas.send("rectangle", "enter-input", "{\"text\":\"700,0\"}").unwrap();
    canvas.send("rectangle", "enter-input", "{\"text\":\"@100,60\"}").unwrap();
    assert_eq!(canvas.entities(), before + 1);
    canvas.send("circle", "enter-input", "{\"text\":\"900,0\"}").unwrap();
    canvas.send("circle", "engagementSubmit", "{\"value\":\"25\"}").unwrap();
    assert_eq!(canvas.entities(), before + 2);
    assert_eq!(canvas.send("circle", "enter-input", "{\"text\":\"abc\"}").unwrap_err(), DwgEditorFault::Input);
}

#[test]
fn polylines_finish_on_enter_and_close_on_c() {
    let mut canvas = Canvas::new();
    let before = canvas.entities();
    for point in [[700.0, 0.0], [750.0, 0.0], [750.0, 40.0]] { canvas.click("polyline", point, ""); }
    canvas.send("polyline", "canvasCommitDraft", "").unwrap();
    for point in [[800.0, 0.0], [850.0, 0.0], [850.0, 40.0]] { canvas.click("polyline", point, ""); }
    canvas.send("polyline", "enter-input", "{\"text\":\"c\"}").unwrap();
    assert_eq!((canvas.entities(), canvas.steps), (before + 2, 2));
}

#[test]
fn click_shift_click_window_and_crossing_select() {
    let mut canvas = Canvas::new();
    canvas.click("select", [300.0, 24.0], "");
    assert_eq!(canvas.selection.len(), 1, "the inner wall");
    let wall = canvas.selection[0];
    canvas.click("select", [300.0, 0.0], ",\"shift\":true");
    assert_eq!(canvas.selection.len(), 2);
    canvas.click("select", [300.0, 24.0], ",\"shift\":true");
    assert_ne!(canvas.selection, vec![wall]);
    assert_eq!(canvas.selection.len(), 1);
    canvas.drag("select", [240.0, 90.0], [440.0, 310.0]);
    let window = canvas.selection.len();
    assert_eq!(window, 5, "table and four chairs lie wholly inside");
    canvas.drag("select", [430.0, 300.0], [350.0, 200.0]);
    assert!(!canvas.selection.is_empty() && canvas.selection.len() < window, "crossing takes what it touches");
    canvas.click("select", [1000.0, 1000.0], "");
    assert!(canvas.selection.is_empty());
    canvas.send("select", "select-all-objects", "").unwrap();
    let all = canvas.selection.len();
    canvas.send("select", "invert-selection", "").unwrap();
    assert!(canvas.selection.is_empty());
    assert!(all > window);
}

#[test]
fn select_similar_finds_every_chair() {
    let mut canvas = Canvas::new();
    canvas.click("select", [320.0, 120.0], "");
    canvas.send("select", "select-similar", "").unwrap();
    assert_eq!(canvas.selection.len(), 4);
}

#[test]
fn move_copy_rotate_and_delete_each_take_one_step() {
    let mut canvas = Canvas::new();
    let before = canvas.entities();
    canvas.click("select", [320.0, 120.0], "");
    let chair = canvas.selection[0];
    canvas.click("move", [300.0, 120.0], "");
    canvas.click("move", [300.0, 70.0], "");
    assert_eq!((canvas.entities(), canvas.steps), (before, 1));
    let bounds = crate::viewer::dwg_ac1024::canvas::scene(&canvas.snapshot, 0).bounds_of(&[chair]).unwrap();
    assert!((bounds[1] - 50.0).abs() < 1e-6, "{bounds:?}");
    canvas.selection = vec![chair];
    canvas.click("copy", [300.0, 70.0], "");
    canvas.click("copy", [200.0, 70.0], "");
    assert_eq!((canvas.entities(), canvas.steps), (before + 1, 2));
    canvas.send("select", "erase-selection", "").unwrap();
    assert_eq!((canvas.entities(), canvas.steps), (before, 3));
    assert_eq!(canvas.send("move", "erase-selection", "").unwrap_err(), DwgEditorFault::Edit(DwgEditFault::EmptySelection));
}

#[test]
fn dragging_a_grip_edits_the_object() {
    let mut canvas = Canvas::new();
    canvas.click("select", [320.0, 120.0], "");
    let chair = canvas.selection[0];
    let outcome = canvas.drag("select", [320.0, 120.0], [340.0, 120.0]);
    assert!(!outcome.mutations.is_empty(), "the quadrant grip resizes the circle");
    let bounds = crate::viewer::dwg_ac1024::canvas::scene(&canvas.snapshot, 0).bounds_of(&[chair]).unwrap();
    assert!((bounds[2] - bounds[0] - 80.0).abs() < 1e-6, "{bounds:?}");
}

#[test]
fn measuring_reports_distance_area_and_angle_without_mutations() {
    let mut canvas = Canvas::new();
    canvas.click("measure-distance", [0.0, 0.0], "");
    canvas.click("measure-distance", [30.0, 40.0], "");
    assert!(readout(&canvas).starts_with("L 50 "), "{}", readout(&canvas));
    for point in [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]] { canvas.click("measure-area", point, ""); }
    assert!(readout(&canvas).starts_with("A 50 "), "{}", readout(&canvas));
    for point in [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]] { canvas.click("measure-angle", point, ""); }
    assert_eq!(readout(&canvas), "∠ 90°");
    assert_eq!(canvas.steps, 0);
}

#[test]
fn ortho_and_object_snap_aim_the_pointer() {
    let mut canvas = Canvas::new();
    canvas.send("line", "toggle-ortho", "").unwrap();
    canvas.click("line", [700.0, 0.0], "");
    let args = canvas.at([800.0, 7.0], "");
    canvas.send("line", "canvasPointerMove", &args).unwrap();
    assert_eq!(canvas.session.cursor, Some([800.0, 0.0]));
    assert_eq!(canvas.session.snap, "ortho");
    canvas.send("line", "toggle-object-snap", "").unwrap();
    let args = canvas.at([598.0, 1.0], "");
    canvas.send("line", "canvasPointerMove", &args).unwrap();
    assert_eq!((canvas.session.cursor, canvas.session.snap.as_str()), (Some([600.0, 0.0]), "endpoint"));
}

#[test]
fn escape_cancels_then_clears_the_selection() {
    let mut canvas = Canvas::new();
    canvas.click("select", [320.0, 120.0], "");
    canvas.click("circle", [700.0, 0.0], "");
    canvas.send("circle", "canvasEscape", "").unwrap();
    assert!(canvas.session.points.is_empty());
    let outcome = canvas.send("circle", "canvasEscape", "").unwrap();
    assert!(canvas.selection.is_empty());
    assert_eq!(outcome.requests, vec![DwgHostRequest::ArmTool("select")]);
}

#[test]
fn layer_commands_change_the_layer_records() {
    let mut canvas = Canvas::new();
    canvas.send("select", "add-layer", "{\"value\":\"Notes\"}").unwrap();
    assert!(canvas.snapshot.drawing.layers.iter().any(|layer| layer.name == "Notes"));
    assert_eq!(canvas.send("select", "add-layer", "{\"value\":\"Notes\"}").unwrap_err(), DwgEditorFault::Edit(DwgEditFault::DuplicateName));
}

#[test]
fn the_grid_spacing_and_parsers_cover_their_forms() {
    assert_eq!(grid_spacing(1.0), 10.0);
    assert_eq!(grid_spacing(0.01), 1000.0);
    assert_eq!(parse_color("#ff0000").unwrap(), DwgEditColor::True(0xff0000));
    assert_eq!(parse_color("ByLayer").unwrap(), DwgEditColor::ByLayer);
    assert_eq!(parse_lineweight("0.25").unwrap(), DwgEditLineweight::Millimetres(0.25));
    assert!(matches!(parse_property("startAngle", "180").unwrap(), DwgEditProperty::StartAngle(angle) if (angle - std::f64::consts::PI).abs() < 1e-12));
}

#[test]
fn annotation_tools_create_their_objects() {
    let mut canvas = Canvas::new();
    for point in [[700.0, 0.0], [800.0, 0.0], [800.0, 80.0]] { canvas.click("hatch", point, ""); }
    canvas.send("hatch", "canvasCommitDraft", "").unwrap();
    canvas.click("leader", [700.0, 100.0], "");
    canvas.click("leader", [740.0, 140.0], "");
    canvas.send("leader", "canvasCommitDraft", "").unwrap();
    canvas.click("mtext", [700.0, 200.0], "");
    canvas.click("mtext", [800.0, 180.0], "");
    canvas.send("mtext", "engagementSubmit", "{\"value\":\"Note\"}").unwrap();
    canvas.click("dimension-radius", [320.0, 120.0], "");
    canvas.click("dimension-radius", [360.0, 100.0], "");
    assert_eq!(canvas.steps, 4);
}

#[test]
fn the_shared_gesture_fixture_yields_its_objects_and_undo_steps() {
    let parsed = semio_framework_pack_json::parse_bytes(include_bytes!("🧫️fixtures/🖱️gestures.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let cases = semio_framework_pack_json::to_dsl_value(&parsed);
    for case in cases.as_array().expect("cases") {
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        let mut canvas = Canvas::new();
        let before = canvas.entities();
        for step in case.get("steps").and_then(DslValue::as_array).expect("steps") {
            let text = |key: &str| step.get(key).and_then(DslValue::as_str).expect("text field");
            let args = match (step.get("point").and_then(DslValue::as_array), step.get("args")) {
                (Some(point), _) => canvas.at([point[0].as_f64().unwrap(), point[1].as_f64().unwrap()], ""),
                (None, Some(args)) => semio_framework_pack_json::to_json_string(args),
                (None, None) => String::new(),
            };
            canvas.send(text("tool"), text("action"), &args).unwrap_or_else(|fault| panic!("{name}: {fault:?}"));
        }
        assert_eq!((canvas.entities() - before) as u64, case.get("added").and_then(DslValue::as_u64).unwrap(), "{name}");
        assert_eq!(canvas.steps as u64, case.get("undoSteps").and_then(DslValue::as_u64).unwrap(), "{name}");
    }
}

/// ⎋️ Escape during a press: the release that follows draws nothing and selects nothing.
#[test]
fn a_release_after_escape_changes_nothing() {
    let mut canvas = Canvas::new();
    let count = canvas.entities();
    let press = canvas.at([0.0, 0.0], "");
    canvas.send("line", "canvasPointerDown", &press).expect("press");
    canvas.send("line", "canvasEscape", "").expect("escape");
    let release = canvas.send("line", "canvasPointerUp", &press).expect("release");
    assert!(release.mutations.is_empty() && release.selection.is_none());
    assert!(canvas.session.points.is_empty() && canvas.entities() == count);
}

#[test]
fn saving_a_copy_without_the_missing_content_downloads_a_dwg() {
    let mut canvas = Canvas::new();
    canvas.snapshot.record_not_loaded(["TABLESTYLE"]);
    let outcome = canvas.send("select", "save-copy-without-missing-content", "").expect("copy");
    assert!(outcome.mutations.is_empty());
    assert!(matches!(outcome.requests.as_slice(), [DwgHostRequest::Download { filename, data, .. }] if filename.ends_with(".dwg") && !data.is_empty()));
}

#[test]
fn every_export_offers_a_download() {
    let mut canvas = Canvas::new();
    for (action, name) in [("export-svg", "drawing.svg"), ("export-png", "drawing.png"), ("export-pdf", "drawing.pdf"), ("export-dxf", "drawing.dxf")] {
        let outcome = canvas.send("select", action, "").expect(action);
        assert!(matches!(outcome.requests.as_slice(), [DwgHostRequest::Download { filename, data, .. }] if *filename == name && !data.is_empty()), "{action}");
    }
}

const ORIGIN: [f64; 2] = [0.0, 0.0];

impl Canvas {
    fn with(snapshot: DwgSnapshot) -> Self {
        Self { snapshot, ..Self::new() }
    }

    fn input(&mut self, tool: &str, text: &str) -> DwgOutcome {
        self.send(tool, "enter-input", &format!("{{\"text\":{}}}", semio_framework_pack_json::to_json_string(&text.to_string()))).expect(text)
    }

    fn command(&mut self, tool: &str, action: &str, args: &str) -> DwgOutcome {
        self.send(tool, action, args).expect(action)
    }

    fn scene(&self) -> std::rc::Rc<DwgScene> {
        crate::viewer::dwg_ac1024::canvas::scene(&self.snapshot, 0)
    }

    fn bounds(&self, handle: u64) -> [f64; 4] {
        self.scene().bounds_of(&[handle]).expect("drawn")
    }

    fn drawn(&self) -> Vec<u64> {
        selectable(&self.scene())
    }

    fn body(&self, handle: u64) -> DwgEntityBody {
        body_of(&self.snapshot, handle).expect("an entity").clone()
    }

    fn pick(&mut self, point: [f64; 2]) -> u64 {
        self.selection.clear();
        self.click("select", point, "");
        *self.selection.first().expect("something there")
    }
}

/// 🪞️ Mirroring keeps its source unless told otherwise.
#[test]
fn mirror_keeps_the_source_by_default_and_deletes_it_on_request() {
    let mut canvas = Canvas::new();
    let chair = canvas.pick([320.0, 120.0]);
    let before = canvas.entities();
    canvas.click("mirror", [500.0, 0.0], "");
    canvas.click("mirror", [500.0, 100.0], "");
    assert_eq!(canvas.entities(), before + 1);
    canvas.selection = vec![chair];
    canvas.input("mirror", "d");
    canvas.click("mirror", [550.0, 0.0], "");
    canvas.click("mirror", [550.0, 100.0], "");
    assert_eq!(canvas.entities(), before + 1);
}

#[test]
fn repeated_copy_copies_the_original_each_time() {
    let mut canvas = Canvas::new();
    let chair = canvas.pick([320.0, 120.0]);
    let before = canvas.entities();
    canvas.click("copy", [300.0, 120.0], "");
    canvas.click("copy", [900.0, 120.0], "");
    canvas.click("copy", [1100.0, 120.0], "");
    assert_eq!((canvas.entities(), canvas.selection.clone()), (before + 2, vec![chair]));
}

/// 🧺️ A modify tool armed without a selection collects objects until Enter, then asks for the base point.
#[test]
fn a_modify_tool_collects_its_objects_first() {
    let mut canvas = Canvas::new();
    canvas.click("move", [320.0, 120.0], "");
    canvas.drag("move", [240.0, 90.0], [440.0, 310.0]);
    assert!(canvas.selection.len() > 1 && canvas.session.selecting);
    canvas.click("move", [320.0, 120.0], ",\"shift\":true");
    let chosen = canvas.selection.len();
    canvas.command("move", "canvasCommitDraft", "");
    assert!(!canvas.session.selecting);
    canvas.click("move", ORIGIN, "");
    canvas.click("move", [0.0, -50.0], "");
    assert_eq!((canvas.selection.len(), canvas.steps), (chosen, 1));
}

#[test]
fn zoom_and_find_frame_in_canvas_coordinates() {
    let mut canvas = Canvas::new();
    let chair = canvas.pick([320.0, 120.0]);
    canvas.command("select", "zoom-selection", "");
    let origin = canvas.scene().origin();
    assert_eq!(canvas.session.frame, crate::viewer::dwg_ac1024::canvas::canvas_bounds(origin, canvas.bounds(chair)));
    canvas.command("select", "zoom-extents", "");
    assert_eq!(canvas.session.frame, crate::viewer::dwg_ac1024::canvas::canvas_bounds(origin, canvas.scene().bounds().unwrap()));
}

#[test]
fn locked_objects_are_skipped_and_counted() {
    let mut canvas = Canvas::new();
    canvas.command("select", "add-layer", "{\"name\":\"Held\"}");
    let layer = crate::editor::dwg_ac1024::panels::layer_records(&canvas.snapshot).find(|(_, record)| record.common.name == "Held").unwrap().0;
    let chair = canvas.pick([320.0, 120.0]);
    canvas.command("select", "set-selection-layer", &format!("{{\"layer\":\"{layer}\"}}"));
    canvas.command("select", "toggle-layer-locked", &format!("{{\"layer\":\"{layer}\",\"value\":\"true\"}}"));
    assert_eq!(canvas.selection, vec![chair], "layer commands keep the object selection");
    let other = canvas.drawn().into_iter().find(|&handle| handle != chair).unwrap();
    canvas.selection = vec![chair, other];
    let before = canvas.entities();
    canvas.command("select", "erase-selection", "");
    assert_eq!((canvas.entities(), canvas.selection.clone()), (before - 1, vec![chair]));
    assert_eq!((canvas.session.notice.as_str(), canvas.session.notice_count), ("locked-skipped", 1));
}

#[test]
fn a_frozen_layer_cannot_become_current() {
    let mut canvas = Canvas::new();
    canvas.command("select", "add-layer", "{\"name\":\"Cold\"}");
    let layer = crate::editor::dwg_ac1024::panels::layer_records(&canvas.snapshot).find(|(_, record)| record.common.name == "Cold").unwrap().0;
    canvas.command("select", "toggle-layer-frozen", &format!("{{\"layer\":\"{layer}\",\"value\":\"true\"}}"));
    assert_eq!(canvas.send("select", "set-current-layer", &format!("{{\"layer\":\"{layer}\"}}")).unwrap_err(), DwgEditorFault::Refused("frozen-current"));
}

#[test]
fn committing_an_unchanged_or_empty_field_does_nothing() {
    let mut canvas = Canvas::new();
    canvas.pick([320.0, 120.0]);
    for (action, value) in [("set-selection-color", ""), ("set-selection-color", "bylayer"), ("set-selection-lineweight", "*varies*"), ("set-selection-linetype-scale", "1"), ("add-layer", " ")] {
        assert!(canvas.command("select", action, &format!("{{\"value\":\"{value}\"}}")).mutations.is_empty(), "{action} {value}");
    }
    assert!(!canvas.command("select", "set-selection-color", "{\"value\":\"#336699\"}").mutations.is_empty());
}

#[test]
fn typed_distances_and_arrays_reach_their_tools() {
    let mut canvas = Canvas::new();
    for (tool, text) in [("offset", "7"), ("fillet", "3"), ("chamfer", "2,4"), ("polygon", "5")] { canvas.input(tool, text); }
    let options = &canvas.session.options;
    assert_eq!((options.distance2, options.radius, options.sides), (4.0, 3.0, 5));
    assert_eq!(options.distance, 2.0);
    canvas.pick([320.0, 120.0]);
    let before = canvas.entities();
    canvas.input("select", "array 2 3 100 100");
    assert_eq!(canvas.entities(), before + 5);
}

#[test]
fn text_asks_for_height_then_text_and_is_edited_in_place() {
    let mut canvas = Canvas::new();
    let before = canvas.entities();
    canvas.click("text", [700.0, 0.0], "");
    assert_eq!(canvas.session.prompt, "height");
    canvas.command("text", "engagementSubmit", "{\"value\":\"5\"}");
    assert_eq!(canvas.send("text", "engagementSubmit", "{\"value\":\"  \"}").unwrap_err(), DwgEditorFault::Refused("empty-text"));
    canvas.session.open_entry("text", String::new());
    canvas.session.points = vec![[700.0, 0.0]];
    canvas.command("text", "engagementSubmit", "{\"value\":\"Kitchen\"}");
    assert_eq!(canvas.entities(), before + 1);
    let handle = canvas.selection[0];
    canvas.click("select", [701.0, 1.0], "");
    canvas.command("select", "canvasDoubleClick", "");
    assert_eq!((canvas.session.prompt.as_str(), canvas.session.seed.as_str()), ("edit", "Kitchen"));
    canvas.command("select", "engagementSubmit", "{\"value\":\"Bath\"}");
    assert!(matches!(canvas.body(handle), DwgEntityBody::Text(text) if text.value == "Bath" && text.height == 5.0));
}

#[test]
fn hidden_and_isolated_objects_come_back() {
    let mut canvas = Canvas::new();
    let all = canvas.drawn().len();
    canvas.pick([320.0, 120.0]);
    canvas.command("select", "isolate-selection", "");
    assert_eq!(canvas.drawn().len(), 1);
    canvas.command("select", "show-all-hidden", "");
    assert_eq!(canvas.drawn().len(), all);
    canvas.command("select", "hide-selection", "");
    assert!(canvas.selection.is_empty());
    assert_eq!(canvas.drawn().len(), all - 1);
}

#[test]
fn a_polyline_takes_arc_segments_closes_and_takes_points_back() {
    let mut canvas = Canvas::new();
    for point in [[700.0, 0.0], [750.0, 0.0]] { canvas.click("polyline", point, ""); }
    let outcome = canvas.command("arc", "canvasPointerMove", &canvas.at([750.0, 40.0], ""));
    assert_eq!(outcome.requests, vec![DwgHostRequest::ArmTool("polyline")]);
    assert!(canvas.session.arc && canvas.session.points.len() == 2);
    canvas.click("polyline", [750.0, 40.0], "");
    canvas.input("polyline", "l");
    canvas.click("polyline", [700.0, 40.0], "");
    canvas.click("polyline", [600.0, 40.0], "");
    canvas.command("polyline", "canvasDraftBackspace", "");
    canvas.input("polyline", "c");
    let DwgEntityBody::LwPolyline(line) = canvas.body(canvas.selection[0]) else { panic!("a polyline") };
    assert!(line.closed && line.vertices.len() == 4);
    assert!((line.vertices[1].bulge - 1.0).abs() < 1e-9, "a half circle leaves the first segment tangentially");
}

#[test]
fn a_hatch_fills_the_object_picked_inside_with_a_pattern() {
    let mut canvas = Canvas::new();
    canvas.input("rectangle", "700,0");
    canvas.input("rectangle", "@100,60");
    canvas.input("hatch", "p");
    let before = canvas.entities();
    canvas.click("hatch", [750.0, 30.0], "");
    assert_eq!(canvas.entities(), before + 1);
    assert!(matches!(canvas.body(canvas.selection[0]), DwgEntityBody::Hatch(hatch) if !hatch.solid));
}

#[test]
fn backspace_takes_a_point_back_and_erases_only_without_a_tool() {
    let mut canvas = Canvas::new();
    canvas.pick([320.0, 120.0]);
    let before = canvas.entities();
    canvas.click("line", [700.0, 0.0], "");
    canvas.command("line", "canvasDraftBackspace", "");
    canvas.command("line", "canvasDraftBackspace", "");
    assert_eq!(canvas.entities(), before);
    canvas.command("select", "canvasDraftBackspace", "");
    assert_eq!(canvas.entities(), before - 1);
}

#[test]
fn circles_by_two_points_three_points_and_tangents_and_arcs_by_centre() {
    let mut canvas = Canvas::new();
    for (mode, points) in [("circle 2p", vec![[700.0, 0.0], [720.0, 0.0]]), ("circle 3p", vec![[700.0, 100.0], [710.0, 110.0], [720.0, 100.0]])] {
        canvas.input("circle", mode);
        for point in points { canvas.click("circle", point, ""); }
        let DwgEntityBody::Circle(circle) = canvas.body(canvas.selection[0]) else { panic!("a circle") };
        assert!((circle.radius - 10.0).abs() < 1e-9 && (circle.center[0] - 710.0).abs() < 1e-9, "{mode}");
    }
    canvas.input("line", "900,0");
    canvas.input("line", "1000,0");
    canvas.command("line", "canvasCommitDraft", "");
    canvas.input("line", "900,0");
    canvas.input("line", "900,100");
    canvas.command("line", "canvasCommitDraft", "");
    canvas.input("circle", "circle ttr");
    canvas.input("circle", "10");
    canvas.click("circle", [950.0, 0.0], "");
    canvas.click("circle", [900.0, 50.0], "");
    let DwgEntityBody::Circle(circle) = canvas.body(canvas.selection[0]) else { panic!("a circle") };
    assert!((circle.center[0] - 910.0).abs() < 1e-9 && (circle.center[1] - 10.0).abs() < 1e-9, "{:?}", circle.center);
    canvas.input("arc", "arc sce");
    for point in [[1100.0, 0.0], [1090.0, 0.0], [1090.0, 10.0]] { canvas.click("arc", point, ""); }
    assert!(matches!(canvas.body(canvas.selection[0]), DwgEntityBody::Arc(arc) if (arc.radius - 10.0).abs() < 1e-9 && (arc.end_angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9));
}

#[test]
fn right_click_finishes_and_enter_leaves_and_repeats_the_tool() {
    let mut canvas = Canvas::new();
    for point in [[700.0, 0.0], [750.0, 0.0]] { canvas.click("polyline", point, ""); }
    let args = canvas.at([760.0, 0.0], ",\"button\":2");
    assert!(!canvas.command("polyline", "canvasPointerDown", &args).mutations.is_empty());
    assert_eq!(canvas.command("polyline", "canvasCommitDraft", "").requests, vec![DwgHostRequest::ArmTool("select")]);
    assert_eq!(canvas.command("select", "canvasCommitDraft", "").requests, vec![DwgHostRequest::ArmTool("polyline")]);
}

#[test]
fn the_entry_line_reads_names_in_both_languages() {
    let mut canvas = Canvas::new();
    for (name, tool) in [("line", "line"), ("L", "line"), ("linie", "line"), ("move", "move"), ("schieben", "move"), ("Kreis", "circle")] {
        assert_eq!(canvas.input("select", name).requests, vec![DwgHostRequest::ArmTool(tool)], "{name}");
    }
}

#[test]
fn new_objects_get_the_current_properties() {
    let mut canvas = Canvas::new();
    canvas.command("select", "set-current-color", "{\"value\":\"3\"}");
    canvas.command("select", "set-current-lineweight", "{\"value\":\"0.5\"}");
    canvas.click("line", [700.0, 0.0], "");
    canvas.click("line", [800.0, 0.0], "");
    let DwgEntityBody::Line(line) = canvas.body(canvas.selection[0]) else { panic!("a line") };
    assert_eq!((color_text(&line.common.color), lineweight_text(line.common.lineweight)), ("3".to_string(), "0.5".to_string()));
}

/// 📦️ Without blocks the insert tool says so and hands the canvas back.
#[test]
fn insert_is_refused_without_blocks() {
    let mut canvas = Canvas::with(crate::editor::dwg_ac1024::new_drawing());
    let outcome = canvas.click("insert", ORIGIN, "");
    assert!(outcome.mutations.is_empty());
    assert_eq!((canvas.session.notice.as_str(), outcome.requests), ("no-blocks", vec![DwgHostRequest::ArmTool("select")]));
}

#[test]
fn another_document_resets_the_sheet_the_selection_and_the_framing() {
    let mut canvas = Canvas::new();
    canvas.command("select", "zoom-extents", "");
    canvas.pick([320.0, 120.0]);
    canvas.snapshot.header.strings.version_guid = "another".into();
    canvas.command("select", "canvasPointerMove", &canvas.at(ORIGIN, ""));
    assert!(canvas.selection.is_empty() && canvas.session.frame_revision == 0 && canvas.session.space == 0);
}

#[test]
fn an_empty_drawing_is_a_complete_document() {
    let snapshot = crate::editor::dwg_ac1024::new_drawing();
    let bytes = semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_dwg(&snapshot).expect("saves");
    assert!(bytes.len() > 1024, "{}", bytes.len());
    let reopened = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(&bytes).expect("reopens");
    assert!(reopened.drawing.layers.iter().any(|layer| layer.name == "0"));
}
