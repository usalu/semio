//! 🖱️ Ephemeral viewport marquee state and hit-testing for the Canvas2d model/results windows.

use super::fem2d_hit_test;

use super::interaction_select_effect;

use super::Fem2dPick;

use super::FEM2D_GRANULARITY_ELEMENT;

use super::FEM2D_GRANULARITY_LOAD;

use super::FEM2D_GRANULARITY_NODE;

use super::FEM2D_GRANULARITY_REGION;

use super::FEM2D_GRANULARITY_SUPPORT;
use super::fem2d_element_endpoints;
use super::find_node_2d;
use super::screen_2d;
use super::fem2d_load_glyph;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_os_kernel::Viewport2d;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfigMutation;
use semio_plugin::ViewModel;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use semio_framework_geometry::geom_sel;
use semio_framework_geometry::Point;

type Fem2dMutation = semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

//#region 🔖️Constants
pub const FEM2D_UTILITY_SELECT_DIRECT: &str = "selectDirect";
pub const FEM2D_UTILITY_SELECT_MARQUEE: &str = "selectMarquee";
pub const FEM2D_UTILITY_SELECT_LASSO: &str = "selectLasso";
pub const FEM2D_UTILITY_EDIT_BOUNDARY: &str = "editBoundary";
pub const FEM2D_UTILITY_DRAW_REGION: &str = "drawRegion";
pub const FEM2D_UTILITY_PAN: &str = "transformMove";
pub const FEM2D_UTILITY_TRANSFORM: &str = "transform";

pub const FEM2D_MARQUEE_THRESHOLD_PX: f64 = 4.0;
/// 📏️ Points of a drag path one release may carry (the shell decimates a lasso to this).
pub const FEM2D_RELEASE_PATH_MAX: usize = 512;
const SELECTION_DRAG_DIRECTION_THRESHOLD_PX: f64 = 4.0;
//#endregion 🔖️Constants

//#region 🔖️GestureStore
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fem2dCanvasGesture {
    pub tracking: bool,
    pub active: bool,
    pub method: String,
    pub canvas_points: Vec<(f64, f64)>,
    pub layer_points: Vec<(f64, f64)>,
}

use semio_s_artifact_fem_2d_mesh_regions::standards::v1::subsets::any::schema::mutations::change_region::{Fem2dBoundaryPointEdit, Fem2dBoundaryVertexEdit};
#[derive(Clone, semio_framework_value::RetireOwned)]
enum BoundaryGesture { Point(Fem2dBoundaryPointEdit), Vertex(Fem2dBoundaryVertexEdit) }
struct BoundaryOwner { instance: u32, active: bool, owner: semio_framework_value::retirement::controlled::ControlledRetirement<(String, String, String, BoundaryGesture, (f64, f64), [u8; 32])> }
const BOUNDARY_OWNER_CAPACITY: usize = 32;
struct PolygonOwner { instance: u32, active: bool, owner: semio_framework_value::retirement::controlled::ControlledRetirement<(String, String, Vec<[f64; 2]>)> }
const POLYGON_OWNER_CAPACITY: usize = 32;
thread_local! {
    static BOUNDARY_DRAGS: RefCell<Vec<BoundaryOwner>> = const { RefCell::new(Vec::new()) };
    static REGION_POLYGONS: RefCell<Vec<PolygonOwner>> = const { RefCell::new(Vec::new()) };
    static GESTURES: RefCell<HashMap<String, Fem2dCanvasGesture>> = RefCell::new(HashMap::new());
}

pub fn gesture_for_window(window_id: &str) -> Fem2dCanvasGesture {
    GESTURES.with(|store| store.borrow().get(window_id).cloned().unwrap_or_default())
}

fn set_gesture(window_id: &str, gesture: Fem2dCanvasGesture) {
    GESTURES.with(|store| {
        store.borrow_mut().insert(window_id.to_string(), gesture);
    });
}

fn take_gesture(window_id: &str) -> Fem2dCanvasGesture {
    GESTURES.with(|store| store.borrow_mut().remove(window_id).unwrap_or_default())
}

fn append_gesture_samples(gesture: &mut Fem2dCanvasGesture, samples: &[(f64, f64)], camera: &Viewport2d, width: f64, height: f64) {
    let lasso = gesture.method == "lasso";
    let retained = gesture.canvas_points.len();
    semio_framework::interaction::gesture::append_selection_drag_points(&mut gesture.canvas_points, &mut gesture.active, lasso, samples, FEM2D_MARQUEE_THRESHOLD_PX);
    let begin = if lasso { retained } else { gesture.layer_points.clear(); 0 };
    for &(x, y) in gesture.canvas_points.iter().skip(begin) {
        gesture.layer_points.push(canvas_to_layer(camera, x, y, width, height));
    }
}

pub fn clear_gesture(window_id: &str) {
    GESTURES.with(|store| {
        store.borrow_mut().remove(window_id);
    });
}

pub fn fem2d_active_utility(view: &ViewModel) -> &str {
    view.window_utility(None).unwrap_or(FEM2D_UTILITY_SELECT_DIRECT)
}

pub fn fem2d_addressed_window_id(view: &ViewModel, fault: &str) -> Result<String, Fault> {
    view.window_id.clone().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("fem.canvas.window-required"), format!("{fault}: the gesture names no window")))
}

fn fem2d_selection_method_for_utility(utility: &str) -> Option<&'static str> {
    match utility {
        FEM2D_UTILITY_SELECT_MARQUEE => Some("rectangle"),
        FEM2D_UTILITY_SELECT_LASSO => Some("lasso"),
        _ => None,
    }
}

pub fn fem2d_is_marquee_utility(utility: &str) -> bool {
    fem2d_selection_method_for_utility(utility).is_some()
}

const FEM2D_MARQUEE_STROKE: [f64; 4] = [0.22, 0.74, 0.97, 0.9];
const FEM2D_MARQUEE_FILL: [f64; 4] = [0.22, 0.74, 0.97, 0.12];

pub fn fem2d_canvas_meta_utility_layer(utility: &str) -> semio_framework_pack_json::Value {
    let mut layer = semio_framework_pack_json::json!({
        "id": "meta:utility",
        "role": "meta",
        "utility": utility,
        "leftDragPans": utility == FEM2D_UTILITY_SELECT_DIRECT,
        "releaseAfterMove": utility == FEM2D_UTILITY_SELECT_DIRECT,
        "rightDragPans": true,
    });
    if let (Some(object), Some(method)) = (layer.as_object_mut(), fem2d_selection_method_for_utility(utility)) {
        object.insert("localDrag", semio_framework_pack_json::json!(method));
    }
    layer
}

pub fn fem2d_gesture_window_id_for_render(view: &ViewModel, window_kind_id: &str) -> Option<String> {
    if let Some(id) = view.window_id.clone() {
        return Some(id);
    }
    view.window_instances.iter().find(|window| window.window_kind_id == window_kind_id).map(|window| window.id.clone())
}

/// 🫧️ The two layer lanes of one canvas frame: the structure layers (the document and its results) and the OVERLAY layers
/// (hover and selection emphasis, the gumball, the marquee) a host draws on top. A selection or hover change moves only
/// `overlay_layers_json`.
pub struct Fem2dCanvasLayers {
    pub layers_json: String,
    pub overlay_layers_json: String,
}

/// 🫧️ Whether a layer rides the overlay lane (`"overlay": true`).
pub fn fem2d_layer_is_overlay(layer: &semio_framework_pack_json::Value) -> bool {
    layer.as_object().and_then(|object| object.get("overlay")).is_some_and(|flag| matches!(flag, semio_framework_pack_json::Value::Bool(true)))
}

fn fem2d_mark_overlay(mut layer: semio_framework_pack_json::Value) -> semio_framework_pack_json::Value {
    if let Some(object) = layer.as_object_mut() {
        object.insert("overlay", semio_framework_pack_json::Value::Bool(true));
    }
    layer
}

/// 🖼️ Finishes a frame: the meta-utility layer first, then the structure layers; the layers already marked overlay, the
/// gumball meta and the marquee ride the overlay lane.
pub fn fem2d_finish_canvas_layers(layers: Vec<semio_framework_pack_json::Value>, window_instance_id: Option<&str>, polygon_owner: Option<(u32, &str)>, active_utility: &str, gumball_meta: Option<semio_framework_pack_json::Value>) -> Fem2dCanvasLayers {
    let (mut overlay, mut base): (Vec<_>, Vec<_>) = layers.into_iter().partition(fem2d_layer_is_overlay);
    base.insert(0, fem2d_canvas_meta_utility_layer(active_utility));
    overlay.splice(0..0, gumball_meta.map(fem2d_mark_overlay));
    if let Some(window_id) = window_instance_id {
        overlay.extend(fem2d_marquee_overlay_layers(&gesture_for_window(window_id)).into_iter().map(fem2d_mark_overlay));
        if let Some(owner) = polygon_owner { if active_utility == FEM2D_UTILITY_DRAW_REGION { overlay.extend(polygon_overlay_layers(owner, window_id).into_iter().map(fem2d_mark_overlay)); } }
    }
    let encode = |layers| semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Array(layers));
    Fem2dCanvasLayers { layers_json: encode(base), overlay_layers_json: encode(overlay) }
}

fn canvas_to_layer(camera: &Viewport2d, x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let zoom = if camera.zoom.abs() < 1e-9 { 1.0 } else { camera.zoom };
    ((x - width * 0.5) / zoom + camera.x, (y - height * 0.5) / zoom + camera.y)
}

fn partial_window_refresh(body_key: &str) -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: vec![body_key.to_owned()],
        panel_bodies: Vec::new(),
        utilities: false,
        tools: false,
        engagements: false,
        measures: false,
        labels: false,
    }
}

//#endregion 🔖️GestureStore

//#region 🔖️MarqueeGeometry
/// 🪪️ A boundary mutation bound to the exact admitted document revision.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "commit-canvas-boundary")]
pub struct CanvasBoundaryCommit {
    pub document_id: String,
    pub revision: String,
    #[dsl(block)]
    pub change: semio_s_artifact_fem_2d_mesh_regions::standards::v1::subsets::any::schema::mutations::change_region::ChangeRegion,
}


/// 🖼️ Projects the current region outline into the canvas overlay.

pub fn polygon_overlay_layers(owner: (u32, &str), window_id: &str) -> Vec<semio_framework_pack_json::Value> {

    REGION_POLYGONS.with(|store| {

        let store = store.borrow();

        let Some((_, _, points)) = store.iter().find(|entry| entry.instance == owner.0 && entry.active && entry.owner.original().is_some_and(|(document, window, _)| document == owner.1 && window == window_id)).and_then(|entry| entry.owner.original()) else { return Vec::new() };

        let mut segments = Vec::new();

        for (index, point) in points.iter().enumerate() {

            let at = screen_2d(point[0], point[1]);

            segments.push(semio_framework_pack_json::json!({ "kind": if index == 0 { "move" } else { "line" }, "to": [at.0, at.1] }));

        }

        if points.len() >= 3 { segments.push(semio_framework_pack_json::json!({ "kind": "close" })); }

        let mut layers = vec![marquee_overlay_layer("overlay:region-draft", segments)];

        for (index, point) in points.iter().enumerate() {

            let at = screen_2d(point[0], point[1]);

            layers.push(semio_framework_pack_json::json!({ "kind": "circle", "id": format!("overlay:region-point-{index}"), "x": at.0 - 4.0, "y": at.1 - 4.0, "width": 8.0, "height": 8.0, "color": "#38bdf8", "selected": true, "overlay": true }));

        }

        layers

    })

}



/// ✏️ Adds a polygon point or opens the region form when its first point is clicked.

pub fn polygon_pointer_down(owner: (u32, &str), camera: &Viewport2d, view: &ViewModel, body: &str, x: f64, y: f64, width: f64, height: f64) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {

    let window = fem2d_addressed_window_id(view, "fem2d.draw-region")?;

    if ![x, y, width, height].into_iter().all(f64::is_finite) || width <= 0.0 || height <= 0.0 || x < 0.0 || y < 0.0 || x > width || y > height { return Ok(no_refresh()); }

    let model = super::fem2d_canvas_to_model(camera, x, y, width, height);

    if !model.0.is_finite() || !model.1.is_finite() { return Ok(no_refresh()); }

    let completed = REGION_POLYGONS.with(|store| {
        let mut store = store.borrow_mut();
        let index = match store.iter().position(|entry| entry.instance == owner.0 && entry.active && entry.owner.original().is_some_and(|(document, id, _)| document == owner.1 && id == &window)) {
            Some(index) => index,
            None => {
                if store.len() >= POLYGON_OWNER_CAPACITY { return Err(Fault::from("fem2d.draw-region.capacity")); }
                store.push(PolygonOwner { instance: owner.0, active: true, owner: semio_framework_value::retirement::controlled::ControlledRetirement::retain((owner.1.to_string(), window, Vec::new())) });
                store.len() - 1
            }
        };
        let entry = &mut store[index];
        let (_, _, points) = entry.owner.original_mut().expect("active polygon retains its original");
        if let Some(first) = points.first() {
            let at = super::fem2d_layer_to_canvas(camera, screen_2d(first[0], first[1]), width, height);
            if (at.0 - x).hypot(at.1 - y) <= 8.0 {
                if points.len() < 3 { return Ok(None); }
                let result = points.clone();
                entry.active = false;
                return Ok(Some(result));
            }
        }
        if points.len() < FEM2D_RELEASE_PATH_MAX { points.push([model.0, model.1]); }
        Ok(None)
    })?;
    let Some(points) = completed else { return Ok(Emit { ui_scope: partial_window_refresh(body), ..Default::default() }) };

    let args = semio_framework_value::DslValue::Object(vec![("outline".into(), semio_framework_value::ToValue::to_value(&points))]);

    Ok(Emit { effects: vec![semio_framework::kernel::Effect::OpenDialog { req: semio_plugin::RequestId(150), dialog_id: "drawRegionProperties".into(), args: Some(args) }], ui_scope: partial_window_refresh(body), ..Default::default() })

}

/// 🚫️ Removes only the addressed document and window draft.

pub fn polygon_cancel(owner: (u32, &str), window_id: &str) {

    REGION_POLYGONS.with(|store| { if let Some(entry) = store.borrow_mut().iter_mut().find(|entry| entry.instance == owner.0 && entry.active && entry.owner.original().is_some_and(|(document, window, _)| document == owner.1 && window == window_id)) { entry.active = false; } });

}

/// 🚫️ Cancels the addressed polygon and refreshes its window.

pub fn polygon_cancel_from_view(owner: (u32, &str), view: &ViewModel, body: &str) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {

    let window = fem2d_addressed_window_id(view, "fem2d.draw-region")?;

    polygon_cancel(owner, &window);

    Ok(Emit { ui_scope: partial_window_refresh(body), ..Default::default() })

}


pub fn polygon_retirement_pending(instance: u32, closing: bool) -> bool { REGION_POLYGONS.with(|store| store.borrow().iter().any(|entry| entry.instance == instance && (closing || !entry.active))) }

pub fn polygon_retirement_demands(instance: u32, closing: bool, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {

    REGION_POLYGONS.with(|store| match store.borrow().iter().find(|entry| entry.instance == instance && (closing || !entry.active)) {

        Some(entry) => entry.owner.selected_demand(body),

        None => Ok(semio_framework_value::RetirementDemand::default()),

    })

}



/// ♻️ Retires one polygon owner under the instance's original lifecycle grant.

pub fn polygon_retirement_step(instance: u32, closing: bool, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {

    REGION_POLYGONS.with(|store| {

        let mut store = store.borrow_mut();

        let Some(index) = store.iter().position(|entry| entry.instance == instance && (closing || !entry.active)) else { return Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default())) };

        let owner = &mut store[index].owner;

        let demand = owner.selected_demand(grant.maximum_copy_bytes)?;

        let step = semio_plugin::app::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {

            let progress = semio_plugin::app::plugin_settle_poll(owner.step(effect.grant().maximum_copy_bytes, effect))?.progress();

            Ok((semio_plugin::PluginLifecycleStep::Progress(progress), owner.terminal_is_empty()))

        })?;

        if store[index].owner.terminal_is_empty() { drop(store.remove(index)); }

        Ok(step)

    })

}



pub fn boundary_pointer_down(owner: (u32, &str), revision: [u8; 32], doc: &Fem2dSnapshot, camera: &Viewport2d, view: &ViewModel, selection: &[String], x: f64, y: f64, width: f64, height: f64) -> Result<(), Fault> {
    boundary_pointer_down_mode(owner, revision, doc, camera, view, selection, x, y, width, height, false)
}

/// ✂️ Shift selects a vertex for removal or an edge for insertion; plain press starts a point drag.
pub fn boundary_pointer_down_mode(owner: (u32, &str), revision: [u8; 32], doc: &Fem2dSnapshot, camera: &Viewport2d, view: &ViewModel, selection: &[String], x: f64, y: f64, width: f64, height: f64, topology: bool) -> Result<(), Fault> {
    let window = fem2d_addressed_window_id(view, "fem2d.boundary")?;
    let mut nearest = None;
    let mut distance = 8.0_f64;
    let mut ambiguous = false;
    for target in selection {
        if super::fem2d_entity_kind(doc, target) != Some("region") { continue; }
        let Some(id) = super::fem2d_entity_raw_id(target) else { continue };
        let Some(region) = doc.regions.iter().find(|region| region.id == id) else { continue };
        for (ring, points) in std::iter::once(&region.outline).chain(region.holes.iter()).enumerate() {
            for (vertex, point) in points.iter().enumerate() {
                let at = super::fem2d_layer_to_canvas(camera, screen_2d(point[0], point[1]), width, height);
                let d = (at.0 - x).hypot(at.1 - y);
                if d < distance {
                    distance = d;
                    ambiguous = false;
                    nearest = if topology {
                        (points.len() > 3).then(|| (region.id.clone(), BoundaryGesture::Vertex(Fem2dBoundaryVertexEdit { ring: ring as u32, index: vertex as u32, insert: false, point: *point, count: points.len() as u32, previous: points[(vertex + points.len() - 1) % points.len()], next: points[(vertex + 1) % points.len()] })))
                    } else {
                        Fem2dBoundaryPointEdit::new(region, ring, vertex, *point).map(|edit| (region.id.clone(), BoundaryGesture::Point(edit)))
                    };
                } else if nearest.is_some() && (d - distance).abs() < 1e-9 {
                    ambiguous = true;
                }
            }
        }
    }
    if topology && distance == 8.0 {
        for target in selection {
            if super::fem2d_entity_kind(doc, target) != Some("region") { continue; }
            let Some(id) = super::fem2d_entity_raw_id(target) else { continue };
            let Some(region) = doc.regions.iter().find(|region| region.id == id) else { continue };
            for (ring, points) in std::iter::once(&region.outline).chain(region.holes.iter()).enumerate() {
                for (vertex, point) in points.iter().enumerate() {
                    let next = points[(vertex + 1) % points.len()];
                    let a = super::fem2d_layer_to_canvas(camera, screen_2d(point[0], point[1]), width, height);
                    let b = super::fem2d_layer_to_canvas(camera, screen_2d(next[0], next[1]), width, height);
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let length = dx * dx + dy * dy;
                    if length <= 1e-18 { continue; }
                    let t = ((x - a.0) * dx + (y - a.1) * dy) / length;
                    if !(0.0..1.0).contains(&t) || t == 0.0 { continue; }
                    let d = (x - (a.0 + t * dx)).hypot(y - (a.1 + t * dy));
                    if d < distance {
                        distance = d;
                        ambiguous = false;
                        let inserted = [point[0] + t * (next[0] - point[0]), point[1] + t * (next[1] - point[1])];
                        nearest = Some((region.id.clone(), BoundaryGesture::Vertex(Fem2dBoundaryVertexEdit { ring: ring as u32, index: (vertex + 1) as u32, insert: true, point: inserted, count: points.len() as u32, previous: *point, next })));
                    } else if nearest.is_some() && (d - distance).abs() < 1e-9 { ambiguous = true; }
                }
            }
        }
    }
    BOUNDARY_DRAGS.with(|store| {
        let mut store = store.borrow_mut();
        if let Some(entry) = store.iter_mut().find(|entry| entry.instance == owner.0 && entry.active && entry.owner.original().is_some_and(|(document, id, ..)| document == owner.1 && id == &window)) { entry.active = false; }
        if !ambiguous {
            if let Some((id, edit)) = nearest {
                if store.len() >= BOUNDARY_OWNER_CAPACITY { return Err(Fault::from("fem2d.boundary.capacity")); }
                store.push(BoundaryOwner { instance: owner.0, active: true, owner: semio_framework_value::retirement::controlled::ControlledRetirement::retain((owner.1.to_string(), window, id, edit, (x, y), revision)) });
            }
        }
        Ok(())
    })
}

/// 🖱️ Releases only the exact admitted boundary owner.
pub fn boundary_pointer_up(owner: (u32, &str), camera: &Viewport2d, view: &ViewModel, x: f64, y: f64, width: f64, height: f64, cancelled: bool) -> Result<Option<Emit<Fem2dMutation, NoConfigMutation>>, Fault> {
    let window = fem2d_addressed_window_id(view, "fem2d.boundary")?;
    let captured = BOUNDARY_DRAGS.with(|store| {
        let mut store = store.borrow_mut();
        let entry = store.iter_mut().find(|entry| entry.instance == owner.0 && entry.active && entry.owner.original().is_some_and(|(document, id, ..)| document == owner.1 && id == &window))?;
        let (_, _, id, edit, press, revision) = entry.owner.original().expect("active boundary retains its original");
        let captured = (id.clone(), edit.clone(), *press, *revision);
        entry.active = false;
        Some(captured)
    });
    let Some((id, edit, press, revision)) = captured else { return Ok(None) };
    if cancelled || fem2d_active_utility(view) != FEM2D_UTILITY_EDIT_BOUNDARY { return Ok(Some(no_refresh())); }
    use semio_s_artifact_fem_2d_mesh_regions::standards::v1::subsets::any::schema::mutations::change_region::ChangeRegion;
    let (boundary_point, boundary_vertex) = match edit {
        BoundaryGesture::Point(mut edit) => {
            if (x - press.0).hypot(y - press.1) <= FEM2D_MARQUEE_THRESHOLD_PX { return Ok(Some(no_refresh())); }
            let point = super::fem2d_canvas_to_model(camera, x, y, width, height);
            edit.to = [point.0, point.1];
            if edit.to == edit.from || !edit.to.into_iter().all(f64::is_finite) { return Ok(Some(no_refresh())); }
            (Some(edit), None)
        },
        BoundaryGesture::Vertex(edit) => {
            if (x - press.0).hypot(y - press.1) > FEM2D_MARQUEE_THRESHOLD_PX { return Ok(Some(no_refresh())); }
            (None, Some(edit))
        },
    };
    let intent = CanvasBoundaryCommit { document_id: owner.1.to_string(), revision: revision.iter().map(|byte| format!("{byte:02x}")).collect(), change: ChangeRegion { id, patch: Default::default(), boundary_point, boundary_vertex } };
    Ok(Some(Emit { effects: vec![semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(151), action: "commitCanvasBoundary".into(), args: Some(semio_framework_value::ToValue::to_value(&intent)), delay_ms: 0 }], ..Default::default() }))
}

/// 🧹️ Whether this instance has boundary custody to retire.
pub fn boundary_retirement_pending(instance: u32, closing: bool) -> bool {
    BOUNDARY_DRAGS.with(|store| store.borrow().iter().any(|entry| entry.instance == instance && (closing || !entry.active)))
}

/// 📏️ Quotes the next boundary retirement step.
pub fn boundary_retirement_demands(instance: u32, closing: bool, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
    BOUNDARY_DRAGS.with(|store| match store.borrow().iter().find(|entry| entry.instance == instance && (closing || !entry.active)) {
        Some(entry) => entry.owner.selected_demand(body),
        None => Ok(semio_framework_value::RetirementDemand::default()),
    })
}

/// ♻️ Retires one captured boundary under the instance lifecycle grant.
pub fn boundary_retirement_step(instance: u32, closing: bool, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
    BOUNDARY_DRAGS.with(|store| {
        let mut store = store.borrow_mut();
        let Some(index) = store.iter().position(|entry| entry.instance == instance && (closing || !entry.active)) else { return Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default())) };
        let owner = &mut store[index].owner;
        let demand = owner.selected_demand(grant.maximum_copy_bytes)?;
        let step = semio_plugin::app::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
            let progress = semio_plugin::app::plugin_settle_poll(owner.step(effect.grant().maximum_copy_bytes, effect))?.progress();
            Ok((semio_plugin::PluginLifecycleStep::Progress(progress), owner.terminal_is_empty()))
        })?;
        if store[index].owner.terminal_is_empty() { drop(store.remove(index)); }
        Ok(step)
    })
}

fn selection_drag_enclosing(method: &str, start: (f64, f64), points: &[(f64, f64)]) -> bool {
    if method == "lasso" {
        for point in points.iter().skip(1) {
            let dx = point.0 - start.0;
            if dx.abs() < SELECTION_DRAG_DIRECTION_THRESHOLD_PX {
                continue;
            }
            return dx > 0.0;
        }
        return false;
    }
    points.last().copied().unwrap_or(start).0 >= start.0
}

fn selection_polygon(method: &str, points: &[(f64, f64)]) -> Vec<Point> {
    if method == "lasso" {
        return points.iter().map(|&(x, y)| Point::new(x, y)).collect();
    }
    let (Some(&start), Some(&end)) = (points.first(), points.last()) else { return Vec::new() };
    vec![Point::new(start.0, start.1), Point::new(end.0, start.1), Point::new(end.0, end.1), Point::new(start.0, end.1)]
}

fn entity_in_marquee(polygon: &[Point], enclosing: bool, probe: (f64, f64), segment: Option<((f64, f64), (f64, f64))>) -> bool {
    if let Some((a, b)) = segment {
        let (a, b) = (Point::new(a.0, a.1), Point::new(b.0, b.1));
        return if enclosing { geom_sel::polygon_contains_segment(polygon, a, b) } else { geom_sel::segment_intersects_polygon(a, b, polygon) };
    }
    geom_sel::polygon_covers_point(polygon, Point::new(probe.0, probe.1))
}
pub fn fem2d_marquee_hits(doc: &Fem2dSnapshot, camera: &Viewport2d, method: &str, canvas_points: &[(f64, f64)], width: f64, height: f64) -> Result<Vec<Fem2dPick>, protocol::wire::ScopedIdentityError> {
    if canvas_points.len() < 2 {
        return Ok(Vec::new());
    }
    let polygon = selection_polygon(method, canvas_points);
    let start = canvas_points[0];
    let enclosing = selection_drag_enclosing(method, start, canvas_points);
    let layer_at = |model: (f64, f64)| super::fem2d_layer_to_canvas(camera, screen_2d(model.0, model.1), width, height);
    let mut hits: Vec<Fem2dPick> = Vec::new();
    let mut seen = HashSet::new();
    let mut push = |pick: Fem2dPick| {
        if seen.insert(pick.clone()) {
            hits.push(pick);
        }
    };

    for node in doc.nodes.iter() {
        let probe = layer_at((node.x, node.y));
        if entity_in_marquee(&polygon, enclosing, probe, None) {
            push((FEM2D_GRANULARITY_NODE, super::fem2d_entity_target_id(FEM2D_GRANULARITY_NODE, &node.id)?));
        }
    }
    for support in &doc.supports {
        let Some((start, end)) = super::fem2d_support_model_segment(doc, support) else { continue };
        let (a, b) = (layer_at(start), layer_at(end));
        if entity_in_marquee(&polygon, enclosing, a, (a != b).then_some((a, b))) {
            push((FEM2D_GRANULARITY_SUPPORT, super::fem2d_entity_target_id(FEM2D_GRANULARITY_SUPPORT, &support.id)?));
        }
    }
    for case in &doc.load_cases {
        for load in &case.loads {
            let Some((start_layer, end_layer)) = fem2d_load_glyph(doc, load) else { continue };
            let start_px = super::fem2d_layer_to_canvas(camera, start_layer, width, height);
            let end_px = super::fem2d_layer_to_canvas(camera, end_layer, width, height);
            if entity_in_marquee(&polygon, enclosing, start_px, Some((start_px, end_px))) {
                push((FEM2D_GRANULARITY_LOAD, super::fem2d_load_target_id(&case.id, semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::load_id(load))?));
            }
        }
    }
    for element in &doc.elements {
        let (start, end) = fem2d_element_endpoints(element);
        let (Some(a), Some(b)) = (find_node_2d(&doc.nodes, start), find_node_2d(&doc.nodes, end)) else { continue };
        let start_px = layer_at((a.x, a.y));
        let end_px = layer_at((b.x, b.y));
        if entity_in_marquee(&polygon, enclosing, start_px, Some((start_px, end_px))) {
            push((FEM2D_GRANULARITY_ELEMENT, super::fem2d_entity_target_id(FEM2D_GRANULARITY_ELEMENT, element_id(element))?));
        }
    }
    for region in &doc.regions {
        let project = |points: &[[f64; 2]]| points.iter().map(|&[x, y]| { let p = layer_at((x, y)); Point::new(p.0, p.1) }).collect::<Vec<_>>();
        let outline = project(&region.outline);
        let selected = if enclosing {
            geom_sel::polygon_contains_polygon(&polygon, &outline)
        } else {
            let holes = region.holes.iter().map(|hole| project(hole)).collect::<Vec<_>>();
            geom_sel::polygon_region_intersects_polygon(&outline, &holes, &polygon)
        };
        if selected {
            push((FEM2D_GRANULARITY_REGION, super::fem2d_entity_target_id(FEM2D_GRANULARITY_REGION, &region.id)?));
        }
    }
    hits.sort_by(|left, right| left.1.cmp(&right.1));
    Ok(hits)
}

fn marquee_overlay_layer(id: &str, segments: Vec<semio_framework_pack_json::Value>) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::json!({
        "id": id,
        "role": "overlay",
        "transform": [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        "segments": segments,
        "fill": { "color": FEM2D_MARQUEE_FILL },
        "stroke": { "color": FEM2D_MARQUEE_STROKE, "width": 1.5, "cap": "round", "join": "round" },
        "fillRule": "evenodd",
        "opacity": 1.0,
        "blendMode": "normal",
        "visible": true,
    })
}

pub fn fem2d_marquee_overlay_layers(gesture: &Fem2dCanvasGesture) -> Vec<semio_framework_pack_json::Value> {
    if !gesture.active || gesture.layer_points.len() < 2 {
        return Vec::new();
    }
    if gesture.method == "lasso" {
        let mut segments = Vec::with_capacity(gesture.layer_points.len() + 1);
        for (index, (x, y)) in gesture.layer_points.iter().enumerate() {
            segments.push(if index == 0 {
                semio_framework_pack_json::json!({ "kind": "move", "to": [x, y] })
            } else {
                semio_framework_pack_json::json!({ "kind": "line", "to": [x, y] })
            });
        }
        segments.push(semio_framework_pack_json::json!({ "kind": "close" }));
        return vec![marquee_overlay_layer("overlay:marquee-lasso", segments)];
    }
    let (x0, y0) = gesture.layer_points[0];
    let (x1, y1) = *gesture.layer_points.last().unwrap_or(&(x0, y0));
    let x = x0.min(x1);
    let y = y0.min(y1);
    let width = (x1 - x0).abs();
    let height = (y1 - y0).abs();
    let segments = vec![
        semio_framework_pack_json::json!({ "kind": "move", "to": [x, y] }),
        semio_framework_pack_json::json!({ "kind": "line", "to": [x + width, y] }),
        semio_framework_pack_json::json!({ "kind": "line", "to": [x + width, y + height] }),
        semio_framework_pack_json::json!({ "kind": "line", "to": [x, y + height] }),
        semio_framework_pack_json::json!({ "kind": "close" }),
    ];
    vec![marquee_overlay_layer("overlay:marquee-rect", segments)]
}
//#endregion 🔖️MarqueeGeometry

//#region 🔖️PointerHandlers
/// 🪶️ An emission that asks for no refresh: `Emit::default()` carries the `Full` scope, which would absorb the narrower scope an applied interaction verb declares for itself.
fn no_refresh() -> Emit<Fem2dMutation, NoConfigMutation> {
    Emit { ui_scope: UiDirtyScope::None, ..Default::default() }
}

pub fn pointer_down(
    doc: &Fem2dSnapshot,
    camera: &Viewport2d,
    view: &ViewModel,
    body: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    button: u32,
    merge: &str,
) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    if button != 0 {
        return Ok(no_refresh());
    }
    let window_id = fem2d_addressed_window_id(view, "fem2d.canvas-pointer-down")?;
    let utility = fem2d_active_utility(view);
    if utility == FEM2D_UTILITY_PAN || utility == FEM2D_UTILITY_TRANSFORM {
        return Ok(no_refresh());
    }
    if let Some(method) = fem2d_selection_method_for_utility(utility) {
        let layer = canvas_to_layer(camera, x, y, width, height);
        set_gesture(
            &window_id,
            Fem2dCanvasGesture { tracking: true, active: false, method: method.to_string(), canvas_points: vec![(x, y)], layer_points: vec![layer] },
        );
                return Ok(Emit { ui_scope: partial_window_refresh(body), ..Default::default() });
    }
    let hit = fem2d_hit_test(doc, camera, x, y, width, height).map_err(|_| Fault::from("fem2d.interaction.identity"))?;
    let targets: Vec<Fem2dPick> = hit.into_iter().collect();
    Ok(Emit { effects: vec![interaction_select_effect(&targets, merge, "pick")], ui_scope: UiDirtyScope::None, ..Default::default() })
}

/// 🧵️ One batched move (design L4): `samples` are canvas pixels, oldest first, never empty.
/// Lasso retains distinct samples; rectangle retains only the start and latest endpoint.
/// Activation latches when any sample crosses the threshold. The partial refresh is emitted once per batch. When
/// nothing is tracking only the last sample is hover hit-tested — intermediate hovers are moot.
pub fn pointer_move(doc: &Fem2dSnapshot, camera: &Viewport2d, view: &ViewModel, body: &str, samples: &[(f64, f64)], width: f64, height: f64) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let window_id = fem2d_addressed_window_id(view, "fem2d.canvas-pointer-move")?;
    let Some(&(x, y)) = samples.last() else { return Ok(no_refresh()) };
    let tracking = GESTURES.with(|store| {
        let mut store = store.borrow_mut();
        let Some(gesture) = store.get_mut(&window_id).filter(|gesture| gesture.tracking) else { return false };
        append_gesture_samples(gesture, samples, camera, width, height);
        true
    });
    if tracking {
        return Ok(Emit { ui_scope: partial_window_refresh(body), ..Default::default() });
    }
    let targets: Vec<Fem2dPick> = fem2d_hit_test(doc, camera, x, y, width, height).map_err(|_| Fault::from("fem2d.interaction.identity"))?.into_iter().collect();
    Ok(Emit { effects: vec![super::interaction_hover_effect(&targets)], ui_scope: UiDirtyScope::None, ..Default::default() })
}

/// 🖱️ Closes the gesture. A release that tracks no gesture (the press of a plain pick already selected) is a no-op:
/// no effect, no refresh. `cancelled` (pointer left the canvas / capture lost — design §2 D) drops any in-flight
/// marquee/lasso and emits ONLY the window refresh: no `interactionSelect`, no pick.
pub fn pointer_up(
    doc: &Fem2dSnapshot,
    camera: &Viewport2d,
    view: &ViewModel,
    body: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    merge: &str,
    cancelled: bool,
) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let window_id = fem2d_addressed_window_id(view, "fem2d.canvas-pointer-up")?;
    let mut gesture = take_gesture(&window_id);
    if !gesture.tracking {
        return Ok(no_refresh());
    }
    if cancelled {
        return Ok(Emit { ui_scope: partial_window_refresh(body), ..Default::default() });
    }
    append_gesture_samples(&mut gesture, &[(x, y)], camera, width, height);
    finish_gesture(doc, camera, gesture, x, y, width, height, merge, partial_window_refresh(body))
}

/// 📦️ Completes a drag the shell kept to itself: the host previews a marquee or lasso locally and sends no press and no move, so the one release carries the whole `path` (canvas pixels, press first). The command is self-contained: it reads no gesture the guest tracked, and asks for no refresh of its own (the applied selection declares its scope; the host clears its own preview). A one-point path is a click and picks.
pub fn pointer_release(doc: &Fem2dSnapshot, camera: &Viewport2d, view: &ViewModel, path: &[(f64, f64)], x: f64, y: f64, width: f64, height: f64, merge: &str) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    fem2d_addressed_window_id(view, "fem2d.canvas-pointer-up")?;
    let Some(method) = fem2d_selection_method_for_utility(fem2d_active_utility(view)) else { return Ok(no_refresh()) };
    let mut gesture = Fem2dCanvasGesture { tracking: true, active: false, method: method.to_string(), canvas_points: Vec::new(), layer_points: Vec::new() };
    append_gesture_samples(&mut gesture, &path[..path.len().min(FEM2D_RELEASE_PATH_MAX)], camera, width, height);
    append_gesture_samples(&mut gesture, &[(x, y)], camera, width, height);
    finish_gesture(doc, camera, gesture, x, y, width, height, merge, UiDirtyScope::None)
}

fn finish_gesture(doc: &Fem2dSnapshot, camera: &Viewport2d, gesture: Fem2dCanvasGesture, x: f64, y: f64, width: f64, height: f64, merge: &str, ui_scope: UiDirtyScope) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    if gesture.active {
        let targets = fem2d_marquee_hits(doc, camera, &gesture.method, &gesture.canvas_points, width, height).map_err(|_| Fault::from("fem2d.interaction.identity"))?;
        return Ok(Emit { effects: vec![interaction_select_effect(&targets, merge, &gesture.method)], ui_scope, ..Default::default() });
    }
    let hit = fem2d_hit_test(doc, camera, x, y, width, height).map_err(|_| Fault::from("fem2d.interaction.identity"))?;
    let targets: Vec<Fem2dPick> = hit.into_iter().collect();
    Ok(Emit { effects: vec![interaction_select_effect(&targets, merge, "pick")], ui_scope, ..Default::default() })
}
//#endregion 🔖️PointerHandlers

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
