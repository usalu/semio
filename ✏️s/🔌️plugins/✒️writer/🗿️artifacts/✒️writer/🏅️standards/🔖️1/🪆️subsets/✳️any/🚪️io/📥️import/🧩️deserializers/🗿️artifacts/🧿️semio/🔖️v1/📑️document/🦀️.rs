//! 📥️ Deserializes `WriterSnapshot` from `s.stdio.semio@v1/document`: a lone code block is taken verbatim, any other block tree becomes Markdown text.

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::semio::v1::document::{doc_runs, styled_runs, SEMIO_DOCUMENT_DIALECT};
use crate::standards::v1::subsets::any::io::rich_text::{normalize_runs, packed, refused, render_markdown, write_inlines, Losses, MarkedRun};
use crate::{writer_snapshot_with_text, WriterSnapshot, WRITER_DOCUMENT_SCHEMA};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_stdio_md::schema::snapshot::{MdBlock, MdInline};
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun, DocTableRow, SemioDocumentSnapshot};

fn marked_runs(runs: &[DocRun], losses: &mut Losses) -> Vec<MarkedRun> {
    runs.iter()
        .map(|run| {
            if run.style.underline {
                losses.note("writer.io.underline-dropped", "Markdown has no underline.");
            }
            if run.style.size.is_some() {
                losses.note("writer.io.font-size-dropped", "Markdown has no font size.");
            }
            if run.style.font.is_some() {
                losses.note("writer.io.font-dropped", "Markdown has no font family.");
            }
            if run.style.color.is_some() {
                losses.note("writer.io.color-dropped", "Markdown has no text color.");
            }
            MarkedRun { text: run.text.clone(), bold: run.style.bold, italic: run.style.italic, code: false, link: run.style.link.clone() }
        })
        .collect()
}

/// 🔎️ Spells a text block and reports when reading it back would not yield the same runs.
fn text_block(level: Option<u8>, runs: &[DocRun], losses: &mut Losses) -> MdBlock {
    let marked = marked_runs(runs, losses);
    let inlines = write_inlines(&marked);
    let block = match level {
        Some(level) => MdBlock::Heading { level, inlines },
        None => MdBlock::Paragraph { inlines },
    };
    let read = MdSnapshot::from_text(&render_markdown(vec![block.clone()])).blocks;
    let read_inlines = match (level, read.as_slice()) {
        (Some(level), [MdBlock::Heading { level: found, inlines }]) if *found == level => Some(inlines),
        (None, [MdBlock::Paragraph { inlines }]) => Some(inlines),
        _ => None,
    };
    let mut ignored = Losses::default();
    let expected = styled_runs(normalize_runs(&marked), &mut ignored);
    if read_inlines.map(|inlines| doc_runs(inlines, &mut ignored)) != Some(expected) {
        losses.note("writer.io.markdown-literal-reinterpreted", "Some literal characters or spaces read as Markdown syntax in the Writer text.");
    }
    block
}

fn plain_text(blocks: &[DocBlock]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for block in blocks {
        parts.push(match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs.iter().map(|run| run.text.as_str()).collect(),
            DocBlock::List { items, .. } => items.iter().map(|item| plain_text(&item.blocks)).collect::<Vec<_>>().join(" "),
            DocBlock::Table { rows } => rows.iter().flat_map(|row| row.cells.iter().map(|cell| plain_text(&cell.blocks))).collect::<Vec<_>>().join(" "),
            DocBlock::Code { text, .. } => text.clone(),
            DocBlock::Quote { blocks } => plain_text(blocks),
            DocBlock::Image { alt, .. } => alt.clone(),
            DocBlock::PageBreak => String::new(),
        });
    }
    parts.join(" ").replace('\n', " ")
}

fn table_block(rows: &[DocTableRow], losses: &mut Losses) -> MdBlock {
    losses.note("writer.io.table-structure-not-restored", "The table is spelled as a pipe table, which the CommonMark codec reads back as a paragraph.");
    let mut inlines = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            inlines.push(MdInline::SoftBreak);
        }
        inlines.push(MdInline::Text { text: "|".into() });
        for cell in &row.cells {
            inlines.push(MdInline::Text { text: " ".into() });
            match cell.blocks.as_slice() {
                [DocBlock::Paragraph { runs, .. }] => inlines.extend(write_inlines(&marked_runs(runs, losses))),
                blocks => {
                    losses.note("writer.io.table-cell-flattened", "Table cell blocks are flattened to one line of text.");
                    inlines.push(MdInline::Text { text: plain_text(blocks) });
                }
            }
            inlines.push(MdInline::Text { text: " |".into() });
        }
        if index == 0 {
            inlines.push(MdInline::SoftBreak);
            inlines.push(MdInline::Text { text: format!("|{}", " --- |".repeat(row.cells.len())) });
        }
    }
    MdBlock::Paragraph { inlines }
}

fn markdown_block(block: &DocBlock, losses: &mut Losses) -> Option<MdBlock> {
    let styled = matches!(block, DocBlock::Paragraph { style_id: Some(_), .. } | DocBlock::Heading { style_id: Some(_), .. });
    if styled {
        losses.note("writer.io.style-reference-dropped", "Markdown has no named paragraph styles.");
    }
    Some(match block {
        DocBlock::Paragraph { runs, .. } => {
            if runs.iter().all(|run| run.text.is_empty()) {
                losses.note("writer.io.empty-block-dropped", "Markdown cannot hold an empty block.");
                return None;
            }
            text_block(None, runs, losses)
        }
        DocBlock::Heading { level, runs, .. } => {
            if !(1..=6).contains(level) {
                losses.note("writer.io.heading-level-clamped", "Markdown headings have levels 1 to 6.");
            }
            text_block(Some((*level).clamp(1, 6)), runs, losses)
        }
        DocBlock::List { ordered, items } => {
            let items = items
                .iter()
                .map(|item| {
                    if item.blocks.is_empty() {
                        losses.note("writer.io.empty-block-dropped", "Markdown cannot hold an empty block.");
                    }
                    if item.blocks.windows(2).any(|pair| matches!(pair, [DocBlock::Paragraph { .. }, DocBlock::Paragraph { .. }])) {
                        losses.note("writer.io.list-item-paragraphs-merged", "Paragraphs of one list item read back as one.");
                    }
                    markdown_blocks(&item.blocks, losses)
                })
                .collect();
            MdBlock::List { ordered: *ordered, start: None, tight: true, items }
        }
        DocBlock::Table { rows } => table_block(rows, losses),
        DocBlock::Code { language, text } => {
            if text.ends_with('\n') || text.lines().any(|line| line.trim_start().starts_with("```")) {
                losses.note("writer.io.markdown-literal-reinterpreted", "Some literal characters or spaces read as Markdown syntax in the Writer text.");
            }
            MdBlock::CodeBlock { info: language.clone(), literal: text.clone() }
        }
        DocBlock::Quote { blocks } => MdBlock::BlockQuote { blocks: markdown_blocks(blocks, losses) },
        DocBlock::Image { image_id, alt, width, height } => {
            losses.note("writer.io.image-data-dropped", "Writer text keeps only the image reference and its alternative text.");
            if width.is_some() || height.is_some() {
                losses.note("writer.io.image-size-dropped", "Markdown images have no size.");
            }
            MdBlock::Paragraph { inlines: vec![MdInline::Image { alt: alt.clone(), url: image_id.clone(), title: None }] }
        }
        DocBlock::PageBreak => {
            losses.note("writer.io.page-break-as-rule", "A page break is spelled as a horizontal rule.");
            MdBlock::ThematicBreak
        }
    })
}

fn markdown_blocks(blocks: &[DocBlock], losses: &mut Losses) -> Vec<MdBlock> {
    if blocks.windows(2).any(|pair| matches!(pair, [DocBlock::List { ordered: a, .. }, DocBlock::List { ordered: b, .. }] if a == b)) {
        losses.note("writer.io.adjacent-lists-merged", "Neighbouring lists of one kind read back as one list.");
    }
    blocks.iter().filter_map(|block| markdown_block(block, losses)).collect()
}

/// 🗒️ The smallest Writer document holding a block tree.
pub fn document_writer(document: &SemioDocumentSnapshot, losses: &mut Losses) -> WriterSnapshot {
    let verbatim = match (document.styles.is_empty() && document.images.is_empty(), document.blocks.as_slice()) {
        (true, []) => Some((String::new(), String::from("plaintext"))),
        (true, [DocBlock::Code { language, text }]) if language.as_deref() != Some("markdown") => Some((text.clone(), language.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| "plaintext".into()))),
        _ => None,
    };
    let (text, language_id) = verbatim.unwrap_or_else(|| {
        if !document.styles.is_empty() {
            losses.note("writer.io.styles-dropped", "Markdown has no named style definitions.");
        }
        if !document.images.is_empty() {
            losses.note("writer.io.image-data-dropped", "Writer text keeps only the image reference and its alternative text.");
        }
        (render_markdown(markdown_blocks(&document.blocks, losses)), "markdown".into())
    });
    writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, "document-import", &language_id, "writer://document-import", &text)
}

//#region 🔖️Deserializer
pub struct SemioDocumentIntoWriter;
impl Deserializer<WriterSnapshot> for SemioDocumentIntoWriter {
    const FROM: Dialect = SEMIO_DOCUMENT_DIALECT;
    /// 🪧️ Lossy: Writer text holds only what Markdown can spell.
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<WriterSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let bytes = packed(payload, "SemioDocumentIntoWriter")?;
        let document = <SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(format!("SemioDocumentIntoWriter: {error}")))?;
        let mut losses = Losses::default();
        let value = document_writer(&document, &mut losses);
        Ok(IoOutcome { value, diagnostics: losses.into_diagnostics() })
    }
}
//#endregion 🔖️Deserializer
