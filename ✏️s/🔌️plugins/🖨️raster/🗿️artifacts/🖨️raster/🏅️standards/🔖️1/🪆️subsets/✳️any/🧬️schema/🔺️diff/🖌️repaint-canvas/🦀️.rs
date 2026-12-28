//! 🖌️ Repaint support: the canvas a stroke or fill paints into, its refusals and the painted diff.

use super::*;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageFrame;

/// 🖼️ The image a repaint (a stroke, a region fill) paints into and where it sits: the source image (decoded, so its
/// profile and metadata ride along), its asset key, and the layer's mask
/// when the target is one.
#[derive(Clone, PartialEq)]
pub struct Canvas {
    pub source: SemioImageSnapshot,
    pub previous: Option<String>,
    pub mask: Option<RasterLayerMask>,
    pub alpha_locked: bool,
    pub extent: (Option<u32>, Option<u32>),
    pub placement: RasterTransform,
}

/// 🧱️ Whether a repaint of `layer_id`'s `target` on `base` is exactly invertible as pixel regions: the image it shows is filed
/// under its content and, for a mask, already holds white plus coverage — the form every repaint leaves a mask in. Any other
/// repaint files and restores the whole image, so an authored asset identity and the colours of a mask survive undo.
pub fn restorable_by_region(base: &RasterSnapshot, layer_id: &str, target: &str) -> bool {
    let key = match find_layer(&base.layers, layer_id) {
        Some(RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. }) if target == "mask" => mask.as_ref().and_then(|mask| mask.image_key.as_deref()),
        Some(RasterLayerNode::Pixel { image_key, .. }) => image_key.as_deref(),
        _ => None,
    };
    key.is_some_and(|key| base.assets.get(key).is_some_and(|child| semio_s_artifact_raster_raster_model::content_keyed(key, child) && (target != "mask" || child.local_owner::<SemioImageSnapshot>().is_some_and(|image| stored_as_coverage(&image)))))
}

/// 🎭️ Whether every pixel of a mask image is white, its coverage in alpha.
fn stored_as_coverage(image: &SemioImageSnapshot) -> bool {
    image.frames.first().is_some_and(|frame| frame.rgba8.chunks_exact(4).all(|pixel| pixel[..3] == [255; 3]))
}

/// 📐️ A repaint that also moves the layer's pixel grid (a rotation, a resize, a crop): the image's new display extent and
/// the layer's new placement.
pub struct Reshape {
    pub width: u32,
    pub height: u32,
    pub transform: RasterTransform,
}

/// ⚠️ Why a repaint cannot land: a state-dependent Error (the layer or its image is not there, or does not take this
/// repaint) or a Fatal application fault, with the target it names.
pub enum Refusal {
    Error(&'static str, String),
    Fatal(&'static str, String),
}

/// 🧩️ The decoded image behind `key`, from the asset pool's own materialized child.
pub fn asset_image(base: &RasterSnapshot, key: &str) -> Result<SemioImageSnapshot, Refusal> {
    Ok(asset_shared(base, key)?.as_ref().clone())
}

/// 🧩️ The shared decoded image behind `key`: read in place, never copied.
pub fn asset_shared(base: &RasterSnapshot, key: &str) -> Result<std::sync::Arc<SemioImageSnapshot>, Refusal> {
    let child = base.assets.get(key).ok_or_else(|| Refusal::Error("mutation.target-missing", format!("Image asset \"{key}\" is not in the document.")))?;
    let image = child.local_owner::<SemioImageSnapshot>().ok_or_else(|| Refusal::Fatal("mutation.apply.image-unmaterialized", format!("Image asset \"{key}\" has no materialized pixels.")))?;
    let frame = image.frames.first().ok_or_else(|| Refusal::Fatal("mutation.apply.image-invalid", format!("Image asset \"{key}\" has no frame.")))?;
    if validate_extent(image.width, image.height).ok().map(|count| count * 4) != Some(frame.rgba8.len()) {
        return Err(Refusal::Fatal("mutation.apply.image-invalid", format!("Image asset \"{key}\" does not hold one RGBA8 pixel per pixel of its extent.")));
    }
    Ok(image)
}

/// 🫥️ A blank `width × height` image filled with `pixel`, refused when the extent is outside the pixel budget.
fn blank(width: u32, height: u32, pixel: [u8; 4]) -> Result<SemioImageSnapshot, Refusal> {
    let count = validate_extent(width, height).map_err(|_| Refusal::Fatal("mutation.apply.image-invalid", format!("A {width}×{height} image is outside the pixel budget.")))?;
    Ok(semio_image_from_rgba8(width, height, pixel.repeat(count)))
}

/// 🖼️ Resolves the image a repaint of `layer_id`'s `target` (`pixels` or `mask`) paints into on `base`.
pub fn canvas(layer_id: &str, target: &str, base: &RasterSnapshot) -> Result<Canvas, Refusal> {
    let layer = find_layer(&base.layers, layer_id).ok_or_else(|| Refusal::Error("mutation.target-missing", format!("Layer \"{layer_id}\" is not in the document.")))?;
    if !layer_protection(&base.layers, layer_id).is_some_and(|protection| protection.editable) {
        return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" is locked.")));
    }
    let layer_extent = match layer {
        RasterLayerNode::Pixel { width, height, .. } => (width.unwrap_or(512), height.unwrap_or(512)),
        _ => (512, 512),
    };
    let placement = match layer {
        RasterLayerNode::Pixel { transform, .. } | RasterLayerNode::Group { transform, .. } | RasterLayerNode::Adjustment { transform, .. } => transform.clone(),
    };
    if target == "mask" {
        let mask = match layer {
            RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. } => mask.clone(),
            RasterLayerNode::Adjustment { .. } => None,
        }
        .ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" has no mask.")))?;
        let source = match &mask.image_key {
            Some(key) => {
                let mut image = asset_image(base, key)?;
                if let Some(frame) = image.frames.first_mut() {
                    for pixel in frame.rgba8.chunks_exact_mut(4) {
                        let coverage = semio_framework_pixels::compositing::layers::mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]);
                        pixel.copy_from_slice(&[255, 255, 255, coverage]);
                    }
                }
                image
            }
            None => blank(mask.width.unwrap_or(layer_extent.0), mask.height.unwrap_or(layer_extent.1), [255; 4])?,
        };
        return Ok(Canvas { source, previous: mask.image_key.clone(), mask: Some(mask), extent: (None, None), placement, alpha_locked: false });
    }
    let RasterLayerNode::Pixel { image_key, width, height, .. } = layer else {
        return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" holds no pixels.")));
    };
    let source = match image_key {
        Some(key) => asset_image(base, key)?,
        None => blank(layer_extent.0, layer_extent.1, [0; 4])?,
    };
    let alpha_locked = matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. });
    Ok(Canvas { source, previous: image_key.clone(), mask: None, extent: (*width, *height), placement, alpha_locked })
}

/// 🔭️ The image a repaint of a target reads, shared and unnormalized, with the same refusals as [`canvas`]; `image` is `None`
/// while the target shows no image yet (the repaint then files a first one whole), `mask` whether the target is the mask.
pub struct CanvasView {
    pub image: Option<std::sync::Arc<SemioImageSnapshot>>,
    pub mask: bool,
}

/// 🔭️ Resolves what a repaint of `layer_id`'s `target` reads on `base` without copying a pixel.
pub fn canvas_view(layer_id: &str, target: &str, base: &RasterSnapshot) -> Result<CanvasView, Refusal> {
    let layer = find_layer(&base.layers, layer_id).ok_or_else(|| Refusal::Error("mutation.target-missing", format!("Layer \"{layer_id}\" is not in the document.")))?;
    if !layer_protection(&base.layers, layer_id).is_some_and(|protection| protection.editable) {
        return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" is locked.")));
    }
    if target == "mask" {
        let mask = match layer {
            RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. } => mask.as_ref(),
            RasterLayerNode::Adjustment { .. } => None,
        }
        .ok_or_else(|| Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" has no mask.")))?;
        return Ok(CanvasView { image: mask.image_key.as_deref().map(|key| asset_shared(base, key)).transpose()?, mask: true });
    }
    let RasterLayerNode::Pixel { image_key, .. } = layer else {
        return Err(Refusal::Error("mutation.target-mismatch", format!("Layer \"{layer_id}\" holds no pixels.")));
    };
    Ok(CanvasView { image: image_key.as_deref().map(|key| asset_shared(base, key)).transpose()?, mask: false })
}

/// 🎨️ What one repaint did: the canvas it painted, the painted image as an asset, and the key it is filed under.
#[derive(Clone)]
pub struct Painted {
    pub canvas: Canvas,
    pub asset: SemioImageSnapshot,
    pub key: String,
}

/// 🧮️ The most pixel bytes one held repaint may keep; a larger one is computed again instead.
pub const HELD_REPAINT_BYTES: usize = 128 << 20;

/// ♻️ The repaint `payload` makes on `canvas`, computed once for the two that ask for it within one mutation step: an
/// edit's diff leaves the result and its inverse takes it. The step releases what nobody took.
pub fn computed_once<P: Clone + PartialEq + 'static>(payload: &P, canvas: Canvas, compute: impl FnOnce(Canvas) -> Result<Option<Painted>, Refusal>) -> Result<Option<Painted>, Refusal> {
    if let Some(Ok(held)) = protocol::take_held().map(|held| held.downcast::<(P, Painted)>()) {
        if held.0 == *payload && held.1.canvas == canvas {
            return Ok(Some(held.1));
        }
    }
    let painted = compute(canvas)?;
    if let Some(result) = &painted {
        let pixels = |image: &SemioImageSnapshot| image.frames.iter().map(|frame| frame.rgba8.len()).sum::<usize>();
        if pixels(&result.canvas.source) + pixels(&result.asset) <= HELD_REPAINT_BYTES {
            protocol::hold_for_step(Box::new((payload.clone(), result.clone())));
        }
    }
    Ok(painted)
}

/// 🗄️ Files `pixels` repainted on `canvas` as a new content-addressed asset of `layer_id` in the lossless carrier.
pub fn painted(canvas: Canvas, mut pixels: Vec<u8>, layer_id: &str) -> Painted {
    if canvas.alpha_locked {
        if let Some(frame) = canvas.source.frames.first() {
            semio_framework_pixels::editing::alpha_lock::lock_alpha(&frame.rgba8, &mut pixels);
        }
    }
    let source = &canvas.source;
    let mut frames = Vec::with_capacity(source.frames.len());
    frames.push(SemioImageFrame { delay_ms: source.frames[0].delay_ms, rgba8: pixels });
    frames.extend_from_slice(&source.frames[1..]);
    let image = SemioImageSnapshot { schema: source.schema.clone(), width: source.width, height: source.height, colorspace: source.colorspace, bit_depth: source.bit_depth, frames, icc: source.icc.clone(), metadata: source.metadata.clone() };
    filed(canvas, image, layer_id)
}

/// 🗄️ Files `image` — of any extent — computed from `canvas` as a new content-addressed asset of `layer_id`.
pub fn reshaped(canvas: Canvas, image: RasterImage, layer_id: &str) -> Painted {
    let image = semio_image_from_rgba8(image.width, image.height, image.pixels);
    filed(canvas, image, layer_id)
}

pub(super) fn filed(canvas: Canvas, image: SemioImageSnapshot, _layer_id: &str) -> Painted {
    let mut hash = semio_s_artifact_raster_raster_model::RasterImageContentHash::new();
    while !hash.advance(&image,32_768).expect("fixed image hash grant is valid").done {}
    let key = semio_s_artifact_raster_raster_model::raster_image_key(hash.finish().expect("canonical image hash completed"));
    let asset = image;
    Painted { canvas, asset, key }
}

/// 🗑️ Whether the image `key` that `layer_id`'s `target` stops showing is shown by nothing else and so leaves the pool.
pub fn released(base: &RasterSnapshot, key: &str, layer_id: &str, target: &str) -> bool {
    base.assets.contains_key(key)
        && !flatten_raster_layers(&base.layers).iter().any(|layer| {
            let own = layer_node_id(layer) == layer_id;
            let pixels = matches!(layer, RasterLayerNode::Pixel { image_key: Some(shown), .. } if shown == key) && !(own && target == "pixels");
            let mask = match layer {
                RasterLayerNode::Pixel { mask: Some(mask), .. } | RasterLayerNode::Group { mask: Some(mask), .. } => mask.image_key.as_deref() == Some(key) && !(own && target == "mask"),
                _ => false,
            };
            pixels || mask
        })
}

/// 🧱️ `width × height` RGBA8 samples at `(x, y)` of a row-major `pixels` buffer `image_width` pixels wide; `None` when the
/// rectangle leaves the buffer.
pub fn rect_samples(pixels: &[u8], image_width: u32, x: u32, y: u32, width: u32, height: u32) -> Option<Vec<u8>> {
    let row_bytes = (width as usize) * 4;
    let mut samples = Vec::with_capacity(row_bytes * height as usize);
    for row in 0..height as usize {
        let at = ((y as usize + row) * image_width as usize + x as usize) * 4;
        samples.extend_from_slice(pixels.get(at..at + row_bytes)?);
    }
    Some(samples)
}

/// ↩️ The region that restores the rectangle `region` writes, read from `base`'s own samples; `None` when `base` shows no
/// image there (the layer's pointer and pool are then restored by the whole-image inverse).
pub fn inverse_pixel_region(region: &RasterPixelRegion, base: &RasterSnapshot) -> Option<RasterPixelRegion> {
    let view = canvas_view(&region.layer_id, &region.target, base).ok()?;
    let image = view.image?;
    let frame = image.frames.first()?;
    let mut samples = rect_samples(&frame.rgba8, image.width, region.x, region.y, region.width, region.height)?;
    if view.mask {
        for pixel in samples.chunks_exact_mut(4) {
            let coverage = semio_framework_pixels::compositing::layers::mask_coverage([pixel[0], pixel[1], pixel[2], pixel[3]]);
            pixel.copy_from_slice(&[255, 255, 255, coverage]);
        }
    }
    Some(RasterPixelRegion { layer_id: region.layer_id.clone(), target: region.target.clone(), x: region.x, y: region.y, width: region.width, height: region.height, samples })
}

/// 🖌️ Applies a validated rectangle to the existing canvas and files the resulting image.
pub fn painted_region(snapshot: &RasterSnapshot, region: &RasterPixelRegion) -> Result<Painted, protocol::MutationApplyError> {
    let refuse = |refusal: Refusal| match refusal {
        Refusal::Error(code, message) | Refusal::Fatal(code, message) => protocol::MutationApplyError::new(code, message),
    };
    let target = canvas(&region.layer_id, &region.target, snapshot).map_err(refuse)?;
    let (width, height) = (target.source.width, target.source.height);
    let Some(frame) = target.source.frames.first() else {
        return Err(protocol::MutationApplyError::new("mutation.apply.image-invalid", "The target image has no frame."));
    };
    let fits = region.width > 0
        && region.height > 0
        && region.x.checked_add(region.width).is_some_and(|end| end <= width)
        && region.y.checked_add(region.height).is_some_and(|end| end <= height)
        && region.samples.len() == (region.width as usize) * (region.height as usize) * 4;
    if !fits {
        return Err(protocol::MutationApplyError::new("mutation.apply.invalid-region", "The pixel region lies outside the image or carries the wrong sample count."));
    }
    let mut pixels = frame.rgba8.clone();
    let row_bytes = (region.width as usize) * 4;
    for row in 0..region.height as usize {
        let at = ((region.y as usize + row) * width as usize + region.x as usize) * 4;
        pixels[at..at + row_bytes].copy_from_slice(&region.samples[row * row_bytes..(row + 1) * row_bytes]);
    }
    Ok(painted(Canvas { alpha_locked: false, ..target }, pixels, &region.layer_id))
}

/// 🔺️ The diff a repaint of `layer_id`'s `target` makes on `base`: the painted image filed under its content key, the
/// layer (or its mask) pointed at it — at its `reshape`d extent and placement when the repaint moved the pixel grid — the
/// replaced image released when nothing else shows it.
pub fn painted_diff(painted: Painted, base: &RasterSnapshot, layer_id: &str, target: &str, reshape: Option<&Reshape>) -> protocol::MutationOutcome<RasterDiff> {
    if painted.canvas.mask.is_none() && matches!(find_layer(&base.layers, layer_id), Some(RasterLayerNode::Pixel { content: Some(_), .. })) {
        return protocol::MutationOutcome::refuse(protocol::OutcomeCode::Invariant, "Painting changes pixels; turn the text or shape into pixels first.", [layer_id.to_string()]);
    }
    let release = painted.canvas.previous.as_deref().filter(|previous| *previous != painted.key && released(base, previous, layer_id, target)).map(str::to_string);
    if !base.assets.contains_key(&painted.key) && release.is_none() && base.assets.len() >= semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
        return protocol::MutationOutcome::fatal("mutation.apply.capacity", format!("The asset pool already holds {} images.", base.assets.len()), [layer_id.to_string()]);
    }
    let patch = match painted.canvas.mask {
        Some(mask) => RasterLayerPatch { mask_content: Some(RasterMaskContent { mask: Some(RasterLayerMask { image_key: Some(painted.key.clone()), ..mask }) }), ..Default::default() },
        None => RasterLayerPatch {
            pixel_content: Some(RasterPixelContent { image_key: Some(painted.key.clone()), width: reshape.map_or(painted.canvas.extent.0, |reshape| Some(reshape.width)), height: reshape.map_or(painted.canvas.extent.1, |reshape| Some(reshape.height)) }),
            transform: reshape.map(|reshape| reshape.transform.clone()),
            ..Default::default()
        },
    };
    let mut entries = std::collections::BTreeMap::new();
    entries.insert(painted.key, Some(painted.asset));
    if let Some(release) = release {
        entries.insert(release, None);
    }
    protocol::MutationOutcome::new(RasterDiff {
        layers: Some(RasterLayersDelta { modified: vec![RasterLayerModification { id: layer_id.to_string(), patch }], ..Default::default() }),
        assets: Some(RasterAssetsDelta { entries }),
        ..Default::default()
    })
}
