//! 🥞️ Bounded PSD sample projection for the Raster import bridge.
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_psd::{PsdColorMode, PsdDocument, PsdLayer, PsdRect};

const MAX_PLANES: usize = 64;
const MAX_DIMENSION: usize = 16_384;
const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_PIXELS_PER_TURN: usize = 8192;
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn valid_rect(rect: PsdRect) -> bool { rect.right >= rect.left && rect.bottom >= rect.top && rect.width() <= MAX_DIMENSION && rect.height() <= MAX_DIMENSION }
fn plane(layer: &PsdLayer, id: i16) -> Result<Option<&[u8]>, ValueError> {
    let mut matching = layer.planes.iter().filter(|plane| plane.id == id);
    let found = matching.next().map(|plane| plane.data.as_slice());
    if matching.next().is_some() { return Err(invalid("PSD has duplicate channels")) }
    Ok(found)
}
fn sample(plane: Option<&[u8]>, depth: u16, index: usize, absent: u8) -> u8 {
    let Some(plane) = plane else { return absent };
    if depth == 16 {
        index.checked_mul(2).and_then(|offset| plane.get(offset..offset + 2)).map_or(absent, |pair| ((u32::from(u16::from_be_bytes([pair[0], pair[1]])) * 255 + 32_767) / 65_535) as u8)
    } else { plane.get(index).copied().unwrap_or(absent) }
}

struct MaskSource<'a> { plane: Option<&'a [u8]>, rect: PsdRect, bounds: PsdRect, outside: u8 }
enum Samples<'a> {
    Colour { planes: [Option<&'a [u8]>; 3], alpha: Option<&'a [u8]>, mask: Option<MaskSource<'a>> },
    Mask { plane: Option<&'a [u8]>, rect: PsdRect, bounds: PsdRect, outside: u8 },
}

enum Allocation { Unreserved, Reserved, Failed(ValueRefusalKind) }

/// 🧵️ Borrows one decoded source and reserves its RGBA result before copying bounded pixel chunks.
/// The caller must take or retire the output before dropping this cursor.
pub struct PsdRasterSamples<'a> { source: Samples<'a>, depth: u16, width: usize, pixels: usize, bytes: Option<Vec<u8>>, allocation: Allocation, mask_refinement_unsupported: bool }
impl<'a> PsdRasterSamples<'a> {
    fn new(document: &PsdDocument, source: Samples<'a>, width: usize, height: usize) -> Result<Self, ValueError> {
        if !matches!(document.depth, 8 | 16) || !matches!(document.color_mode, PsdColorMode::Rgb | PsdColorMode::Grayscale) || width > MAX_DIMENSION || height > MAX_DIMENSION { return Err(invalid("PSD sample shape is unsupported")) }
        let pixels = width.checked_mul(height).ok_or_else(|| invalid("PSD pixel extent overflow"))?;
        if pixels.checked_mul(4).is_none_or(|bytes| bytes > MAX_BYTES) { return Err(invalid("PSD pixel extent exceeds the projection bound")) }
        let sample_bytes = usize::from(document.depth / 8);
        let short = |data: Option<&[u8]>, count: Option<usize>, required: bool| {
            let Some(needed) = count.and_then(|count| count.checked_mul(sample_bytes)) else { return true };
            match data { None => required && needed != 0, Some(data) => data.len() < needed }
        };
        let incomplete = match &source {
            Samples::Colour { planes, alpha, mask } => planes.iter().any(|plane| short(*plane, Some(pixels), true)) || short(*alpha, Some(pixels), false) || mask.as_ref().is_some_and(|mask| short(mask.plane, mask.rect.width().checked_mul(mask.rect.height()), true)),
            Samples::Mask { plane, rect, .. } => short(*plane, rect.width().checked_mul(rect.height()), true),
        };
        if incomplete { return Err(invalid("PSD source channel is missing or truncated")) }
        Ok(Self { source, depth: document.depth, width, pixels, bytes: Some(Vec::new()), allocation: Allocation::Unreserved, mask_refinement_unsupported: false })
    }
    /// 🖼️ Projects the exact planar samples of one layer to straight RGBA8.
    pub fn layer(document: &PsdDocument, layer: &'a PsdLayer) -> Result<Self, ValueError> {
        if layer.planes.len() > MAX_PLANES || !valid_rect(layer.rect) { return Err(invalid("PSD layer extent or channel count exceeds the projection bound")) }
        let grey = document.color_mode == PsdColorMode::Grayscale;
        let red = plane(layer, 0)?; let green = if grey { red } else { plane(layer, 1)? }; let blue = if grey { red } else { plane(layer, 2)? };
        Self::new(document, Samples::Colour { planes: [red, green, blue], alpha: plane(layer, -1)?, mask: None }, layer.rect.width(), layer.rect.height())
    }
    /// 🎭️ Projects a flattened preview while retaining the original planes and mask separately.
    /// Unsupported mask refinements are refused instead of being silently approximated.
    pub fn masked_layer(document: &PsdDocument, layer: &'a PsdLayer) -> Result<Self, ValueError> {
        let Some(mask) = layer.mask.as_ref() else { return Self::layer(document, layer) };
        if mask.disabled() { return Self::layer(document, layer) }
        if mask.flags != 0 || !mask.parameters.is_empty() || layer.planes.len() > MAX_PLANES || !valid_rect(layer.rect) || !valid_rect(mask.rect) || plane(layer, -3)?.is_some() { return Err(invalid("PSD mask refinement or extent is unsupported")) }
        let grey = document.color_mode == PsdColorMode::Grayscale;
        let red = plane(layer, 0)?; let green = if grey { red } else { plane(layer, 1)? }; let blue = if grey { red } else { plane(layer, 2)? };
        let mask = MaskSource { plane: plane(layer, -2)?, rect: mask.rect, bounds: layer.rect, outside: mask.default_color };
        Self::new(document, Samples::Colour { planes: [red, green, blue], alpha: plane(layer, -1)?, mask: Some(mask) }, layer.rect.width(), layer.rect.height())
    }
    /// 🖼️ Projects the merged planes when no layered content is available.
    pub fn composite(document: &'a PsdDocument) -> Result<Self, ValueError> {
        if document.composite.len() > MAX_PLANES { return Err(invalid("PSD composite channel count exceeds the projection bound")) }
        let grey = document.color_mode == PsdColorMode::Grayscale; let get = |index: usize| document.composite.get(index).map(Vec::as_slice);
        Self::new(document, Samples::Colour { planes: [get(0), get(usize::from(!grey)), get(if grey { 0 } else { 2 })], alpha: get(document.color_mode.channels()), mask: None }, document.width as usize, document.height as usize)
    }
    /// 🎭️ Projects mask coverage over its requested bounds, including the authored outside value.
    pub fn mask(document: &PsdDocument, layer: &'a PsdLayer, bounds: PsdRect) -> Result<Self, ValueError> {
        if layer.planes.len() > MAX_PLANES || !valid_rect(bounds) { return Err(invalid("PSD mask extent or channel count exceeds the projection bound")) }
        let mask = layer.mask.as_ref().ok_or_else(|| invalid("PSD layer has no mask"))?;
        if !valid_rect(mask.rect) { return Err(invalid("PSD mask extent exceeds the projection bound")) }
        let unsupported = mask.flags & !2 != 0 || !mask.parameters.is_empty() || plane(layer, -3)?.is_some();
        let mut result = Self::new(document, Samples::Mask { plane: plane(layer, -2)?, rect: mask.rect, bounds, outside: mask.default_color }, bounds.width(), bounds.height())?;
        result.mask_refinement_unsupported = unsupported;
        Ok(result)
    }
    pub fn done(&self) -> bool { matches!(self.allocation, Allocation::Reserved) && self.bytes.as_ref().is_some_and(|bytes| bytes.len() == self.pixels * 4) }
    /// ⚠️ Reports mask flags, refinements or real-mask data not represented by this asset.
    pub fn mask_refinement_unsupported(&self) -> bool { self.mask_refinement_unsupported }
    /// 🎚️ Reports the lossy 16-bit-to-8-bit sample reduction.
    pub fn depth_reduced(&self) -> bool { self.depth == 16 }
    pub fn progress(&self) -> (usize, usize) { (self.bytes.as_ref().map_or(0, |bytes| bytes.len() / 4), self.pixels) }
    /// ⏭️ Reserves once under the capacity grant, then produces at most the requested bounded pixels.
    pub fn advance(&mut self, grant: RetainedCloneGrant, maximum_pixels: usize) -> Result<RetainedCloneStep, ValueError> {
        let bytes = self.bytes.as_mut().ok_or_else(|| invalid("PSD samples were already returned"))?;
        if matches!(self.allocation, Allocation::Reserved) && bytes.len() == self.pixels * 4 { return Ok(RetainedCloneStep::Complete(Default::default())) }
        if let Allocation::Failed(kind) = self.allocation {
            return Err(ValueError::literal(kind, "PSD sample allocation failed and must be retired"));
        }
        if matches!(self.allocation, Allocation::Unreserved) {
            let capacity = self.pixels * 4; let d = RetirementDemand { capacity_bytes: capacity, depth: 1, ..Default::default() };
            if maximum_pixels == 0 || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, d) { return Ok(RetainedCloneStep::Progress(Default::default())) }
            if bytes.try_reserve_exact(capacity).is_err() {
                let kind = ValueRefusalKind::AllocationFailed;
                self.allocation = Allocation::Failed(kind);
                return Err(ValueError::literal(kind, "PSD sample allocation was refused"));
            }
            let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes.capacity(), ..Default::default() };
            if !receipt.fits(grant) {
                let kind = ValueRefusalKind::InvariantViolated;
                self.allocation = Allocation::Failed(kind);
                return Err(ValueError::literal(kind, "PSD sample allocation exceeded its grant").with_retained_progress(receipt));
            }
            self.allocation = Allocation::Reserved;
            return Ok(RetainedCloneStep::Progress(receipt));
        }
        let count = maximum_pixels.min(MAX_PIXELS_PER_TURN).min(grant.maximum_copy_bytes / 4).min(self.pixels - bytes.len() / 4);
        if count == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())) }
        for index in bytes.len() / 4..bytes.len() / 4 + count {
            let pixel = match &self.source {
                Samples::Colour { planes, alpha, mask } => {
                    let alpha = sample(*alpha, self.depth, index, 255);
                    let coverage = mask.as_ref().map_or(255, |mask| mask_sample(mask.plane, mask.rect, mask.bounds, mask.outside, self.depth, self.width, index));
                    [sample(planes[0], self.depth, index, 0), sample(planes[1], self.depth, index, 0), sample(planes[2], self.depth, index, 0), ((u32::from(alpha) * u32::from(coverage) + 127) / 255) as u8]
                },
                Samples::Mask { plane, rect, bounds, outside } => {
                    let value = mask_sample(*plane, *rect, *bounds, *outside, self.depth, self.width, index);
                    [value, value, value, 255]
                }
            };
            bytes.extend_from_slice(&pixel);
        }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: count * 4, ..Default::default() };
        Ok(if bytes.len() == self.pixels * 4 { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }
    /// 🎁️ Transfers the completed bytes without copying them.
    pub fn take(&mut self) -> Option<Vec<u8>> { if self.done() { self.bytes.take() } else { None } }
    /// ♻️ Transfers partial bytes to the caller's controlled retirement.
    pub fn retire(&mut self) -> Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<u8>>> { self.bytes.take().map(semio_framework_value::retirement::controlled::ControlledRetirement::retain) }
}
fn mask_sample(plane: Option<&[u8]>, rect: PsdRect, bounds: PsdRect, outside: u8, depth: u16, width: usize, index: usize) -> u8 {
    let x = i64::from(bounds.left) + (index % width) as i64 - i64::from(rect.left);
    let y = i64::from(bounds.top) + (index / width) as i64 - i64::from(rect.top);
    if x >= 0 && y >= 0 && x < rect.width() as i64 && y < rect.height() as i64 { sample(plane, depth, y as usize * rect.width() + x as usize, outside) } else { outside }
}
impl Drop for PsdRasterSamples<'_> { fn drop(&mut self) { assert!(self.bytes.is_none() || std::thread::panicking(), "PSD sample owner abandoned before return") } }

#[cfg(test)]
#[path = "psd-samples-draft-test.rs"]
mod tests;

#[cfg(psd_sample_harness)]
#[path = "psd-samples-stub-overage.rs"]
pub mod stub_overage;
