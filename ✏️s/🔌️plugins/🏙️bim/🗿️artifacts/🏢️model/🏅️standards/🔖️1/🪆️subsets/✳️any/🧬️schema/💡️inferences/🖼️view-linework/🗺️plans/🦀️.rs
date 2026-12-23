//! 🗺️ The plan and ceiling plan of a view: the `plan-linework` of its storey cut at the height the view resolves, looked at from above (a plan) or from below (a ceiling plan, which draws what lies above the
//! cut as projection and what lies below it dashed), then filtered by the categories, phase and detail level of the view and cropped to its crop rectangle.

use crate::standards::v1::subsets::any::schema::inferences::plan_linework;
use crate::standards::v1::subsets::any::schema::inferences::plan_linework::{plan_at, Inputs, PlanLinework, PlanStyle, PlanVertex, Sheet};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::view_linework::clip::Rect;
use crate::standards::v1::subsets::any::schema::inferences::view_linework::filters::{crop_plan, cut_plan, lets_through};
use crate::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{view_cut_height, ModelSnapshot, View};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, ViewKind};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout;
use semio_framework_geometry::Point;

fn mirrored(style: PlanStyle) -> PlanStyle {
    match style {
        PlanStyle::Projection => PlanStyle::Hidden,
        PlanStyle::Hidden => PlanStyle::Projection,
        other => other,
    }
}

fn vertices(rows: &[PlanVertex]) -> Vec<PlanVertex> {
    rows.to_vec()
}

/// 🗺️ The linework of a plan or ceiling plan view; an empty drawing when the storey it cuts is not there.
pub fn plan_view(snapshot: &ModelSnapshot, id: &str, view: &View, inputs: &Inputs<'_>) -> ViewLinework {
    let Some((storey, cut)) = view.storey.as_deref().zip(view_cut_height(snapshot, view)) else {
        return ViewLinework::empty(id, view);
    };
    let plan = plan_at(snapshot, storey, inputs, cut);
    let scaled = (view.scale != annotation_layout::PLAN_SCALE).then(|| annotation_layout::hosted(snapshot, &AnnotationHost::on_storey(storey), view.scale, &annotation_layout::Inputs { layouts: inputs.layouts.clone() }));
    let flip = view.kind == ViewKind::CeilingPlan;
    let style = |style: PlanStyle| if flip { mirrored(style) } else { style };
    let mut sheet = Sheet::default();
    for region in plan.regions.iter().filter(|region| lets_through(snapshot, view, &region.element, region.kind, style(region.style)) && !(scaled.is_some() && region.kind.is_notation())) {
        sheet.region(&region.element, region.kind, style(region.style), vertices(&region.outer), region.holes.iter().map(|hole| vertices(hole)).collect());
    }
    for line in plan.polylines.iter().filter(|line| lets_through(snapshot, view, &line.element, line.kind, style(line.style)) && !(scaled.is_some() && line.kind.is_notation())) {
        sheet.polyline(&line.element, line.kind, style(line.style), line.closed, vertices(&line.vertices));
    }
    for text in plan.texts.iter().filter(|text| lets_through(snapshot, view, &text.element, text.kind, style(text.style)) && !(scaled.is_some() && text.kind.is_notation())) {
        sheet.text(&text.element, text.kind, style(text.style), Point::new(text.x, text.y), text.rotation, &text.label, &text.detail, text.measure);
        if let Some(output) = sheet.texts.last_mut() { output.height = text.height; }
    }
    plan_linework::notation::draw(&mut sheet, scaled.as_ref());
    let lines = sheet.finish(storey, plan.cut_elevation);
    let lines = PlanLinework { cut_height: cut, ..lines };
    let lines = view.crop.map_or(lines.clone(), |crop| {
        let rect = Rect { x0: crop.min.x, y0: crop.min.y, x1: crop.max.x, y1: crop.max.y };
        if view.detail_of.is_some() { cut_plan(lines, &rect) } else { crop_plan(lines, &rect) }
    });
    ViewLinework { view: id.to_string(), kind: view.kind, scale: view.scale, detail: view.detail, lines, rescaled: Vec::new() }
}
