//! ↩️ Inverse for `ResizeOutput` — restore the prior output spec, then re-pin every pixel the
//! shrink cascaded away, in the canonical row-major pin order so both index and value come back.

use crate::standards::v1::subsets::any::schema::mutations::pin_pixel::pin_pixel;
use crate::standards::v1::subsets::any::schema::mutations::resize_output::resize_output;
use crate::schema::snapshot::{restricted_colors, BitmapRestrictedPixel, BitmapSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::restrict_pixels::{restrict_pixels, RestrictPixels};

pub fn inverse<Op>(payload: &super::ResizeOutput, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::pin_pixel::PinPixel> + From<crate::standards::v1::subsets::any::schema::mutations::resize_output::ResizeOutput> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_pixels::RestrictPixels>,
{
    Ok((|| {
    if base.output.width == payload.width && base.output.height == payload.height && base.output.periodic == payload.periodic {
        return Vec::new();
    }
    let mut steps = vec![resize_output(base.output.width, base.output.height, base.output.periodic)];
    let released: Vec<BitmapRestrictedPixel> = base.restricted.iter().filter(|row| row.x >= payload.width || row.y >= payload.height).copied().collect();
    let mut cells: Vec<(u32, u32, Vec<u32>)> = released.iter().map(|row| (row.x, row.y, Vec::new())).collect();
    cells.dedup();
    for (x, y, colors) in &mut cells {
        colors.extend(restricted_colors(&released, *x, *y));
    }
    steps.extend(RestrictPixels::of(cells.iter().map(|(x, y, colors)| (*x, *y, colors.as_slice()))).map(restrict_pixels));
    steps.extend(base.pinned.iter().filter(|pin| pin.x >= payload.width || pin.y >= payload.height).map(|pin| pin_pixel(pin.x, pin.y, pin.color)));
    steps.reverse();
    steps

    })())
}
