//! 🥞️ Batch projection of an already decoded PSD into editable Raster layers.
#![allow(clippy::result_large_err)]

use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterTransform, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_model::{create_raster_id, image_content_child_handle_with, RasterAssetChild, RasterBlendMode, RasterCanvas, RasterLayerMask, RasterOwnedMap};
use semio_s_artifact_stdio_psd::{PsdBlend, PsdColorMode, PsdDocument, PsdLayer, PsdRect};
use std::sync::Arc;

/// ⚠️ Information deliberately not represented by this batch projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterPsdLoss { DepthReduced, SourceColourConverted, DocumentMetadata, LayerMetadata(String), GroupOpenState(String), UnsupportedBlend(String), PassThrough(String) }

/// 🚫️ Input that cannot be represented safely by the supported editable subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterPsdImportError { Canvas, UnsupportedColour, NoLayers, Limit, InvalidPlane, UnsupportedMask, AssetCapacity, Cancelled(String) }

/// 🎁️ An editable snapshot and explicit loss notices; the caller owns its retirement.
pub struct RasterPsdImport { pub snapshot: RasterSnapshot, pub losses: Vec<RasterPsdLoss> }

const MAX_SIDE: usize = 16_384;
const MAX_OUTPUT: usize = 64 * 1024 * 1024;
/// 🔢️ Maximum layer, group, and section records in one editable Photoshop import.
pub const RASTER_PSD_MAXIMUM_EDITABLE_RECORDS: usize = 256;
const MAX_DEPTH: usize = 32;

struct Import<'a> { document: &'a PsdDocument, checkpoint: &'a mut dyn FnMut() -> Result<(), String>, canvas: RasterCanvas, assets: Option<RasterOwnedMap<RasterAssetChild>>, losses: Vec<RasterPsdLoss>, nodes: usize, bytes: usize }
impl Drop for Import<'_> { fn drop(&mut self) { if let Some(assets) = &mut self.assets { assets.retire(); } } }

fn extent(rect: PsdRect) -> Result<(usize, usize, usize), RasterPsdImportError> {
    if rect.right < rect.left || rect.bottom < rect.top { return Err(RasterPsdImportError::InvalidPlane) }
    let (width, height) = (rect.width(), rect.height());
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE { return Err(RasterPsdImportError::Limit) }
    semio_framework_pixels::editing::validate_extent(width as u32, height as u32).map_err(|_| RasterPsdImportError::Limit)?;
    let pixels = width.checked_mul(height).ok_or(RasterPsdImportError::Limit)?;
    if pixels.checked_mul(4).is_none_or(|n| n > MAX_OUTPUT) { return Err(RasterPsdImportError::Limit) }
    Ok((width, height, pixels))
}

impl Import<'_> {
    fn charge(&mut self, pixels: usize) -> Result<(), RasterPsdImportError> {
        self.bytes = self.bytes.checked_add(pixels.checked_mul(4).ok_or(RasterPsdImportError::Limit)?).ok_or(RasterPsdImportError::Limit)?;
        if self.bytes > MAX_OUTPUT { return Err(RasterPsdImportError::Limit) } Ok(())
    }
    fn asset(&mut self, width: usize, height: usize, rgba8: Vec<u8>) -> Result<String, RasterPsdImportError> {
        (self.checkpoint)().map_err(RasterPsdImportError::Cancelled)?;
        let key = create_raster_id("psd-asset");
        let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: width as u32, height: height as u32, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
        let child = image_content_child_handle_with(&key, &image, self.checkpoint).map_err(RasterPsdImportError::Cancelled)?.with_local_owner(Arc::new(image));
        (self.checkpoint)().map_err(RasterPsdImportError::Cancelled)?;
        self.assets.as_mut().expect("batch owner").insert(key.clone(), child).map_err(|_| RasterPsdImportError::AssetCapacity)?;
        Ok(key)
    }
    fn check_planes(&self, layer: &PsdLayer, pixels: usize) -> Result<(), RasterPsdImportError> {
        if layer.planes.len() > 64 { return Err(RasterPsdImportError::Limit) }
        for (i, plane) in layer.planes.iter().enumerate() {
            if layer.planes[..i].iter().any(|other| other.id == plane.id) { return Err(RasterPsdImportError::InvalidPlane) }
        }
        let needed = pixels.checked_mul(self.document.sample_bytes()).ok_or(RasterPsdImportError::Limit)?;
        for id in 0..self.document.color_mode.channels() {
            if layer.plane(id as i16).is_none_or(|p| p.len() != needed) { return Err(RasterPsdImportError::InvalidPlane) }
        }
        if layer.plane(-1).is_some_and(|p| p.len() != needed) { return Err(RasterPsdImportError::InvalidPlane) }
        Ok(())
    }
    fn blend(&mut self, layer: &PsdLayer) -> RasterBlendMode {
        if layer.blend == PsdBlend::PassThrough { self.losses.push(RasterPsdLoss::PassThrough(layer.name.clone())); return RasterBlendMode::Normal }
        layer.blend.name().parse().unwrap_or_else(|_| { self.losses.push(RasterPsdLoss::UnsupportedBlend(layer.name.clone())); RasterBlendMode::Normal })
    }
    fn mask(&mut self, layer: &PsdLayer, bounds: PsdRect) -> Result<Option<RasterLayerMask>, RasterPsdImportError> {
        let Some(mask) = &layer.mask else { return Ok(None) };
        if mask.flags & !2 != 0 || !(mask.parameters.is_empty() || mask.parameters == [0, 0]) || layer.plane(-3).is_some() { return Err(RasterPsdImportError::UnsupportedMask) }
        let (_, _, mask_pixels) = extent(mask.rect)?;
        let needed = mask_pixels.checked_mul(self.document.sample_bytes()).ok_or(RasterPsdImportError::Limit)?;
        if layer.plane(-2).is_none_or(|p| p.len() != needed) { return Err(RasterPsdImportError::InvalidPlane) }
        let (width, height, pixels) = extent(bounds)?; self.charge(pixels)?;
        (self.checkpoint)().map_err(RasterPsdImportError::Cancelled)?;
        let rgba = self.document.mask_rgba8_with(layer, bounds, self.checkpoint).map_err(RasterPsdImportError::Cancelled)?.ok_or(RasterPsdImportError::Limit)?;
        let key = self.asset(width, height, rgba)?;
        Ok(Some(RasterLayerMask { enabled: !mask.disabled(), linked: true, invert: false, width: Some(width as u32), height: Some(height as u32), image_key: Some(key), transform: RasterTransform::default() }))
    }
    fn nodes(&mut self, layers: &[PsdLayer], depth: usize) -> Result<Vec<RasterLayerNode>, RasterPsdImportError> {
        if depth > MAX_DEPTH { return Err(RasterPsdImportError::Limit) }
        let mut out = Vec::new();
        for layer in layers {
            (self.checkpoint)().map_err(RasterPsdImportError::Cancelled)?;
            self.nodes += 1;
            if self.nodes > RASTER_PSD_MAXIMUM_EDITABLE_RECORDS || layer.name.len() > 4096 || layer.blocks.len() > 64 || layer.planes.len() > 64 { return Err(RasterPsdImportError::Limit) }
            if layer.planes.iter().enumerate().any(|(i, plane)| layer.planes[..i].iter().any(|other| other.id == plane.id)) { return Err(RasterPsdImportError::InvalidPlane) }
            if !layer.blocks.is_empty() || !layer.blending_ranges.is_empty() || layer.flags & !3 != 0 || (layer.group.is_some() && (layer.flags & 1 != 0 || layer.planes.iter().any(|plane| plane.id != -2))) || layer.planes.iter().any(|plane| !matches!(plane.id, -2 | -1 | 0 | 1 | 2)) { self.losses.push(RasterPsdLoss::LayerMetadata(layer.name.clone())); }
            if layer.mask.is_none() && layer.plane(-2).is_some() { return Err(RasterPsdImportError::UnsupportedMask) }
            let blend_mode = self.blend(layer);
            let common_id = create_raster_id("psd-layer");
            if let Some(group) = &layer.group {
                self.losses.push(RasterPsdLoss::GroupOpenState(layer.name.clone()));
                let canvas = PsdRect { left: 0, top: 0, right: self.document.width as i32, bottom: self.document.height as i32 };
                let mask = self.mask(layer, canvas)?;
                let children = self.nodes(&group.children, depth + 1)?;
                out.push(RasterLayerNode::Group { id: common_id, name: layer.name.clone(), visible: layer.visible(), locked: false, clipping: layer.clipping, opacity: f32::from(layer.opacity) / 255.0, blend_mode, transform: RasterTransform::default(), mask, children, style: None });
            } else {
                let (width, height, transform) = raster_psd_pixel_frame(self.canvas, layer.rect)?;
                let pixels = width as usize * height as usize;
                self.check_planes(layer, pixels)?;
                self.charge(pixels)?;
                (self.checkpoint)().map_err(RasterPsdImportError::Cancelled)?;
                let rgba = self.document.layer_rgba8_with(layer, self.checkpoint).map_err(RasterPsdImportError::Cancelled)?; let key = self.asset(width as usize, height as usize, rgba)?;
                let mask = self.mask(layer, layer.rect)?;
                out.push(RasterLayerNode::Pixel { id: common_id, name: layer.name.clone(), visible: layer.visible(), locked: false, clipping: layer.clipping, alpha_locked: layer.flags & 1 != 0, opacity: f32::from(layer.opacity) / 255.0, blend_mode, transform, mask, width: Some(width), height: Some(height), image_key: Some(key), content: None, style: None });
            }
        }
        Ok(out)
    }
}

/// 📥️ Projects an already decoded layered PSD for a synchronous batch caller.
pub fn raster_snapshot_from_decoded_psd<'a>(document: &'a PsdDocument, checkpoint: &'a mut dyn FnMut() -> Result<(), String>) -> Result<RasterPsdImport, RasterPsdImportError> {
    checkpoint().map_err(RasterPsdImportError::Cancelled)?;
    if !matches!(document.depth, 8 | 16) || !matches!(document.color_mode, PsdColorMode::Rgb | PsdColorMode::Grayscale) { return Err(RasterPsdImportError::UnsupportedColour) }
    if document.layers.is_empty() { return Err(RasterPsdImportError::NoLayers) }
    let canvas = RasterCanvas::centered(document.width, document.height); canvas.validate().map_err(|_| RasterPsdImportError::Canvas)?;
    if document.width as usize > MAX_SIDE || document.height as usize > MAX_SIDE { return Err(RasterPsdImportError::Limit) }
    let mut import = Import { document, checkpoint, canvas, assets: Some(RasterOwnedMap::new()), losses: Vec::new(), nodes: 0, bytes: 0 };
    if document.depth == 16 { import.losses.push(RasterPsdLoss::DepthReduced) }
    if document.source_color_mode != document.color_mode { import.losses.push(RasterPsdLoss::SourceColourConverted) }
    if !document.resources.is_empty() || !document.blocks.is_empty() || !document.global_mask.is_empty() { import.losses.push(RasterPsdLoss::DocumentMetadata) }
    let layers = import.nodes(&document.layers, 0)?;
    let snapshot = RasterSnapshot { schema: RASTER_DOCUMENT_SCHEMA.into(), id: create_raster_id("psd-import"), title: None, canvas, guides: Vec::new(), layers, assets: import.assets.take().expect("batch owner") };
    Ok(RasterPsdImport { snapshot, losses: std::mem::take(&mut import.losses) })
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

#[path = "🧩️pages/🦀️.rs"]
mod pages;
pub use pages::*;

#[path = "🖼️assets/🦀️.rs"]
mod assets;
pub use assets::*;

#[path = "🌳️layers/🦀️.rs"]
mod layers;
pub use layers::*;

#[path = "📥️source/🦀️.rs"]
mod source;
pub use source::*;

#[path = "📤️export/🦀️.rs"]
mod export;
pub use export::*;

#[path = "📋️admission/🦀️.rs"]
mod admission;
pub use admission::*;

#[path = "🧾️transaction/🦀️.rs"]
mod transaction;
pub use transaction::*;
