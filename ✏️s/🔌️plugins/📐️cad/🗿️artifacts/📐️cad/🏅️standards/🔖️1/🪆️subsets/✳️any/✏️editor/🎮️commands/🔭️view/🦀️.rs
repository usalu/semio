//! 🔭️ CAD world-window view commands: standard views, zoom, display mode, pick filter, section plane and isolation. Every
//! one changes only the invoking window's local view state.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation, CadWindowView, CAD_DISPLAY_MODES, CAD_ISOLATION_MAXIMUM_IDS, CAD_PICK_FILTERS, CAD_SECTION_AXES, CAD_GRID_STEPS, CAD_SNAP_KINDS};
use semio_s_artifact_cad_cad_inferences::{cad_camera_distance, cad_camera_projection_config, cad_camera_set_projection_config, object_mesh_data, resolve_object_mesh_url};
use semio_s_artifact_cad_cad_interaction::work_plane::WorkPlane;
use semio_s_artifact_cad_cad_kit::{CadDispatchCtx, CadInteractionSnapshot, CadPlayRuntime, CadPlayView};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadGeometry, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::{CadCamera, CadPaneId, CadSnapshot};
use semio_s_artifact_cad_cad_modes::windows::config as window_config;
use semio_s_artifact_cad_cad_modes::world_fit_revision;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_plugin::{world3d_projection_pose, ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧭️ The world-axis standard views, in menu and shortcut order.
pub const CAD_STANDARD_VIEWS: [&str; 7] = ["top", "bottom", "front", "back", "left", "right", "isometric"];
/// ✂️ What `setSectionPlane` accepts: an axis or `off`, then the relative operations.
pub const CAD_SECTION_OPERATIONS: [&str; 8] = ["off", "x", "y", "z", "toggle", "flip", "forward", "backward"];
const CAD_SECTION_STEPS: f64 = 20.0;

/// 🧭️ `(value, English, German)` of every standard view.
pub const CAD_STANDARD_VIEW_WORDS: [(&str, &str, &str); 8] = [("top", "Top view", "Draufsicht"), ("bottom", "Bottom view", "Untersicht"), ("front", "Front view", "Vorderansicht"), ("back", "Back view", "Rückansicht"), ("left", "Left view", "Ansicht von links"), ("right", "Right view", "Ansicht von rechts"), ("isometric", "Isometric view", "Isometrie"), ("constructionPlane", "Look at Construction Plane", "Auf Konstruktionsebene blicken")];
/// 🎨️ `(value, English, German)` of every display mode.
pub const CAD_DISPLAY_MODE_WORDS: [(&str, &str, &str); 4] = [("shaded", "Shaded", "Schattiert"), ("shadedEdges", "Shaded with edges", "Schattiert mit Kanten"), ("wireframe", "Wireframe", "Drahtgitter"), ("xray", "X-ray", "Röntgen")];
/// ✂️ `(value, English, German)` of every section operation.
pub const CAD_SECTION_WORDS: [(&str, &str, &str); 8] = [("off", "No section", "Kein Schnitt"), ("x", "Section along X", "Schnitt entlang X"), ("y", "Section along Y", "Schnitt entlang Y"), ("z", "Section along Z", "Schnitt entlang Z"), ("toggle", "Section on or off", "Schnitt ein oder aus"), ("flip", "Flip section side", "Schnittseite wechseln"), ("forward", "Move section forward", "Schnitt vorwärts schieben"), ("backward", "Move section back", "Schnitt zurück schieben")];
/// 🫵️ `(value, English, German)` of every pick filter.
pub const CAD_PICK_FILTER_WORDS: [(&str, &str, &str); 6] = [("all", "Pick everything", "Alles wählen"), ("object", "Pick objects only", "Nur Objekte wählen"), ("face", "Pick faces only", "Nur Flächen wählen"), ("edge", "Pick edges only", "Nur Kanten wählen"), ("vertex", "Pick vertices only", "Nur Eckpunkte wählen"), ("next", "Next pick filter", "Nächster Auswahlfilter")];

/// 📦️ An axis-aligned world box.
pub type CadBounds = ([f64; 3], [f64; 3]);

fn refusal(code: &'static str, message: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

fn invalid(value: &str) -> Fault {
    refusal("cad.view.unknown-value", &format!("'{value}' is not a view setting"))
}

/// 🪟️ The pane of the invoking window.
pub fn invoking_pane(ctx: &CadDispatchCtx) -> Result<CadPaneId, Fault> {
    window_config::cad_pane_from_view(ctx.view_state.as_ref().ok_or_else(|| Fault::from("cad.window.required: command has no view state"))?)
}

fn pane_view(doc: &ArtifactView<'_, CadSnapshot>) -> CadPlayView {
    CadPlayView::of(doc.snapshot, &doc.children, CadPlayRuntime::default(), CadInteractionSnapshot::default())
}

/// 👁️ The pane's objects as its layers present them, the set the scene frames.
fn presented(view: &CadPlayView, pane: CadPaneId) -> Vec<CadObject> {
    cad_presented_objects(&view.panes.pane(pane).objects, &view.document.layers)
}

/// 🌀️ `point` scaled, turned by the unit quaternion `[x, y, z, w]` and moved to `origin`, as the renderers place an instance.
pub fn cad_placed_point(point: [f64; 3], origin: [f64; 3], orientation: [f64; 4], scale: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = orientation;
    let v = [point[0] * scale[0], point[1] * scale[1], point[2] * scale[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let t = cross([x, y, z], v).map(|component| 2.0 * component);
    let u = cross([x, y, z], t);
    [0, 1, 2].map(|axis| origin[axis] + v[axis] + w * t[axis] + u[axis])
}

/// 📦️ `bounds` grown to hold `point`.
pub fn cad_grown_bounds(bounds: Option<CadBounds>, point: [f64; 3]) -> Option<CadBounds> {
    if point.iter().any(|value| !value.is_finite()) {
        return bounds;
    }
    let (low, high) = bounds.unwrap_or((point, point));
    Some(([0, 1, 2].map(|axis| low[axis].min(point[axis])), [0, 1, 2].map(|axis| high[axis].max(point[axis]))))
}

/// 📦️ The world box of the visible objects `keep` admits; a flat box is padded so it can be framed.
pub fn cad_object_bounds(objects: &[CadObject], geometry: Option<&CadGeometry>, keep: impl Fn(&str) -> bool) -> Option<CadBounds> {
    let mut bounds = None;
    for object in objects.iter().filter(|object| object.visible && keep(&object.id)) {
        let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let scale = object.scale.unwrap_or([1.0; 3]);
        let points: Vec<[f64; 3]> = if resolve_object_mesh_url(object).is_some() {
            let half = object.extent.unwrap_or([1.0; 3]).map(|size| size * 0.5);
            (0..8).map(|corner| [0, 1, 2].map(|axis| if corner >> axis & 1 == 0 { -half[axis] } else { half[axis] })).collect()
        } else {
            object_mesh_data(object, geometry).positions.chunks_exact(3).map(|point| [f64::from(point[0]), f64::from(point[1]), f64::from(point[2])]).collect()
        };
        for point in points {
            bounds = cad_grown_bounds(bounds, cad_placed_point(point, object.origin, orientation, scale));
        }
    }
    bounds.map(|(low, high)| {
        let pad = [0, 1, 2].map(|axis| if high[axis] - low[axis] > 1e-6 { 0.0 } else { 0.5 });
        ([0, 1, 2].map(|axis| low[axis] - pad[axis]), [0, 1, 2].map(|axis| high[axis] + pad[axis]))
    })
}

fn centre((low, high): CadBounds) -> [f64; 3] {
    [0, 1, 2].map(|axis| (low[axis] + high[axis]) * 0.5)
}

/// 🎯️ `camera` moved so it looks at `target` from the same direction and distance.
pub fn cad_aimed_camera(camera: &CadCamera, target: [f64; 3]) -> CadCamera {
    CadCamera { target, position: [0, 1, 2].map(|axis| target[axis] + camera.position[axis] - camera.target[axis]), ..camera.clone() }
}

/// 🧭️ `camera` turned to the standard view `view` of `target`: a parallel view along an axis, or the isometric one.
pub fn cad_standard_camera(camera: &CadCamera, view: &str, target: [f64; 3]) -> Result<CadCamera, Fault> {
    if !CAD_STANDARD_VIEWS.contains(&view) {
        return Err(invalid(view));
    }
    let mut projection = cad_camera_projection_config(camera);
    if view == "isometric" {
        projection.kind = "axonometric".into();
        projection.axonometric_variant = "isometric".into();
        projection.axonometric_quadrant = "se".into();
    } else {
        projection.kind = "orthographic".into();
        projection.orthographic_view = view.into();
    }
    let (position, _up) = world3d_projection_pose(&projection, target, cad_camera_distance(camera));
    let mut next = CadCamera { position, target, up: None, ..camera.clone() };
    cad_camera_set_projection_config(&mut next, &projection);
    Ok(next)
}

/// 📏️ Looks at the active plane from its positive normal with its Y axis up.
fn cad_construction_plane_camera(camera: &CadCamera, plane: WorkPlane, focus: [f64; 3]) -> CadCamera {
    let [x, y, _] = plane.to_local(focus);
    let mut next = CadCamera {
        position: plane.to_world([x, y, cad_camera_distance(camera)]),
        target: plane.to_world([x, y, 0.0]),
        up: Some(plane.y_axis),
        ..camera.clone()
    };
    next.projection.kind = "orthographic".into();
    next
}

fn request_framing(view: &mut CadWindowView, basis: u32, (low, high): CadBounds) {
    view.frame_count = view.frame_count.wrapping_add(1).max(1);
    view.frame_basis = basis;
    view.frame_minimum = low;
    view.frame_maximum = high;
}

fn window_emit(ctx: &CadDispatchCtx, config: window_config::CadWorldWindowConfig) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    Ok(Emit { window_config_mutations: vec![window_config::addressed_from_context(ctx, config)?], ..Default::default() })
}

fn zoom(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &CadDispatchCtx, selected: bool) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let pane = invoking_pane(ctx)?;
    let mut config = window_config::current(cfg);
    let view = pane_view(doc);
    let objects = presented(&view, pane);
    let bounds = cad_object_bounds(&objects, view.panes.pane(pane).geometry(pane), |id| config.view.shows(id) && (!selected || ctx.interaction.is_selected(id)));
    let Some(bounds) = bounds else {
        return Err(if selected { refusal("cad.view.selection-required", "nothing is selected in this window") } else { refusal("cad.view.nothing-to-frame", "this window shows no object") });
    };
    config.camera = cad_aimed_camera(&config.camera, centre(bounds));
    request_framing(&mut config.view, world_fit_revision(&view.document, pane), bounds);
    window_emit(ctx, config)
}

macro_rules! view_command {
    ($module:ident, $name:ident, $keyword:tt, { $($fields:tt)* }, |$payload:pat_param, $doc:pat_param, $cfg:pat_param, $ctx:pat_param| $body:block) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name { $($fields)* }

            pub fn handle($payload: &$name, $doc: &ArtifactView<'_, CadSnapshot>, $cfg: &ConfigView<'_, CadConfig>, $ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> $body
        }
    };
}

view_command!(set_standard_view, SetStandardView, "standard-view", { pub view: String }, |payload, doc, cfg, ctx| {
    let pane = invoking_pane(ctx)?;
    let mut config = window_config::current(cfg);
    let view = pane_view(doc);
    let objects = presented(&view, pane);
    let bounds = cad_object_bounds(&objects, view.panes.pane(pane).geometry(pane), |id| config.view.shows(id));
    let focus = bounds.map_or(config.camera.target, centre);
    config.camera = if payload.view == "constructionPlane" {
        cad_construction_plane_camera(&config.camera, WorkPlane::resolve(&config.active_plane_id, &doc.snapshot.construction_planes), focus)
    } else {
        cad_standard_camera(&config.camera, &payload.view, focus)?
    };
    if let Some(bounds) = bounds {
        request_framing(&mut config.view, world_fit_revision(&view.document, pane), bounds);
    }
    window_emit(ctx, config)
});

view_command!(zoom_extents, ZoomExtents, "zoom-extents", {}, |_payload, doc, cfg, ctx| { zoom(doc, cfg, ctx, false) });

view_command!(zoom_selection, ZoomSelection, "zoom-selection", {}, |_payload, doc, cfg, ctx| { zoom(doc, cfg, ctx, true) });

view_command!(set_display_mode, SetDisplayMode, "display-mode", { pub mode: String }, |payload, _doc, cfg, ctx| {
    if !CAD_DISPLAY_MODES.contains(&payload.mode.as_str()) {
        return Err(invalid(&payload.mode));
    }
    let mut config = window_config::current(cfg);
    config.view.display_mode = payload.mode.clone();
    window_emit(ctx, config)
});

view_command!(set_pick_filter, SetPickFilter, "pick-filter", { pub filter: String }, |payload, _doc, cfg, ctx| {
    let mut config = window_config::current(cfg);
    let filter = if payload.filter == "next" {
        let held = CAD_PICK_FILTERS.iter().position(|filter| *filter == config.view.pick_filter).unwrap_or(0);
        CAD_PICK_FILTERS[(held + 1) % CAD_PICK_FILTERS.len()]
    } else {
        CAD_PICK_FILTERS.iter().copied().find(|filter| *filter == payload.filter).ok_or_else(|| invalid(&payload.filter))?
    };
    config.view.pick_filter = filter.into();
    window_emit(ctx, config)
});

view_command!(set_snap, SetSnap, "snap-kind", { pub kind: String }, |payload, _doc, cfg, ctx| {
    if !CAD_SNAP_KINDS.contains(&payload.kind.as_str()) {
        return Err(invalid(&payload.kind));
    }
    let mut config = window_config::current(cfg);
    let off = &mut config.view.snaps_off;
    match off.iter().position(|kind| *kind == payload.kind) {
        Some(at) => drop(off.remove(at)),
        None => off.push(payload.kind.clone()),
    }
    window_emit(ctx, config)
});

view_command!(set_grid_step, SetGridStep, "grid-step", { pub step: String }, |payload, _doc, cfg, ctx| {
    let step = CAD_GRID_STEPS.into_iter().find(|step| step.to_string() == payload.step).ok_or_else(|| invalid(&payload.step))?;
    let mut config = window_config::current(cfg);
    config.view.grid_step = step;
    window_emit(ctx, config)
});

/// ✂️ `view` after one section operation; `value` sets the offset and `bounds` supply the range a newly cut axis moves in.
pub fn cad_section_applied(mut view: CadWindowView, operation: Option<&str>, value: Option<f64>, bounds: Option<CadBounds>) -> Result<CadWindowView, Fault> {
    let operation = match operation {
        Some("toggle") => Some(if view.section_axis == "off" { "z" } else { "off" }),
        other => other,
    };
    match operation {
        Some(axis) if CAD_SECTION_AXES.contains(&axis) => {
            view.section_axis = axis.into();
            if let Some(index) = ["x", "y", "z"].iter().position(|candidate| *candidate == axis) {
                let (low, high) = bounds.map_or((-10.0, 10.0), |(low, high)| (low[index], high[index]));
                let margin = (high - low) * 0.05;
                view.section_minimum = low - margin;
                view.section_maximum = high + margin;
                view.section_offset = (low + high) * 0.5;
            }
        }
        Some("flip") => view.section_flipped = !view.section_flipped,
        Some(step @ ("forward" | "backward")) => {
            let size = (view.section_maximum - view.section_minimum) / CAD_SECTION_STEPS;
            view.section_offset += if step == "forward" { size } else { -size };
        }
        Some(other) => return Err(invalid(other)),
        None => {}
    }
    if let Some(value) = value.filter(|value| value.is_finite()) {
        view.section_offset = value;
    }
    view.section_offset = view.section_offset.clamp(view.section_minimum, view.section_maximum.max(view.section_minimum));
    Ok(view)
}

view_command!(set_section_plane, SetSectionPlane, "section-plane", { pub mode: Option<String>, pub value: Option<f64> }, |payload, doc, cfg, ctx| {
    let pane = invoking_pane(ctx)?;
    let mut config = window_config::current(cfg);
    let view = pane_view(doc);
    let bounds = cad_object_bounds(&presented(&view, pane), view.panes.pane(pane).geometry(pane), |id| config.view.shows(id));
    config.view = cad_section_applied(config.view.clone(), payload.mode.as_deref(), payload.value, bounds)?;
    window_emit(ctx, config)
});

view_command!(isolate_selection, IsolateSelection, "isolate-selection", {}, |_payload, doc, cfg, ctx| {
    let pane = invoking_pane(ctx)?;
    let view = pane_view(doc);
    let objects = &view.panes.pane(pane).objects;
    let mut config = window_config::current(cfg);
    if !semio_s_artifact_cad_cad_kit::cad_has_visible_selection(doc.snapshot, objects, &config.view, &ctx.interaction.ids) {
        return Err(refusal("cad.view.selection-required", "nothing visible is selected in this window"));
    }
    let hidden: Vec<String> = objects.iter().filter(|object| !ctx.interaction.is_selected(&object.id)).map(|object| object.id.clone()).collect();
    if hidden.len() > CAD_ISOLATION_MAXIMUM_IDS {
        return Err(refusal("cad.view.isolation-too-large", "this window holds too many objects to isolate"));
    }
    config.view.isolation_hidden_ids = hidden;
    window_emit(ctx, config)
});

view_command!(end_isolation, EndIsolation, "end-isolation", {}, |_payload, _doc, cfg, ctx| {
    let mut config = window_config::current(cfg);
    config.view.isolation_hidden_ids.clear();
    window_emit(ctx, config)
});

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
