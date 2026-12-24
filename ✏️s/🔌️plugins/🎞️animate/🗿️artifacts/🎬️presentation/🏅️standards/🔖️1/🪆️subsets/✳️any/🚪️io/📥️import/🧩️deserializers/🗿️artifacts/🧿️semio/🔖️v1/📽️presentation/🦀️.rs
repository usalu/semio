//! 📽️ presentation <- `s.stdio.semio@v1/presentation`: the source figure from the `source` master (else the first picture),
//! one tile per slide in slide order. EMU frames become fractions of the 16:9 canvas.

use super::presentation_into_semio_presentation::{loss, source_kind_of_mime, SEMIO_PRESENTATION_DIALECT, SLIDE_HEIGHT_EMU, SLIDE_WIDTH_EMU, SOURCE_MASTER_ID};
use crate::{FigureTileDraft, FigureTileFrame, FigureTileSource, PresentationSnapshot};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, SlideFrame, SlidePictureImage, SlideShape};
use semio_framework_value::{ValueError, ValueRefusalKind};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_artifact_reference::Dialect;

fn unit_frame(frame: &SlideFrame) -> FigureTileFrame {
    FigureTileFrame { x: frame.origin.x / SLIDE_WIDTH_EMU, y: frame.origin.y / SLIDE_HEIGHT_EMU, width: frame.width / SLIDE_WIDTH_EMU, height: frame.height / SLIDE_HEIGHT_EMU }
}

fn whole_canvas() -> FigureTileFrame {
    FigureTileFrame { x: 0.0, y: 0.0, width: 1.0, height: 1.0 }
}

fn first_picture(shapes: &[SlideShape]) -> Option<(&SlideFrame, &SlidePictureImage)> {
    shapes.iter().find_map(|shape| match shape {
        SlideShape::Picture { frame, image } => Some((frame, image)),
        _ => None,
    })
}

fn source_of(image: &SlidePictureImage, frame: FigureTileFrame) -> FigureTileSource {
    let (src, kind) = match image.bytes.is_empty() {
        true => (image.asset_id.clone(), image.mime.clone()),
        false => (format!("data:{};base64,{}", image.mime, semio_framework_value::bytes::encode_base64(&image.bytes)), source_kind_of_mime(&image.mime)),
    };
    FigureTileSource { src, kind, frame, source_aspect: None, pdf_page: None }
}

fn paragraph_text(block: &DocBlock) -> Option<String> {
    match block {
        DocBlock::Paragraph { runs, .. } => Some(runs.iter().map(|run| run.text.as_str()).collect()),
        _ => None,
    }
}

pub struct SemioPresentationIntoPresentation;

impl Deserializer<PresentationSnapshot> for SemioPresentationIntoPresentation {
    const FROM: Dialect = SEMIO_PRESENTATION_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<PresentationSnapshot> {
        let invalid = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("presentation import expects a binary presentation snapshot".into())) };
        let hub = <SemioPresentationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("presentation import: {error}")))?;
        let mut diagnostics = Vec::new();
        let master = hub.masters.iter().find(|master| master.id == SOURCE_MASTER_ID).or_else(|| hub.masters.first()).and_then(|master| first_picture(&master.shapes));
        let source = match master.or_else(|| hub.slides.iter().find_map(|slide| first_picture(&slide.shapes))) {
            Some((frame, image)) => source_of(image, if master.is_some() { unit_frame(frame) } else { whole_canvas() }),
            None => {
                diagnostics.push(loss("presentation.import.no-figure", "the deck holds no picture; the source figure is left empty"));
                FigureTileSource { src: String::new(), kind: String::new(), frame: whole_canvas(), source_aspect: None, pdf_page: None }
            }
        };
        let mut used = std::collections::BTreeSet::new();
        let mut dropped_shapes = 0usize;
        let mut dropped_notes = 0usize;
        let mut other_pictures = 0usize;
        let mut tiles = Vec::with_capacity(hub.slides.len());
        for (index, slide) in hub.slides.iter().enumerate() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let picture = first_picture(&slide.shapes);
            dropped_shapes += slide.shapes.len() - usize::from(picture.is_some());
            other_pictures += usize::from(picture.is_some_and(|(_, image)| source_of(image, whole_canvas()).src != source.src));
            let crop = match picture {
                Some((frame, _)) => unit_frame(frame),
                None => {
                    diagnostics.push(loss("presentation.import.slide-without-picture", format!("slide {index} has no picture; its tile covers the whole canvas")));
                    whole_canvas()
                }
            };
            let name = slide.notes.first().and_then(paragraph_text);
            dropped_notes += slide.notes.len() - usize::from(name.is_some());
            let mut id = slide.id.clone();
            if id.is_empty() || used.contains(&id) {
                id = (index + 1..).map(|number| format!("slide-{number}")).find(|candidate| !used.contains(candidate)).unwrap_or_default();
                diagnostics.push(loss("presentation.import.slide-id", format!("slide {index} has no unique id and is named {id}")));
            }
            used.insert(id.clone());
            tiles.push(FigureTileDraft { id, name: name.unwrap_or_default(), crop });
        }
        if dropped_shapes > 0 {
            diagnostics.push(loss("presentation.import.shapes", format!("{dropped_shapes} further slide shapes are dropped")));
        }
        if other_pictures > 0 {
            diagnostics.push(loss("presentation.import.pictures", format!("{other_pictures} slides show another picture than the source figure")));
        }
        if dropped_notes > 0 {
            diagnostics.push(loss("presentation.import.notes", format!("{dropped_notes} further note blocks are dropped")));
        }
        if !hub.layouts.is_empty() || hub.masters.iter().any(|master| master.id != SOURCE_MASTER_ID) {
            diagnostics.push(loss("presentation.import.masters", "layouts and further masters are dropped"));
        }
        Ok(IoOutcome { value: crate::presentation_snapshot_with_tiles(&source, &tiles), diagnostics })
    }
}
