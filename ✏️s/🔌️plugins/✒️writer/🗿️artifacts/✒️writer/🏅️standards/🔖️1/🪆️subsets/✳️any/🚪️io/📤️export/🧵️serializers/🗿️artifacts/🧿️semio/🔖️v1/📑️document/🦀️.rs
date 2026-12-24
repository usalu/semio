//! 📤️ Serializes `WriterSnapshot` into `s.stdio.semio@v1/document`: Markdown text becomes the block tree, any other language one code block.

use crate::standards::v1::subsets::any::io::rich_text::{read_inlines, Losses, MarkedRun};
use crate::{writer_text, WriterSnapshot};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_stdio_md::schema::snapshot::{MdBlock, MdInline};
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocListItem, DocRun, RunStyle, SemioDocumentSnapshot};

pub const SEMIO_DOCUMENT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

/// ✍️ Markdown inlines as document runs.
pub fn doc_runs(inlines: &[MdInline], losses: &mut Losses) -> Vec<DocRun> {
    let mut runs = Vec::new();
    read_inlines(inlines, &MarkedRun::default(), " ", &mut runs, losses);
    styled_runs(runs, losses)
}

/// 🎨️ Marked runs as document runs, equal neighbours joined.
pub fn styled_runs(runs: Vec<MarkedRun>, losses: &mut Losses) -> Vec<DocRun> {
    let mut out: Vec<DocRun> = Vec::new();
    for run in runs {
        if run.code {
            losses.note("writer.io.code-mark-dropped", "Document runs have no inline code mark.");
        }
        let style = RunStyle { bold: run.bold, italic: run.italic, link: run.link, ..RunStyle::default() };
        match out.last_mut() {
            Some(last) if last.style == style => last.text.push_str(&run.text),
            _ => out.push(DocRun { text: run.text, style }),
        }
    }
    out
}

fn doc_block(block: &MdBlock, losses: &mut Losses) -> Option<DocBlock> {
    Some(match block {
        MdBlock::Heading { level, inlines } => DocBlock::Heading { level: *level, style_id: None, runs: doc_runs(inlines, losses) },
        MdBlock::Paragraph { inlines } => DocBlock::Paragraph { style_id: None, runs: doc_runs(inlines, losses) },
        MdBlock::List { ordered, start, items, .. } => {
            if *ordered && start.unwrap_or(1) != 1 {
                losses.note("writer.io.list-start-dropped", "Document lists have no start number.");
            }
            DocBlock::List { ordered: *ordered, items: items.iter().map(|blocks| DocListItem { blocks: doc_blocks(blocks, losses) }).collect() }
        }
        MdBlock::CodeBlock { info, literal } => DocBlock::Code { language: info.clone(), text: literal.clone() },
        MdBlock::BlockQuote { blocks } => DocBlock::Quote { blocks: doc_blocks(blocks, losses) },
        MdBlock::ThematicBreak => {
            losses.note("writer.io.thematic-break-dropped", "Documents have no horizontal rule.");
            return None;
        }
        MdBlock::HtmlBlock { raw } => {
            losses.note("writer.io.html-as-text", "Raw HTML is kept as literal text.");
            DocBlock::paragraph(raw.clone())
        }
    })
}

/// 🧱️ Markdown blocks as document blocks.
pub fn doc_blocks(blocks: &[MdBlock], losses: &mut Losses) -> Vec<DocBlock> {
    blocks.iter().filter_map(|block| doc_block(block, losses)).collect()
}

/// 📑️ The document a Writer snapshot stands for.
pub fn writer_document(from: &WriterSnapshot, losses: &mut Losses) -> SemioDocumentSnapshot {
    losses.identity();
    let text = writer_text(from);
    if from.language_id == "markdown" {
        SemioDocumentSnapshot { blocks: doc_blocks(&MdSnapshot::from_text(&text).blocks, losses), ..SemioDocumentSnapshot::default() }
    } else {
        semio_s_artifact_writer_writer_schema::document_snapshot_from_text(&text, &from.language_id)
    }
}

//#region 🔖️Serializer
pub struct WriterIntoSemioDocument;
impl Serializer<WriterSnapshot> for WriterIntoSemioDocument {
    const INTO: Dialect = SEMIO_DOCUMENT_DIALECT;
    /// 🪧️ Lossy: a document carries no Writer identity.
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &WriterSnapshot, _: &ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let mut losses = Losses::default();
        let document = writer_document(from, &mut losses);
        Ok(IoOutcome { value: IoPayload::Binary(<SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&document)), diagnostics: losses.into_diagnostics() })
    }
}
//#endregion 🔖️Serializer
