//! 🖼️ The neutral projection both the editor and the viewer paint: sheets laid side by side in one millimetre layout space, posed outlines, hit testing, rule violations, figures and the canvas fit.

use crate::inferences::conversion::{engine_contour, engine_placements, instance_key, problem, stock_contour};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{self, Contour, ViolationKind};
use std::collections::BTreeSet;

#[path = "🎨️paint/🦀️.rs"]
pub mod paint;
#[path = "🧾️tables/🦀️.rs"]
pub mod tables;
#[path = "🔤️words/🦀️.rs"]
pub mod words;

/// 🗣️ The dialect both apps of `s.nest.nest2d` answer to.
pub const NEST_2D_DIALECT: Dialect = Dialect { artifact_kind: NEST_2D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };

/// 📏️ Largest chord error of the outlines drawn and picked, in millimetres.
pub const DISPLAY_TOLERANCE: f64 = 0.5;
/// 🔭️ The canvas world extent the whole layout is fitted into.
pub const CANVAS_EXTENT: f64 = 900.0;
const SHEET_GAP: f64 = 0.06;

//#region 🔖️Geometry
/// 🪡️ The flattened ring of one contour.
pub fn ring(contour: &Contour) -> Vec<[f64; 2]> {
    planar::shape::flatten(contour, DISPLAY_TOLERANCE).0
}

/// 🧭️ `ring` mirrored (x to -x), rotated by the pose's degrees and translated.
pub fn posed(ring: &[[f64; 2]], pose: &Nest2dPose) -> Vec<[f64; 2]> {
    let (sin, cos) = pose.angle.to_radians().sin_cos();
    ring.iter().map(|point| {
        let x = if pose.mirrored { -point[0] } else { point[0] };
        [x * cos - point[1] * sin + pose.x, x * sin + point[1] * cos + pose.y]
    }).collect()
}

/// 📦️ The axis-parallel bounds `[min x, min y, max x, max y]` of points; all zero when there are none.
pub fn bounds<'a>(points: impl IntoIterator<Item = &'a [f64; 2]>) -> [f64; 4] {
    let mut found = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for point in points {
        found = [found[0].min(point[0]), found[1].min(point[1]), found[2].max(point[0]), found[3].max(point[1])];
    }
    if found[0].is_finite() { found } else { [0.0; 4] }
}

/// 📐️ Unsigned area of a ring.
pub fn area(ring: &[[f64; 2]]) -> f64 {
    planar::shape::signed_area(ring).abs()
}

/// 🎯️ Even-odd containment.
pub fn contains(ring: &[[f64; 2]], point: [f64; 2]) -> bool {
    let mut inside = false;
    for index in 0..ring.len() {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}
//#endregion 🔖️Geometry

//#region 🔖️Sheets
/// 🟫️ One drawn stock copy: its document index, copy number, offset into layout space and local bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub stock: usize,
    pub copy: u32,
    pub offset: [f64; 2],
    pub local: [f64; 4],
}

impl Sheet {
    /// 📦️ The bounds in layout space.
    pub fn world(&self) -> [f64; 4] {
        [self.local[0] + self.offset[0], self.local[1] + self.offset[1], self.local[2] + self.offset[0], self.local[3] + self.offset[1]]
    }
}

/// 🟫️ Every drawn stock copy left to right in document order: the first of each piece and every occupied one.
pub fn sheets(document: &Nest2dSnapshot) -> Vec<Sheet> {
    let boxes: Vec<[f64; 4]> = document.stock.iter().map(|stock| bounds(&ring(&stock_contour(stock)))).collect();
    let gap = SHEET_GAP * boxes.iter().map(|b| (b[2] - b[0]).max(b[3] - b[1])).fold(0.0, f64::max);
    let mut cursor = 0.0;
    let mut out = Vec::new();
    for (index, (stock, local)) in document.stock.iter().zip(boxes).enumerate() {
        let used = document.placements.iter().filter(|placement| placement.stock_id == stock.id).map(|placement| placement.stock_copy + 1).max().unwrap_or(1).min(stock.quantity.max(1));
        for copy in 0..used {
            out.push(Sheet { stock: index, copy, offset: [cursor - local[0], -local[1]], local });
            cursor += (local[2] - local[0]) + gap;
        }
    }
    out
}

/// 🟫️ The sheet a placement lies on.
pub fn sheet_of<'a>(document: &Nest2dSnapshot, sheets: &'a [Sheet], placement: &Nest2dPlacement) -> Option<&'a Sheet> {
    sheets.iter().find(|sheet| sheet.copy == placement.stock_copy && document.stock.get(sheet.stock).is_some_and(|stock| stock.id == placement.stock_id))
}

/// 🟫️ The sheet under a layout-space point, else the nearest one.
pub fn sheet_at(sheets: &[Sheet], point: [f64; 2]) -> Option<&Sheet> {
    let away = |sheet: &Sheet| {
        let [x0, y0, x1, y1] = sheet.world();
        (point[0] - point[0].clamp(x0, x1)).hypot(point[1] - point[1].clamp(y0, y1))
    };
    sheets.iter().min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// 🧩️ One placed copy in layout space.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub key: Nest2dInstanceKey,
    pub part: usize,
    pub pinned: bool,
    pub outline: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
}

/// 🧩️ Posed outlines of one part.
pub fn shape_of(document: &Nest2dSnapshot, placement: &Nest2dPlacement, offset: [f64; 2]) -> Option<Shape> {
    let index = document.parts.iter().position(|part| part.id == placement.part_id)?;
    let part = &document.parts[index];
    let place = |contour: &Nest2dContour| posed(&ring(&engine_contour(contour)), &placement.pose).into_iter().map(|p| [p[0] + offset[0], p[1] + offset[1]]).collect();
    Some(Shape { key: placement.key(), part: index, pinned: placement.pinned, outline: place(&part.outline), holes: part.holes.iter().map(place).collect() })
}

/// 🧩️ Every placement in layout space.
pub fn shapes(document: &Nest2dSnapshot) -> Vec<Shape> {
    let sheets = sheets(document);
    document.placements.iter().filter_map(|placement| shape_of(document, placement, sheet_of(document, &sheets, placement)?.offset)).collect()
}

/// 👆️ The smallest placed copy whose material holds the point.
pub fn hit(shapes: &[Shape], point: [f64; 2]) -> Option<Nest2dInstanceKey> {
    shapes.iter().filter(|shape| contains(&shape.outline, point) && !shape.holes.iter().any(|hole| contains(hole, point))).min_by(|a, b| area(&a.outline).total_cmp(&area(&b.outline))).map(|shape| shape.key.clone())
}
//#endregion 🔖️Sheets

//#region 🔖️Handle
/// 📏️ How far above the selection the rotate knob sits, in canvas units.
pub const HANDLE_RISE: f64 = 24.0;
/// 📏️ How close a press must be to the knob, in canvas units.
pub const HANDLE_REACH: f64 = 10.0;

/// 🔄️ The rotate handle of a selection: the pivot it turns about, the top of its bounds and the knob, in layout space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotateHandle {
    pub pivot: [f64; 2],
    pub top: [f64; 2],
    pub knob: [f64; 2],
}

/// 🔄️ The handle above the common bounds of the selected shapes.
pub fn rotate_handle(shapes: &[Shape], selected: &BTreeSet<Nest2dInstanceKey>, scale: f64) -> Option<RotateHandle> {
    let points: Vec<&[f64; 2]> = shapes.iter().filter(|shape| selected.contains(&shape.key)).flat_map(|shape| shape.outline.iter()).collect();
    if points.is_empty() {
        return None;
    }
    let [x0, y0, x1, y1] = bounds(points);
    let middle = (x0 + x1) / 2.0;
    Some(RotateHandle { pivot: [middle, (y0 + y1) / 2.0], top: [middle, y1], knob: [middle, y1 + HANDLE_RISE / scale] })
}

/// 🔄️ The signed angle in degrees, in `(-180, 180]`, from `from` to `to` as seen from `pivot`.
pub fn turn_degrees(pivot: [f64; 2], from: [f64; 2], to: [f64; 2]) -> f64 {
    let heading = |point: [f64; 2]| (point[1] - pivot[1]).atan2(point[0] - pivot[0]).to_degrees();
    let angle = (heading(to) - heading(from)).rem_euclid(360.0);
    if angle > 180.0 { angle - 360.0 } else { angle }
}
//#endregion 🔖️Handle

//#region 🔖️Checks
/// 🚨️ One broken rule and the copies it involves.
#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    pub kind: ViolationKind,
    pub keys: Vec<Nest2dInstanceKey>,
}

/// 🚨️ The exact check of the authored layout; unknown instances are not document violations.
pub fn violations(document: &Nest2dSnapshot) -> Vec<Violation> {
    if document.placements.is_empty() {
        return Vec::new();
    }
    planar::verify(&problem(document), &engine_placements(document, &document.placements))
        .into_iter()
        .filter(|violation| violation.kind != ViolationKind::UnknownInstance)
        .map(|violation| Violation { kind: violation.kind, keys: violation.instances.iter().filter_map(|instance| instance_key(document, *instance)).collect() })
        .collect()
}

/// 🚨️ Every copy named by a violation.
pub fn violating(violations: &[Violation]) -> BTreeSet<Nest2dInstanceKey> {
    violations.iter().flat_map(|violation| violation.keys.iter().cloned()).collect()
}

/// 📤️ Every declared copy that is not placed.
pub fn unplaced(document: &Nest2dSnapshot) -> Vec<Nest2dInstanceKey> {
    let placed: BTreeSet<Nest2dInstanceKey> = document.placements.iter().map(Nest2dPlacement::key).collect();
    document.parts.iter().flat_map(|part| (0..part.quantity).map(|copy| Nest2dInstanceKey { part_id: part.id.clone(), copy })).filter(|key| !placed.contains(key)).collect()
}

/// 📊️ The figures of the authored layout, lengths in millimetres.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figures {
    pub placed: usize,
    pub unplaced: usize,
    pub used_stock: usize,
    pub utilisation: f64,
    pub used_length: f64,
    pub cut_length: f64,
    pub pierces: u32,
    pub remnants: usize,
}

/// 📊️ Utilisation is placed part material over the area of the sheets used.
pub fn figures(document: &Nest2dSnapshot) -> Figures {
    let sheets = sheets(document);
    let shapes = shapes(document);
    let material: f64 = shapes.iter().map(|shape| area(&shape.outline) - shape.holes.iter().map(|hole| area(hole)).sum::<f64>()).sum();
    let used: BTreeSet<(&str, u32)> = document.placements.iter().map(|placement| (placement.stock_id.as_str(), placement.stock_copy)).collect();
    let used_area: f64 = used.iter().filter_map(|(id, _)| document.stock.iter().find(|stock| stock.id == *id)).map(|stock| area(&ring(&stock_contour(stock))) - stock.holes.iter().map(|hole| area(&ring(&engine_contour(hole)))).sum::<f64>()).sum();
    let used_length = document.placements.iter().filter_map(|placement| {
        let sheet = sheet_of(document, &sheets, placement)?;
        let shape = shape_of(document, placement, sheet.offset)?;
        Some(bounds(&shape.outline)[2] - sheet.world()[0])
    }).fold(0.0, f64::max);
    let problem = problem(document);
    let layout = engine_placements(document, &document.placements);
    let cuts = if layout.is_empty() { None } else { Some(planar::cut_plan(&problem, &layout)) };
    Figures {
        placed: document.placements.len(),
        unplaced: unplaced(document).len(),
        used_stock: used.len(),
        utilisation: if used_area > 0.0 { material / used_area } else { 0.0 },
        used_length,
        cut_length: cuts.as_ref().map_or(0.0, |plan| plan.length),
        pierces: cuts.as_ref().map_or(0, |plan| plan.pierces),
        remnants: if layout.is_empty() { 0 } else { planar::remnants(&problem, &layout, 100.0).len() },
    }
}
//#endregion 🔖️Checks

//#region 🔖️Fit
/// 🔭️ Layout millimetres to canvas world units: uniform scale with the vertical axis flipped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub scale: f64,
    pub offset: [f64; 2],
}

impl Fit {
    /// 🖼️ Canvas world position of a layout point.
    pub fn canvas(&self, point: [f64; 2]) -> [f64; 2] {
        [point[0] * self.scale + self.offset[0], -point[1] * self.scale + self.offset[1]]
    }

    /// 📍️ Layout point of a canvas world position.
    pub fn layout(&self, canvas: [f64; 2]) -> [f64; 2] {
        [(canvas[0] - self.offset[0]) / self.scale, (self.offset[1] - canvas[1]) / self.scale]
    }
}

/// 🔭️ Centres all sheets in [`CANVAS_EXTENT`].
pub fn fit(document: &Nest2dSnapshot) -> Fit {
    let all = sheets(document);
    let corners: Vec<[f64; 2]> = all.iter().flat_map(|sheet| { let b = sheet.world(); [[b[0], b[1]], [b[2], b[3]]] }).collect();
    let [x0, y0, x1, y1] = bounds(&corners);
    let extent = (x1 - x0).max(y1 - y0);
    if !(extent.is_finite() && extent > 0.0) {
        return Fit { scale: 1.0, offset: [0.0, 0.0] };
    }
    let scale = CANVAS_EXTENT / extent;
    Fit { scale, offset: [-(x0 + x1) / 2.0 * scale, (y0 + y1) / 2.0 * scale] }
}
//#endregion 🔖️Fit

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
