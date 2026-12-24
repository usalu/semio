//! 📽️ presentation -> `s.stdio.semio@v1/presentation`: a master holding the whole source figure, one slide per tile in tile order.
//! The artifact's frames are fractions of a 16:9 canvas with a top-left origin and y down; hub frames are EMU.

use crate::{FigureTileFrame, FigureTileSource, PresentationSnapshot};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, Slide, SlideFrame, SlideMaster, SlidePictureImage, SlideShape, STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA};
use {semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_PRESENTATION_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("presentation") };
/// 📏️ Width of the 16:9 slide canvas the unit frame spans, in EMU.
pub const SLIDE_WIDTH_EMU: f64 = 12_192_000.0;
/// 📏️ Height of the 16:9 slide canvas the unit frame spans, in EMU.
pub const SLIDE_HEIGHT_EMU: f64 = 6_858_000.0;
/// 🖼️ Master id of the whole source figure.
pub const SOURCE_MASTER_ID: &str = "source";

/// ⚠️ A typed loss of one kind of information.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

fn hub_frame(frame: &FigureTileFrame) -> SlideFrame {
    SlideFrame { origin: SemioPoint2 { x: frame.x * SLIDE_WIDTH_EMU, y: frame.y * SLIDE_HEIGHT_EMU }, width: frame.width * SLIDE_WIDTH_EMU, height: frame.height * SLIDE_HEIGHT_EMU }
}

/// 🖼️ The media type and bytes of a base64 `data:` URL.
pub fn embedded_source(src: &str) -> Option<(String, Vec<u8>)> {
    let (mime, payload) = src.strip_prefix("data:")?.split_once(";base64,")?;
    Some((mime.to_string(), semio_framework_value::bytes::decode_base64(payload).ok()?))
}

/// 🏷️ The artifact's source kind for an embedded media type.
pub fn source_kind_of_mime(mime: &str) -> String {
    match mime {
        "application/pdf" => "pdf".into(),
        mime if mime.starts_with("image/") => "image".into(),
        mime => mime.into(),
    }
}

/// 📤️ The hub image of the source figure, embedded when the source is a `data:` URL.
pub fn source_image(source: &FigureTileSource, diagnostics: &mut Vec<Diagnostic>) -> SlidePictureImage {
    match embedded_source(&source.src) {
        Some((mime, bytes)) => {
            if source.kind != source_kind_of_mime(&mime) {
                diagnostics.push(loss("presentation.export.source-kind", format!("source kind {:?} is replaced by the embedded media type {mime}", source.kind)));
            }
            SlidePictureImage { asset_id: SOURCE_MASTER_ID.into(), mime, bytes }
        }
        None => {
            diagnostics.push(loss("presentation.export.source-not-embedded", format!("source {:?} is referenced by URL; no pixels are embedded", source.src)));
            SlidePictureImage { asset_id: source.src.clone(), mime: source.kind.clone(), bytes: Vec::new() }
        }
    }
}

/// 🚿️ Reports the source facts no hub dialect of this artifact carries.
pub fn source_losses(source: &FigureTileSource, diagnostics: &mut Vec<Diagnostic>) {
    if let Some(aspect) = source.source_aspect {
        diagnostics.push(loss("presentation.export.source-aspect", format!("source aspect {aspect} has no slot and is dropped")));
    }
    if let Some(page) = source.pdf_page {
        diagnostics.push(loss("presentation.export.source-page", format!("source page {page} has no slot and is dropped")));
    }
}

pub struct PresentationIntoSemioPresentation;

impl Serializer<PresentationSnapshot> for PresentationIntoSemioPresentation {
    const INTO: Dialect = SEMIO_PRESENTATION_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PresentationSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut diagnostics = Vec::new();
        source_losses(&from.source, &mut diagnostics);
        let image = source_image(&from.source, &mut diagnostics);
        if !from.tiles.is_empty() {
            diagnostics.push(loss("presentation.export.crop", "a slide picture places the whole source in the tile's rectangle; the hub has no source crop"));
        }
        let master = SlideMaster { id: SOURCE_MASTER_ID.into(), shapes: vec![SlideShape::Picture { frame: hub_frame(&from.source.frame), image: image.clone() }] };
        let mut slides = Vec::with_capacity(from.tiles.len());
        for tile in &from.tiles {
            control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
            slides.push(Slide { id: tile.id.clone(), layout_id: None, shapes: vec![SlideShape::Picture { frame: hub_frame(&tile.crop), image: image.clone() }], notes: vec![DocBlock::paragraph(tile.name.clone())] });
        }
        let hub = SemioPresentationSnapshot { schema: STDIO_SEMIOPRESENTATION_DOCUMENT_SCHEMA.into(), masters: vec![master], layouts: Vec::new(), slides };
        Ok(IoOutcome { value: IoPayload::Binary(<SemioPresentationSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&hub)), diagnostics })
    }
}
