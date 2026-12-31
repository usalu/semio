//! 📤️ Export the visible layer composition as BMP, TIFF, GIF or WebP through cancellable download jobs. None of them edits the document, so none has an undo.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};
use semio_framework_value_derive::{FromValue,ToValue};

/// 🗂️ Action id, [English, German] name and [English, German] description of each command.
pub const EXPORT_FORMAT_COMMANDS:[(&str,[&str;2],[&str;2]);8]=[
    ("exportBmp",["Export BMP","BMP exportieren"],["Downloads the visible image as an uncompressed 32-bit BMP with transparency. The file grows with the canvas alone. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.","Lädt das sichtbare Bild als unkomprimiertes 32-Bit-BMP mit Transparenz herunter. Die Dateigröße hängt nur von der Leinwand ab. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."]),
    ("exportTiff",["Export TIFF","TIFF exportieren"],["Downloads the visible image as an uncompressed TIFF with transparency. The file grows with the canvas alone. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.","Lädt das sichtbare Bild als unkomprimiertes TIFF mit Transparenz herunter. Die Dateigröße hängt nur von der Leinwand ab. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."]),
    ("exportGif",["Export GIF","GIF exportieren"],["Downloads the visible image as a GIF with 252 fixed colours and dithering. Pixels less than half opaque become transparent. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.","Lädt das sichtbare Bild als GIF mit 252 festen Farben und Rasterung herunter. Weniger als halb deckende Pixel werden transparent. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."]),
    ("exportWebp",["Export WebP","WebP exportieren"],["Downloads the visible image as a lossless WebP with transparency. It is stored without compression. Optionally scaled by a percentage or to a width or height; the aspect ratio is kept.","Lädt das sichtbare Bild als verlustfreies WebP mit Transparenz herunter. Es wird ohne Kompression gespeichert. Wahlweise um einen Prozentwert oder auf eine Breite oder Höhe skaliert; das Seitenverhältnis bleibt erhalten."]),
    ("exportSvg",["Export SVG","SVG exportieren"],["Downloads the visible image as an SVG that embeds it as a picture. Layers and guides are not kept.","Lädt das sichtbare Bild als SVG herunter, das es als Pixelbild einbettet. Ebenen und Hilfslinien bleiben nicht erhalten."]),
    ("exportPdf",["Export PDF","PDF exportieren"],["Downloads the visible image as a one-page PDF, one point per pixel, keeping transparency. Layers and guides are not kept.","Lädt das sichtbare Bild als einseitiges PDF herunter, ein Punkt je Pixel, mit Transparenz. Ebenen und Hilfslinien bleiben nicht erhalten."]),
    ("exportJson",["Export JSON","JSON exportieren"],["Downloads the whole document with its layers, guides and pixels as JSON, which Import opens again.","Lädt das ganze Dokument mit Ebenen, Hilfslinien und Pixeln als JSON herunter, das der Import wieder öffnet."]),
    ("exportPsd",["Export Photoshop (PSD)","Photoshop (PSD) exportieren"],["Downloads the editable RGB document with its pixel layers, groups and supported masks.", "Lädt das bearbeitbare RGB-Dokument mit Pixelebenen, Gruppen und unterstützten Masken herunter."]),
];

/// 🪟️ Export as BMP.
pub mod export_bmp {
    use super::*;
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-bmp")]
    pub struct ExportBmp {pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}
    pub fn handle(_: &ExportBmp,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🖼️ Export as TIFF.
pub mod export_tiff {
    use super::*;
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-tiff")]
    pub struct ExportTiff {pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}
    pub fn handle(_: &ExportTiff,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🎞️ Export as GIF.
pub mod export_gif {
    use super::*;
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-gif")]
    pub struct ExportGif {pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}
    pub fn handle(_: &ExportGif,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
/// 🕸️ Export as WebP.
pub mod export_webp {
    use super::*;
    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-webp")]
    pub struct ExportWebp {pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}
    pub fn handle(_: &ExportWebp,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}

/// 🖋️ Export as SVG.
pub mod export_svg {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-svg")]
    pub struct ExportSvg {}
    pub fn handle(_: &ExportSvg,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}

/// 📕️ Export as PDF.
pub mod export_pdf {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-pdf")]
    pub struct ExportPdf {}
    pub fn handle(_: &ExportPdf,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}

/// 🧾️ Export as JSON.
pub mod export_json {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-json")]
    pub struct ExportJson {}
    pub fn handle(_: &ExportJson,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}


/// 🥞️ Export as a layered Photoshop document.
pub mod export_psd {
    use super::*;
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword="export-psd")]
    pub struct ExportPsd {}
    pub fn handle(_: &ExportPsd,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
}
