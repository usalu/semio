//! 📐️ Raster geometry commands: layer and selection transform, nudge, image resize, canvas size and crop, as payloads and
//! resumable pixel pipelines.
//!
//! 🔗 The pipelines emit the existing content and placement mutations (`add-layer-asset`, `change-layer-pixels`,
//! `change-layer-mask`, `change-layer-transform`, `remove-layer-asset`, `change-canvas`), so one command is one undoable edit.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_framework_schema as schema;
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🚨️ The app fault carrying `code`, which the fault notices localize.
pub fn fault(code: &'static str) -> semio_plugin::Fault {
    semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

/// 🗂️ `(id, [English, German] name, [English, German] description)` of the geometry commands `app-assembly` declares.
pub const RASTER_GEOMETRY_COMMANDS: &[(&str, [&str; 2], [&str; 2])] = &[
    ("transformLayer", ["Transform Layer", "Ebene transformieren"], ["Moves, scales, rotates or skews a layer without resampling its pixels. Undo restores the previous placement.", "Verschiebt, skaliert, dreht oder neigt eine Ebene, ohne ihre Pixel neu zu berechnen. Rückgängig stellt die vorherige Lage wieder her."]),
    ("transformSelection", ["Transform Selection", "Auswahl transformieren"], ["Transforms the selected pixels of a layer or its mask. The change is one undoable edit.", "Transformiert die ausgewählten Pixel einer Ebene oder ihrer Maske. Die Änderung ist ein rückgängig machbarer Schritt."]),
    ("nudgeLayer", ["Nudge", "Schrittweise verschieben"], ["Moves the selected layer, or its selected pixels, by a small step.", "Verschiebt die ausgewählte Ebene oder ihre ausgewählten Pixel um einen kleinen Schritt."]),
    ("resizeImage", ["Image Size", "Bildgröße"], ["Resamples every layer and mask and the canvas to a new size. Undo restores the previous image.", "Berechnet alle Ebenen, Masken und die Leinwand in einer neuen Größe neu. Rückgängig stellt das vorherige Bild wieder her."]),
    ("changeCanvasSize", ["Canvas Size", "Leinwandgröße"], ["Changes the extent of the canvas around an anchor. Layers keep their pixels and place.", "Ändert die Ausdehnung der Leinwand um einen Ankerpunkt. Ebenen behalten Pixel und Lage."]),
    ("cropCanvas", ["Crop", "Zuschneiden"], ["Cuts the canvas to a rectangle. Layers keep their pixels.", "Schneidet die Leinwand auf ein Rechteck zu. Ebenen behalten ihre Pixel."]),
    ("transformCanvas", ["Rotate or Flip Canvas", "Arbeitsfläche drehen oder spiegeln"], ["Turns or mirrors the whole image without resampling its pixels. Undo restores the previous canvas.", "Dreht oder spiegelt das ganze Bild, ohne seine Pixel neu zu berechnen. Rückgängig stellt die vorherige Arbeitsfläche wieder her."]),
    ("setSizeOption", ["Set Size Option", "Größenoption festlegen"], ["Fills in the Canvas Size and Image Size forms, for this session.", "Füllt die Formulare für Leinwandgröße und Bildgröße aus, für diese Sitzung."]),
];

#[path = "🎛️controls/🦀️.rs"]
pub mod controls;
#[path = "../📏️change-canvas-size/🦀️.rs"]
pub mod change_canvas_size;
#[path = "../✂️crop-canvas/🦀️.rs"]
pub mod crop_canvas;
#[path = "../👣️nudge-layer/🦀️.rs"]
pub mod nudge_layer;
#[path = "../🖼️resize-image/🦀️.rs"]
pub mod resize_image;
#[path = "../📐️set-size-option/🦀️.rs"]
pub mod set_size_option;
#[path = "../🔄️transform-canvas/🦀️.rs"]
pub mod transform_canvas;
#[path = "../🔀️transform-layer/🦀️.rs"]
pub mod transform_layer;
#[path = "../🫳️transform-selection/🦀️.rs"]
pub mod transform_selection;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
