//! 🔖️ The markers a drawing carries to the views that show a part of it closer: in a plan the line of every section and elevation of its building, with an arrow at both ends to the side it looks at; in any
//! drawing the frame of each of its detail views. Each is labelled by the name of the view, or, when that view stands on a sheet, by the number of its viewport and the number of the sheet. They are derived, never authored.

use crate::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanStyle, PlanVertex, Sheet};
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{dep_object, dep_value};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ViewCategory, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, View};
use semio_framework_geometry::Point;
use semio_framework_value::DslValue;

/// 📏️ The length of the arrow at each end of a section or elevation line, in metres of the plan.
pub const ARROW: f64 = 0.7;
/// 📏️ Half the width of an arrow head in metres.
pub const HEAD: f64 = 0.18;

/// 🔢️ What a marker of the view `id` reads: its name, or `n / sheet` for its first viewport, `n` counting the viewports of that sheet from the top left.
pub fn label(snapshot: &ModelSnapshot, id: &str, name: &str) -> String {
    let rank = |sheet: &str, own: &str| {
        let mut row: Vec<(f64, f64, &str)> = snapshot.viewports.iter().filter(|(_, viewport)| viewport.sheet == sheet).map(|(key, viewport)| (viewport.position.y, viewport.position.x, key.as_str())).collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(b.2)));
        row.iter().position(|(_, _, key)| *key == own).map_or(0, |index| index + 1)
    };
    let placed = snapshot.viewports.iter().filter(|(_, viewport)| viewport.view == id).filter_map(|(key, viewport)| snapshot.sheets.get(&viewport.sheet).map(|sheet| (sheet.number.as_str(), rank(&viewport.sheet, key)))).min();
    placed.map_or_else(|| name.to_string(), |(sheet, number)| format!("{number} / {sheet}"))
}

fn vertex([x, y]: [f64; 2]) -> PlanVertex {
    PlanVertex { x, y, bulge: 0.0 }
}

/// 🔖️ Draws the markers of the drawing of `view`, stored under `id`, unless the view hides them.
pub fn draw(sheet: &mut Sheet, snapshot: &ModelSnapshot, id: &str, view: &View) {
    if view.hidden.contains(&ViewCategory::Markers) {
        return;
    }
    let plan = matches!(view.kind, ViewKind::Plan | ViewKind::CeilingPlan);
    for (marked, row) in snapshot.views.iter().filter(|(_, row)| plan && view.detail_of.is_none() && row.building == view.building && row.detail_of.is_none() && row.kind.is_vertical()) {
        let Some(plane) = row.plane else { continue };
        let (start, end) = ([plane.start.x, plane.start.y], [plane.end.x, plane.end.y]);
        let length = (end[0] - start[0]).hypot(end[1] - start[1]);
        if length <= 1e-6 {
            continue;
        }
        let along = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
        let look = [-along[1], along[0]];
        let offset = |p: [f64; 2], side: f64, ahead: f64| [p[0] + along[0] * side + look[0] * ahead, p[1] + along[1] * side + look[1] * ahead];
        sheet.polyline(marked, PlanKind::ViewMarker, PlanStyle::Annotation, false, vec![vertex(start), vertex(end)]);
        for point in [start, end] {
            sheet.polyline(marked, PlanKind::ViewMarker, PlanStyle::Annotation, false, vec![vertex(point), vertex(offset(point, 0.0, ARROW))]);
            sheet.polyline(marked, PlanKind::ViewMarker, PlanStyle::Annotation, true, vec![vertex(offset(point, -HEAD, ARROW)), vertex(offset(point, 0.0, ARROW + 2.0 * HEAD)), vertex(offset(point, HEAD, ARROW))]);
        }
        let [x, y] = offset(start, -2.0 * HEAD, -HEAD);
        sheet.text(marked, PlanKind::ViewMarker, PlanStyle::Annotation, Point::new(x, y), 0.0, &label(snapshot, marked, &row.name), "", None);
    }
    for (detail, row) in snapshot.views.iter().filter(|(_, row)| row.detail_of.as_deref() == Some(id)) {
        let Some(crop) = row.crop else { continue };
        sheet.polyline(detail, PlanKind::ViewMarker, PlanStyle::Annotation, true, vec![vertex([crop.min.x, crop.min.y]), vertex([crop.max.x, crop.min.y]), vertex([crop.max.x, crop.max.y]), vertex([crop.min.x, crop.max.y])]);
        sheet.text(detail, PlanKind::ViewMarker, PlanStyle::Annotation, Point::new(crop.min.x, crop.max.y + HEAD), 0.0, &label(snapshot, detail, &row.name), "", None);
    }
}

/// 🔑️ What the markers of the view `id` read of the snapshot, and nothing they do not draw: for every view they mark its plane or crop and the label it is drawn with. A change to sheets or viewports that moves no label leaves the drawing standing.
pub fn dependency(snapshot: &ModelSnapshot, id: &str, view: &View) -> DslValue {
    if view.hidden.contains(&ViewCategory::Markers) {
        return DslValue::Null;
    }
    let plan = matches!(view.kind, ViewKind::Plan | ViewKind::CeilingPlan) && view.detail_of.is_none();
    let marked = snapshot.views.iter().filter(|(_, row)| row.detail_of.as_deref() == Some(id) || (plan && row.building == view.building && row.detail_of.is_none() && row.kind.is_vertical()));
    DslValue::object(marked.map(|(key, row)| (key.clone(), dep_object([("plane", dep_value(&row.plane)), ("crop", dep_value(&row.crop)), ("label", DslValue::String(label(snapshot, key, &row.name)))]))))
}
