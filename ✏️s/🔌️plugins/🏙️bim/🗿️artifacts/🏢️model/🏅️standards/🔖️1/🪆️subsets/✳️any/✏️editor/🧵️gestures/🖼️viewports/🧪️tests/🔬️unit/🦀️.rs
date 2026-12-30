//! 🧪️ The sheet tools: standard scales, picking and moving viewports to the whole millimetre, scaling by the corner handle, nothing written for a press that did not travel, the place tool and the ghosts.

use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::PaperRect;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::P;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Pointer, Step, Surface, ToolContext, ToolEvent};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{dist, point2};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Tool, PICK_PIXELS};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_entities::editor::bim::entities::sheets::{next_view, scale_of};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_mut_any_146::standards::v1::subsets::any::schema::mutations::create_viewport::CreateViewport;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_mut_any_37::standards::v1::subsets::any::schema::mutations::set_viewport::SetViewport;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::windows::{place, WINDOW_PADDING};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::{PlacedViewport, SheetLayout};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{view_is_drawn, Viewport};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::{context_pick, layout, set};
use semio_s_artifact_bim_model_coordination::editor::bim::gestures::viewports::{nearest_scale, SERIES, Arrange, handles, Place, VIEW_MISSING};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Modifiers;
use semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::testkit::{house_with_sheets, inferred};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

fn pointer(at: P) -> Pointer {
    Pointer { at, modifiers: Modifiers::default(), tolerance: 0.5 }
}

struct Rig {
    model: ModelSnapshot,
    inference: ModelInference,
}

fn rig() -> Rig {
    let model = house_with_sheets();
    let inference = inferred(&model);
    Rig { model, inference }
}

impl Rig {
    fn context(&self, selected: &'static [String]) -> ToolContext<'_> {
        let mut context = ToolContext::new(&self.model, &self.inference, Surface::Sheet { sheet: "sh-plans".into() }, "seed");
        context.selected = selected;
        context
    }

    fn window(&self, viewport: &str) -> PaperRect {
        self.inference.sheet_layouts["sh-plans"].viewports.iter().find(|placed| placed.viewport == viewport).expect("a placed viewport").window
    }
}

fn centre(window: &PaperRect) -> P {
    [window.x + window.width / 2.0, window.y + window.height / 2.0]
}

fn selected(ids: &[&str]) -> &'static [String] {
    Box::leak(ids.iter().map(|id| id.to_string()).collect::<Vec<_>>().into_boxed_slice())
}

#[test]
fn the_nearest_standard_scale_is_found_on_the_logarithmic_scale() {
    for (wanted, scale) in [(90.0, 100), (60.0, 50), (1500.0, 1000), (0.4, 1), (160.0, 150), (180.0, 200), (110.0, 100), (240.0, 250)] {
        assert_eq!(nearest_scale(wanted), scale, "{wanted}");
    }
    assert!(SERIES.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn a_press_selects_the_viewport_under_the_pointer_and_a_drag_moves_it_to_the_whole_millimetre() {
    let rig = rig();
    let mut context = rig.context(&[]);
    let window = rig.window("vp-ground");
    let start = centre(&window);
    let mut tool = Arrange::default();
    let pressed = tool.event(&mut context, &ToolEvent::Down(pointer(start)));
    assert_eq!(pressed.pick.as_ref().map(|pick| pick.targets.clone()), Some(vec![("viewport".to_string(), "vp-ground".to_string())]));
    assert!(pressed.mutations.is_empty());
    assert!(tool.preview(&context).is_empty());
    tool.event(&mut context, &ToolEvent::Move(pointer([start[0] + 20.4, start[1] + 10.2])));
    assert!(!tool.preview(&context).is_empty());
    let released = tool.event(&mut context, &ToolEvent::Up(pointer([start[0] + 20.4, start[1] + 10.2])));
    let [ModelMutation::SetViewport(set)] = released.mutations.as_slice() else { panic!("one set-viewport: {released:?}") };
    assert_eq!(set.id, "vp-ground");
    assert_eq!((set.position, set.scale), (Some(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2 { x: 50.0, y: 40.0 }), None));
    assert!(tool.preview(&context).is_empty());
}

#[test]
fn shift_moves_in_tenths_of_a_millimetre() {
    let rig = rig();
    let mut context = rig.context(&[]);
    let start = centre(&rig.window("vp-ground"));
    let mut tool = Arrange::default();
    tool.event(&mut context, &ToolEvent::Down(pointer(start)));
    let fine = Pointer { modifiers: Modifiers { shift: true, ..Modifiers::default() }, ..pointer([start[0] + 20.44, start[1]]) };
    let released = tool.event(&mut context, &ToolEvent::Up(fine));
    let [ModelMutation::SetViewport(set)] = released.mutations.as_slice() else { panic!("one set-viewport") };
    assert_eq!(set.position.map(|position| position.x), Some(50.4));
}

#[test]
fn a_press_that_did_not_travel_writes_nothing() {
    let rig = rig();
    let mut context = rig.context(&[]);
    let start = centre(&rig.window("vp-ground"));
    let mut tool = Arrange::default();
    tool.event(&mut context, &ToolEvent::Down(pointer(start)));
    let released = tool.event(&mut context, &ToolEvent::Up(pointer([start[0] + 0.7, start[1] - 0.6])));
    assert!(released.mutations.is_empty() && released.refused.is_none());
}

#[test]
fn a_press_on_the_bare_paper_clears_the_selection() {
    let rig = rig();
    let mut context = rig.context(selected(&["vp-ground"]));
    let mut tool = Arrange::default();
    let pressed = tool.event(&mut context, &ToolEvent::Down(pointer([2.0, 2.0])));
    assert_eq!(pressed.pick.as_ref().map(|pick| (pick.targets.len(), pick.merge)), Some((0, "replace")));
}

#[test]
fn dragging_the_corner_handle_of_a_selected_viewport_scales_it_to_a_standard_scale() {
    let rig = rig();
    let mut context = rig.context(selected(&["vp-ground"]));
    let window = rig.window("vp-ground");
    let handle = [window.right(), window.bottom()];
    let mut tool = Arrange::default();
    let pressed = tool.event(&mut context, &ToolEvent::Down(pointer(handle)));
    assert!(pressed.pick.is_none(), "the handle press keeps the selection");
    let content = window.width - 10.0;
    let half = [window.x + 10.0 + content / 2.0, handle[1]];
    tool.event(&mut context, &ToolEvent::Move(pointer(half)));
    assert!(!tool.preview(&context).is_empty());
    let released = tool.event(&mut context, &ToolEvent::Up(pointer(half)));
    let [ModelMutation::SetViewport(set)] = released.mutations.as_slice() else { panic!("one set-viewport: {released:?}") };
    assert_eq!((set.id.as_str(), set.scale, set.position), ("vp-ground", Some(200), None));
}

#[test]
fn the_scale_handle_uses_pointer_displacement_and_ignores_clicks() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧫️scale-handle.json")).expect("scale handle vectors");
    for case in vectors.as_array().expect("cases") {
        let mut rig = rig();
        let placed = rig.inference.sheet_layouts.get_mut("sh-plans").unwrap().viewports.iter_mut().find(|placed| placed.viewport == "vp-ground").unwrap();
        placed.window.width = case["width"].as_f64().unwrap();
        placed.cropped = case["cropped"].as_bool().unwrap();
        placed.scale = case["scale"].as_u64().unwrap() as u32;
        let handle = [placed.window.right(), placed.window.bottom()];
        let start = [handle[0] + case["grabOffset"].as_f64().unwrap(), handle[1]];
        let end = [start[0] + case["delta"].as_f64().unwrap(), start[1] + case["deltaY"].as_f64().unwrap_or_default()];
        let mut context = rig.context(selected(&["vp-ground"]));
        let mut tool = Arrange::default();
        assert!(tool.event(&mut context, &ToolEvent::Down(pointer(start))).mutations.is_empty());
        if let Some(excursion) = case["excursion"].as_f64() {
            tool.event(&mut context, &ToolEvent::Move(pointer([start[0] + excursion, start[1]])));
        }
        tool.event(&mut context, &ToolEvent::Move(pointer(end)));
        let expected = case["expected"].as_u64().map(|value| value as u32);
        assert_eq!(!tool.preview(&context).is_empty(), expected.is_some(), "{case}");
        let released = tool.event(&mut context, &ToolEvent::Up(pointer(end)));
        match expected {
            None => assert!(released.mutations.is_empty(), "{case}"),
            Some(scale) => {
                let [ModelMutation::SetViewport(set)] = released.mutations.as_slice() else { panic!("one set-viewport: {released:?}") };
                assert_eq!((set.scale, set.crop.as_ref()), (Some(scale), None), "{case}");
            }
        }
    }
}

#[test]
fn a_context_menu_selects_the_viewport_under_the_pointer_and_keeps_the_selection_elsewhere() {
    let rig = rig();
    let context = rig.context(selected(&["vp-ground"]));
    let (own, other) = (rig.window("vp-ground"), rig.window("vp-first"));
    let picked = |at: P| context_pick(&context, &pointer(at)).pick.map(|pick| pick.targets);
    assert_eq!(picked(centre(&other)), Some(vec![("viewport".to_string(), "vp-first".to_string())]));
    for kept in [centre(&own), [own.right(), own.bottom()], [2.0, 2.0]] {
        assert_eq!(picked(kept), None, "{kept:?}");
    }
}

#[test]
fn the_handles_belong_to_the_selected_viewports_only() {
    let rig = rig();
    let layout = &rig.inference.sheet_layouts["sh-plans"];
    assert_eq!(handles(layout, &[]).len(), 0);
    let marks = handles(layout, &["vp-first".to_string()]);
    assert_eq!(marks.len(), 1);
    let window = rig.window("vp-first");
    assert_eq!(marks[0].points, vec![window.right(), window.bottom()]);
}

#[test]
fn escape_drops_the_drag() {
    let rig = rig();
    let mut context = rig.context(&[]);
    let start = centre(&rig.window("vp-ground"));
    let mut tool = Arrange::default();
    tool.event(&mut context, &ToolEvent::Down(pointer(start)));
    tool.event(&mut context, &ToolEvent::Move(pointer([start[0] + 30.0, start[1]])));
    tool.event(&mut context, &ToolEvent::Escape);
    assert!(tool.preview(&context).is_empty());
    assert!(tool.event(&mut context, &ToolEvent::Up(pointer([start[0] + 30.0, start[1]]))).mutations.is_empty());
}

#[test]
fn a_click_with_the_place_tool_puts_the_selected_view_on_the_sheet_and_selects_the_viewport() {
    let rig = rig();
    let mut context = rig.context(selected(&["v-section-b"]));
    let mut tool = Place::default();
    tool.event(&mut context, &ToolEvent::Move(pointer([100.2, 120.7])));
    assert!(!tool.preview(&context).is_empty());
    let placed = tool.event(&mut context, &ToolEvent::Down(pointer([100.2, 120.7])));
    let [ModelMutation::CreateViewport(create)] = placed.mutations.as_slice() else { panic!("one create-viewport: {placed:?}") };
    assert_eq!((create.viewport.sheet.as_str(), create.viewport.view.as_str()), ("sh-plans", "v-section-b"));
    assert_eq!((create.viewport.position.x, create.viewport.position.y), (100.0, 121.0));
    assert_eq!(placed.pick.as_ref().map(|pick| pick.targets.clone()), Some(vec![("viewport".to_string(), create.id.clone())]));
}

#[test]
fn the_place_tool_puts_the_schedule_picked_in_the_library_on_the_sheet_as_a_table() {
    let mut rig = rig();
    rig.model.schedules.cold_insert("sch-walls".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::schedule_kit::preset("wall", "Walls").expect("the wall preset"));
    let mut context = rig.context(&[]);
    context.library = selected(&["sch-walls"]);
    let placed = Place::default().event(&mut context, &ToolEvent::Down(pointer([60.0, 60.0])));
    let [ModelMutation::CreateViewport(create)] = placed.mutations.as_slice() else { panic!("one create-viewport: {placed:?}") };
    assert_eq!(create.viewport.view, "sch-walls");
    assert!(create.viewport.table.is_some());
}

#[test]
fn the_place_tool_takes_the_next_view_that_is_not_on_the_sheet_without_a_selected_one() {
    let rig = rig();
    let mut context = rig.context(&[]);
    let placed = Place::default().event(&mut context, &ToolEvent::Down(pointer([60.0, 60.0])));
    let [ModelMutation::CreateViewport(create)] = placed.mutations.as_slice() else { panic!("one create-viewport: {placed:?}") };
    assert!(!["v-plan-st-ground", "v-plan-st-first"].contains(&create.viewport.view.as_str()));
    assert_ne!(create.viewport.view, "v-3d");
}

#[test]
fn the_place_tool_uses_the_shown_ceiling_plan_and_keeps_an_explicit_selection_first() {
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
    let mut rig = rig();
    let mut ceiling = rig.model.views["v-plan-st-ground"].clone();
    ceiling.kind = ViewKind::CeilingPlan;
    rig.model.views.cold_insert("zz-ceiling-plan".into(), ceiling);
    for (selection, expected) in [(&[][..], "zz-ceiling-plan"), (selected(&["v-section-b"]), "v-section-b")] {
        let mut context = rig.context(selection);
        context.working = "st-ground";
        context.on_view = Some("zz-ceiling-plan".into());
        let placed = Place::default().event(&mut context, &ToolEvent::Down(pointer([60.0, 60.0])));
        let [ModelMutation::CreateViewport(create)] = placed.mutations.as_slice() else { panic!("one create-viewport: {placed:?}") };
        assert_eq!(create.viewport.view, expected);
    }
}

#[test]
fn the_place_tool_skips_the_shown_plan_if_it_is_already_on_the_sheet() {
    let rig = rig();
    let mut context = rig.context(&[]);
    context.working = "st-ground";
    context.on_view = Some("v-plan-st-ground".into());
    let placed = Place::default().event(&mut context, &ToolEvent::Down(pointer([60.0, 60.0])));
    let [ModelMutation::CreateViewport(create)] = placed.mutations.as_slice() else { panic!("one create-viewport: {placed:?}") };
    assert_eq!(Some(create.viewport.view.clone()), next_view(&rig.model, "sh-plans"));
}


#[test]
fn the_place_preview_draws_and_moves_the_reflected_ceiling_linework_without_writing() {
    use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanKind, PlanPolyline, PlanStyle, PlanText, PlanVertex};
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind;
    let vector: serde_json::Value = serde_json::from_str(include_str!("🧫️ceiling-preview.json")).expect("sheet preview vector");
    let number = |value: &serde_json::Value| value.as_f64().expect("coordinate");
    let key = vector["view"].as_str().expect("view id");
    let label = vector["label"].as_str().expect("view label");
    let mut rig = rig();
    let mut ceiling = rig.model.views["v-plan-st-ground"].clone();
    ceiling.kind = ViewKind::CeilingPlan;
    ceiling.scale = vector["scale"].as_u64().expect("drawing scale") as u32;
    ceiling.name = label.into();
    rig.model.views.cold_insert(key.into(), ceiling);
    let mut drawing = rig.inference.view_linework["v-plan-st-ground"].clone();
    drawing.rescaled.clear();
    drawing.lines.regions.clear();
    let bounds = &vector["bounds"];
    drawing.lines.bounds = PlanBounds { min_x: number(&bounds[0]), min_y: number(&bounds[1]), max_x: number(&bounds[2]), max_y: number(&bounds[3]) };
    drawing.lines.polylines = vec![PlanPolyline { id: "ceiling-line".into(), element: "ceiling".into(), kind: PlanKind::WallOutline, style: PlanStyle::Projection, closed: false,
        vertices: vector["vertices"].as_array().expect("drawn path").iter().map(|point| PlanVertex { x: number(&point[0]), y: number(&point[1]), bulge: 0.0 }).collect() }];
    let annotation = vector["annotation"]["label"].as_str().expect("text annotation");
    let point = &vector["annotation"]["anchor"];
    drawing.lines.texts = vec![PlanText { id: "ceiling-label".into(), element: "ceiling".into(), kind: PlanKind::WallOutline, style: PlanStyle::Annotation,
        x: number(&point[0]), y: number(&point[1]), rotation: 0.0, label: annotation.into(), detail: String::new(), measure: None, height: 0.0 }];
    rig.inference.view_linework.insert(key.into(), drawing);
    let mut context = rig.context(&[]);
    context.on_view = Some(key.into());
    let mut tool = Place::default();
    for state in [&vector["first"], &vector["second"]] {
        let pointer = pointer([number(&state["pointer"][0]), number(&state["pointer"][1])]);
        assert!(tool.event(&mut context, &ToolEvent::Move(pointer)).mutations.is_empty());
        let marks = tool.preview(&context).marks;
        let points: Vec<_> = state["points"].as_array().expect("paper path").iter().map(number).collect();
        assert!(marks.iter().any(|mark| !mark.closed && mark.style == Style::Ghost && mark.points == points), "{marks:?}");
        assert!(marks.iter().any(|mark| mark.text.contains(label)));
        assert!(marks.iter().any(|mark| mark.text == annotation && mark.points == [number(&state["annotation"][0]), number(&state["annotation"][1])]));
    }
    assert!(tool.event(&mut context, &ToolEvent::Escape).mutations.is_empty());
    assert!(tool.preview(&context).is_empty());
    drop(context);
    let outside = &mut rig.inference.view_linework.get_mut(key).expect("reference drawing").lines.texts[0];
    outside.x = 0.0;
    outside.y = 0.0;
    let crop = &vector["drag"]["crop"];
    let mut viewport = rig.model.viewports["vp-ground"].clone();
    viewport.view = key.into();
    viewport.scale = vector["scale"].as_u64().expect("drawing scale") as u32;
    viewport.crop = Some(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewCrop {
        min: point2([number(&crop[0]), number(&crop[1])]), max: point2([number(&crop[2]), number(&crop[3])]),
    });
    rig.model.viewports.cold_insert("vp-ground".into(), viewport);
    let mut context = rig.context(&[]);
    let start = centre(&rig.window("vp-ground"));
    let event_point = |variant: &str| {
        let movement = &vector["drag"][variant];
        pointer([start[0] + number(&movement[0]), start[1] + number(&movement[1])])
    };
    let mut tool = Arrange::default();
    tool.event(&mut context, &ToolEvent::Down(pointer(start)));
    assert!(tool.preview(&context).is_empty());
    assert!(tool.event(&mut context, &ToolEvent::Move(event_point("below"))).mutations.is_empty());
    assert!(tool.preview(&context).is_empty());
    assert!(tool.event(&mut context, &ToolEvent::Move(event_point("above"))).mutations.is_empty());
    let points: Vec<_> = vector["drag"]["points"].as_array().expect("clipped paper path").iter().map(number).collect();
    let marks = tool.preview(&context).marks;
    assert!(marks.iter().any(|mark| !mark.closed && mark.style == Style::Ghost && mark.points == points), "{marks:?}");
    assert!(!marks.iter().any(|mark| mark.text == annotation));
    let release = tool.event(&mut context, &ToolEvent::Up(event_point("above")));
    let [ModelMutation::SetViewport(update)] = release.mutations.as_slice() else { panic!("one move: {release:?}") };
    let published = &vector["drag"]["publishedPosition"];
    assert_eq!(update.position, Some(point2([number(&published[0]), number(&published[1])])));
    assert!(tool.preview(&context).is_empty());
}

#[test]
fn off_frame_geometry_spends_the_projection_budget_after_visible_anchors() {
    use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanKind, PlanPolyline, PlanStyle, PlanVertex};
    let vector: serde_json::Value = serde_json::from_str(include_str!("🧫️ceiling-preview.json")).expect("sheet preview vector");
    let workload = &vector["projection"];
    let coordinates = |value: &serde_json::Value| value.as_array().expect("coordinates").iter().map(|number| number.as_f64().expect("number")).collect::<Vec<_>>();
    let vertex = |x, y| PlanVertex { x, y, bulge: 0.0 };
    let vertices = |row: &serde_json::Value| row.as_array().expect("world path").iter().map(|position| {
        let point = coordinates(position);
        vertex(point[0], point[1])
    }).collect::<Vec<_>>();
    let line = |name: &str, vertices| PlanPolyline { id: name.into(), element: name.into(), kind: PlanKind::WallOutline, style: PlanStyle::Projection, closed: false, vertices };
    let outside = &workload["outside"];
    let outside_vertices = || {
        let first = coordinates(&outside["first"]);
        let stride = outside["stride"].as_f64().expect("outside step");
        (0..outside["points"].as_u64().expect("outside count")).map(|i| vertex(first[0] + i as f64 * stride, first[1])).collect::<Vec<_>>()
    };
    let mut rig = rig();
    let mut view = rig.model.views["v-plan-st-ground"].clone();
    view.scale = vector["scale"].as_u64().expect("drawing scale") as u32;
    rig.model.views.cold_insert("projection-budget".into(), view);
    let mut drawing = rig.inference.view_linework["v-plan-st-ground"].clone();
    drawing.rescaled.clear();
    drawing.lines.regions.clear();
    drawing.lines.texts.clear();
    let bounds = coordinates(&vector["bounds"]);
    drawing.lines.bounds = PlanBounds { min_x: bounds[0], min_y: bounds[1], max_x: bounds[2], max_y: bounds[3] };
    drawing.lines.polylines = vec![line("outside-a", outside_vertices()), line("outside-b", outside_vertices()),
        line("visible", vertices(&workload["visible"]["world"])), line("crossing", vertices(&workload["crossing"]["world"]))];
    rig.inference.view_linework.insert("projection-budget".into(), drawing);
    let mut context = rig.context(selected(&["projection-budget"]));
    let mut tool = Place::default();
    let position = coordinates(&vector["first"]["pointer"]);
    assert!(tool.event(&mut context, &ToolEvent::Move(pointer([position[0], position[1]]))).mutations.is_empty());
    let marks = tool.preview(&context).marks;
    assert!(marks.iter().any(|mark| !mark.closed && mark.points == coordinates(&workload["visible"]["paper"])), "{marks:?}");
    assert!(!marks.iter().any(|mark| !mark.closed && mark.points == coordinates(&workload["crossing"]["paper"])), "{marks:?}");
}

#[test]
fn the_tools_do_nothing_off_a_sheet_surface() {
    let rig = rig();
    let mut context = ToolContext::new(&rig.model, &rig.inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    assert_eq!(Arrange::default().event(&mut context, &ToolEvent::Down(pointer([40.0, 40.0]))), Step::default());
    assert_eq!(Place::default().event(&mut context, &ToolEvent::Down(pointer([40.0, 40.0]))), Step::refuse(VIEW_MISSING));
}
