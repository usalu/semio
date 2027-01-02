//! 🖼️ The neutral projection both the editor and the viewer paint: sheets laid side by side in one millimetre layout space, posed outlines, hit testing, rule violations, figures and the canvas fit.

use crate::inferences::conversion::{engine_placements, instance_key, problem, DocumentContourSource};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{self, ViolationKind};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🔑️interaction.rs"]
pub mod interaction;
#[path = "🪡️contour-handles/🦀️.rs"]
pub mod contour_handles;
#[path = "📏️staging/🦀️.rs"]
pub mod staging;
#[path = "🎨️paint/🦀️.rs"]
pub mod paint;
#[path = "🧾️tables/🦀️.rs"]
pub mod tables;
#[path = "🔤️words/🦀️.rs"]
pub mod words;

/// 🗣️ The dialect both apps of `s.nest.nest2d` answer to.
pub const NEST_2D_DIALECT: Dialect = Dialect { artifact_kind: NEST_2D_DOCUMENT_SCHEMA, standard: StandardId("1"), subset: SubsetId::ANY };

/// 📏️ Display tessellation tolerance in millimetres, subject to the per-edge preview budget.
pub const DISPLAY_TOLERANCE: f64 = 0.5;
/// 🔭️ The canvas world extent the whole layout is fitted into.
pub const CANVAS_EXTENT: f64 = 520.0;
const SHEET_GAP: f64 = 0.06;

//#region 🔖️Geometry
/// 🪡️ Tessellates the authored contour directly for display.
pub fn ring(contour: &Nest2dContour) -> Vec<[f64; 2]> {
    planar::shape::flatten(DocumentContourSource::new(contour), DISPLAY_TOLERANCE).0
}

/// 🪵️ The stock outline in its local coordinates.
pub fn stock_ring(stock: &Nest2dStock) -> Vec<[f64; 2]> {
    match &stock.outline {
        Nest2dStockOutline::Rectangle(size) => planar::shape::flatten(&planar::Contour::rectangle(size.width, size.height), DISPLAY_TOLERANCE).0,
        Nest2dStockOutline::Contour(contour) => ring(contour),
    }
}

/// 📏️ Bounds of the stock outline at display tolerance without joining tessellation pages.
pub fn stock_display_bounds(stock: &Nest2dStock) -> [f64; 4] {
    match &stock.outline {
        Nest2dStockOutline::Rectangle(size) if size.width.is_finite() && size.height.is_finite() && size.width > 1e-9 && size.height > 1e-9 => [0.0, 0.0, size.width, size.height],
        Nest2dStockOutline::Rectangle(_) => bounds(&stock_ring(stock)),
        Nest2dStockOutline::Contour(contour) => {
            let mut cursor = planar::shape::FlattenCursor::display(DocumentContourSource::new(contour), DISPLAY_TOLERANCE);
            while cursor.advance(usize::MAX) == planar::shape::FlattenStatus::Pending {}
            bounds(cursor.pages().flatten())
        }
    }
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
    let mut bounds = BoundsAccumulator::new();
    bounds.extend(points);
    bounds.finish().unwrap_or_default()
}

struct BoundsAccumulator {
    raw: Option<[f64; 4]>,
}

impl BoundsAccumulator {
    fn new() -> Self { Self { raw: None } }

    fn extend<'a>(&mut self, points: impl IntoIterator<Item = &'a [f64; 2]>) {
        for point in points {
            let found = self.raw.get_or_insert([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
            *found = [found[0].min(point[0]), found[1].min(point[1]), found[2].max(point[0]), found[3].max(point[1])];
        }
    }

    fn finish(self) -> Option<[f64; 4]> {
        self.raw.map(|found| if found[0].is_finite() { found } else { [0.0; 4] })
    }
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

/// 🔖️ The selection marker above a rendered stock copy.
pub fn stock_heading(sheet: &Sheet, scale: f64) -> [f64; 2] {
    let [x, _, _, y] = sheet.world();
    [x, y + 10.0 / scale]
}

/// 🧭️ The stock kind represented by the nearest visible heading marker.
pub fn stock_heading_hit(document: &Nest2dSnapshot, projection: &Projection, point: [f64; 2]) -> Option<String> {
    let scale = projection.fit.scale;
    let (_, index) = projection.sheets.iter().filter_map(|sheet| {
        let [x, y] = stock_heading(sheet, scale);
        let distance = (x - point[0]).hypot(y - point[1]) * scale;
        (distance < HANDLE_REACH).then_some((distance, sheet.stock))
    }).min_by(|a, b| a.0.total_cmp(&b.0))?;
    document.stock.get(index).map(|stock| format!("stock:{}", stock.id))
}

/// 🪡️ One bounded page of outline points on the first visible copy of the selected stock kind.
pub fn stock_outline_points<'a>(
    document: &'a Nest2dSnapshot,
    sheets: &[Sheet],
    selection: impl IntoIterator<Item = &'a str>,
) -> Option<(&'a str, Option<u32>, contour_handles::ContourHandlePage)> {
    let (id, selected) = selected_stock_target(selection)?;
    let (stock, sheet) = stock_outline_sheet(document, sheets, id)?;
    let Nest2dStockOutline::Contour(contour) = &stock.outline else { return None };
    Some((&stock.id, selected, contour_handles::page(contour, sheet.offset, selected)?))
}

/// 🎯️ The shared inspection and canvas focus among selected stock and outline points.
pub fn selected_stock_target<'a>(selection: impl IntoIterator<Item = &'a str>) -> Option<(&'a str, Option<u32>)> {
    selection.into_iter().filter_map(|target| {
        contour_handles::parse_target_id(target).map(|(id, anchor)| (id, Some(anchor)))
            .or_else(|| target.strip_prefix("stock:").map(|id| (id, None)))
    }).min_by_key(|&(id, selected)| (selected.is_none(), id, selected))
}

/// 🟫️ Resolves the stock and the first visible copy used to edit its outline.
pub fn stock_outline_sheet<'a, 'b>(document: &'a Nest2dSnapshot, sheets: &'b [Sheet], id: &str) -> Option<(&'a Nest2dStock, &'b Sheet)> {
    let (index, stock) = document.stock.iter().enumerate().find(|(_, stock)| stock.id == id)?;
    Some((stock, sheets.iter().find(|sheet| sheet.stock == index)?))
}

/// 🎯️ The outline point at a layout coordinate, using the same bounded page as paint.
pub fn stock_outline_point_hit<'a>(document: &'a Nest2dSnapshot, projection: &Projection, selection: impl IntoIterator<Item = &'a str>, point: [f64; 2]) -> Option<String> {
    let (id, _, page) = stock_outline_points(document, &projection.sheets, selection)?;
    let handle = contour_handles::hit(&page.handles, point, HANDLE_REACH / projection.fit.scale)?;
    Some(contour_handles::target_id(id, handle.anchor))
}

/// 📐️ Resize handles for an origin-anchored rectangular sheet.
pub fn stock_handles(sheet: &Sheet) -> [(&'static str, [f64; 2]); 3] {
    let [x0, y0, x1, y1] = sheet.world();
    [("xy", [x1, y1]), ("x", [x1, (y0 + y1) / 2.0]), ("y", [(x0 + x1) / 2.0, y1])]
}

/// 🟫️ Every drawn stock copy left to right in document order: the first of each piece and every occupied one.
pub fn sheets(document: &Nest2dSnapshot) -> Vec<Sheet> {
    layout_sheets(document, sheet_keys(document))
}

fn sheet_keys(document: &Nest2dSnapshot) -> impl Iterator<Item = (usize, u32)> + '_ {
    let stock: BTreeMap<_, _> = document.stock.iter().enumerate().map(|(index, row)| (row.id.as_str(), (index, row.quantity))).collect();
    let mut keys: BTreeSet<_> = (0..document.stock.len()).map(|index| (index, 0)).collect();
    keys.extend(document.placements.iter().filter_map(|row| {
        let &(index, quantity) = stock.get(row.stock_id.as_str())?;
        (row.stock_copy < quantity).then_some((index, row.stock_copy))
    }));
    keys.into_iter()
}

fn layout_sheets(document: &Nest2dSnapshot, keys: impl IntoIterator<Item = (usize, u32)>) -> Vec<Sheet> {
    let boxes: Vec<_> = document.stock.iter().map(stock_display_bounds).collect();
    let gap = SHEET_GAP * boxes.iter().map(|b| (b[2] - b[0]).max(b[3] - b[1])).fold(0.0, f64::max);
    let mut cursor = 0.0;
    keys.into_iter().map(|(stock, copy)| {
        let local = boxes[stock];
        let offset = [cursor - local[0], -local[1]];
        cursor += local[2] - local[0] + gap;
        Sheet { stock, copy, offset, local }
    }).collect()
}

/// 🟫️ The sheet a placement lies on.
pub fn sheet_of<'a>(document: &Nest2dSnapshot, sheets: &'a [Sheet], placement: &Nest2dPlacement) -> Option<&'a Sheet> {
    sheets.iter().find(|sheet| sheet.copy == placement.stock_copy && document.stock.get(sheet.stock).is_some_and(|stock| stock.id == placement.stock_id))
}

/// 🧲️ Stock material at the pointer, excluding gaps, cutouts and space beyond the outline.
pub fn sheet_hit<'a>(document: &Nest2dSnapshot, sheets: &'a [Sheet], point: [f64; 2]) -> Option<&'a Sheet> {
    sheets.iter().rev().find(|sheet| {
        let [x0, y0, x1, y1] = sheet.world();
        if !(x0..=x1).contains(&point[0]) || !(y0..=y1).contains(&point[1]) {
            return false;
        }
        let Some(stock) = document.stock.get(sheet.stock) else { return false };
        let local = [point[0] - sheet.offset[0], point[1] - sheet.offset[1]];
        contains(&stock_ring(stock), local) &&
            !stock.holes.iter().any(|hole| contains(&ring(hole), local))
    })
}

/// 🟫️ The sheet under a layout-space point, else the nearest one.
pub fn sheet_at(sheets: &[Sheet], point: [f64; 2]) -> Option<&Sheet> {
    let away = |sheet: &Sheet| {
        let [x0, y0, x1, y1] = sheet.world();
        (point[0] - point[0].clamp(x0, x1)).hypot(point[1] - point[1].clamp(y0, y1))
    };
    sheets.iter().rev().min_by(|a, b| away(a).total_cmp(&away(b)))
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

struct FlatPart {
    outline: Vec<[f64; 2]>,
    bounds: [f64; 4],
    holes: Vec<Vec<[f64; 2]>>,
    outline_area: std::cell::OnceCell<f64>,
}

impl FlatPart {
    fn new(part: &Nest2dPart) -> Self {
        let outline = ring(&part.outline);
        Self { bounds: bounds(&outline), outline, holes: part.holes.iter().map(ring).collect(), outline_area: std::cell::OnceCell::new() }
    }

    fn area(&self) -> f64 {
        *self.outline_area.get_or_init(|| area(&self.outline))
    }

    fn shape(&self, part: usize, placement: &Nest2dPlacement, offset: [f64; 2]) -> Shape {
        let place = |ring: &[[f64; 2]]| {
            let mut points = posed(ring, &placement.pose);
            for p in &mut points {
                p[0] += offset[0];
                p[1] += offset[1];
            }
            points
        };
        Shape { key: placement.key(), part, pinned: placement.pinned, outline: place(&self.outline), holes: self.holes.iter().map(|hole| place(hole)).collect() }
    }
}

struct ShapeProjection<'a> {
    document: &'a Nest2dSnapshot,
    part_indices: BTreeMap<&'a str, usize>,
    sheets: BTreeMap<(&'a str, u32), &'a Sheet>,
    flat: Vec<Option<FlatPart>>,
}

impl<'a> ShapeProjection<'a> {
    fn new(document: &'a Nest2dSnapshot, sheets: &'a [Sheet]) -> Self {
        let part_indices = document.parts.iter().enumerate().map(|(index, part)| (part.id.as_str(), index)).collect();
        let mut indexed = BTreeMap::new();
        for sheet in sheets {
            if let Some(stock) = document.stock.get(sheet.stock) {
                indexed.entry((stock.id.as_str(), sheet.copy)).or_insert(sheet);
            }
        }
        let flat = (0..document.parts.len()).map(|_| None).collect();
        Self { document, part_indices, sheets: indexed, flat }
    }

    fn sheet(&self, placement: &Nest2dPlacement) -> Option<&'a Sheet> {
        self.sheets.get(&(placement.stock_id.as_str(), placement.stock_copy)).copied()
    }

    fn local_shape(&mut self, placement: &Nest2dPlacement) -> Option<(usize, &FlatPart, [f64; 2])> {
        let &part = self.part_indices.get(placement.part_id.as_str())?;
        let source = &self.document.parts[part];
        if placement.copy >= source.quantity { return None; }
        let offset = self.sheet(placement)?.offset;
        let flat = self.flat[part].get_or_insert_with(|| FlatPart::new(source));
        Some((part, flat, offset))
    }

    fn shape(&mut self, placement: &Nest2dPlacement) -> Option<Shape> {
        let (part, flat, offset) = self.local_shape(placement)?;
        Some(flat.shape(part, placement, offset))
    }
}

/// 🧩️ Posed outlines of one part.
pub fn shape_of(document: &Nest2dSnapshot, placement: &Nest2dPlacement, offset: [f64; 2]) -> Option<Shape> {
    let part = document.parts.iter().position(|part| part.id == placement.part_id)?;
    Some(FlatPart::new(&document.parts[part]).shape(part, placement, offset))
}

/// 🧩️ Every placement in layout space.
pub fn shapes(document: &Nest2dSnapshot) -> Vec<Shape> {
    let sheets = sheets(document);
    shapes_in(document, &sheets)
}

/// 🧷️ Projects the document's placed outlines onto the displayed sheets.
pub fn shapes_in(document: &Nest2dSnapshot, sheets: &[Sheet]) -> Vec<Shape> {
    shapes_for_rows(document, sheets, &document.placements)
}

/// 🧮️ Projects only the supplied placement rows onto their sheets.
pub fn shapes_for_rows(document: &Nest2dSnapshot, sheets: &[Sheet], placements: &[Nest2dPlacement]) -> Vec<Shape> {
    let mut projection = ShapeProjection::new(document, sheets);
    placements.iter().filter_map(|placement| projection.shape(placement)).collect()
}

/// 🎯️ Picks the smallest displayed part containing the point in its local material.
pub fn hit_placement<'a>(document: &Nest2dSnapshot, sheets: &[Sheet], placements: &'a [Nest2dPlacement], point: [f64; 2]) -> Option<&'a Nest2dPlacement> {
    let mut projection = ShapeProjection::new(document, sheets);
    let mut best: Option<(&Nest2dPlacement, f64)> = None;
    for placement in placements {
        let Some((_, flat, offset)) = projection.local_shape(placement) else { continue };
        if best.is_some_and(|(_, smallest)| !flat.area().total_cmp(&smallest).is_lt()) { continue; }
        let pose = &placement.pose;
        let [dx, dy] = [point[0] - offset[0] - pose.x, point[1] - offset[1] - pose.y];
        let (sin, cos) = pose.angle.to_radians().sin_cos();
        let x = dx * cos + dy * sin;
        let local = [if pose.mirrored { -x } else { x }, -dx * sin + dy * cos];
        let [left, bottom, right, top] = flat.bounds;
        if (left..=right).contains(&local[0]) && (bottom..=top).contains(&local[1])
            && contains(&flat.outline, local) && !flat.holes.iter().any(|hole| contains(hole, local)) {
            best = Some((placement, flat.area()));
        }
    }
    best.map(|(placement, _)| placement)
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
    let mut bounds = BoundsAccumulator::new();
    bounds.extend(shapes.iter().filter(|shape| selected.contains(&shape.key)).flat_map(|shape| &shape.outline));
    bounds.finish().map(|bounds| rotate_handle_from_bounds(bounds, scale))
}

fn rotate_handle_from_bounds([x0, y0, x1, y1]: [f64; 4], scale: f64) -> RotateHandle {
    let middle = (x0 + x1) / 2.0;
    RotateHandle { pivot: [middle, (y0 + y1) / 2.0], top: [middle, y1], knob: [middle, y1 + HANDLE_RISE / scale] }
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
    violations_for_rows(document, &document.placements)
}

fn violations_for_rows(document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Vec<Violation> {
    if rows.is_empty() {
        return Vec::new();
    }
    planar::verify(&problem(document), &engine_placements(document, rows))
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
    unplaced_keys(document).collect()
}

/// 🎟️ Enumerates unplaced copies lazily without allocating names for placed copies.
pub fn unplaced_keys(document: &Nest2dSnapshot) -> impl Iterator<Item = Nest2dInstanceKey> + '_ {
    unplaced_keys_for(document, &document.placements)
}

/// 🧮️ Enumerates waiting ids from the placement rows displayed by the editor.
pub fn unplaced_keys_for<'a>(document: &'a Nest2dSnapshot, placements: &'a [Nest2dPlacement]) -> impl Iterator<Item = Nest2dInstanceKey> + 'a {
    let placed: BTreeSet<_> = placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    document.parts.iter().flat_map(|part| (0..part.quantity).map(move |copy| (part.id.as_str(), copy)))
        .filter(move |key| !placed.contains(key))
        .map(|(part_id, copy)| Nest2dInstanceKey { part_id: part_id.into(), copy })
}

fn unplaced_count(document: &Nest2dSnapshot) -> usize {
    let quantities: BTreeMap<_, _> = document.parts.iter().map(|part| (part.id.as_str(), part.quantity)).collect();
    let declared = quantities.values().fold(0usize, |total, &quantity| total.saturating_add(quantity as usize));
    let placed: BTreeSet<_> = document.placements.iter().filter_map(|row| {
        let id = row.part_id.as_str();
        (row.copy < *quantities.get(id)?).then_some((id, row.copy))
    }).collect();
    declared.saturating_sub(placed.len())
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
    let mut projection = ShapeProjection::new(document, &sheets);
    let (material, used_length) = document.placements.iter().filter_map(|placement| {
        let left = projection.sheet(placement)?.world()[0];
        let shape = projection.shape(placement)?;
        let material = area(&shape.outline) - shape.holes.iter().map(|hole| area(hole)).sum::<f64>();
        Some((material, bounds(&shape.outline)[2] - left))
    }).fold((0.0, 0.0_f64), |(material, length), (added, extent)| (material + added, length.max(extent)));
    let used: BTreeSet<(&str, u32)> = document.placements.iter().map(|placement| (placement.stock_id.as_str(), placement.stock_copy)).collect();
    let stock: BTreeMap<_, _> = document.stock.iter().map(|row| (row.id.as_str(), row)).collect();
    let mut areas = BTreeMap::new();
    let used_area: f64 = used.iter().filter_map(|&(id, _)| {
        let row = stock.get(id)?;
        Some(*areas.entry(id).or_insert_with(|| area(&stock_ring(row)) - row.holes.iter().map(|hole| area(&ring(hole))).sum::<f64>()))
    }).sum();
    let problem = problem(document);
    let layout = engine_placements(document, &document.placements);
    let cuts = if layout.is_empty() { None } else { Some(planar::cut_plan(&problem, &layout)) };
    Figures {
        placed: document.placements.len(),
        unplaced: unplaced_count(document),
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
    /// 🧊️ Restores a saved canvas mapping without reading any document geometry.
    pub fn from_frozen(values: &[f64]) -> Option<Self> {
        let [scale, x, y] = *values else { return None };
        (scale > 0.0 && values.iter().all(|value| value.is_finite())).then_some(Self { scale, offset: [x, y] })
    }

    /// 🖼️ Canvas world position of a layout point.
    pub fn canvas(&self, point: [f64; 2]) -> [f64; 2] {
        [point[0] * self.scale + self.offset[0], -point[1] * self.scale + self.offset[1]]
    }

    /// 📍️ Layout point of a canvas world position.
    pub fn layout(&self, canvas: [f64; 2]) -> [f64; 2] {
        [(canvas[0] - self.offset[0]) / self.scale, (self.offset[1] - canvas[1]) / self.scale]
    }
}

fn fit_sheets(all: &[Sheet]) -> Fit {
    let corners: Vec<[f64; 2]> = all.iter().flat_map(|sheet| { let b = sheet.world(); [[b[0], b[1]], [b[2], b[3]]] }).collect();
    let [x0, y0, x1, y1] = bounds(&corners);
    let extent = (x1 - x0).max(y1 - y0);
    if !(extent.is_finite() && extent > 0.0) {
        return Fit { scale: 1.0, offset: [0.0, 0.0] };
    }
    let scale = CANVAS_EXTENT / extent;
    Fit { scale, offset: [-(x0 + x1) / 2.0 * scale, (y0 + y1) / 2.0 * scale] }
}

/// 👁️ Selects the current linear layout, with bounded inference when no solve is available.
#[derive(Clone, Debug)]
pub enum LinearPreview<'a> {
    Borrowed(&'a crate::inferences::linear::Nest2dLinearResult),
    Shared(std::sync::Arc<crate::inferences::linear::Nest2dLinearResult>),
}

impl std::ops::Deref for LinearPreview<'_> {
    type Target = crate::inferences::linear::Nest2dLinearResult;
    fn deref(&self) -> &Self::Target { match self { Self::Borrowed(result) => result, Self::Shared(result) => result } }
}

/// 👁️ Reuses live, accepted or cached idle rows without copying them.
pub fn linear_preview<'a>(document: &'a Nest2dSnapshot, live: Option<&'a crate::inferences::linear::Nest2dLinearResult>) -> Option<LinearPreview<'a>> {
    let plan = document.rules.linear.as_ref()?;
    if let Some(live) = live { return Some(LinearPreview::Borrowed(live)); }
    if let Some(saved) = &document.linear_result {
        if saved.source == linear_source_identity(plan) {
            return Some(LinearPreview::Borrowed(&saved.result));
        }
    }
    crate::inferences::linear::idle_preview(plan).map(LinearPreview::Shared)
}

/// 🔷️ The first-vertex grip, offset from the line so covered targets remain reachable.
pub fn linear_target_grip(curve: &[[f64; 2]], scale: f64) -> Option<[f64; 2]> {
    let &[x, y] = curve.first()?;
    Some([x, y + 18.0 / scale])
}

/// ✥ The whole-target grip, opposite the first-vertex grip.
pub fn linear_target_move_grip(curve: &[[f64; 2]], scale: f64) -> Option<[f64; 2]> {
    let &[x, y] = curve.first()?;
    Some([x, y - 18.0 / scale])
}

/// 🧲️ The nearest editable point on the selected target within the pointer tolerance.
pub fn linear_vertex_hit(curve: &[[f64; 2]], point: [f64; 2], tolerance: f64) -> Option<usize> {
    curve.iter().enumerate().map(|(index, at)| (index, (at[0] - point[0]).hypot(at[1] - point[1])))
        .filter(|&(_, distance)| distance <= tolerance)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// 🎯️ The closest linear placement or target within a layout-space tolerance.
pub fn linear_hit(document: &Nest2dSnapshot, result: Option<&crate::inferences::linear::Nest2dLinearResult>, point: [f64; 2], tolerance: f64) -> Option<String> {
    let linear = document.rules.linear.as_ref()?;
    if !tolerance.is_finite() || tolerance < 0.0 { return None; }
    let distance = |a, b| interaction::segment_projection(a, b, point).map_or(f64::INFINITY, |(error, _, _)| error);
    if let Some(result) = result.filter(|result| !result.placements.is_empty()) {
        let elements = visible_linear_elements(linear, &result.placements);
        let mut closest = None;
        for placement in &result.placements {
            let Some(element) = elements.get(&(placement.instance.part_id.as_str(), placement.instance.copy)).copied().flatten() else { continue; };
            let (sin, cos) = placement.angle.sin_cos();
            let transform = |p: [f64; 2]| [cos * p[0] - sin * p[1] + placement.translation[0], sin * p[0] + cos * p[1] + placement.translation[1]];
            let found = distance(transform(element.start), transform(element.end));
            if found <= tolerance && closest.is_none_or(|(best, _)| found < best) { closest = Some((found, &placement.instance)); }
        }
        if let Some((_, instance)) = closest { return Some(interaction::linear_id(&instance.part_id, instance.copy)); }
    }
    linear.curve.windows(2).any(|line| distance(line[0], line[1]) <= tolerance).then(|| "linear:target".to_string())
}

fn visible_linear_elements<'a>(plan: &'a Nest2dLinearSnapshot, placements: &'a [Nest2dLinearPlacement]) -> std::collections::HashMap<(&'a str, u32), Option<&'a Nest2dLinearElement>> {
    let mut elements: std::collections::HashMap<_, _> = placements.iter().map(|row| ((row.instance.part_id.as_str(), row.instance.copy), None)).collect();
    if placements.is_empty() { return elements; }
    let mut missing = elements.len();
    for element in &plan.elements {
        if let Some(slot) = elements.get_mut(&(element.part_id.as_str(), element.copy)).filter(|slot| slot.is_none()) {
            *slot = Some(element);
            missing -= 1;
            if missing == 0 { break; }
        }
    }
    elements
}

fn prepared_linear_curve(curve: &[[f64; 2]]) -> Option<semio_s_plugin_nest_engine::linear::PreparedCurve> {
    use semio_s_plugin_nest_engine::linear::{Point, PreparedCurve};
    PreparedCurve::new(curve.iter().map(|&[x, y]| Point { x, y }).collect()).ok()
}

pub(crate) fn linear_pose_at(curve: &semio_s_plugin_nest_engine::linear::PreparedCurve, source: &Nest2dLinearElement, distance: f64) -> Option<(f64, [f64; 2])> {
    use semio_s_plugin_nest_engine::{foundation::InstanceId, linear::{Element, Point}};
    let point = |[x, y]: [f64; 2]| Point { x, y };
    let element = Element { instance: InstanceId::new(0, source.copy), start: point(source.start), end: point(source.end) };
    let pose = curve.placement(element, distance).ok()?;
    Some((pose.angle, [pose.translation.x, pose.translation.y]))
}

/// 🧬️ Combines valid solver rows with the authored placements and locally held poses.
pub fn with_preview<'a>(document: &'a Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>) -> std::borrow::Cow<'a, Nest2dSnapshot> {
    with_preview_reserved(document, preview, held, &BTreeSet::new())
}

/// 👁️ Overlays a revision-fenced run, including explicitly held reservations.
pub fn with_preview_reserved<'a>(document: &'a Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>, held_reservations: &BTreeSet<Nest2dInstanceKey>) -> std::borrow::Cow<'a, Nest2dSnapshot> {
    match preview_placements(document, preview, held, held_reservations) {
        std::borrow::Cow::Borrowed(_) => std::borrow::Cow::Borrowed(document),
        std::borrow::Cow::Owned(placements) => std::borrow::Cow::Owned(Nest2dSnapshot {
            parts: document.parts.clone(),
            stock: document.stock.clone(),
            rules: document.rules.clone(),
            placements,
            waiting_reservations: document.waiting_reservations.clone(),
            linear_result: document.linear_result.clone(),
            linear_stage: document.linear_stage.clone(),
        }),
    }
}

/// 👁️ Overlays displayed placement rows without copying the document geometry.
pub fn preview_placements<'a>(document: &'a Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>, held_reservations: &BTreeSet<Nest2dInstanceKey>) -> std::borrow::Cow<'a, [Nest2dPlacement]> {
    if preview.is_empty() {
        return std::borrow::Cow::Borrowed(&document.placements);
    }
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let stock: BTreeMap<_, _> = document.stock.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let mut positions: BTreeMap<_, _> = document.placements.iter().enumerate().map(|(index, row)| ((row.part_id.as_str(), row.copy), index)).collect();
    let mut displayed = std::borrow::Cow::Borrowed(document.placements.as_slice());
    for row in preview {
        let id = (row.part_id.as_str(), row.copy);
        if (document.waiting_reservations.binary_search_by(|key| (key.part_id.as_str(), key.copy).cmp(&id)).is_ok() && !held_reservations.contains(&row.key())) || !parts.get(id.0).is_some_and(|quantity| id.1 < *quantity) ||
            !stock.get(row.stock_id.as_str()).is_some_and(|quantity| row.stock_copy < *quantity) {
            continue;
        }
        if let Some(&index) = positions.get(&id) {
            let current = &displayed[index];
            let moved = current.stock_id != row.stock_id || current.stock_copy != row.stock_copy || current.pose != row.pose;
            if moved && !current.pinned && (held.is_empty() || !held.contains(&row.key())) {
                displayed.to_mut()[index] = Nest2dPlacement { pinned: false, ..row.clone() };
            }
        } else {
            positions.insert(id, displayed.len());
            displayed.to_mut().push(Nest2dPlacement { pinned: held_reservations.contains(&row.key()), ..row.clone() });
        }
    }
    displayed
}

/// 🗺️ One set of displayed stock sheets and its mapping between the document and canvas.
#[derive(Clone, Debug)]
pub struct Projection {
    pub sheets: Vec<Sheet>,
    pub fit: Fit,
}

/// 🗺️ Fits the target while preserving layout-space scale and ordinate direction.
fn project_linear(curve: &[[f64; 2]]) -> Projection {
    let [x0, y0, x1, y1] = staging::frame(curve);
    let extent = (x1 - x0).max(y1 - y0);
    let scale = CANVAS_EXTENT / extent;
    let offset = [-(x0 / 2.0 + x1 / 2.0) * scale, (y0 / 2.0 + y1 / 2.0) * scale];
    let fit = if scale.is_finite() && scale > 0.0 && offset.iter().all(|value| value.is_finite()) {
        Fit { scale, offset }
    } else {
        Fit { scale: 1.0, offset: [0.0, 0.0] }
    };
    Projection { sheets: Vec::new(), fit }
}

/// 📐️ Keeps committed sheets in order and appends candidate-only copies without expanding gaps in copy numbers.
pub fn project(document: &Nest2dSnapshot, preview: &[Nest2dPlacement]) -> Projection {
    project_with_held(document, preview, &BTreeSet::new())
}

fn project_with_held(document: &Nest2dSnapshot, preview: &[Nest2dPlacement], held: &BTreeSet<Nest2dInstanceKey>) -> Projection {
    if let Some(linear) = &document.rules.linear {
        return project_linear(&linear.curve);
    }
    if preview.is_empty() {
        let sheets = sheets(document);
        return Projection { fit: fit_sheets(&sheets), sheets };
    }
    let displayed = preview_placements(document, preview, held, &BTreeSet::new());
    project_displayed(document, &displayed)
}

fn project_displayed(document: &Nest2dSnapshot, displayed: &[Nest2dPlacement]) -> Projection {
    let committed: Vec<_> = sheet_keys(document).collect();
    let present: BTreeSet<_> = committed.iter().copied().collect();
    let stock_by_id: BTreeMap<_, _> = document.stock.iter().enumerate().map(|(index, row)| (row.id.as_str(), (index, row.quantity))).collect();
    let parts: BTreeMap<_, _> = document.parts.iter().map(|row| (row.id.as_str(), row.quantity)).collect();
    let extra: BTreeSet<_> = displayed.iter().filter_map(|row| {
        let &(stock, quantity) = stock_by_id.get(row.stock_id.as_str())?;
        let &part_quantity = parts.get(row.part_id.as_str())?;
        let key = (stock, row.stock_copy);
        (row.copy < part_quantity && row.stock_copy < quantity && !present.contains(&key)).then_some(key)
    }).collect();
    let sheets = layout_sheets(document, committed.into_iter().chain(extra));
    Projection { fit: fit_sheets(&sheets), sheets }
}

/// 🧊️ Restores the arrangement held by an in-flight pointer interaction.
pub fn restore_projection(document: &Nest2dSnapshot, stock_ids: &[String], copies: &[u32], fit: &[f64], offsets: &[f64]) -> Option<Projection> {
    let fit = frozen_projection_fit(stock_ids, copies, fit, offsets)?;
    let stock_by_id: BTreeMap<_, _> = document.stock.iter().enumerate().map(|(index, row)| (row.id.as_str(), (index, row))).collect();
    let mut boxes = BTreeMap::new();
    let mut sheets = Vec::with_capacity(stock_ids.len());
    for ((id, &copy), offset) in stock_ids.iter().zip(copies).zip(offsets.chunks_exact(2)) {
        let Some(&(stock, row)) = stock_by_id.get(id.as_str()) else { continue };
        if copy >= row.quantity.max(1) { continue; }
        let local = *boxes.entry(stock).or_insert_with(|| stock_display_bounds(row));
        sheets.push(Sheet { stock, copy, offset: [offset[0], offset[1]], local });
    }
    Some(Projection { sheets, fit })
}
/// 🔐️ Validates the frozen view binding without projecting stock geometry.
pub fn frozen_projection_fit(stock_ids: &[String], copies: &[u32], fit: &[f64], offsets: &[f64]) -> Option<Fit> {
    let fit = Fit::from_frozen(fit)?;
    if stock_ids.len() != copies.len() || stock_ids.len().checked_mul(2)? != offsets.len() ||
        !offsets.iter().all(|value| value.is_finite()) {
        return None;
    }
    let mut seen = BTreeSet::new();
    stock_ids.iter().zip(copies).all(|key| seen.insert(key)).then_some(fit)
}

//#endregion 🔖️Fit

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/held.rs"]
mod tests;
