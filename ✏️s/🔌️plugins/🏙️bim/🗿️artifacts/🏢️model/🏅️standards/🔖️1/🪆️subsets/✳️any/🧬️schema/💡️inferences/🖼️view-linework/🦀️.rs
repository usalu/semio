//! 🖼️ `view-linework`: the drawing of every authored view, derived from the model and never stored. A view is a plan or ceiling plan of one storey, a section or an elevation through a vertical plane, or a camera;
//! this field generalises the `plan-linework` of a storey to any of them. The drawing is a [`ViewLinework`]: the same typed primitives as a plan (filled regions with holes, stroked paths, text anchors, each
//! with a style, a kind and the id of its element), in the coordinates of the view: building metres for a plan, `(u, z)` for a section or elevation, with `u` along the plane and `z` above the building datum.
//!
//! * A **plan** is the plan of its storey cut at the height the view resolves (its own, else the storey's, else the plan convention), filtered by hidden categories, phase and detail, cropped.
//! * A **ceiling plan** is the same cut looked at from below: what lies above the cut is drawn as projection, what lies below it dashed.
//! * A **section** cuts every solid the plane passes through (the poché is the section of its triangle mesh by the plane) and projects what lies behind the plane; an **elevation** cuts nothing. Projection removes
//!   hidden lines: an edge is drawn where no nearer face covers it, which is exact for polyhedra and so for the prisms of walls, columns, beams and slabs (see [`hidden_lines`]).
//! * A **camera** view draws nothing here; it is rendered by the 3D window.
//!
//! The graph is `Storey` (+ the plan inputs of its storey, or the `Solid`s of its building) → `View(id)`: editing one view recomputes that view only, editing the model recomputes the views that see the edit.
//!
//! Related: <https://en.wikipedia.org/wiki/Orthographic_projection>, <https://en.wikipedia.org/wiki/Hidden-line_removal>.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{dep_object, dep_value, ElementSolid};
use crate::standards::v1::subsets::any::schema::inferences::plan_linework::{self, Inputs as PlanInputs, PlanBounds, PlanKind, PlanLinework, PlanStyle};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, DetailLevel, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{resolved, ModelSnapshot, View};
use semio_framework_2d::booleans::BooleanOperation;
use semio_framework_2d::regions::{region_boolean, Region};
use semio_framework_2d::retirement::BlockingTurns;
use semio_framework_value::DslValue;
use std::collections::{BTreeMap, BTreeSet};

#[path = "🔎️filters/🦀️.rs"]
pub mod filters;
#[path = "🗺️plans/🦀️.rs"]
pub mod plans;
#[path = "🏛️vertical/🦀️.rs"]
pub mod vertical;
#[path = "🔖️markers/🦀️.rs"]
pub mod markers;

//#region 🔖️Values
/// 🖼️ The drawing of one view: the kind, scale and detail it was drawn at, and the linework in the coordinates of the view. A plan view's `lines.storey` is its storey, a vertical view's is empty.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct ViewLinework {
    pub view: String,
    pub kind: ViewKind,
    pub scale: u32,
    pub detail: DetailLevel,
    pub lines: PlanLinework,
    /// 🖨️ The same drawing at the other scales its viewports print it at: annotations keep their size on paper, so they differ.
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub rescaled: Vec<ScaledLines>,
}

/// 🖨️ The linework of a view drawn for one viewport scale.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct ScaledLines {
    pub scale: u32,
    pub lines: PlanLinework,
}

impl ViewLinework {
    /// 🕳️ The empty drawing of `view`: a camera, or a view whose storey or plane is not there.
    pub fn empty(id: &str, view: &View) -> Self {
        let lines = plan_linework::Sheet::default().finish(view.storey.as_deref().unwrap_or_default(), 0.0);
        Self { view: id.to_string(), kind: view.kind, scale: view.scale, detail: view.detail, lines: PlanLinework { cut_height: 0.0, ..lines }, rescaled: Vec::new() }
    }

    /// 🖨️ The linework to print at `1:scale`.
    pub fn at(&self, scale: u32) -> &PlanLinework {
        self.rescaled.iter().find(|row| row.scale == scale).map_or(&self.lines, |row| &row.lines)
    }
}
//#endregion 🔖️Values

//#region 🔖️Inputs
/// 🧾️ What a view is drawn from: the parents of its `View` node. A plan view reads the plan inputs of its storey, a vertical view the levels of its building and the solids in `solids`, by element id.
#[derive(Default)]
pub struct ViewInputs<'a> {
    pub plan: PlanInputs<'a>,
    pub solids: BTreeMap<&'a str, &'a ElementSolid>,
}

/// 🖼️ The drawing of the view `id` from the values its parents inferred, with a variant for every other scale a viewport prints its annotations at.
pub fn view_of(snapshot: &ModelSnapshot, id: &str, view: &View, inputs: &ViewInputs<'_>) -> ViewLinework {
    let view = &resolved(snapshot, view);
    let mut drawing = drawn_at(snapshot, id, view, inputs);
    if is_annotated(snapshot, id, view) {
        let scales: BTreeSet<u32> = snapshot.viewports.values().filter(|viewport| viewport.draws(id) && viewport.scale != view.scale).map(|viewport| viewport.scale).collect();
        drawing.rescaled = scales.into_iter().map(|scale| ScaledLines { scale, lines: drawn_at(snapshot, id, &View { scale, ..view.clone() }, inputs).lines }).collect();
    }
    drawing
}

/// 🪧️ Whether anything sized on paper is drawn in the view: an annotation of it or of the storey it cuts.
fn is_annotated(snapshot: &ModelSnapshot, id: &str, view: &View) -> bool {
    let own = |on: &AnnotationHost| on.view() == Some(id) || on.storey().is_some_and(|storey| view.storey.as_deref() == Some(storey));
    snapshot.dimensions.values().any(|row| own(&row.on)) || snapshot.tags.values().any(|row| own(&row.on)) || snapshot.text_notes.values().any(|row| own(&row.on)) || snapshot.leaders.values().any(|row| own(&row.on))
}

fn drawn_at(snapshot: &ModelSnapshot, id: &str, view: &View, inputs: &ViewInputs<'_>) -> ViewLinework {
    let mut drawing = match view.kind {
        ViewKind::Plan | ViewKind::CeilingPlan => plans::plan_view(snapshot, id, view, &inputs.plan),
        ViewKind::Section | ViewKind::Elevation => vertical::vertical_view(snapshot, id, view, &vertical::Inputs { levels: &inputs.plan.levels, solids: &inputs.solids }),
        ViewKind::Orthographic | ViewKind::Perspective => return ViewLinework::empty(id, view),
    };
    let mut over = plan_linework::Sheet::default();
    let hosted = annotation_layout::hosted(snapshot, &AnnotationHost::View { view: id.to_string() }, view.scale, &annotation_layout::Inputs { layouts: inputs.plan.layouts.clone() });
    plan_linework::notation::draw(&mut over, Some(&hosted));
    markers::draw(&mut over, snapshot, id, view);
    let over = over.finish(&drawing.lines.storey, drawing.lines.cut_elevation);
    cover(&mut drawing.lines, &over, view.scale);
    drawing.lines.regions.extend(over.regions);
    drawing.lines.polylines.extend(over.polylines);
    drawing.lines.texts.extend(over.texts);
    drawing
}

/// 📏️ Widens the bounds of `lines` to everything `over` draws on top, the texts by the room their letters take, so no window of a sheet cuts them.
fn cover(lines: &mut PlanLinework, over: &PlanLinework, scale: u32) {
    let paper = annotation_layout::paper_metres(2.5, scale);
    let mut points: Vec<[f64; 2]> = Vec::new();
    if !(over.regions.is_empty() && over.polylines.is_empty()) {
        points.extend([[over.bounds.min_x, over.bounds.min_y], [over.bounds.max_x, over.bounds.max_y]]);
    }
    for text in &over.texts {
        let height = if text.height > 0.0 { text.height } else { paper };
        let half = 0.3 * height * text.label.chars().count() as f64;
        let (sin, cos) = text.rotation.sin_cos();
        for (along, up) in [(-half, 0.0), (half, 0.0), (-half, height), (half, height)] {
            points.push([text.x + along * cos - up * sin, text.y + along * sin + up * cos]);
        }
    }
    if lines.regions.is_empty() && lines.polylines.is_empty() && lines.texts.is_empty() {
        let Some(&[x, y]) = points.first() else { return };
        lines.bounds = PlanBounds { min_x: x, min_y: y, max_x: x, max_y: y };
    }
    for [x, y] in points {
        lines.bounds = PlanBounds { min_x: lines.bounds.min_x.min(x), min_y: lines.bounds.min_y.min(y), max_x: lines.bounds.max_x.max(x), max_y: lines.bounds.max_y.max(y) };
    }
}

//#endregion 🔖️Inputs

//#region 🔖️Dependency
/// 🔑️ Everything the drawing of the view `id` reads of the snapshot besides the values of its parents: the view without its name, the storeys of its building (the datum labels carry their names), the phases of the walls
/// when the view filters by phase, and for a plan view what the plan of its storey reads.
pub fn dependency(snapshot: &ModelSnapshot, id: &str) -> DslValue {
    let Some(authored) = snapshot.views.get(id) else { return DslValue::Null };
    let view = &resolved(snapshot, authored);
    let storeys = snapshot.storeys.iter().filter(|(_, storey)| storey.building == view.building).map(|(storey, row)| (storey.clone(), dep_value(row)));
    let phases = if view.phase.is_some() { DslValue::object(filters::phases_of(snapshot, &view.building).into_iter().map(|(wall, phase)| (wall, dep_value(&phase)))) } else { DslValue::Null };
    dep_object([
        ("view", dep_value(&View { name: String::new(), ..view.clone() })),
        ("storeys", DslValue::object(storeys)),
        ("phases", phases),
        ("plan", view.storey.as_deref().map_or(DslValue::Null, |storey| plan_linework::dependency(snapshot, storey))),
        ("storey_annotations", view.storey.as_deref().map_or(DslValue::Null, |storey| annotation_layout::dependency(snapshot, storey))),
        ("annotations", annotation_layout::hosted_dependency(snapshot, &AnnotationHost::View { view: id.to_string() })),
        ("markers", markers::dependency(snapshot, id, view)),
        ("print_scales", dep_value(&snapshot.viewports.values().filter(|viewport| viewport.draws(id)).map(|viewport| viewport.scale).collect::<BTreeSet<u32>>().into_iter().collect::<Vec<u32>>())),
    ])
}

/// 📖️ The snapshot collections the drawing of a view reads.
pub const READS: &[&str] = &["families", "family_parameters", "family_solids", "views", "storeys", "buildings", "sites", "walls", "curtain_walls", "curtain_wall_types", "curtain_panel_overrides", "columns", "beams", "slabs", "ceilings", "roofs", "stairs", "railings", "ramps", "spaces", "openings", "dimensions", "tags", "text_notes", "leaders", "annotation_styles", "grids", "viewports", "sheets"];
//#endregion 🔖️Dependency

//#region 🔖️Metrics
fn rings_area(outer: &[plan_linework::PlanVertex], holes: &[Vec<plan_linework::PlanVertex>]) -> Region {
    let ring = |vertices: &[plan_linework::PlanVertex]| vertices.iter().map(|vertex| [vertex.x, vertex.y]).collect::<Vec<_>>();
    Region::new(&ring(outer), &holes.iter().map(|hole| ring(hole)).collect::<Vec<_>>())
}

impl ViewLinework {
    /// 📐️ The area, in square metres of the drawing, of the union of the regions of `kind`: what a third party computes with `unary_union`.
    pub fn union_area_of(&self, kind: PlanKind) -> f64 {
        let regions: Vec<Region> = self.lines.regions.iter().filter(|region| region.kind == kind).map(|region| rings_area(&region.outer, &region.holes)).collect();
        match regions.len() {
            0 => 0.0,
            1 => regions[0].area(),
            _ => region_boolean(BooleanOperation::Union, &regions, &[], &mut |_| true, &mut BlockingTurns::new(1 << 20)).map_or(f64::NAN, |united| united.iter().map(Region::area).sum()),
        }
    }

    /// 📏️ The length of the stroked paths of `kind` drawn in `style`.
    pub fn length_in(&self, kind: PlanKind, style: PlanStyle) -> f64 {
        let only = PlanLinework { polylines: self.lines.polylines.iter().filter(|line| line.style == style).cloned().collect(), ..self.lines.clone() };
        only.length_of(kind)
    }
}

/// 📏️ The measures of a vertical view that third-party geometry libraries adjudicate: the union area of the silhouettes (the projection outline), the area of the cut and the length of the datum lines. The edges are decided by hidden-line
/// removal, which no third-party library offers; they are pinned by the unit tests of [`hidden_lines`].
pub const VERTICAL_METRICS: &[&str] = &["Silhouette.union_area", "SectionCut.area", "Datum.length"];
//#endregion 🔖️Metrics


