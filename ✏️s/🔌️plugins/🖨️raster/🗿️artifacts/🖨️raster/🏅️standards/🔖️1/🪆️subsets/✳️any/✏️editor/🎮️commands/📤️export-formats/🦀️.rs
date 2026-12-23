//! 📤️ Export the visible layer composition as BMP, TIFF, GIF or WebP through cancellable download jobs. None of them edits the document, so none has an undo.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};
use semio_framework_value_derive::{FromValue,ToValue};

/// 🗂️ Action id, [English, German] name and [English, German] description of each command.
pub const EXPORT_FORMAT_COMMANDS:[(&str,[&str;2],[&str;2]);4]=[
    ("exportBmp",["Export BMP","BMP exportieren"],["Downloads the visible image as an uncompressed 32-bit BMP with transparency. The file grows with the canvas alone.","Lädt das sichtbare Bild als unkomprimiertes 32-Bit-BMP mit Transparenz herunter. Die Dateigröße hängt nur von der Leinwand ab."]),
    ("exportTiff",["Export TIFF","TIFF exportieren"],["Downloads the visible image as an uncompressed TIFF with transparency. The file grows with the canvas alone.","Lädt das sichtbare Bild als unkomprimiertes TIFF mit Transparenz herunter. Die Dateigröße hängt nur von der Leinwand ab."]),
    ("exportGif",["Export GIF","GIF exportieren"],["Downloads the visible image as a GIF with 252 fixed colours and dithering. Pixels less than half opaque become transparent.","Lädt das sichtbare Bild als GIF mit 252 festen Farben und Rasterung herunter. Weniger als halb deckende Pixel werden transparent."]),
    ("exportWebp",["Export WebP","WebP exportieren"],["Downloads the visible image as a lossless WebP with transparency. It is stored without compression.","Lädt das sichtbare Bild als verlustfreies WebP mit Transparenz herunter. Es wird ohne Kompression gespeichert."]),
];

/// 🪟️ Export as BMP.
pub mod export_bmp {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-bmp")]
    pub struct ExportBmp {}
    pub fn handle(_: &ExportBmp,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🖼️ Export as TIFF.
pub mod export_tiff {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-tiff")]
    pub struct ExportTiff {}
    pub fn handle(_: &ExportTiff,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🎞️ Export as GIF.
pub mod export_gif {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-gif")]
    pub struct ExportGif {}
    pub fn handle(_: &ExportGif,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🕸️ Export as WebP.
pub mod export_webp {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-webp")]
    pub struct ExportWebp {}
    pub fn handle(_: &ExportWebp,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
