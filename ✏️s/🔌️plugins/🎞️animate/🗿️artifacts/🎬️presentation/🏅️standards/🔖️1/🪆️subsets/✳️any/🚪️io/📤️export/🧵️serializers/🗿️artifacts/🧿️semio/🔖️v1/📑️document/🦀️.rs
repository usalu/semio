//! 📑️ presentation -> `s.stdio.semio@v1/document`: one page per tile in tile order, headed by the tile name over the source figure.

use super::presentation_into_semio_presentation::{embedded_source, loss, source_losses, SOURCE_MASTER_ID};
use crate::PresentationSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocImage, DocRun, SemioDocumentSnapshot, STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA};
use {semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_DOCUMENT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

pub struct PresentationIntoSemioDocument;

impl Serializer<PresentationSnapshot> for PresentationIntoSemioDocument {
    const INTO: Dialect = SEMIO_DOCUMENT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &PresentationSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut diagnostics = Vec::new();
        source_losses(&from.source, &mut diagnostics);
        diagnostics.push(loss("presentation.export.frame", "the document has no placement; the source frame and the tile rectangles are dropped"));
        let images = match embedded_source(&from.source.src) {
            Some((mime, bytes)) => vec![DocImage { id: SOURCE_MASTER_ID.into(), mime, bytes }],
            None => {
                diagnostics.push(loss("presentation.export.source-not-embedded", format!("source {:?} is referenced by URL; no pixels are embedded", from.source.src)));
                Vec::new()
            }
        };
        let figure = |alt: &str| match images.is_empty() {
            true => DocBlock::paragraph(from.source.src.clone()),
            false => DocBlock::Image { image_id: SOURCE_MASTER_ID.into(), alt: alt.into(), width: None, height: None },
        };
        let mut blocks = Vec::new();
        for (index, tile) in from.tiles.iter().enumerate() {
            control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
            if index > 0 {
                blocks.push(DocBlock::PageBreak);
            }
            blocks.push(DocBlock::Heading { level: 1, style_id: None, runs: vec![DocRun::plain(tile.name.clone())] });
            blocks.push(figure(&tile.name));
        }
        if from.tiles.is_empty() {
            blocks.push(figure(""));
        }
        let hub = SemioDocumentSnapshot { schema: STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA.into(), styles: Vec::new(), images, blocks };
        Ok(IoOutcome { value: IoPayload::Binary(<SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&hub)), diagnostics })
    }
}
