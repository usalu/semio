//! 🔄️ Pure conversion between the `s.nest.nest2d` document and the planar nesting engine, both ways.
//! Documents speak degrees and string ids, the engine radians and indices into the document's part and stock lists.

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::inferences::{Nest2dViolation, Nest2dViolationKind};
use semio_s_plugin_nest_engine::planar::{Contour, Corner, Edge, Hold, InstanceId, Margins, Objective, PlanarPart, PlanarPlacement, PlanarPose, PlanarProblem, PlanarRules, PlanarStock, Rotation, StockId, Violation, ViolationKind, Zone};
use std::collections::BTreeMap;

/// 📏️ Poses closer than this, in millimetres and degrees, are the same pose.
pub const POSE_EPSILON: f64 = 1e-6;

/// 🪡️ One document contour as an engine contour.
pub fn engine_contour(contour: &Nest2dContour) -> Contour {
    Contour {
        start: contour.start,
        edges: contour.segments.iter().map(|segment| match segment {
            Nest2dSegment::Line(line) => Edge::Line { to: line.to },
            Nest2dSegment::Arc(arc) => Edge::Arc { to: arc.to, bulge: arc.bulge },
            Nest2dSegment::Cubic(cubic) => Edge::Cubic { first: cubic.control1, second: cubic.control2, to: cubic.to },
        }).collect(),
    }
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

/// 🧩️ The engine problem of a document; part and stock indices follow document order.
pub fn problem(document: &Nest2dSnapshot) -> PlanarProblem {
    let mut groups: BTreeMap<&str, u32> = BTreeMap::new();
    let parts = document.parts.iter().map(|part| {
        let group = part.group.as_deref().map(|name| {
            let next = u32::try_from(groups.len()).unwrap_or(u32::MAX);
            *groups.entry(name).or_insert(next)
        });
        PlanarPart {
            outline: engine_contour(&part.outline),
            holes: part.holes.iter().map(engine_contour).collect(),
            quantity: part.quantity,
            priority: part.priority,
            value: part.value,
            rotation: rotation(&part.orientation),
            mirrorable: part.mirrorable,
            grain: part.grain_degrees.map(f64::to_radians),
            material: part.material.clone(),
            thickness: part.thickness,
            spacing: part.spacing.unwrap_or(0.0),
            allowed_stock: document.stock.iter().enumerate().filter(|(_, stock)| part.allowed_stock_ids.contains(&stock.id)).filter_map(|(index, _)| u32::try_from(index).ok()).collect(),
            group,
            minimum_grade: part.minimum_grade,
        }
    }).collect();
    let stock = document.stock.iter().map(|stock| PlanarStock {
        outline: stock_contour(stock),
        holes: stock.holes.iter().map(engine_contour).collect(),
        defects: stock.zones.iter().filter(|zone| zone.kind == Nest2dZoneKind::Defect).map(|zone| engine_contour(&zone.outline)).collect(),
        zones: stock.zones.iter().filter_map(|zone| match zone.kind {
            Nest2dZoneKind::Quality(quality) => Some(Zone { contour: engine_contour(&zone.outline), grade: quality.grade }),
            Nest2dZoneKind::Defect => None,
        }).collect(),
        quantity: Some(stock.quantity),
        cost: stock.cost,
        material: stock.material.clone(),
        thickness: stock.thickness,
        grain: stock.grain_degrees.map(f64::to_radians),
        remnant: stock.remnant,
        margins: Margins { left: stock.margin.left, right: stock.margin.right, bottom: stock.margin.bottom, top: stock.margin.top },
    }).collect();
    let rules = &document.rules;
    PlanarProblem {
        parts,
        stock,
        rules: PlanarRules {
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
            ..PlanarRules::default()
        },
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
    Some(PlanarPlacement {
        instance: instance_id(document, &row.key())?,
        stock: stock_id(document, &row.stock_id, row.stock_copy)?,
        pose: engine_pose(&row.pose),
        hold: if row.pinned { Hold::Pinned } else { Hold::Free },
    })
}

/// 🧾️ Every resolvable document placement as an engine placement.
pub fn engine_placements(document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Vec<PlanarPlacement> {
    rows.iter().filter_map(|row| engine_placement(document, row)).collect()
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
