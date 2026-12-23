//! 🔖️ The section and elevation markers of a plan window, derived from the authored views and never stored: each vertical view of the building stands on its line, with an arrow at both ends to the side it looks at and its name.
//! A double click on a marker or on the frame of a detail opens its view. Opening a view is an `OpenWindow` of the kind that shows it, carrying the `setView` to dispatch there, so it works with that window closed too.
//!
//! The markers themselves are drawn by the view linework, so the plan window and the sheets show the same ones; this module only finds what was picked.

use super::config::BimPlanWindowConfig;
use super::{active_view, pixel_to_model};
use crate::editor::bim::utilities::window_kinds;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Point2, ViewCategory, ViewCrop, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{DslValue, Effect, ViewModel};

/// 🔖️ The marker of one vertical view: its id, its name and the line it stands on; it looks to the left of `start` to `end`.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub view: String,
    pub name: String,
    pub start: [f64; 2],
    pub end: [f64; 2],
}

/// 🔖️ The markers of the sections and elevations of `building`, in view id order, without the views in `hidden`.
pub fn markers(snapshot: &ModelSnapshot, building: &str, hidden: &[String]) -> Vec<Marker> {
    let at = |point: Point2| [point.x, point.y];
    snapshot
        .views
        .iter()
        .filter(|(id, view)| view.building == building && view.kind.is_vertical() && !hidden.contains(id))
        .filter_map(|(id, view)| view.plane.map(|plane| Marker { view: id.clone(), name: view.name.clone(), start: at(plane.start), end: at(plane.end) }))
        .filter(|marker| (marker.end[0] - marker.start[0]).hypot(marker.end[1] - marker.start[1]) > 1e-6)
        .collect()
}

/// 🎯️ The view whose marker line lies nearest to the plan point `at`, within `tolerance` metres.
pub fn marker_at(markers: &[Marker], at: [f64; 2], tolerance: f64) -> Option<&str> {
    let distance = |marker: &Marker| {
        let d = [marker.end[0] - marker.start[0], marker.end[1] - marker.start[1]];
        let t = (((at[0] - marker.start[0]) * d[0] + (at[1] - marker.start[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
        (at[0] - marker.start[0] - d[0] * t).hypot(at[1] - marker.start[1] - d[1] * t)
    };
    markers.iter().map(|marker| (distance(marker), marker)).filter(|(distance, _)| *distance <= tolerance).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, marker)| marker.view.as_str())
}

//#region 🔖️Open
/// 🪟️ The window kind that shows a view of `kind`; none for a camera view.
pub fn window_kind_of(kind: ViewKind) -> Option<&'static str> {
    if kind.is_plan() {
        Some(window_kinds::PLAN)
    } else if kind.is_vertical() {
        Some(window_kinds::SECTION)
    } else {
        None
    }
}

/// 🪟️ The window a view of `kind` opens in: the addressed one when it fits, else the first window of the fitting kind.
pub fn window_of(view: &ViewModel, kind: ViewKind) -> Option<&str> {
    let wanted = window_kind_of(kind)?;
    let fitting = || view.window_instances.iter().filter(move |window| window.window_kind_id == wanted);
    fitting().find(|window| view.window_id.as_deref() == Some(window.id.as_str())).or_else(|| fitting().next()).map(|window| window.id.as_str())
}

/// 🚪️ Opens the view `id`: the host opens or raises a window of the kind that shows it and dispatches `setView` there, adding the window it chose. A camera view has no such kind and answers a notice.
pub fn open_effect(view: &ViewModel, kind: ViewKind, id: &str) -> Effect {
    let Some(window) = window_kind_of(kind) else { return Effect::Notify { message: semio_plugin::surface_name(view.locale, "A camera view opens from a 3D window.", "Eine Kameraansicht wird aus einem 3D-Fenster geöffnet.").to_string() } };
    let text = |value: &str| DslValue::String(value.to_string());
    let args = DslValue::object([("field".to_string(), text("view")), ("value".to_string(), text(id))]);
    let params = DslValue::object([("action".to_string(), text("setView")), ("args".to_string(), args)]);
    Effect::OpenWindow { req: semio_plugin::RequestId(OPEN_REQUEST), kind: semio_framework::kernel::WindowKindId(window.to_string()), params }
}

const OPEN_REQUEST: u64 = 0x6269_6d76;
//#endregion 🔖️Open

/// 🔍️ The detail of the view `shown` whose crop frame passes within `tolerance` metres of the plan point `at`.
pub fn detail_at<'a>(snapshot: &'a ModelSnapshot, shown: &str, [x, y]: [f64; 2], tolerance: f64) -> Option<&'a str> {
    let on = |crop: &ViewCrop| {
        let within = |low: f64, high: f64, value: f64| value >= low - tolerance && value <= high + tolerance;
        let near = |edge: f64, value: f64| (value - edge).abs() <= tolerance;
        within(crop.min.x, crop.max.x, x) && within(crop.min.y, crop.max.y, y) && (near(crop.min.x, x) || near(crop.max.x, x) || near(crop.min.y, y) || near(crop.max.y, y))
    };
    snapshot.views.iter().find(|(_, view)| view.detail_of.as_deref() == Some(shown) && view.crop.as_ref().is_some_and(&on)).map(|(id, _)| id.as_str())
}

/// 👆️ What a double click at the canvas pixel `[x, y, width, height]` of a plan window opens: the view of the marker under it, within eight pixels.
pub fn opened_at(view: &ViewModel, snapshot: &ModelSnapshot, config: &BimPlanWindowConfig, [x, y, width, height]: [f64; 4]) -> Option<Effect> {
    let shown = active_view(snapshot, config)?;
    let building = &snapshot.views.get(&shown)?.building;
    let (east, north) = pixel_to_model(&config.viewport, x, y, width, height);
    let tolerance = 8.0 / config.viewport.zoom.max(0.01);
    let own = snapshot.views.get(&shown)?;
    if own.hidden.contains(&ViewCategory::Markers) {
        return None;
    }
    let found = if own.detail_of.is_some() { Vec::new() } else { markers(snapshot, building, &config.hidden_elements) };
    let id = detail_at(snapshot, &shown, [east, north], tolerance).or_else(|| marker_at(&found, [east, north], tolerance))?;
    Some(open_effect(view, snapshot.views.get(id)?.kind, id))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
