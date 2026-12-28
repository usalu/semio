//! 📏️ New extent of the canvas, keeping the anchored corner, edge or centre where it is. Layers do not move.
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_pixels_resample::{canvas_offset, constrained_side, Anchor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::RasterCanvas;
use semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-canvas-size")]
pub struct ChangeCanvasSize {
    pub width: u32,
    pub height: u32,
    pub anchor: String,
    pub constrain: bool,
}

/// ⚓️ The anchor `name` stands for.
pub fn anchor(name: &str) -> Result<Anchor, &'static str> {
    Ok(match name {
        "topLeft" => Anchor::TopLeft,
        "top" => Anchor::Top,
        "topRight" => Anchor::TopRight,
        "left" => Anchor::Left,
        "center" => Anchor::Center,
        "right" => Anchor::Right,
        "bottomLeft" => Anchor::BottomLeft,
        "bottom" => Anchor::Bottom,
        "bottomRight" => Anchor::BottomRight,
        _ => return Err("raster.transform.invalid"),
    })
}

/// 🖼️ The canvas `payload` asks for; `constrain` derives the height from the width.
pub fn resized(payload: &ChangeCanvasSize, old: RasterCanvas) -> Result<RasterCanvas, &'static str> {
    let width = payload.width;
    let height = if payload.constrain { constrained_side(width, old.width, old.height) } else { payload.height };
    let place = anchor(&payload.anchor)?;
    let fits = |side: u32| (1..=16_384).contains(&side);
    if !fits(width) || !fits(height) {
        return Err("raster.image.too-large");
    }
    let (x, y) = canvas_offset((old.width, old.height), (width, height), place);
    let canvas = RasterCanvas { x: old.x - f64::from(x), y: old.y - f64::from(y), width, height };
    canvas.validate().map_err(|_| "raster.image.too-large")?;
    Ok(canvas)
}

/// 📏️ The new canvas as a change of `expected`; `None` when the rectangle stays.
pub fn change(payload: &ChangeCanvasSize, expected: RasterCanvas) -> Result<Option<ChangeCanvas>, &'static str> {
    let canvas = resized(payload, expected)?;
    Ok((canvas != expected).then(|| ChangeCanvas { expected, canvas }))
}

/// 🖼️ The canvas an image imported into a document without layers takes, in the import's own edit: the image's size,
/// centred where its layer sits. `None` when the document has layers, already has that canvas, or cannot cover it.
pub fn first_image(snapshot: &RasterSnapshot, width: u32, height: u32) -> Option<RasterMutation> {
    if !snapshot.layers.is_empty() {
        return None;
    }
    let canvas = RasterCanvas::centered(width, height);
    (canvas.validate().is_ok() && canvas != snapshot.canvas).then(|| RasterMutation::ChangeCanvas(ChangeCanvas { expected: snapshot.canvas, canvas }))
}

pub fn handle(payload: &ChangeCanvasSize, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    Ok(Emit::mutations(change(payload, doc.snapshot.canvas).map_err(fault)?.map(RasterMutation::ChangeCanvas).into_iter().collect()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
