//! 📝️ Decks as CommonMark through the stdio md codec: one section per slide, separated by thematic breaks.

use crate::{deck_of, place, DocBlock, DocListItem, DocRun, RunStyle, SemioPoint2, SemioPresentationSnapshot, Slide, SlideFrame, SlidePictureImage, SlideShape, SlideTableCell, SlideTableRow};
use semio_framework_io_base64::{base64_standard_decode, base64_standard_encode};
use semio_s_artifact_stdio_exchange_table::{LossKind, Losses};
use semio_s_artifact_stdio_md::schema::snapshot::{MdBlock, MdInline};
use semio_s_artifact_stdio_md::standards::v_commonmark::subsets::any::io::export::serializers::{render_gfm_table, render_markdown_blocks};
use semio_s_artifact_stdio_md::standards::v_commonmark::subsets::any::io::import::deserializers::{parse_gfm_table, parse_markdown_blocks};

const NOTES_MARKER: &str = "<!-- notes -->";
const EMPTY_MARKER: &str = "<!-- slide -->";
const TITLE_FRAME: [f64; 4] = [838_200.0, 365_125.0, 10_515_600.0, 1_325_563.0];
const BODY_FRAME: [f64; 4] = [838_200.0, 1_825_625.0, 10_515_600.0, 4_351_338.0];

fn same_style(left: &RunStyle, right: &RunStyle) -> bool {
    (left.bold, left.italic, &left.link) == (right.bold, right.italic, &right.link)
}

fn inlines(runs: &[DocRun], single_line: bool, place: &str, losses: &mut Losses) -> Vec<MdInline> {
    let mut merged: Vec<DocRun> = Vec::new();
    for run in runs {
        if run.style.underline || run.style.size.is_some() || run.style.font.is_some() || run.style.color.is_some() {
            losses.add(LossKind::FormattingDropped, place);
        }
        match merged.last_mut().filter(|last| same_style(&last.style, &run.style)) {
            Some(last) => last.text.push_str(&run.text),
            None => merged.push(run.clone()),
        }
    }
    let mut out = Vec::new();
    for run in merged {
        for (index, raw) in run.text.split('\n').enumerate() {
            if index > 0 {
                if single_line {
                    losses.add(LossKind::ControlCharacterReplaced, place);
                    out.push(MdInline::Text { text: " ".into() });
                } else {
                    out.push(MdInline::HardBreak);
                }
            }
            let inner = raw.trim();
            if inner.is_empty() || !(run.style.bold || run.style.italic || run.style.link.is_some()) {
                out.push(MdInline::Text { text: raw.into() });
                continue;
            }
            let start = raw.len() - raw.trim_start().len();
            let mut node = MdInline::Text { text: inner.into() };
            if run.style.italic {
                node = MdInline::Emphasis { inlines: vec![node] };
            }
            if run.style.bold {
                node = MdInline::Strong { inlines: vec![node] };
            }
            if let Some(url) = &run.style.link {
                node = MdInline::Link { text: vec![node], url: url.clone(), title: None };
            }
            out.push(MdInline::Text { text: raw[..start].into() });
            out.push(node);
            out.push(MdInline::Text { text: raw[start + inner.len()..].into() });
        }
    }
    out.retain(|inline| !matches!(inline, MdInline::Text { text } if text.is_empty()));
    let mut line_start = true;
    for inline in &mut out {
        match inline {
            MdInline::Text { text } if line_start => {
                let trimmed = text.trim_start();
                if trimmed.len() != text.len() {
                    losses.add(LossKind::FormattingDropped, place);
                }
                *text = trimmed.to_string();
                line_start = false;
            }
            MdInline::HardBreak => line_start = true,
            _ => line_start = false,
        }
    }
    out
}

fn cell_inlines(blocks: &[DocBlock], place: &str, losses: &mut Losses) -> Vec<MdInline> {
    let mut runs = Vec::new();
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs: next, .. } => {
                if !runs.is_empty() {
                    losses.add(LossKind::ControlCharacterReplaced, place);
                    runs.push(DocRun::plain(" "));
                }
                runs.extend(next.iter().cloned());
            }
            _ => losses.add(LossKind::UnsupportedBlock, place),
        }
    }
    inlines(&runs, true, place, losses)
}

/// 🧮️ A table as the GFM source the md codec keeps verbatim.
fn table(rows: &[SlideTableRow], place: &str, losses: &mut Losses) -> Option<MdBlock> {
    if rows.iter().all(|row| row.cells.is_empty()) {
        return None;
    }
    let cells: Vec<Vec<Vec<MdInline>>> = rows.iter().map(|row| row.cells.iter().map(|cell| cell_inlines(&cell.blocks, place, losses)).collect()).collect();
    Some(MdBlock::HtmlBlock { raw: render_gfm_table(&cells) })
}

fn blocks(source: &[DocBlock], place: &str, losses: &mut Losses) -> Vec<MdBlock> {
    let mut out = Vec::new();
    for block in source {
        match block {
            DocBlock::Paragraph { style_id, runs } => {
                if style_id.is_some() {
                    losses.add(LossKind::FormattingDropped, place);
                }
                out.push(MdBlock::Paragraph { inlines: inlines(runs, false, place, losses) });
            }
            DocBlock::Heading { level, style_id, runs } => {
                if style_id.is_some() || *level < 2 {
                    losses.add(LossKind::FormattingDropped, place);
                }
                out.push(MdBlock::Heading { level: (*level).clamp(2, 6), inlines: inlines(runs, true, place, losses) });
            }
            DocBlock::List { ordered, items } => out.push(MdBlock::List { ordered: *ordered, start: None, tight: true, items: items.iter().map(|item| blocks(&item.blocks, place, losses)).collect() }),
            DocBlock::Code { language, text } => out.push(MdBlock::CodeBlock { info: language.clone(), literal: text.clone() }),
            DocBlock::Quote { blocks: quoted } => out.push(MdBlock::BlockQuote { blocks: blocks(quoted, place, losses) }),
            DocBlock::Table { rows } => {
                let rows: Vec<SlideTableRow> = rows.iter().map(|row| SlideTableRow { cells: row.cells.iter().map(|cell| SlideTableCell { blocks: cell.blocks.clone() }).collect() }).collect();
                match table(&rows, place, losses) {
                    Some(block) => out.push(block),
                    None => losses.add(LossKind::UnsupportedBlock, place),
                }
            }
            DocBlock::Image { alt, .. } => {
                losses.add(LossKind::ImageDropped, place);
                out.push(MdBlock::Paragraph { inlines: vec![MdInline::Text { text: alt.clone() }] });
            }
            DocBlock::PageBreak => losses.add(LossKind::PageBreakDropped, place),
        }
    }
    out
}

fn title_of(shape: &SlideShape) -> Option<&[DocRun]> {
    match shape {
        SlideShape::TextBox { blocks, .. } => match blocks.as_slice() {
            [DocBlock::Heading { level: 1, runs, .. }] => Some(runs),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn write(deck: &SemioPresentationSnapshot, losses: &mut Losses) -> Vec<u8> {
    let mut out = Vec::new();
    for (index, slide) in deck.slides.iter().enumerate() {
        let place = place(index);
        if index > 0 {
            out.push(MdBlock::ThematicBreak);
        }
        let start = out.len();
        if slide.layout_id.is_some() || !slide.shapes.is_empty() {
            losses.add(LossKind::LayoutDropped, &place);
        }
        let title = slide.shapes.iter().position(|shape| title_of(shape).is_some());
        if let Some(runs) = title.and_then(|position| title_of(&slide.shapes[position])) {
            out.push(MdBlock::Heading { level: 1, inlines: inlines(runs, true, &place, losses) });
        }
        for (position, shape) in slide.shapes.iter().enumerate() {
            if Some(position) == title {
                continue;
            }
            match shape {
                SlideShape::TextBox { blocks: source, .. } => out.extend(blocks(source, &place, losses)),
                SlideShape::Picture { image, .. } if image.bytes.is_empty() => losses.add(LossKind::ImageDropped, &place),
                SlideShape::Picture { image, .. } => out.push(MdBlock::Paragraph { inlines: vec![MdInline::Image { alt: image.asset_id.replace(['[', ']'], ""), url: format!("data:{};base64,{}", image.mime, base64_standard_encode(&image.bytes)), title: None }] }),
                SlideShape::Table { rows, .. } => match table(rows, &place, losses) {
                    Some(block) => out.push(block),
                    None => losses.add(LossKind::UnsupportedBlock, &place),
                },
                SlideShape::Placeholder { .. } => losses.add(LossKind::LayoutDropped, &place),
            }
        }
        if !slide.notes.is_empty() {
            out.push(MdBlock::HtmlBlock { raw: NOTES_MARKER.into() });
            out.extend(blocks(&slide.notes, &place, losses));
        }
        if out.len() == start {
            out.push(MdBlock::HtmlBlock { raw: EMPTY_MARKER.into() });
        }
    }
    let mut text = render_markdown_blocks(&out);
    if !text.is_empty() {
        text.push('\n');
    }
    text.into_bytes()
}

fn push_run(runs: &mut Vec<DocRun>, text: &str, style: &RunStyle) {
    match runs.last_mut().filter(|last| last.style == *style) {
        Some(last) => last.text.push_str(text),
        None => runs.push(DocRun { text: text.to_string(), style: style.clone() }),
    }
}

fn runs_of(source: &[MdInline], style: &RunStyle, place: &str, losses: &mut Losses, runs: &mut Vec<DocRun>) {
    for inline in source {
        match inline {
            MdInline::Text { text } => push_run(runs, text, style),
            MdInline::Strong { inlines } => runs_of(inlines, &RunStyle { bold: true, ..style.clone() }, place, losses, runs),
            MdInline::Emphasis { inlines } => runs_of(inlines, &RunStyle { italic: true, ..style.clone() }, place, losses, runs),
            MdInline::Link { text, url, .. } => runs_of(text, &RunStyle { link: Some(url.clone()), ..style.clone() }, place, losses, runs),
            MdInline::Code { literal } => {
                losses.add(LossKind::FormattingDropped, place);
                push_run(runs, literal, style);
            }
            MdInline::SoftBreak => push_run(runs, " ", style),
            MdInline::HardBreak => push_run(runs, "\n", style),
            MdInline::Image { alt, .. } => {
                losses.add(LossKind::ImageDropped, place);
                push_run(runs, alt, style);
            }
            MdInline::HtmlInline { raw } => {
                losses.add(LossKind::FormattingDropped, place);
                push_run(runs, raw, style);
            }
        }
    }
}

fn doc_runs(source: &[MdInline], place: &str, losses: &mut Losses) -> Vec<DocRun> {
    let mut runs = Vec::new();
    runs_of(source, &RunStyle::default(), place, losses, &mut runs);
    runs
}

fn doc_blocks(source: &[MdBlock], place: &str, losses: &mut Losses) -> Vec<DocBlock> {
    let mut out = Vec::new();
    for block in source {
        match block {
            MdBlock::Paragraph { inlines } => out.push(DocBlock::Paragraph { style_id: None, runs: doc_runs(inlines, place, losses) }),
            MdBlock::Heading { level, inlines } => out.push(DocBlock::Heading { level: *level, style_id: None, runs: doc_runs(inlines, place, losses) }),
            MdBlock::List { ordered, items, .. } => out.push(DocBlock::List { ordered: *ordered, items: items.iter().map(|item| DocListItem { blocks: doc_blocks(item, place, losses) }).collect() }),
            MdBlock::CodeBlock { info, literal } => out.push(DocBlock::Code { language: info.clone(), text: literal.clone() }),
            MdBlock::BlockQuote { blocks } => out.push(DocBlock::Quote { blocks: doc_blocks(blocks, place, losses) }),
            MdBlock::ThematicBreak => out.push(DocBlock::PageBreak),
            MdBlock::HtmlBlock { .. } => losses.add(LossKind::UnsupportedBlock, place),
        }
    }
    out
}

fn picture(block: &MdBlock) -> Option<SlidePictureImage> {
    let MdBlock::Paragraph { inlines } = block else { return None };
    let [MdInline::Image { alt, url, .. }] = inlines.as_slice() else { return None };
    let (mime, data) = url.strip_prefix("data:")?.split_once(";base64,")?;
    Some(SlidePictureImage { asset_id: alt.clone(), mime: mime.to_string(), bytes: base64_standard_decode(data).ok()? })
}

fn gfm_table(raw: &str, place: &str, losses: &mut Losses) -> Option<Vec<SlideTableRow>> {
    let rows = parse_gfm_table(raw)?;
    Some(rows.iter().map(|row| SlideTableRow { cells: row.iter().map(|cell| SlideTableCell { blocks: if cell.is_empty() { Vec::new() } else { vec![DocBlock::Paragraph { style_id: None, runs: doc_runs(cell, place, losses) }] } }).collect() }).collect())
}

fn frame([x, y, width, height]: [f64; 4]) -> SlideFrame {
    SlideFrame { origin: SemioPoint2 { x, y }, width, height }
}

/// 🧩️ One slide from the blocks between two thematic breaks.
fn slide(index: usize, source: &[MdBlock], losses: &mut Losses) -> Slide {
    let place = place(index);
    let notes_at = source.iter().position(|block| matches!(block, MdBlock::HtmlBlock { raw } if raw.trim() == NOTES_MARKER));
    let (content, notes) = match notes_at {
        Some(at) => (&source[..at], doc_blocks(&source[at + 1..], &place, losses)),
        None => (source, Vec::new()),
    };
    let mut title = None;
    let mut body: Vec<SlideShape> = Vec::new();
    let mut text: Vec<MdBlock> = Vec::new();
    let flush = |text: &mut Vec<MdBlock>, body: &mut Vec<SlideShape>, losses: &mut Losses| {
        if !text.is_empty() {
            body.push(SlideShape::TextBox { frame: frame(BODY_FRAME), blocks: doc_blocks(text, &place, losses) });
            text.clear();
        }
    };
    for (position, block) in content.iter().enumerate() {
        match block {
            MdBlock::Heading { level: 1, inlines } if position == 0 => title = Some(SlideShape::TextBox { frame: frame(TITLE_FRAME), blocks: vec![DocBlock::Heading { level: 1, style_id: None, runs: doc_runs(inlines, &place, losses) }] }),
            MdBlock::HtmlBlock { raw } if raw.trim() == EMPTY_MARKER => {}
            MdBlock::HtmlBlock { raw } => match gfm_table(raw, &place, losses) {
                Some(rows) => {
                    flush(&mut text, &mut body, losses);
                    body.push(SlideShape::Table { frame: frame(BODY_FRAME), rows });
                }
                None => losses.add(LossKind::UnsupportedBlock, &place),
            },
            other => match picture(other) {
                Some(image) => {
                    flush(&mut text, &mut body, losses);
                    body.push(SlideShape::Picture { frame: frame(BODY_FRAME), image });
                }
                None => text.push(other.clone()),
            },
        }
    }
    flush(&mut text, &mut body, losses);
    let share = (BODY_FRAME[3] / body.len().max(1) as f64).floor();
    for (position, shape) in body.iter_mut().enumerate() {
        let (SlideShape::TextBox { frame, .. } | SlideShape::Picture { frame, .. } | SlideShape::Table { frame, .. } | SlideShape::Placeholder { frame, .. }) = shape;
        frame.origin.y = BODY_FRAME[1] + share * position as f64;
        frame.height = share;
    }
    Slide { id: format!("slide{}", index + 1), layout_id: None, shapes: title.into_iter().chain(body).collect(), notes }
}

pub(crate) fn read(text: &str, losses: &mut Losses) -> SemioPresentationSnapshot {
    let parsed = parse_markdown_blocks(text);
    if parsed.is_empty() {
        return deck_of(Vec::new());
    }
    deck_of(parsed.split(|block| matches!(block, MdBlock::ThematicBreak)).enumerate().map(|(index, source)| slide(index, source, losses)).collect())
}
