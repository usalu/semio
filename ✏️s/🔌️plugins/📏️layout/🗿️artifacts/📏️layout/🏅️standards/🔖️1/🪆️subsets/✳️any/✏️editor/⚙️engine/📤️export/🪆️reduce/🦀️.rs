//! 🪆️ Reduces one decoded image to what the output shows of it, a bounded row of pixels per turn. See [`super`].

use super::*;
use semio_framework_value::{ByteReadSource, RetainedCloneProgress, RetirementDemand};

/// 🖨️ The pixels per point an embedded PDF picture keeps: 300 dpi.
const PDF_IMAGE_DENSITY: f64 = 300.0 / 72.0;
const TURN_PIXELS: usize = 64;
const SAMPLES_PER_SIDE: u32 = 8;
const TURN_COPY_BYTES: usize = TURN_PIXELS * ((SAMPLES_PER_SIDE * SAMPLES_PER_SIDE) as usize + 1) * 4;

/// 🧮️ The reduced pixels written so far.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Reduction {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
}

/// 🎯️ What the output asks of its pictures: pixels per page unit, and the share of the pixel budget the next one may take.
#[derive(Clone, Copy)]
pub(super) struct ImagePlan {
    pub(super) kind: LayoutExportKind,
    pub(super) scale: f64,
    pub(super) budget: u64,
}

/// 📐️ The pixels a `source` picture keeps when the output shows it `shown` units large at `density` pixels per unit, within `budget` pixels.
pub(super) fn reduced_size(source: (u32, u32), shown: (f64, f64), density: f64, budget: u64) -> (u32, u32) {
    let side = |source: u32, shown: f64| ((shown * density - 1e-6).ceil().max(1.0) as u32).min(source).max(1);
    let (mut width, mut height) = (side(source.0, shown.0), side(source.1, shown.1));
    if u64::from(width) * u64::from(height) > budget {
        let factor = (budget as f64 / (f64::from(width) * f64::from(height))).sqrt();
        width = ((f64::from(width) * factor) as u32).max(1);
        height = ((f64::from(height) * factor) as u32).max(1);
        width = u64::from(width).min(budget / u64::from(height)).max(1) as u32;
    }
    (width, height)
}

/// 🎨️ The alpha-weighted mean of the source block the target pixel covers, read at most eight samples a side.
pub(super) fn reduced_pixel(read: impl Fn(usize) -> Option<[u8; 4]>, source: (u32, u32), target: (u32, u32), x: u32, y: u32) -> Option<[u8; 4]> {
    let block = |at: u32, source: u32, target: u32| {
        let first = (u64::from(at) * u64::from(source) / u64::from(target)) as u32;
        let end = (u64::from(at + 1) * u64::from(source) / u64::from(target)) as u32;
        (first, end.max(first + 1) - first)
    };
    let ((left, width), (top, height)) = (block(x, source.0, target.0), block(y, source.1, target.1));
    let (columns, rows) = (width.min(SAMPLES_PER_SIDE), height.min(SAMPLES_PER_SIDE));
    let mut sum = [0u64; 4];
    for row in 0..rows {
        let sample_y = top + (u64::from(2 * row + 1) * u64::from(height) / u64::from(2 * rows)) as u32;
        for column in 0..columns {
            let sample_x = left + (u64::from(2 * column + 1) * u64::from(width) / u64::from(2 * columns)) as u32;
            let pixel = read(sample_y as usize * source.0 as usize + sample_x as usize)?;
            for channel in 0..3 {
                sum[channel] += u64::from(pixel[channel]) * u64::from(pixel[3]);
            }
            sum[3] += u64::from(pixel[3]);
        }
    }
    let count = u64::from(columns * rows);
    let color = |channel: usize| if sum[3] == 0 { 0 } else { ((sum[channel] + sum[3] / 2) / sum[3]) as u8 };
    Some([color(0), color(1), color(2), ((sum[3] + count / 2) / count) as u8])
}

impl ImagePlan {
    /// 🎯️ The size one picture item is reduced to and whether that loses something the output could have shown.
    fn target(&self, item: &PdfItem) -> Option<((u32, u32), bool)> {
        let PdfItem::Image { width, height, card, raster: Some(raster), .. } = item else { return None };
        let source = (raster.width, raster.height);
        let density = match self.kind {
            LayoutExportKind::Png if card.is_some() => 1.0,
            LayoutExportKind::Png => self.scale,
            LayoutExportKind::Pdf => PDF_IMAGE_DENSITY,
            _ => return Some(((1, 1), false)),
        };
        let matrix = faithful_primitives::image_affine(item)?;
        let shown = (matrix[0].hypot(matrix[1]) * f64::from(*width), matrix[2].hypot(matrix[3]) * f64::from(*height));
        let target = reduced_size(source, shown, density, self.budget);
        let lossy = self.kind == LayoutExportKind::Pdf || target != reduced_size(source, shown, density, u64::MAX);
        Some((target, lossy))
    }
}

/// 📏️ The turn that reduces the picture at `item`, when it still has to be.
pub(super) fn reduction_demand(reduction: &Option<Reduction>, item: &PdfItem, plan: ImagePlan) -> Result<Option<RetirementDemand>, semio_framework_value::ValueError> {
    let PdfItem::Image { raster: Some(raster), placeholder: false, .. } = item else { return Ok(None) };
    let Some((target, _)) = plan.target(item) else { return Ok(None) };
    if raster.resource.is_some() || target == (raster.width, raster.height) {
        return Ok(None);
    }
    Ok(Some(match reduction {
        None => RetirementDemand { copy_bytes: size_of::<Option<Reduction>>(), capacity_bytes: target.0 as usize * target.1 as usize * 4, depth: 1, ..Default::default() },
        Some(_) => RetirementDemand { copy_bytes: TURN_COPY_BYTES, depth: raster.rgba.read_depth(0, raster.rgba.byte_len().saturating_sub(1))?, ..Default::default() },
    }))
}

/// 👣️ Spends one turn on the picture at `item`; `true` once it has its final size. The replaced source goes to `discarded`.
pub(super) fn reduce_one(reduction: &mut Option<Reduction>, item: &mut PdfItem, plan: ImagePlan, discarded: &mut Option<RasterStorage>, cx: &mut StepContext<'_>) -> Result<bool, String> {
    let Some((target, lossy)) = plan.target(item) else { return Ok(true) };
    let Some(demand) = reduction_demand(reduction, item, plan).map_err(|error| error.to_string())? else { return Ok(true) };
    if cx.fuel_remaining() == 0 || !cx.admit_work_step(demand).map_err(|error| error.to_string())? {
        return Ok(false);
    }
    let PdfItem::Image { raster: Some(raster), .. } = item else { return Ok(true) };
    let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    match reduction {
        None => {
            let mut pixels = Vec::new();
            pixels.try_reserve_exact(demand.capacity_bytes).map_err(|_| "layout-export-image-memory")?;
            progress.retained_capacity_bytes = pixels.capacity();
            *reduction = Some(Reduction { pixels, width: target.0, height: target.1 });
        }
        Some(state) => {
            let total = state.width as usize * state.height as usize;
            for at in (state.pixels.len() / 4..total).take(TURN_PIXELS) {
                let pixel = reduced_pixel(|index| raster.rgba.pixel(index), (raster.width, raster.height), (state.width, state.height), (at % state.width as usize) as u32, (at / state.width as usize) as u32).ok_or("layout-export-image-source")?;
                state.pixels.extend_from_slice(&pixel);
            }
            if state.pixels.len() / 4 == total {
                if let Some(state) = reduction.take() {
                    (raster.width, raster.height, raster.reduced) = (state.width, state.height, lossy);
                    *discarded = Some(std::mem::replace(&mut raster.rgba, RasterStorage::Contiguous(state.pixels)));
                }
            }
        }
    }
    cx.consume_retained(progress).map_err(|error| error.to_string())?;
    cx.consume_fuel(1);
    Ok(false)
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
