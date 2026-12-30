//! 🎚️ Bounded borrowed PSD layer metadata projection; image and mask ownership are separate.
use semio_s_artifact_raster_raster_model::{RasterBlendMode, RasterTransform};
use semio_s_artifact_stdio_psd::{PsdBlend, PsdError, PsdLayer, PsdMask, PsdRect};

/// 🧩️ The topology/adjustment owner supplies the layer kind; this cursor does not infer it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LayerKind { Pixel, Group, Adjustment }

/// ⚠️ Explicit metadata that this prerequisite cannot faithfully represent yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum MetadataLoss { UnsupportedBlend=1, PassThrough=2, MaskNotProjected=4, MaskRefinement=8, MaskPlaneMissing=16, AlphaLockUnrepresented=32, PartialProtection=64, LayerFlags=128, OpaqueBlock=256, BlendRanges=512 }

/// 📋️ Scalar Raster fields and borrowed PSD metadata, with no claimed image or mask conversion.
pub struct LayerMetadata<'a> {
    pub name: &'a str, pub source_rect: PsdRect, pub transform: RasterTransform,
    pub opacity: f32, pub visible: bool, pub clipping: bool, pub locked: bool,
    pub alpha_locked: Option<bool>, pub blend_mode: RasterBlendMode, pub mask: Option<&'a PsdMask>, losses: u16,
}
impl LayerMetadata<'_> {
    /// 🔎️ Tests one explicit loss without allocating a list.
    pub fn has_loss(&self, loss: MetadataLoss) -> bool { self.losses & loss as u16 != 0 }
}

/// 🧾️ One turn's actual work and terminal status, including refusals.
pub struct MetadataTurn { pub work: usize, pub done: bool, pub result: Result<(), PsdError> }

/// 🧭️ Owns only scalar progress and borrows the exact source layer until completion or cancel.
pub struct PsdLayerMetadata<'a> {
    layer: &'a PsdLayer, kind: LayerKind, metadata: LayerMetadata<'a>, block: usize, plane: usize,
    seen_protection: bool, seen_mask: bool, seen_real_mask: bool, alpha: bool,
    finished: bool, cancelled: bool, failure: Option<PsdError>,
}
impl<'a> PsdLayerMetadata<'a> {
    /// 🎟️ Validates constant-size fields and bounds without walking blocks or channels.
    pub fn new(layer: &'a PsdLayer, kind: LayerKind, canvas_x: f64, canvas_y: f64, maximum_blocks: usize, maximum_planes: usize) -> Result<Self, PsdError> {
        if layer.blocks.len() > maximum_blocks { return Err(PsdError::Limit { what: "layer blocks", requested: layer.blocks.len() as u64, limit: maximum_blocks as u64 }) }
        if layer.planes.len() > maximum_planes { return Err(PsdError::Limit { what: "layer channels", requested: layer.planes.len() as u64, limit: maximum_planes as u64 }) }
        let rect = layer.rect;
        if rect.right < rect.left || rect.bottom < rect.top || !canvas_x.is_finite() || !canvas_y.is_finite() { return Err(PsdError::Malformed("a layer rectangle")) }
        if layer.mask.as_ref().is_some_and(|mask| mask.rect.right < mask.rect.left || mask.rect.bottom < mask.rect.top) { return Err(PsdError::Malformed("a layer mask")) }
        let (blend_mode, blend_loss) = match layer.blend {
            PsdBlend::Normal => (RasterBlendMode::Normal, None), PsdBlend::Multiply => (RasterBlendMode::Multiply, None),
            PsdBlend::Screen => (RasterBlendMode::Screen, None), PsdBlend::Overlay => (RasterBlendMode::Overlay, None),
            PsdBlend::Darken => (RasterBlendMode::Darken, None), PsdBlend::Lighten => (RasterBlendMode::Lighten, None),
            PsdBlend::ColorDodge => (RasterBlendMode::ColorDodge, None), PsdBlend::ColorBurn => (RasterBlendMode::ColorBurn, None),
            PsdBlend::HardLight => (RasterBlendMode::HardLight, None), PsdBlend::SoftLight => (RasterBlendMode::SoftLight, None),
            PsdBlend::Difference => (RasterBlendMode::Difference, None), PsdBlend::Exclusion => (RasterBlendMode::Exclusion, None),
            PsdBlend::Hue => (RasterBlendMode::Hue, None), PsdBlend::Saturation => (RasterBlendMode::Saturation, None),
            PsdBlend::Color => (RasterBlendMode::Color, None), PsdBlend::Luminosity => (RasterBlendMode::Luminosity, None),
            PsdBlend::PassThrough => (RasterBlendMode::Normal, Some(MetadataLoss::PassThrough)),
            _ => (RasterBlendMode::Normal, Some(MetadataLoss::UnsupportedBlend)),
        };
        let mut transform = RasterTransform::default();
        if kind == LayerKind::Pixel { transform.x = canvas_x + (f64::from(rect.left) + f64::from(rect.right)) / 2.0; transform.y = canvas_y + (f64::from(rect.top) + f64::from(rect.bottom)) / 2.0; }
        if !transform.x.is_finite() || !transform.y.is_finite() { return Err(PsdError::Malformed("a layer rectangle")) }
        let mut losses = blend_loss.map_or(0, |loss| loss as u16);
        if layer.flags & !3 != 0 { losses |= MetadataLoss::LayerFlags as u16 }
        if !layer.blending_ranges.is_empty() { losses |= MetadataLoss::BlendRanges as u16 }
        if let Some(mask) = &layer.mask {
            losses |= MetadataLoss::MaskNotProjected as u16;
            if mask.flags & !2 != 0 || !mask.parameters.is_empty() { losses |= MetadataLoss::MaskRefinement as u16 }
        }
        let metadata = LayerMetadata { name: &layer.name, source_rect: rect, transform, opacity: f32::from(layer.opacity) / 255.0, visible: layer.visible(), clipping: layer.clipping, locked: false, alpha_locked: (kind == LayerKind::Pixel).then_some(false), blend_mode, mask: layer.mask.as_ref(), losses };
        Ok(Self { layer, kind, metadata, block: 0, plane: 0, seen_protection: false, seen_mask: false, seen_real_mask: false, alpha: layer.flags & 1 != 0, finished: false, cancelled: false, failure: None })
    }
    fn fail(&mut self, work: usize, error: PsdError) -> MetadataTurn { self.failure = Some(error.clone()); MetadataTurn { work, done: false, result: Err(error) } }
    /// 🛑️ Cancels and prevents the borrowed output from being published.
    pub fn cancel(&mut self) { self.cancelled = true }
    /// 🎁️ Lends only a complete, noncancelled metadata result.
    pub fn result(&self) -> Option<&LayerMetadata<'a>> { (self.finished && !self.cancelled && self.failure.is_none()).then_some(&self.metadata) }
    /// ⏭️ Inspects at most the caller's budget in block, plane or finalization units.
    pub fn step(&mut self, budget: usize) -> MetadataTurn {
        if self.cancelled { return MetadataTurn { work: 0, done: false, result: Err(PsdError::Cancelled) } }
        if let Some(error) = &self.failure { return MetadataTurn { work: 0, done: false, result: Err(error.clone()) } }
        if self.finished { return MetadataTurn { work: 0, done: true, result: Ok(()) } }
        let mut work = 0;
        while work < budget {
            if let Some(block) = self.layer.blocks.get(self.block) {
                self.block += 1; work += 1;
                if &block.key == b"lspf" {
                    if self.seen_protection || block.data.len() != 4 { return self.fail(work, PsdError::Malformed("layer protection")) }
                    self.seen_protection = true; let bits = u32::from_be_bytes([block.data[0], block.data[1], block.data[2], block.data[3]]);
                    self.alpha |= bits & 1 != 0; self.metadata.locked |= bits & 0x8000_0000 != 0;
                    if bits & 0x7fff_fffe != 0 { self.metadata.losses |= MetadataLoss::PartialProtection as u16 }
                } else { self.metadata.losses |= MetadataLoss::OpaqueBlock as u16 }
            } else if let Some(plane) = self.layer.planes.get(self.plane) {
                self.plane += 1; work += 1;
                if plane.id == -2 { if self.seen_mask { return self.fail(work, PsdError::Malformed("a duplicated mask channel")) } self.seen_mask = true }
                if plane.id == -3 { if self.seen_real_mask { return self.fail(work, PsdError::Malformed("a duplicated mask channel")) } self.seen_real_mask = true; self.metadata.losses |= MetadataLoss::MaskRefinement as u16 }
            } else {
                work += 1;
                if self.layer.mask.is_none() && (self.seen_mask || self.seen_real_mask) { return self.fail(work, PsdError::Malformed("a mask channel without a mask")) }
                if self.layer.mask.as_ref().is_some_and(|mask| mask.rect.width() > 0 && mask.rect.height() > 0) && !self.seen_mask { self.metadata.losses |= MetadataLoss::MaskPlaneMissing as u16 }
                if self.kind == LayerKind::Pixel { self.metadata.alpha_locked = Some(self.alpha) } else if self.alpha { self.metadata.losses |= MetadataLoss::AlphaLockUnrepresented as u16 }
                self.finished = true; break
            }
        }
        MetadataTurn { work, done: self.finished, result: Ok(()) }
    }
}
