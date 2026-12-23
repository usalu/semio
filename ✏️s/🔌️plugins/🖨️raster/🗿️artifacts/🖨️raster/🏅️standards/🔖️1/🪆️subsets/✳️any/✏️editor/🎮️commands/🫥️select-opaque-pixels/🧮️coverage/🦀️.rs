//! 🫥️ Alpha to selection: the coverage of a layer's opaque pixels, computed in bounded chunks; the TypeScript twin is `🟦️.ts`.

use semio_framework_pixels::compositing::layers::mask_coverage;
use semio_framework_pixels::compositing::{inverse, multiply, CompositeAffine};
use semio_framework_pixels::editing::PixelProgress;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_transform, RasterLayerNode, SemioImageSnapshot};

/// 🎨️ Where the coverage comes from: the alpha of RGBA layer pixels, the values of RGBA mask pixels, or one value everywhere.
pub enum OpaqueSource<'a> {
    Alpha(&'a [u8]),
    Mask { pixels: &'a [u8], invert: bool },
    Uniform(u8),
}

/// 🎭️ The enabled mask of a pixel layer, sampled at the nearest mask pixel; `from_layer` leads from layer pixels to mask pixels.
pub struct OpaqueMask<'a> {
    pub pixels: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub from_layer: CompositeAffine,
    pub invert: bool,
}

/// 🧭️ The affine from the pixels of a layer image to the pixels of its mask image, as the compositor places both; `None` for a degenerate placement.
pub fn mask_placement(layer: CompositeAffine, linked: bool, mask: CompositeAffine, layer_size: [u32; 2], image_size: [u32; 2], mask_size: [u32; 2], mask_image_size: [u32; 2]) -> Option<CompositeAffine> {
    let centred = |value: CompositeAffine, size: [u32; 2], source: [u32; 2]| {
        multiply(value, [f64::from(size[0]) / f64::from(source[0]), 0.0, 0.0, f64::from(size[1]) / f64::from(source[1]), -f64::from(size[0]) / 2.0, -f64::from(size[1]) / 2.0])
    };
    let local = inverse(centred(layer, layer_size, image_size)).ok()?;
    let placed = multiply(if linked { layer } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] }, centred(mask, mask_size, mask_image_size));
    inverse(multiply(local, placed)).ok()
}

impl OpaqueMask<'_> {
    fn at(&self, x: f64, y: f64) -> u8 {
        let [a, b, c, d, e, f] = self.from_layer;
        let (column, row) = ((a * x + c * y + e).floor(), (b * x + d * y + f).floor());
        let value = if column >= 0.0 && row >= 0.0 && column < f64::from(self.width) && row < f64::from(self.height) {
            let offset = (row as usize * self.width as usize + column as usize) * 4;
            self.pixels.get(offset..offset + 4).map_or(0, |pixel| mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]))
        } else {
            0
        };
        if self.invert { 255 - value } else { value }
    }
}

/// 🧵️ Extends `matched` by at most `maximum_work` pixels of a `width` wide image of `count` pixels.
pub fn advance_opaque(source: &OpaqueSource<'_>, mask: Option<&OpaqueMask<'_>>, width: u32, count: usize, matched: &mut Vec<u8>, maximum_work: usize, continue_work: &mut dyn FnMut() -> bool) -> Result<PixelProgress, &'static str> {
    let expected = count.checked_mul(4);
    let fits = match source { OpaqueSource::Alpha(pixels) | OpaqueSource::Mask { pixels, .. } => Some(pixels.len()) == expected, OpaqueSource::Uniform(_) => true };
    if width == 0 || !fits { return Err("raster-selection-source-changed"); }
    let mut work = 0;
    while matched.len() < count && work < maximum_work && continue_work() {
        let index = matched.len();
        let own = match source {
            OpaqueSource::Alpha(pixels) => pixels[index * 4 + 3],
            OpaqueSource::Mask { pixels, invert } => {
                let offset = index * 4;
                let value = mask_coverage([pixels[offset], pixels[offset + 1], pixels[offset + 2], pixels[offset + 3]]);
                if *invert { 255 - value } else { value }
            }
            OpaqueSource::Uniform(value) => *value,
        };
        let coverage = match mask {
            Some(mask) if own > 0 => {
                let (x, y) = ((index % width as usize) as f64 + 0.5, (index / width as usize) as f64 + 0.5);
                ((u32::from(own) * u32::from(mask.at(x, y)) + 127) / 255) as u8
            }
            _ => own,
        };
        matched.push(coverage);
        work += 1;
    }
    Ok(PixelProgress { completed: matched.len(), total: count, done: matched.len() == count })
}

/// 🧲️ Extends `matched` with the next opaque coverage of one layer target, read straight from the immutable `document`; the caller passes the same document every turn.
pub fn advance_layer(document: &RasterSnapshot, layer_id: &str, target: &str, width: u32, height: u32, matched: &mut Vec<u8>, maximum_work: usize, continue_work: &mut dyn FnMut() -> bool) -> Result<PixelProgress, &'static str> {
    let node = find_layer(&document.layers, layer_id).ok_or("raster-selection-source-changed")?;
    let image = |key: &str| {
        document.assets.get(key).and_then(|child| child.local_owner::<SemioImageSnapshot>()).filter(|image| image.frames.first().is_some_and(|frame| frame.rgba8.len() == image.width as usize * image.height as usize * 4)).ok_or("raster-selection-source-missing")
    };
    let mask = match node { RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. } => mask.as_ref(), RasterLayerNode::Adjustment { .. } => None };
    let count = (width as usize).checked_mul(height as usize).ok_or("raster-selection-extent-invalid")?;
    if target == "mask" {
        let mask = mask.ok_or("raster-selection-source-missing")?;
        let Some(key) = mask.image_key.as_deref() else {
            return advance_opaque(&OpaqueSource::Uniform(if mask.invert { 0 } else { 255 }), None, width, count, matched, maximum_work, continue_work);
        };
        let owner = image(key)?;
        return advance_opaque(&OpaqueSource::Mask { pixels: &owner.frames[0].rgba8, invert: mask.invert }, None, width, count, matched, maximum_work, continue_work);
    }
    let RasterLayerNode::Pixel { image_key, width: stated_width, height: stated_height, .. } = node else { return Err("raster-selection-source-missing") };
    let enabled = mask.filter(|mask| mask.enabled);
    let Some(key) = image_key.as_deref().filter(|_| !enabled.is_some_and(|mask| mask.invert && mask.image_key.is_none())) else {
        return advance_opaque(&OpaqueSource::Uniform(0), None, width, count, matched, maximum_work, continue_work);
    };
    let owner = image(key)?;
    let source = OpaqueSource::Alpha(&owner.frames[0].rgba8);
    let Some((mask, mask_key)) = enabled.and_then(|mask| mask.image_key.as_deref().map(|key| (mask, key))) else {
        return advance_opaque(&source, None, width, count, matched, maximum_work, continue_work);
    };
    let covering = image(mask_key)?;
    let placement = mask_placement(
        layer_transform(node).as_affine(),
        mask.linked,
        mask.transform.as_affine(),
        [stated_width.unwrap_or(owner.width), stated_height.unwrap_or(owner.height)],
        [owner.width, owner.height],
        [mask.width.unwrap_or(covering.width), mask.height.unwrap_or(covering.height)],
        [covering.width, covering.height],
    )
    .ok_or("raster-selection-source-changed")?;
    let sampled = OpaqueMask { pixels: &covering.frames[0].rgba8, width: covering.width, height: covering.height, from_layer: placement, invert: mask.invert };
    advance_opaque(&source, Some(&sampled), width, count, matched, maximum_work, continue_work)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
