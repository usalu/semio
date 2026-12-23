//! ↩️ Restores the prior rows of exactly the addressed cells.
use crate::schema::snapshot::{restricted_colors, restricted_with, BitmapRestrictedPixel, BitmapSnapshot};

pub fn inverse<Op>(payload: &super::RestrictPixels, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_pixels::RestrictPixels>,
{
    if restricted_with(&base.restricted, &payload.cells, &payload.allowed) == base.restricted {
        return Ok(Vec::new());
    }
    let prior: Vec<BitmapRestrictedPixel> = payload.cells.iter().flat_map(|cell| restricted_colors(&base.restricted, cell.x, cell.y).map(move |color| BitmapRestrictedPixel { x: cell.x, y: cell.y, color })).collect();
    Ok(vec![crate::schema::mutations::restrict_pixels::restrict_pixels(payload.cells.clone(), prior)])
}
