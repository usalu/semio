//! 🔄️ Pure conversion between the `s.nest.nest2d` document and the planar nesting engine, both ways.
//! Documents speak degrees and string ids, the engine radians and indices into the document's part and stock lists.

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::inferences::{Nest2dViolation, Nest2dViolationKind};
use semio_s_plugin_nest_engine::planar::{Contour, Corner, Edge, Hold, InstanceId, Margins, Objective, PlanarPart, PlanarPlacement, PlanarPose, PlanarProblem, PlanarRules, PlanarStock, Rotation, StockId, Violation, ViolationKind, Zone};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ Poses closer than this, in millimetres and degrees, are the same pose.
pub const POSE_EPSILON: f64 = 1e-6;

fn engine_edge(segment: &Nest2dSegment) -> Edge {
    match segment {
        Nest2dSegment::Line(line) => Edge::Line { to: line.to },
        Nest2dSegment::Arc(arc) => Edge::Arc { to: arc.to, bulge: arc.bulge },
        Nest2dSegment::Cubic(cubic) => Edge::Cubic { first: cubic.control1, second: cubic.control2, to: cubic.to },
    }
}

/// 🧵️ A borrowed document contour mapped to engine edges on demand.
#[derive(Clone, Copy)]
pub struct DocumentContourSource<'a> { contour: &'a Nest2dContour }

impl<'a> DocumentContourSource<'a> {
    /// 🪡️ Borrows the authored contour without collecting its segments.
    pub fn new(contour: &'a Nest2dContour) -> Self { Self { contour } }
}

impl semio_s_plugin_nest_engine::planar::shape::ContourSource for DocumentContourSource<'_> {
    fn start(&self) -> [f64; 2] { self.contour.start }
    fn edge(&self, index: usize) -> Option<Edge> { self.contour.segments.get(index).map(engine_edge) }
}

/// 🧵️ A retained, locally guarded stock outline projected over an immutable snapshot.
pub struct RetainedStockContourSource {
    snapshot: std::sync::Arc<Nest2dSnapshot>,
    stock: usize,
    projection: crate::diff::contour_anchor::ContourAnchorProjection,
}

impl RetainedStockContourSource {
    /// 🪡️ Captures an indexed contour without copying its segments; the snapshot must be validated.
    pub fn new(snapshot: std::sync::Arc<Nest2dSnapshot>, stock: usize, edit: &crate::diff::ContourAnchorEdit) -> Option<Self> {
        let Nest2dStockOutline::Contour(contour) = &snapshot.stock.get(stock)?.outline else { return None };
        let projection = edit.projection(contour)?;
        Some(Self { snapshot, stock, projection })
    }

    fn contour(&self) -> &Nest2dContour {
        let Nest2dStockOutline::Contour(contour) = &self.snapshot.stock[self.stock].outline else { unreachable!("immutable captured contour") };
        contour
    }
}

impl semio_s_plugin_nest_engine::planar::shape::ContourSource for RetainedStockContourSource {
    fn start(&self) -> [f64; 2] { self.projection.start(self.contour()) }
    fn edge(&self, index: usize) -> Option<Edge> { self.projection.segment(self.contour(), index).as_ref().map(engine_edge) }
}

/// 🪡️ One document contour as an engine contour.
pub fn engine_contour(contour: &Nest2dContour) -> Contour {
    Contour { start: contour.start, edges: contour.segments.iter().map(engine_edge).collect() }
}

/// 🟫️ The outline of a stock piece as an engine contour.
pub fn stock_contour(stock: &Nest2dStock) -> Contour {
    match &stock.outline {
        Nest2dStockOutline::Rectangle(rectangle) => Contour::rectangle(rectangle.width, rectangle.height),
        Nest2dStockOutline::Contour(contour) => engine_contour(contour),
    }
}

fn rotation(orientation: &Nest2dOrientation) -> Rotation {
    match orientation {
        Nest2dOrientation::Fixed => Rotation::Fixed,
        Nest2dOrientation::Step(step) => Rotation::Step(step.degrees.to_radians()),
        Nest2dOrientation::List(list) => Rotation::List(list.degrees.iter().map(|degrees| degrees.to_radians()).collect()),
        Nest2dOrientation::Free => Rotation::Free,
    }
}

#[path = "⏳️preparation/🦀️.rs"]
mod preparation;
pub use preparation::{ProblemPreparation, ProblemPreparationRetirement};

/// 🧩️ The engine problem of a document; part and stock indices follow document order.
pub fn problem(document: &Nest2dSnapshot) -> PlanarProblem {
    preparation::batch_problem(document)
}

fn engine_rules(rules: &Nest2dRules) -> PlanarRules {
    PlanarRules {
        spacing: rules.spacing,
        kerf: rules.kerf,
        objective: match rules.objective {
            Nest2dObjective::MinimiseExtent => Objective::MinimiseExtent,
            Nest2dObjective::MinimiseCount => Objective::MinimiseCount,
            Nest2dObjective::MinimiseCost => Objective::MinimiseCost,
            Nest2dObjective::MaximiseValue => Objective::MaximiseValue,
        },
        part_in_hole: rules.part_in_hole,
        common_line: rules.common_line,
        guillotine: rules.guillotine,
        corner: match rules.start_corner {
            Nest2dCorner::BottomLeft => Corner::BottomLeft,
            Nest2dCorner::BottomRight => Corner::BottomRight,
            Nest2dCorner::TopLeft => Corner::TopLeft,
            Nest2dCorner::TopRight => Corner::TopRight,
        },
        work_limit: rules.work_limit,
        lanes: rules.search_lanes.unwrap_or(PlanarRules::default().lanes),
        tolerance: rules.curve_tolerance.unwrap_or(PlanarRules::default().tolerance),
    }
}

/// 🔑️ The engine instance of one copy, when the document declares its part and that many copies.
pub fn instance_id(document: &Nest2dSnapshot, key: &Nest2dInstanceKey) -> Option<InstanceId> {
    let index = document.parts.iter().position(|part| part.id == key.part_id && key.copy < part.quantity)?;
    Some(InstanceId { part: u32::try_from(index).ok()?, copy: key.copy })
}

/// 🔑️ The document key of an engine instance.
pub fn instance_key(document: &Nest2dSnapshot, instance: InstanceId) -> Option<Nest2dInstanceKey> {
    document.parts.get(instance.part as usize).map(|part| Nest2dInstanceKey { part_id: part.id.clone(), copy: instance.copy })
}

/// 🟫️ The engine sheet of one stock copy, when the document declares it.
pub fn stock_id(document: &Nest2dSnapshot, id: &str, copy: u32) -> Option<StockId> {
    let index = document.stock.iter().position(|stock| stock.id == id && copy < stock.quantity)?;
    Some(StockId { stock: u32::try_from(index).ok()?, copy })
}

/// 🧭️ A document pose in engine units.
pub fn engine_pose(pose: &Nest2dPose) -> PlanarPose {
    PlanarPose { x: pose.x, y: pose.y, angle: pose.angle.to_radians(), mirrored: pose.mirrored }
}

/// 🧭️ An engine pose in document units, the angle in `[0, 360)` to a billionth of a degree.
pub fn document_pose(pose: PlanarPose) -> Nest2dPose {
    let angle = ((pose.angle.to_degrees() * 1e9).round() / 1e9).rem_euclid(360.0);
    Nest2dPose { x: pose.x, y: pose.y, angle, mirrored: pose.mirrored }
}

/// 📌️ One document placement as an engine placement.
pub fn engine_placement(document: &Nest2dSnapshot, row: &Nest2dPlacement) -> Option<PlanarPlacement> {
    Some(engine_placement_at(row, instance_id(document, &row.key())?, stock_id(document, &row.stock_id, row.stock_copy)?))
}

fn engine_placement_at(row: &Nest2dPlacement, instance: InstanceId, stock: StockId) -> PlanarPlacement {
    PlanarPlacement { instance, stock, pose: engine_pose(&row.pose), hold: if row.pinned { Hold::Pinned } else { Hold::Free } }
}

/// 📇️ Inventory indices shared by batch and staged placement conversion.
#[derive(Default)]
pub struct PlacementIndex<K> {
    parts: BTreeMap<K, (u32, u32)>,
    stock: BTreeMap<K, (u32, u32)>,
}

impl<K: Ord + std::borrow::Borrow<str>> PlacementIndex<K> {
    /// 🧩️ Registers a part's document index and copy capacity.
    pub fn part(&mut self, id: K, index: usize, quantity: u32) {
        if let Ok(index) = u32::try_from(index) { self.parts.insert(id, (index, quantity)); }
    }

    /// 🟫️ Registers a stock kind's document index and copy capacity.
    pub fn stock(&mut self, id: K, index: usize, quantity: u32) {
        if let Ok(index) = u32::try_from(index) { self.stock.insert(id, (index, quantity)); }
    }

    /// 🧾️ Maps a placement if both inventory copies remain available.
    pub fn placement(&self, row: &Nest2dPlacement) -> Option<PlanarPlacement> {
        let &(part, quantity) = self.parts.get(row.part_id.as_str())?;
        let &(stock, stock_quantity) = self.stock.get(row.stock_id.as_str())?;
        if row.copy >= quantity || row.stock_copy >= stock_quantity { return None; }
        Some(engine_placement_at(row, InstanceId { part, copy: row.copy }, StockId { stock, copy: row.stock_copy }))
    }
}

/// 🧾️ Every resolvable document placement as an engine placement.
pub fn engine_placements(document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Vec<PlanarPlacement> {
    if rows.len() < 2 { return rows.iter().filter_map(|row| engine_placement(document, row)).collect(); }
    let mut index = PlacementIndex::default();
    for (number, part) in document.parts.iter().enumerate() { index.part(part.id.as_str(), number, part.quantity); }
    for (number, stock) in document.stock.iter().enumerate() { index.stock(stock.id.as_str(), number, stock.quantity); }
    rows.iter().filter_map(|row| index.placement(row)).collect()
}

/// 📌️ One engine placement as a document placement; pinned exactly when the engine holds it pinned.
pub fn document_placement(document: &Nest2dSnapshot, placement: &PlanarPlacement) -> Option<Nest2dPlacement> {
    let key = instance_key(document, placement.instance)?;
    let stock = document.stock.get(placement.stock.stock as usize)?;
    Some(Nest2dPlacement { part_id: key.part_id, copy: key.copy, stock_id: stock.id.clone(), stock_copy: placement.stock.copy, pose: document_pose(placement.pose), pinned: placement.hold == Hold::Pinned })
}

/// 🟰️ Whether two rows lie at the same place, ignoring the pin.
pub fn same_pose(a: &Nest2dPlacement, b: &Nest2dPlacement) -> bool {
    let turn = (a.pose.angle - b.pose.angle).rem_euclid(360.0);
    a.stock_id == b.stock_id
        && a.stock_copy == b.stock_copy
        && a.pose.mirrored == b.pose.mirrored
        && (a.pose.x - b.pose.x).abs() < POSE_EPSILON
        && (a.pose.y - b.pose.y).abs() < POSE_EPSILON
        && turn.min(360.0 - turn) < POSE_EPSILON
}

/// 🚦️ The document kind of an engine kind; the planar engine never reports the spatial ones.
fn violation_kind(kind: ViolationKind) -> Nest2dViolationKind {
    match kind {
        ViolationKind::Overlap => Nest2dViolationKind::Overlap,
        ViolationKind::Spacing => Nest2dViolationKind::Spacing,
        ViolationKind::OutsideStock => Nest2dViolationKind::OutsideStock,
        ViolationKind::Defect => Nest2dViolationKind::Defect,
        ViolationKind::QualityZone => Nest2dViolationKind::QualityZone,
        ViolationKind::Rotation => Nest2dViolationKind::Rotation,
        ViolationKind::Mirroring => Nest2dViolationKind::Mirroring,
        ViolationKind::Grain => Nest2dViolationKind::Grain,
        ViolationKind::Material => Nest2dViolationKind::Material,
        ViolationKind::StockNotAllowed => Nest2dViolationKind::StockNotAllowed,
        ViolationKind::Group => Nest2dViolationKind::Group,
        ViolationKind::Guillotine => Nest2dViolationKind::Guillotine,
        ViolationKind::Duplicate => Nest2dViolationKind::Duplicate,
        ViolationKind::UnknownInstance => Nest2dViolationKind::UnknownInstance,
        ViolationKind::UnknownStock => Nest2dViolationKind::UnknownStock,
        _ => Nest2dViolationKind::Overlap,
    }
}

/// 🚨️ One engine violation naming document copies.
pub fn violation(document: &Nest2dSnapshot, found: &Violation) -> Nest2dViolation {
    Nest2dViolation { kind: violation_kind(found.kind), instances: found.instances.iter().filter_map(|instance| instance_key(document, *instance)).collect() }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod contour_source_tests;
