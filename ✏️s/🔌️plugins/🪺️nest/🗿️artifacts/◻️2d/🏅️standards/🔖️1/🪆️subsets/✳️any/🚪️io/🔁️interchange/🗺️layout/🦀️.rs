//! 🗺️ Where the drawing exporters put sheets and copies on one page, in millimetres with y up.

use super::geometry::{bounds, flatten, line, map_contour, Affine, FLATTEN_TOLERANCE};
use crate::schema::snapshot::{Nest2dContour, Nest2dPart, Nest2dPose, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline};
use std::collections::BTreeSet;

/// ↔️ The space between sheets and between unplaced copies.
pub const GAP: f64 = 20.0;

/// ▭️ A stock outline as a contour.
pub fn stock_contour(stock: &Nest2dStock) -> Nest2dContour {
    match &stock.outline {
        Nest2dStockOutline::Rectangle(r) => Nest2dContour { start: [0.0, 0.0], segments: vec![line([r.width, 0.0]), line([r.width, r.height]), line([0.0, r.height])] },
        Nest2dStockOutline::Contour(c) => c.clone(),
    }
}

/// 🧭️ The pose as a map: mirror, then rotate, then move.
pub fn pose_map(pose: &Nest2dPose) -> Affine {
    let mirror = if pose.mirrored { Affine::scale(-1.0, 1.0) } else { Affine::IDENTITY };
    Affine::translate(pose.x, pose.y).after(&Affine::rotate(pose.angle).after(&mirror))
}

/// 🟫️ One drawn sheet copy.
pub struct Sheet<'a> {
    pub stock: &'a Nest2dStock,
    pub copy: u32,
    pub origin: [f64; 2],
}

/// 🧩️ One drawn part copy; `sheet` is empty for an unplaced copy.
pub struct Instance<'a> {
    pub part: &'a Nest2dPart,
    pub copy: u32,
    pub sheet: Option<(String, u32)>,
    pub pose: Nest2dPose,
}

/// 📃️ The page: every used sheet (at least one per stock) in a row, unplaced copies in a row below.
pub struct Page<'a> {
    pub sheets: Vec<Sheet<'a>>,
    pub instances: Vec<Instance<'a>>,
    pub bounds: [f64; 4],
}

fn outline_bounds(contour: &Nest2dContour, map: &Affine) -> [f64; 4] {
    bounds(flatten(&map_contour(map, contour), FLATTEN_TOLERANCE))
}

fn grow(total: &mut [f64; 4], b: [f64; 4]) {
    *total = [total[0].min(b[0]), total[1].min(b[1]), total[2].max(b[2]), total[3].max(b[3])];
}

/// 🏗️ Lays out the page; `all_copies` draws every unplaced copy, else one per part without a placed one.
pub fn page(snapshot: &Nest2dSnapshot, all_copies: bool) -> Page<'_> {
    let mut total = [0.0, 0.0, 0.0, 0.0];
    let mut used: BTreeSet<(&str, u32)> = snapshot.stock.iter().map(|s| (s.id.as_str(), 0)).collect();
    used.extend(snapshot.placements.iter().map(|p| (p.stock_id.as_str(), p.stock_copy)));
    let mut sheets = Vec::new();
    let mut x = 0.0;
    for (id, copy) in used {
        let Some(stock) = snapshot.stock.iter().find(|s| s.id == id) else { continue };
        let b = outline_bounds(&stock_contour(stock), &Affine::IDENTITY);
        let origin = [x - b[0], -b[1]];
        grow(&mut total, [x, 0.0, x + b[2] - b[0], b[3] - b[1]]);
        x += b[2] - b[0] + GAP;
        sheets.push(Sheet { stock, copy, origin });
    }
    let mut instances = Vec::new();
    let mut x = 0.0;
    for part in &snapshot.parts {
        let placed: Vec<_> = snapshot.placements.iter().filter(|p| p.part_id == part.id).collect();
        for placement in &placed {
            let Some(sheet) = sheets.iter().find(|s| s.stock.id == placement.stock_id && s.copy == placement.stock_copy) else { continue };
            let pose = Nest2dPose { x: placement.pose.x + sheet.origin[0], y: placement.pose.y + sheet.origin[1], ..placement.pose };
            grow(&mut total, outline_bounds(&part.outline, &pose_map(&pose)));
            instances.push(Instance { part, copy: placement.copy, sheet: Some((placement.stock_id.clone(), placement.stock_copy)), pose });
        }
        let missing = (0..part.quantity).filter(|copy| placed.iter().all(|p| p.copy != *copy));
        let limit = if all_copies { usize::MAX } else { usize::from(placed.is_empty()) };
        let b = outline_bounds(&part.outline, &Affine::IDENTITY);
        for copy in missing.take(limit) {
            let pose = Nest2dPose { x: x - b[0], y: -GAP - b[3], angle: 0.0, mirrored: false };
            grow(&mut total, outline_bounds(&part.outline, &pose_map(&pose)));
            instances.push(Instance { part, copy, sheet: None, pose });
            x += b[2] - b[0] + GAP;
        }
    }
    Page { sheets, instances, bounds: total }
}
