//! 🧱️ The block trees of text boxes, cells and notes as flat slide paragraphs, and back.

use semio_s_artifact_stdio_exchange_table::{LossKind, Losses};
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::construction::deck::{DeckMarker, DeckParagraph, DeckRun};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocListItem, DocRun, RunStyle};

const CODE_FONT: &str = "Consolas";

/// 🧹️ Text with line breaks normalised and the characters no format holds replaced.
pub(crate) fn clean(text: &str, place: &str, losses: &mut Losses) -> String {
    let text = text.replace("\r\n", "\n");
    let unfit = |character: char| (character.is_control() && character != '\n' && character != '\t') || matches!(character, '\u{fffe}' | '\u{ffff}');
    if text.contains(unfit) {
        losses.add(LossKind::ControlCharacterReplaced, place);
    }
    text.replace(unfit, " ")
}

fn color(value: &str) -> Option<String> {
    let digits = value.strip_prefix('#').unwrap_or(value);
    (digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| digits.to_string())
}

fn run(source: &DocRun, place: &str, losses: &mut Losses) -> DeckRun {
    let style = &source.style;
    let color = style.color.as_deref().and_then(color);
    if style.color.is_some() && color.is_none() {
        losses.add(LossKind::FormattingDropped, place);
    }
    DeckRun {
        text: clean(&source.text, place, losses),
        bold: style.bold,
        italic: style.italic,
        underline: style.underline,
        size: style.size.filter(|size| size.is_finite() && *size > 0.0).map(|size| (size * 100.0).round() as u32),
        font: style.font.clone(),
        color,
        link: style.link.clone(),
    }
}

fn paragraph(marker: DeckMarker, level: u8, runs: &[DocRun], place: &str, losses: &mut Losses) -> DeckParagraph {
    DeckParagraph { level, marker, runs: runs.iter().map(|source| run(source, place, losses)).collect() }
}

fn literal(text: &str, font: Option<&str>, place: &str, losses: &mut Losses) -> DeckParagraph {
    let style = RunStyle { font: font.map(str::to_string), ..RunStyle::default() };
    paragraph(DeckMarker::Plain, 0, &[DocRun { text: text.to_string(), style }], place, losses)
}

fn plain_text(blocks: &[DocBlock]) -> String {
    let joined = |runs: &[DocRun]| runs.iter().map(|run| run.text.as_str()).collect::<String>();
    blocks
        .iter()
        .map(|block| match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => joined(runs),
            DocBlock::List { items, .. } => items.iter().map(|item| plain_text(&item.blocks)).collect::<Vec<_>>().join("\n"),
            DocBlock::Table { rows } => rows.iter().map(|row| row.cells.iter().map(|cell| plain_text(&cell.blocks)).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n"),
            DocBlock::Code { text, .. } => text.clone(),
            DocBlock::Quote { blocks } => plain_text(blocks),
            DocBlock::Image { alt, .. } => alt.clone(),
            DocBlock::PageBreak => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn list(ordered: bool, items: &[DocListItem], level: u8, place: &str, losses: &mut Losses, out: &mut Vec<DeckParagraph>) {
    let marker = if ordered { DeckMarker::Number } else { DeckMarker::Bullet };
    for item in items {
        if !matches!(item.blocks.first(), Some(DocBlock::Paragraph { .. } | DocBlock::Heading { .. } | DocBlock::Code { .. })) {
            out.push(DeckParagraph { level, marker, runs: Vec::new() });
        }
        for (position, block) in item.blocks.iter().enumerate() {
            if let DocBlock::List { ordered, items } = block {
                list(*ordered, items, level.saturating_add(1), place, losses, out);
                continue;
            }
            let start = out.len();
            blocks(std::slice::from_ref(block), place, losses, out);
            for (offset, paragraph) in out[start..].iter_mut().enumerate() {
                paragraph.level = level;
                paragraph.marker = if position == 0 && offset == 0 { marker } else { DeckMarker::Continuation };
            }
        }
    }
}

/// 📤️ Appends the paragraphs of `source`, reporting what flat paragraphs cannot hold.
pub(crate) fn blocks(source: &[DocBlock], place: &str, losses: &mut Losses, out: &mut Vec<DeckParagraph>) {
    let mut previous_list = None;
    for block in source {
        let current_list = match block {
            DocBlock::List { ordered, .. } => Some(*ordered),
            _ => None,
        };
        if current_list.is_some() && current_list == previous_list {
            losses.add(LossKind::ListFlattened, place);
        }
        previous_list = current_list;
        match block {
            DocBlock::Paragraph { style_id, runs } => {
                if style_id.is_some() {
                    losses.add(LossKind::FormattingDropped, place);
                }
                out.push(paragraph(DeckMarker::Plain, 0, runs, place, losses));
            }
            DocBlock::Heading { runs, .. } => {
                losses.add(LossKind::FormattingDropped, place);
                let mut heading = paragraph(DeckMarker::Plain, 0, runs, place, losses);
                heading.runs.iter_mut().for_each(|run| run.bold = true);
                out.push(heading);
            }
            DocBlock::List { ordered, items } => list(*ordered, items, 0, place, losses, out),
            DocBlock::Code { text, .. } => {
                losses.add(LossKind::FormattingDropped, place);
                out.extend(text.lines().map(|line| literal(line, Some(CODE_FONT), place, losses)).collect::<Vec<_>>());
            }
            DocBlock::Quote { blocks: quoted } => {
                losses.add(LossKind::FormattingDropped, place);
                blocks(quoted, place, losses, out);
            }
            DocBlock::Table { .. } => {
                losses.add(LossKind::UnsupportedBlock, place);
                for line in plain_text(std::slice::from_ref(block)).lines() {
                    out.push(literal(line, None, place, losses));
                }
            }
            DocBlock::Image { alt, .. } => {
                losses.add(LossKind::ImageDropped, place);
                out.push(literal(alt, None, place, losses));
            }
            DocBlock::PageBreak => losses.add(LossKind::PageBreakDropped, place),
        }
    }
}

/// 📤️ The paragraphs of `source`.
pub(crate) fn of(source: &[DocBlock], place: &str, losses: &mut Losses) -> Vec<DeckParagraph> {
    let mut out = Vec::new();
    blocks(source, place, losses, &mut out);
    out
}

/// 📥️ The document run of a slide run.
pub(crate) fn doc_run(source: &DeckRun) -> DocRun {
    DocRun {
        text: source.text.clone(),
        style: RunStyle { bold: source.bold, italic: source.italic, underline: source.underline, size: source.size.map(|size| f64::from(size) / 100.0), font: source.font.clone(), color: source.color.as_ref().map(|color| format!("#{color}")), link: source.link.clone() },
    }
}

fn block_of(source: &DeckParagraph) -> DocBlock {
    DocBlock::Paragraph { style_id: None, runs: source.runs.iter().map(doc_run).collect() }
}

fn list_of(source: &[DeckParagraph]) -> (DocBlock, usize) {
    let (level, ordered) = (source[0].level, source[0].marker == DeckMarker::Number);
    let mut items: Vec<DocListItem> = Vec::new();
    let mut used = 0;
    while let Some(next) = source.get(used) {
        if next.marker == DeckMarker::Plain || next.level < level {
            break;
        }
        match next.marker {
            DeckMarker::Bullet | DeckMarker::Number if next.level > level => {
                let (nested, taken) = list_of(&source[used..]);
                if let Some(item) = items.last_mut() {
                    item.blocks.push(nested);
                }
                used += taken;
                continue;
            }
            DeckMarker::Continuation => {
                if let Some(item) = items.last_mut() {
                    item.blocks.push(block_of(next));
                }
            }
            _ if (next.marker == DeckMarker::Number) != ordered => break,
            _ => items.push(DocListItem { blocks: vec![block_of(next)] }),
        }
        used += 1;
    }
    (DocBlock::List { ordered, items }, used)
}

/// 📥️ The block tree of flat paragraphs: bulleted and numbered runs become nested lists.
pub(crate) fn tree(source: &[DeckParagraph]) -> Vec<DocBlock> {
    let mut out = Vec::new();
    let mut index = 0;
    while let Some(next) = source.get(index) {
        if matches!(next.marker, DeckMarker::Bullet | DeckMarker::Number) {
            let (list, used) = list_of(&source[index..]);
            out.push(list);
            index += used;
        } else {
            out.push(block_of(next));
            index += 1;
        }
    }
    out
}
