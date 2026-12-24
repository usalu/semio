//! 🖼️ The view browser of the outliner: below each building one `Views` node whose children are the views of the building, grouped by kind (plans, ceiling plans, sections, elevations, 3D views) and ordered
//! by the level of their storey and their name. A row is the id of its view, so a click selects the view in the same `elements` domain as every other element, and the properties panel edits it. A view that
//! a window kind can show also offers the row action that opens it.

use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use crate::editor::bim::panels::outliner::{entity_item, item, leaf};
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of;
use semio_s_artifact_bim_model_entities::editor::bim::entities::underlays::drawn_on;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{ui_capacity_error, ui_value_map, ui_value_text, BIM_EDITOR_CONTROLLER_ID};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::markers::{window_kind_of, window_of};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, ViewKind};
use semio_plugin::BuiltNode;
use semio_plugin::HasBase;
use semio_plugin::{row_action, row_target, RowActionPlacement};
use semio_plugin::ViewModel;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use std::collections::BTreeSet;

/// 🗂️ The browser group of a kind: plans, ceiling plans, sections, elevations, cameras.
pub fn group_of(kind: ViewKind) -> usize {
    match kind {
        ViewKind::Plan => 0,
        ViewKind::CeilingPlan => 1,
        ViewKind::Section => 2,
        ViewKind::Elevation => 3,
        ViewKind::Orthographic | ViewKind::Perspective => 4,
    }
}

fn group_label(labels: &BimLabels, group: usize) -> &str {
    match group {
        0 => labels.group_view_plans.as_str(),
        1 => labels.group_view_ceiling_plans.as_str(),
        2 => labels.group_view_sections.as_str(),
        3 => labels.group_view_elevations.as_str(),
        _ => labels.group_view_cameras.as_str(),
    }
}

/// 🖼️ The views of a building in browser order, as `(group, ids)` for the groups that are not empty.
pub fn groups(snapshot: &ModelSnapshot, building: &str) -> Vec<(usize, Vec<String>)> {
    let mut rows: Vec<(usize, i32, &String, &String)> = snapshot.views.iter().filter(|(_, view)| view.building == building).map(|(id, view)| (group_of(view.kind), view.storey.as_ref().and_then(|storey| snapshot.storeys.get(storey)).map_or(0, |storey| storey.level), &view.name, id)).collect();
    rows.sort();
    (0..5).filter_map(|group| Some((group, rows.iter().filter(|row| row.0 == group).map(|row| row.3.clone()).collect::<Vec<_>>())).filter(|(_, ids)| !ids.is_empty())).collect()
}

pub fn scale_text(snapshot: &ModelSnapshot, id: &str) -> Option<String> {
    snapshot.views.get(id).map(|view| format!("1:{}", view.scale))
}

/// 🔗️ `builder` with the row action that shows the view `id` in a window of its kind, naming the open one when there is one (`setView` opens one otherwise); unchanged for a view no window kind shows.
fn openable(builder: semio_ui_contract::TreeItemBuilder, view: &ViewModel, snapshot: &ModelSnapshot, id: &str) -> UiAssemblyResult<semio_ui_contract::TreeItemBuilder> {
    let Some((row, kind)) = snapshot.views.get(id).and_then(|row| Some((row, window_kind_of(row.kind)?))) else { return Ok(builder) };
    let args = match window_of(view, row.kind) {
        Some(window) => ui_value_map([("windowId", ui_value_text(window)?), ("windowKindId", ui_value_text(kind)?), ("field", ui_value_text("view")?), ("value", ui_value_text(id)?)])?,
        None => ui_value_map([("field", ui_value_text("view")?), ("value", ui_value_text(id)?)])?,
    };
    builder
        .target(row_target(BIM_EDITOR_CONTROLLER_ID, Some(args), None)?)
        .try_row_action(row_action("external-link", semio_plugin::surface_name(view.locale, "Open view", "Ansicht öffnen"), "setView", RowActionPlacement::Row)?)
        .map_err(|_| ui_capacity_error())
}

/// 🗺️ The row of one view, with the underlays drawn in it as its children.
fn view_row(windows: &TreeWindows<'_>, way: &BTreeSet<String>, view: &ViewModel, snapshot: &ModelSnapshot, id: &str) -> UiAssemblyResult<BuiltNode> {
    let (Some(row), Some(underlay)) = (kind_of("view"), kind_of("underlay")) else { return Err(ui_capacity_error()) };
    let builder = openable(entity_item(snapshot, row, id, scale_text(snapshot, id).as_deref())?, view, snapshot, id)?;
    let drawn = drawn_on(snapshot, &AnnotationHost::View { view: id.to_string() });
    if drawn.is_empty() {
        return leaf(builder);
    }
    let held = || drawn.iter().enumerate().find(|(_, (underlay, _))| way.contains(*underlay)).map(|(index, (underlay, _))| (index, (*underlay).clone()));
    crate::editor::bim::panels::outliner::branch(windows, way, builder, id, false, drawn.len(), held, |position| leaf(entity_item(snapshot, underlay, drawn[position].0, None)?))
}

/// 🖼️ The `Views` node of one building, none when it has no view.
pub fn views_row(windows: &TreeWindows<'_>, way: &BTreeSet<String>, view: &ViewModel, snapshot: &ModelSnapshot, labels: &BimLabels, building: &str) -> Option<UiAssemblyResult<BuiltNode>> {
    let groups = groups(snapshot, building);
    if groups.is_empty() {
        return None;
    }
    let row = kind_of("view")?;
    let node_id = format!("{building}::views");
    let count = groups.iter().map(|(_, ids)| ids.len()).sum::<usize>().to_string();
    Some(item(&node_id, labels.group_views.as_str(), row.icon, None, Some(&count)).and_then(|builder| {
        let held = || groups.iter().map(|(group, _)| format!("{building}::views::{group}")).enumerate().find(|(_, group)| way.contains(group));
        crate::editor::bim::panels::outliner::branch(windows, way, builder, &node_id, true, groups.len(), held, |index| {
            let (group, ids) = &groups[index];
            let group_id = format!("{building}::views::{group}");
            let builder = item(&group_id, group_label(labels, *group), row.icon, None, Some(&ids.len().to_string()))?;
            let held = || ids.iter().enumerate().find(|(_, id)| way.contains(*id)).map(|(index, id)| (index, id.clone()));
            crate::editor::bim::panels::outliner::branch(windows, way, builder, &group_id, true, ids.len(), held, |position| view_row(windows, way, view, snapshot, &ids[position]))
        })
    }))
}


