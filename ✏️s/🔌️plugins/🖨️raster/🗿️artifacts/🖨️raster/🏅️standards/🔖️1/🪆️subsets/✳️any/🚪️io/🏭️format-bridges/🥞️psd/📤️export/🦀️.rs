//! 📤️ Bounded Raster snapshot projection into an editable PSD document.
use crate::*;
use semio_s_artifact_stdio_psd::{psd_composite_shape_extent, PsdBlend, PsdColorMode, PsdCompositeExtent, PsdCompositeShape, PsdCompression, PsdDocument, PsdGroup, PsdLayer, PsdMask, PsdPlane, PsdRect, PsdVersion};

#[path = "🧵️plane/🦀️.rs"]
mod raw_plane_work;
pub use raw_plane_work::*;

/// 🧾️ Raster information omitted by the projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterPsdExportLoss { DocumentIdentity, CanvasOrigin, Guides, LayerIdentity(String), LayerLock(String), OpacityPrecision(String), ImageMetadata(String), MaskSource(String), UnreferencedAssets }
/// 📦️ A document ready for the PSD encoder and its disclosed losses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterPsdExport { pub document: PsdDocument, pub losses: Vec<RasterPsdExportLoss> }
/// 🚫️ Refusal prevents unsupported editable content from being silently flattened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterPsdExportError { Unsupported(&'static str), Invalid(&'static str), Work(String) }

/// 📏️ Quotes the four-plane merged section before layer or composite pixels are allocated.
pub fn raster_psd_composite_preflight(snapshot: &RasterSnapshot, compression: PsdCompression) -> Result<PsdCompositeExtent, RasterPsdExportError> {
    const MAX_PIXELS: usize = 16 * 1024 * 1024;
    if snapshot.schema != RASTER_DOCUMENT_SCHEMA { return Err(RasterPsdExportError::Invalid("snapshot schema")); }
    let canvas = &snapshot.canvas;
    canvas.validate().map_err(RasterPsdExportError::Invalid)?;
    (canvas.width as usize).checked_mul(canvas.height as usize).filter(|n| *n <= MAX_PIXELS).ok_or(RasterPsdExportError::Invalid("canvas pixel budget"))?;
    if canvas.width > 30_000 || canvas.height > 30_000 || snapshot.layers.is_empty() || snapshot.layers.len() > 128 { return Err(RasterPsdExportError::Invalid("PSD extent or layer count")); }
    let shape = PsdCompositeShape { version: PsdVersion::Psd, width: canvas.width, height: canvas.height, depth: 8, color_mode: PsdColorMode::Rgb, planes: 4 };
    psd_composite_shape_extent(shape, compression).map_err(|_| RasterPsdExportError::Invalid("PSD composite shape"))
}

fn project_layers(snapshot: &RasterSnapshot, nodes: &[RasterLayerNode], depth: usize, budget: &mut usize, node_count: &mut usize, losses: &mut Vec<RasterPsdExportLoss>, used: &mut std::collections::BTreeSet<String>, checkpoint: &mut dyn FnMut() -> Result<(), String>) -> Result<Vec<PsdLayer>, RasterPsdExportError> {
    const MAX_PIXELS: usize = 16 * 1024 * 1024;
    let canvas = &snapshot.canvas;
    let mut layers = Vec::new();
    for node in nodes {
        *node_count += 1;
        if *node_count > 128 { return Err(RasterPsdExportError::Invalid("layer count")); }
        checkpoint().map_err(RasterPsdExportError::Work)?;
        if let RasterLayerNode::Group { id, name, visible, locked, clipping, opacity, blend_mode, transform, mask, children, style } = node {
            if depth >= 32 { return Err(RasterPsdExportError::Invalid("group depth")); }
            if id.len() > 4096 || name.len() > 4096 { return Err(RasterPsdExportError::Invalid("layer text budget")); }
            if *clipping || *opacity != 1.0 || blend_mode.name() != "normal" || *transform != RasterTransform::default() || mask.is_some() || style.is_some() { return Err(RasterPsdExportError::Unsupported("group properties")); }
            losses.push(RasterPsdExportLoss::LayerIdentity(id.clone()));
            if *locked { losses.push(RasterPsdExportLoss::LayerLock(id.clone())); }
            let children = project_layers(snapshot, children, depth + 1, budget, node_count, losses, used, checkpoint)?;
            let mut layer = PsdLayer { name: name.clone(), group: Some(PsdGroup { open: true, children }), ..Default::default() };
            layer.set_visible(*visible);
            layers.push(layer);
            continue;
        }
        let RasterLayerNode::Pixel { id, name, visible, locked, clipping, alpha_locked, opacity, blend_mode, transform, mask, width, height, image_key, content, style } = node else { return Err(RasterPsdExportError::Unsupported("adjustment layer")); };
        if id.len() > 4096 || name.len() > 4096 { return Err(RasterPsdExportError::Invalid("layer text budget")); }
        if content.is_some() || style.is_some() { return Err(RasterPsdExportError::Unsupported("vector content or layer style")); }
        if [transform.a, transform.b, transform.c, transform.d] != [1.0, 0.0, 0.0, 1.0] { return Err(RasterPsdExportError::Unsupported("non-translation transform")); }
        let key = image_key.as_ref().ok_or(RasterPsdExportError::Unsupported("pixel layer without image"))?;
        let image = snapshot.assets.get(key).and_then(|child| child.local_owner_ref::<SemioImageSnapshot>()).ok_or(RasterPsdExportError::Invalid("unmaterialized image"))?;
        if image.bit_depth != 8 || image.frames.len() != 1 || width.unwrap_or(image.width) != image.width || height.unwrap_or(image.height) != image.height { return Err(RasterPsdExportError::Unsupported("image depth, animation or scaled layer")); }
        let pixels = (image.width as usize).checked_mul(image.height as usize).filter(|n| *n > 0).ok_or(RasterPsdExportError::Invalid("image extent"))?;
        *budget = budget.checked_add(pixels).filter(|n| *n <= MAX_PIXELS).ok_or(RasterPsdExportError::Invalid("pixel budget"))?;
        let rgba = &image.frames[0].rgba8;
        if rgba.len() != pixels.checked_mul(4).ok_or(RasterPsdExportError::Invalid("image length"))? { return Err(RasterPsdExportError::Invalid("image length")); }
        let coordinate = |n: f64| if n.is_finite() && n.fract() == 0.0 && n >= f64::from(i32::MIN) && n <= f64::from(i32::MAX) { Some(n as i32) } else { None };
        let left = coordinate(transform.x - f64::from(image.width) / 2.0 - canvas.x).ok_or(RasterPsdExportError::Unsupported("fractional or out-of-range placement"))?;
        let top = coordinate(transform.y - f64::from(image.height) / 2.0 - canvas.y).ok_or(RasterPsdExportError::Unsupported("fractional or out-of-range placement"))?;
        let right = left.checked_add(i32::try_from(image.width).map_err(|_| RasterPsdExportError::Invalid("image width"))?).ok_or(RasterPsdExportError::Invalid("layer rectangle"))?;
        let bottom = top.checked_add(i32::try_from(image.height).map_err(|_| RasterPsdExportError::Invalid("image height"))?).ok_or(RasterPsdExportError::Invalid("layer rectangle"))?;
        if !opacity.is_finite() || !(0.0..=1.0).contains(opacity) { return Err(RasterPsdExportError::Invalid("layer opacity")); }
        let alpha = (opacity * 255.0).round() as u8;
        if f32::from(alpha) / 255.0 != *opacity { losses.push(RasterPsdExportLoss::OpacityPrecision(id.clone())); }
        losses.push(RasterPsdExportLoss::LayerIdentity(id.clone()));
        if *locked { losses.push(RasterPsdExportLoss::LayerLock(id.clone())); }
        if image.icc.is_some() || !image.metadata.is_empty() || image.frames[0].delay_ms != 0 || image.colorspace != SemioColorspace::Rgba { losses.push(RasterPsdExportLoss::ImageMetadata(id.clone())); }
        let mut planes: Vec<PsdPlane> = [0, 1, 2, -1].into_iter().map(|id| PsdPlane { id, data: Vec::with_capacity(pixels) }).collect();
        for row in rgba.chunks(32_768 * 4) {
            checkpoint().map_err(RasterPsdExportError::Work)?;
            for pixel in row.chunks_exact(4) { for channel in 0..4 { planes[channel].data.push(pixel[channel]); } }
        }
        let mut layer = PsdLayer { name: name.clone(), rect: PsdRect { top, left, bottom, right }, blend: PsdBlend::from_name(blend_mode.name()).ok_or(RasterPsdExportError::Unsupported("blend mode"))?, opacity: alpha, clipping: *clipping, flags: u8::from(*alpha_locked), planes, ..Default::default() };
        layer.set_visible(*visible);
        if let Some(mask) = mask {
            if !mask.linked || mask.transform != RasterTransform::default() { return Err(RasterPsdExportError::Unsupported("mask placement")); }
            let mask_key = mask.image_key.as_ref().ok_or(RasterPsdExportError::Unsupported("mask without image"))?;
            let source = snapshot.assets.get(mask_key).and_then(|child| child.local_owner_ref::<SemioImageSnapshot>()).ok_or(RasterPsdExportError::Invalid("unmaterialized mask"))?;
            if source.bit_depth != 8 || source.frames.len() != 1 || source.width != image.width || source.height != image.height || mask.width.unwrap_or(source.width) != image.width || mask.height.unwrap_or(source.height) != image.height { return Err(RasterPsdExportError::Unsupported("mask extent or image")); }
            *budget = budget.checked_add(pixels).filter(|n| *n <= MAX_PIXELS).ok_or(RasterPsdExportError::Invalid("pixel budget"))?;
            let rgba = &source.frames[0].rgba8;
            if rgba.len() != pixels * 4 { return Err(RasterPsdExportError::Invalid("mask length")); }
            let mut coverage = Vec::with_capacity(pixels);
            for chunk in rgba.chunks(32_768 * 4) {
                checkpoint().map_err(RasterPsdExportError::Work)?;
                for pixel in chunk.chunks_exact(4) {
                    let value = semio_framework_pixels::compositing::layers::mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]);
                    coverage.push(if mask.invert { 255 - value } else { value });
                }
            }
            layer.mask = Some(PsdMask { rect: layer.rect, default_color: if mask.invert { 255 } else { 0 }, flags: if mask.enabled { 0 } else { 2 }, parameters: Vec::new() });
            layer.planes.push(PsdPlane { id: -2, data: coverage });
            losses.push(RasterPsdExportLoss::MaskSource(id.clone()));
            used.insert(mask_key.clone());
        }
        layers.push(layer);
        used.insert(key.clone());
    }
    Ok(layers)
}

/// 📐️ Project a bounded materialized pixel stack, using Raster's compositor for the merged image.
/// The caller supplies a cancellation checkpoint; this batch route is not an interactive UI operation.
pub fn decoded_psd_from_raster_snapshot(snapshot: &RasterSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), String>) -> Result<RasterPsdExport, RasterPsdExportError> {
    checkpoint().map_err(RasterPsdExportError::Work)?;
    let extent = raster_psd_composite_preflight(snapshot, PsdCompression::Raw)?;
    let canvas = &snapshot.canvas;
    let count = extent.exact_bytes.and_then(|n| n.checked_sub(2)).filter(|n| n % 4 == 0).and_then(|n| usize::try_from(n / 4).ok()).ok_or(RasterPsdExportError::Invalid("canvas pixel budget"))?;
    let mut budget = count;
    let mut losses = vec![RasterPsdExportLoss::DocumentIdentity];
    if canvas.x != 0.0 || canvas.y != 0.0 { losses.push(RasterPsdExportLoss::CanvasOrigin); }
    if !snapshot.guides.is_empty() { losses.push(RasterPsdExportLoss::Guides); }
    let mut used = std::collections::BTreeSet::new();
    let mut node_count = 0;
    let layers = project_layers(snapshot, &snapshot.layers, 0, &mut budget, &mut node_count, &mut losses, &mut used, checkpoint)?;
    if snapshot.assets.len() != used.len() { losses.push(RasterPsdExportLoss::UnreferencedAssets); }
    let composite = raster_composite_image_with(snapshot, checkpoint).map_err(RasterPsdExportError::Work)?;
    let rgba = &composite.frames[0].rgba8;
    if rgba.len() != count * 4 { return Err(RasterPsdExportError::Invalid("composite length")); }
    let mut channels = vec![Vec::with_capacity(count), Vec::with_capacity(count), Vec::with_capacity(count), Vec::with_capacity(count)];
    for row in rgba.chunks(32_768 * 4) {
        checkpoint().map_err(RasterPsdExportError::Work)?;
        for pixel in row.chunks_exact(4) { for channel in 0..4 { channels[channel].push(pixel[channel]); } }
    }
    Ok(RasterPsdExport { document: PsdDocument { version: PsdVersion::Psd, width: canvas.width, height: canvas.height, depth: 8, color_mode: PsdColorMode::Rgb, source_color_mode: PsdColorMode::Rgb, layers, merged_alpha: true, composite: channels, ..Default::default() }, losses })
}
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
