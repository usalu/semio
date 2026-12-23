//! 🔤️ Documents as plain text: one line per paragraph, table rows tab-separated, a form feed per page break.

use crate::{run_text, DocBlock, DocRun, LossKind, Losses, RunStyle, SemioDocumentSnapshot};
use semio_s_artifact_stdio_txt_schema::schema::snapshot::LineEnding;
use semio_s_artifact_stdio_txt_schema::TxtSnapshot;

const PAGE_BREAK: &str = "\u{c}";

fn note_runs(runs: &[DocRun], losses: &mut Losses) {
    for run in runs {
        if run.style.link.is_some() {
            losses.add(LossKind::LinkTargetDropped, "");
        }
        if run.style != (RunStyle { link: run.style.link.clone(), ..RunStyle::default() }) {
            losses.add(LossKind::FormattingDropped, "");
        }
    }
}

fn lines(blocks: &[DocBlock], out: &mut Vec<String>, losses: &mut Losses) {
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs, .. } => {
                note_runs(runs, losses);
                out.extend(run_text(runs).split('\n').map(str::to_string));
            }
            DocBlock::Heading { runs, .. } => {
                note_runs(runs, losses);
                losses.add(LossKind::FormattingDropped, "");
                out.extend(run_text(runs).split('\n').map(str::to_string));
            }
            DocBlock::List { items, .. } => {
                losses.add(LossKind::ListFlattened, "");
                items.iter().for_each(|item| lines(&item.blocks, out, losses));
            }
            DocBlock::Table { rows } => {
                losses.add(LossKind::LayoutDropped, "");
                for row in rows {
                    let cells: Vec<String> = row.cells.iter().map(|cell| {
                        let mut inner = Vec::new();
                        lines(&cell.blocks, &mut inner, losses);
                        inner.join(" ")
                    }).collect();
                    out.push(cells.join("\t"));
                }
            }
            DocBlock::Code { text, .. } => {
                losses.add(LossKind::FormattingDropped, "");
                out.extend(text.split('\n').map(str::to_string));
            }
            DocBlock::Quote { blocks } => {
                losses.add(LossKind::FormattingDropped, "");
                lines(blocks, out, losses);
            }
            DocBlock::Image { alt, .. } => {
                losses.add(LossKind::ImageDropped, "");
                out.push(alt.clone());
            }
            DocBlock::PageBreak => out.push(PAGE_BREAK.to_string()),
        }
    }
}

/// 📤️ The plain text snapshot of a document.
pub fn snapshot(document: &SemioDocumentSnapshot, losses: &mut Losses) -> TxtSnapshot {
    let mut out = Vec::new();
    lines(&document.blocks, &mut out, losses);
    if !document.styles.is_empty() {
        losses.add(LossKind::FormattingDropped, "styles");
    }
    TxtSnapshot { trailing_newline: !out.is_empty(), lines: out, line_ending: LineEnding::Lf, ..TxtSnapshot::default() }
}

pub(crate) fn write(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Vec<u8> {
    snapshot(document, losses).to_body().into_bytes()
}

/// 🔎️ The document of a plain text snapshot.
pub fn document(snapshot: &TxtSnapshot) -> SemioDocumentSnapshot {
    let blocks = snapshot.lines.iter().map(|line| match line.as_str() {
        PAGE_BREAK => DocBlock::PageBreak,
        _ => DocBlock::Paragraph { style_id: None, runs: if line.is_empty() { Vec::new() } else { vec![DocRun::plain(line.clone())] } },
    }).collect();
    SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }
}

pub(crate) fn read(body: &str) -> SemioDocumentSnapshot {
    document(&TxtSnapshot::from_body(body))
}
