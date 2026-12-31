//! 🪵️ Guarded stock gestures shared by the canvas and solver command dispatch.

use super::{Nest2dMutation, Nest2dRectangle, Nest2dSnapshot, Nest2dStock};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::move_stock_anchor::MoveStockAnchor;
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::{inventory_row_source, Nest2dStockOutline};
use semio_s_artifact_nest_2d_mut_any::diff::ContourAnchorEdit;
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::resize_stock::ResizeStock;

fn rectangle_resize<'a>(document: &'a Nest2dSnapshot, keys: &[String], base: &[String], from: [f64; 2], to: [f64; 2]) -> Option<(usize, &'a Nest2dStock, ResizeStock)> {
    let [key] = keys else { return None };
    let (axis, id) = key.strip_prefix("stock-resize:")?.split_once(':')?;
    let [width, height] = base else { return None };
    let expected = Nest2dRectangle { width: width.parse().ok()?, height: height.parse().ok()? };
    let (index, stock) = document.stock.iter().enumerate().find(|(_, stock)| stock.id == id)?;
    let mut rectangle = expected;
    match axis {
        "x" => rectangle.width += to[0] - from[0],
        "y" => rectangle.height += to[1] - from[1],
        "xy" => {
            rectangle.width += to[0] - from[0];
            rectangle.height += to[1] - from[1];
        }
        _ => return None,
    }
    Some((index, stock, ResizeStock { id: stock.id.clone(), expected, rectangle }))
}

/// 👁️ Projects the guarded resize for painting.
pub fn stock_resize(document: &Nest2dSnapshot, keys: &[String], base: &[String], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dSnapshot> {
    let (index, stock, resize) = rectangle_resize(document, keys, base, from, to)?;
    let resized = resize.resized(stock).ok()?;
    let mut next = document.clone();
    next.stock[index] = resized;
    Some(next)
}

/// 🧾️ Produces the same guarded resize for the held solver and for release.
pub fn stock_resize_leaf(document: &Nest2dSnapshot, keys: &[String], base: &[String], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dMutation> {
    let (_, stock, resize) = rectangle_resize(document, keys, base, from, to)?;
    resize.resized(stock).ok()?;
    Some(Nest2dMutation::ResizeStock(resize))
}


const CONTOUR_GESTURE: &str = "stock-contour-v1";
const SOURCE_PREFIX: &str = "nest2d-kind-v1:";
const FLOAT_WITNESS_BYTES: usize = 32;

/// 🪡️ Captured contour anchor, original shape guard and copy-local pointer origin.
pub struct StockAnchorDrag {
    id: String,
    source: String,
    edit: ContourAnchorEdit,
    offset: [f64; 2],
    origin: [f64; 2],
}

impl StockAnchorDrag {
    /// 📸️ Captures the authored anchor and shape identity at pointer press.
    pub fn capture(stock: &Nest2dStock, anchor: u32, offset: [f64; 2], origin: [f64; 2]) -> Option<Self> {
        if !offset.into_iter().chain(origin).all(f64::is_finite) { return None; }
        let Nest2dStockOutline::Contour(contour) = &stock.outline else { return None };
        let point = if anchor == 0 { contour.start } else { contour.segments.get(usize::try_from(anchor).ok()?.checked_sub(1)?)?.to() };
        let edit = ContourAnchorEdit::from_drag(contour, anchor, point)?;
        edit.projection(contour)?;
        let origin = [origin[0] - offset[0], origin[1] - offset[1]];
        if !origin.into_iter().all(f64::is_finite) { return None; }
        Some(Self { id: stock.id.clone(), source: inventory_row_source(&stock.outline), edit, offset, origin })
    }

    /// 🟫️ The selected copy offset captured at pointer press.
    pub fn sheet_offset(&self) -> [f64; 2] { self.offset }

    /// 🔖️ The authored target stored in the transient drag key.
    pub fn gesture_target(&self) -> String { crate::scene::contour_handles::target_id(&self.id, self.edit.anchor) }

    /// 📦️ A fixed-field witness for the existing transient drag base.
    pub fn gesture_base(&self) -> Vec<String> {
        let point = |value: f64| format!("{value:e}");
        let optional = |change: Option<semio_s_artifact_nest_2d_mut_any::diff::ContourPointChange>| match change {
            Some(change) => [point(change.expected[0]), point(change.expected[1])],
            None => [String::new(), String::new()],
        };
        let incoming = optional(self.edit.incoming);
        let outgoing = optional(self.edit.outgoing);
        vec![CONTOUR_GESTURE.into(), self.source.clone(), point(self.edit.point.expected[0]), point(self.edit.point.expected[1]), incoming[0].clone(), incoming[1].clone(), outgoing[0].clone(), outgoing[1].clone(), point(self.offset[0]), point(self.offset[1])]
    }

    /// 📥️ Restores a validated witness without reading or hashing the current stock.
    pub fn from_gesture(target: &str, base: &[String], origin: [f64; 2]) -> Option<Self> {
        let [version, source, px, py, ix, iy, ox, oy, sx, sy] = base else { return None };
        if version != CONTOUR_GESTURE || !origin.into_iter().all(f64::is_finite) { return None; }
        let digest = source.strip_prefix(SOURCE_PREFIX)?;
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return None; }
        let parse = |text: &str| -> Option<f64> {
            if text.len() > FLOAT_WITNESS_BYTES { return None; }
            let value: f64 = text.parse().ok()?;
            value.is_finite().then_some(value)
        };
        let change = |x: &str, y: &str| -> Option<semio_s_artifact_nest_2d_mut_any::diff::ContourPointChange> {
            let expected = [parse(x)?, parse(y)?];
            Some(semio_s_artifact_nest_2d_mut_any::diff::ContourPointChange { expected, replacement: expected })
        };
        let control = |x: &str, y: &str| {
            if x.is_empty() && y.is_empty() { Some(None) } else { change(x, y).map(Some) }
        };
        let (id, anchor) = crate::scene::contour_handles::parse_target_id(target)?;
        let offset = [parse(sx)?, parse(sy)?];
        let origin = [origin[0] - offset[0], origin[1] - offset[1]];
        if !origin.into_iter().all(f64::is_finite) { return None; }
        Some(Self { id: id.into(), source: source.clone(), edit: ContourAnchorEdit { anchor, point: change(px, py)?, incoming: control(ix, iy)?, outgoing: control(ox, oy)? }, offset, origin })
    }

    fn local_at(&self, pointer: [f64; 2]) -> Option<[f64; 2]> {
        if !pointer.into_iter().all(f64::is_finite) { return None; }
        let local = [pointer[0] - self.offset[0], pointer[1] - self.offset[1]];
        let point = [self.edit.point.expected[0] + (local[0] - self.origin[0]), self.edit.point.expected[1] + (local[1] - self.origin[1])];
        point.into_iter().all(f64::is_finite).then_some(point)
    }

    /// 📍️ The draft marker in layout coordinates, without constructing a mutation.
    pub fn marker(&self, pointer: [f64; 2]) -> Option<[f64; 2]> {
        let local = self.local_at(pointer)?;
        let point = [local[0] + self.offset[0], local[1] + self.offset[1]];
        point.into_iter().all(f64::is_finite).then_some(point)
    }

    /// 📤️ Constructs a guarded pointer draft; applying it performs full shape validation.
    pub fn at(&self, pointer: [f64; 2]) -> Option<MoveStockAnchor> {
        self.to_local(self.local_at(pointer)?)
    }

    /// 📍️ Places the captured anchor at an exact local coordinate.
    pub fn to_local(&self, point: [f64; 2]) -> Option<MoveStockAnchor> {
        let delta = [point[0] - self.edit.point.expected[0], point[1] - self.edit.point.expected[1]];
        let shift = |change: &mut semio_s_artifact_nest_2d_mut_any::diff::ContourPointChange| {
            change.replacement = [change.expected[0] + delta[0], change.expected[1] + delta[1]];
            change.replacement.into_iter().all(f64::is_finite)
        };
        let mut edit = self.edit.clone();
        if !point.into_iter().chain(delta).all(f64::is_finite) || edit.incoming.as_mut().is_some_and(|change| !shift(change)) || edit.outgoing.as_mut().is_some_and(|change| !shift(change)) { return None; }
        edit.point.replacement = point;
        Some(MoveStockAnchor { id: self.id.clone(), source: self.source.clone(), edit })
    }
}


#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 🤏️ Captures a contour handle from its displayed sheet copy.
pub fn capture_outline_drag(document: &Nest2dSnapshot, sheets: &[crate::scene::Sheet], target: &str, point: [f64; 2]) -> Option<StockAnchorDrag> {
    let (id, anchor) = crate::scene::contour_handles::parse_target_id(target)?;
    let (stock, sheet) = crate::scene::stock_outline_sheet(document, sheets, id)?;
    StockAnchorDrag::capture(stock, anchor, sheet.offset, point)
}

/// 🧷️ Restores an outline gesture from the transient drag lane.
pub fn outline_drag(keys: &[String], base: &[String], origin: [f64; 2]) -> Option<StockAnchorDrag> {
    let [key] = keys else { return None };
    StockAnchorDrag::from_gesture(key, base, origin)
}

impl StockAnchorDrag {
    fn contour<'a>(&self, document: &'a Nest2dSnapshot) -> Option<&'a super::Nest2dContour> {
        let stock = document.stock.iter().find(|stock| stock.id == self.id)?;
        match &stock.outline { Nest2dStockOutline::Contour(contour) => Some(contour), _ => None }
    }

    /// 🛑️ Skips a no-op or locally stale release before publishing the guarded event.
    pub fn release(&self, document: &Nest2dSnapshot, pointer: [f64; 2]) -> Option<MoveStockAnchor> {
        let mutation = self.at(pointer)?;
        if mutation.edit.point.expected == mutation.edit.point.replacement { return None; }
        mutation.edit.projection(self.contour(document)?)?;
        Some(mutation)
    }

    /// 🎨️ Previews only the spans whose authored endpoints or handles move.
    pub fn preview(&self, document: &Nest2dSnapshot, pointer: [f64; 2]) -> Option<crate::scene::paint::OutlineDraft> {
        let contour = self.contour(document)?;
        let edit = self.at(pointer)?.edit;
        if edit.point.expected == edit.point.replacement { return None; }
        let point = self.marker(pointer)?;
        let paths = crate::scene::contour_handles::draft_neighbors(contour, &edit, self.sheet_offset())?;
        Some(crate::scene::paint::OutlineDraft { target: self.gesture_target(), point, paths })
    }
}
