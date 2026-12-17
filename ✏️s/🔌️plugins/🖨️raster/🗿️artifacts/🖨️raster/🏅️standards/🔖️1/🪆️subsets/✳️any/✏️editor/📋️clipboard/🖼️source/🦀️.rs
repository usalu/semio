//! 🖼️ Borrows the selected layer's exact retained frame and session selection.
use semio_framework_pixels::editing::validate_extent;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_raster_raster_editor_session::selection::RasterPixelSelection;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterSelectionSpans, SemioImageSnapshot, snapshot::RasterSnapshot};

/// 🔎️ Read-only image content remains owned by the original retained document.
pub struct ClipboardSource<'a> {
    pub pixels: Option<&'a [u8]>,
    pub width: u32,
    pub height: u32,
    pub spans: Option<&'a RasterSelectionSpans>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

pub fn borrow<'a>(
    snapshot: &'a RasterSnapshot,
    layer: &'a RasterLayerNode,
    selection: Option<&'a RasterPixelSelection>,
) -> Result<ClipboardSource<'a>, ValueError> {
    let RasterLayerNode::Pixel { id, width, height, image_key, .. } = layer else {
        return Err(invalid("clipboard requires a pixel layer"));
    };
    let (pixels, width, height) = if let Some(key) = image_key {
        let image = snapshot.assets.get(key)
            .and_then(|child| child.local_owner.as_deref())
            .and_then(|owner| owner.downcast_ref::<SemioImageSnapshot>())
            .ok_or_else(|| invalid("clipboard image is not materialized"))?;
        let count = validate_extent(image.width, image.height).map_err(|_| invalid("clipboard image extent is invalid"))?;
        let frame = image.frames.first().ok_or_else(|| invalid("clipboard image has no frame"))?;
        if frame.rgba8.len() != count * 4 { return Err(invalid("clipboard image frame has an invalid extent")); }
        (Some(frame.rgba8.as_slice()), image.width, image.height)
    } else {
        let width = width.unwrap_or(512);
        let height = height.unwrap_or(512);
        validate_extent(width, height).map_err(|_| invalid("clipboard image extent is invalid"))?;
        (None, width, height)
    };
    let spans = if let Some(selection) = selection {
        if selection.layer_id != *id || selection.target != "pixels" || (selection.width, selection.height) != (width, height) {
            return Err(invalid("clipboard selection does not match the pixel layer"));
        }
        selection.validate_fields().map_err(invalid)?;
        Some(&selection.spans)
    } else { None };
    Ok(ClipboardSource { pixels, width, height, spans })
}
