//! 📝️ Documents as CommonMark with GFM tables, through the md codec.

use crate::{add_image, data_uri, find_image, merge_runs, parse_data_uri, DocBlock, DocListItem, DocRun, DocTableCell, DocTableRow, LossKind, Losses, RunStyle, SemioDocumentSnapshot, MONOSPACE};
use semio_s_artifact_stdio_md_snapshot::schema::snapshot::{MdBlock, MdInline, MdSnapshot};
use semio_s_artifact_stdio_md_snapshot::standards::v_commonmark::subsets::any::io::export::serializers::{render_gfm_table, render_markdown_blocks};
use semio_s_artifact_stdio_md_snapshot::standards::v_commonmark::subsets::any::io::import::deserializers::{parse_gfm_table, parse_markdown_blocks};

const PAGE_BREAK: &str = "<div style=\"page-break-after: always\"></div>";
const SEPARATOR: &str = "<!-- -->";

fn text(value: impl Into<String>) -> MdInline {
    MdInline::Text { text: value.into() }
}

fn html(raw: &str) -> MdInline {
    MdInline::HtmlInline { raw: raw.into() }
}

/// 🧅️ The wrappers of a run from the outside in.
fn wraps(style: &RunStyle, layer: usize) -> Option<String> {
    match layer {
        0 => style.link.clone(),
        1 => style.bold.then(String::new),
        2 => style.italic.then(String::new),
        3 => style.underline.then(String::new),
        _ => (style.font.as_deref() == Some(MONOSPACE)).then(String::new),
    }
}

fn group(runs: &[DocRun], layer: usize, losses: &mut Losses) -> Vec<MdInline> {
    let mut out: Vec<MdInline> = Vec::new();
    let mut at = 0;
    while at < runs.len() {
        if layer == 5 {
            for (index, line) in runs[at].text.split('\n').enumerate() {
                if index > 0 {
                    out.push(MdInline::HardBreak);
                }
                if !line.is_empty() {
                    out.push(text(line));
                }
            }
            at += 1;
            continue;
        }
        let key = wraps(&runs[at].style, layer);
        let end = at + runs[at..].iter().take_while(|run| wraps(&run.style, layer) == key).count();
        let slice = &runs[at..end];
        at = end;
        let Some(key) = key else {
            out.extend(group(slice, layer + 1, losses));
            continue;
        };
        if matches!(out.last(), Some(MdInline::Strong { .. } | MdInline::Emphasis { .. })) && (layer == 1 || layer == 2) {
            out.push(html(SEPARATOR));
        }
        match layer {
            0 => out.push(MdInline::Link { text: group(slice, 1, losses), url: key.replace(' ', "%20"), title: None }),
            1 => out.push(MdInline::Strong { inlines: group(slice, 2, losses) }),
            2 => out.push(MdInline::Emphasis { inlines: group(slice, 3, losses) }),
            3 => {
                out.push(html("<u>"));
                out.extend(group(slice, 4, losses));
                out.push(html("</u>"));
            }
            _ => {
                let literal: String = slice.iter().map(|run| run.text.as_str()).collect();
                if literal.contains(['`', '\n']) {
                    losses.add(LossKind::FormattingDropped, "code");
                    out.extend(group(slice, 5, losses));
                } else {
                    out.push(MdInline::Code { literal });
                }
            }
        }
    }
    out
}

/// ✂️ Moves the blanks at the edges of emphasised runs outside the emphasis, where markers can open and close.
fn trim_emphasis(runs: &[DocRun]) -> Vec<DocRun> {
    let mut out = Vec::new();
    for run in runs {
        if !(run.style.bold || run.style.italic) {
            out.push(run.clone());
            continue;
        }
        let core = run.text.trim();
        let start = run.text.len() - run.text.trim_start().len();
        let plain = RunStyle { bold: false, italic: false, ..run.style.clone() };
        for (piece, style) in [(&run.text[..start], &plain), (core, &run.style), (&run.text[start + core.len()..], &plain)] {
            if !piece.is_empty() {
                out.push(DocRun { text: piece.to_string(), style: style.clone() });
            }
        }
    }
    merge_runs(&out)
}

fn inlines(runs: &[DocRun], losses: &mut Losses) -> Vec<MdInline> {
    for run in runs {
        let style = &run.style;
        if style.color.is_some() || style.size.is_some() || style.font.as_deref().is_some_and(|font| font != MONOSPACE) {
            losses.add(LossKind::FormattingDropped, "");
        }
    }
    group(&trim_emphasis(&merge_runs(runs)), 0, losses)
}

struct Writer<'a, 'l> {
    document: &'a SemioDocumentSnapshot,
    losses: &'l mut Losses,
    used: Vec<&'a str>,
}

impl<'a> Writer<'a, '_> {
    fn image(&mut self, image_id: &str, alt: &str, width: Option<f64>, height: Option<f64>) -> MdInline {
        if width.is_some() || height.is_some() {
            self.losses.add(LossKind::LayoutDropped, "image size");
        }
        match find_image(self.document, image_id) {
            Some(image) => {
                self.used.push(&image.id);
                MdInline::Image { alt: alt.into(), url: data_uri(image), title: Some(image.id.clone()) }
            }
            None => {
                self.losses.add(LossKind::ImageDropped, image_id);
                MdInline::Image { alt: alt.into(), url: image_id.into(), title: None }
            }
        }
    }

    fn cell(&mut self, cell: &'a DocTableCell) -> Vec<MdInline> {
        let mut out = Vec::new();
        for (index, block) in cell.blocks.iter().enumerate() {
            if index > 0 {
                out.push(html("<br>"));
            }
            let content = match block {
                DocBlock::Paragraph { runs, .. } => inlines(runs, self.losses),
                DocBlock::Image { image_id, alt, width, height } => vec![self.image(image_id, alt, *width, *height)],
                other => {
                    self.losses.add(LossKind::UnsupportedBlock, "table cell");
                    vec![text(plain(other))]
                }
            };
            out.extend(content.into_iter().map(|inline| if inline == MdInline::HardBreak { html("<br>") } else { inline }));
        }
        out
    }

    fn blocks(&mut self, blocks: &'a [DocBlock]) -> Vec<MdBlock> {
        let mut out: Vec<MdBlock> = Vec::new();
        for block in blocks {
            if let (Some(MdBlock::List { ordered: previous, .. }), DocBlock::List { ordered, .. }) = (out.last(), block) {
                if previous == ordered {
                    out.push(MdBlock::HtmlBlock { raw: SEPARATOR.into() });
                }
            }
            if matches!((out.last(), block), (Some(MdBlock::BlockQuote { .. }), DocBlock::Quote { .. })) {
                out.push(MdBlock::HtmlBlock { raw: SEPARATOR.into() });
            }
            match block {
                DocBlock::Paragraph { style_id, runs } => {
                    if style_id.is_some() {
                        self.losses.add(LossKind::FormattingDropped, "styles");
                    }
                    let content = inlines(runs, self.losses);
                    if content.is_empty() {
                        self.losses.add(LossKind::UnsupportedBlock, "empty paragraph");
                    } else {
                        out.push(MdBlock::Paragraph { inlines: content });
                    }
                }
                DocBlock::Heading { level, style_id, runs } => {
                    if style_id.is_some() {
                        self.losses.add(LossKind::FormattingDropped, "styles");
                    }
                    let runs: Vec<DocRun> = runs.iter().map(|run| DocRun { text: run.text.replace('\n', " "), style: run.style.clone() }).collect();
                    out.push(MdBlock::Heading { level: (*level).clamp(1, 6), inlines: inlines(&runs, self.losses) });
                }
                DocBlock::List { ordered, items } => {
                    let items = items.iter().map(|item| self.blocks(&item.blocks)).collect();
                    out.push(MdBlock::List { ordered: *ordered, start: None, tight: false, items });
                }
                DocBlock::Table { rows } => {
                    let rows: Vec<Vec<Vec<MdInline>>> = rows.iter().map(|row| row.cells.iter().map(|cell| self.cell(cell)).collect()).collect();
                    out.push(MdBlock::HtmlBlock { raw: render_gfm_table(&rows) });
                }
                DocBlock::Code { language, text } => out.push(MdBlock::CodeBlock { info: language.clone(), literal: text.clone() }),
                DocBlock::Quote { blocks } => {
                    let blocks = self.blocks(blocks);
                    out.push(MdBlock::BlockQuote { blocks });
                }
                DocBlock::Image { image_id, alt, width, height } => {
                    let image = self.image(image_id, alt, *width, *height);
                    out.push(MdBlock::Paragraph { inlines: vec![image] });
                }
                DocBlock::PageBreak => out.push(MdBlock::HtmlBlock { raw: PAGE_BREAK.into() }),
            }
        }
        out
    }
}

fn plain(block: &DocBlock) -> String {
    let join = |blocks: &[DocBlock]| blocks.iter().map(plain).collect::<Vec<_>>().join(" ");
    match block {
        DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => crate::run_text(runs).replace('\n', " "),
        DocBlock::Code { text, .. } => text.replace('\n', " "),
        DocBlock::Quote { blocks } => join(blocks),
        DocBlock::List { items, .. } => items.iter().map(|item| join(&item.blocks)).collect::<Vec<_>>().join(" "),
        DocBlock::Table { rows } => rows.iter().flat_map(|row| row.cells.iter()).map(|cell| join(&cell.blocks)).collect::<Vec<_>>().join(" "),
        DocBlock::Image { alt, .. } => alt.clone(),
        DocBlock::PageBreak => String::new(),
    }
}

/// 📤️ The markdown snapshot of a document.
pub fn snapshot(document: &SemioDocumentSnapshot, losses: &mut Losses) -> MdSnapshot {
    let mut writer = Writer { document, losses, used: Vec::new() };
    let blocks = writer.blocks(&document.blocks);
    for image in &document.images {
        if !writer.used.contains(&image.id.as_str()) {
            writer.losses.add(LossKind::ImageDropped, &image.id);
        }
    }
    if !document.styles.is_empty() {
        writer.losses.add(LossKind::FormattingDropped, "styles");
    }
    MdSnapshot { blocks, ..MdSnapshot::default() }
}

pub(crate) fn write(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Vec<u8> {
    let mut out = render_markdown_blocks(&snapshot(document, losses).blocks);
    if !out.is_empty() {
        out.push('\n');
    }
    out.into_bytes()
}

struct Reader<'l> {
    document: SemioDocumentSnapshot,
    losses: &'l mut Losses,
}

/// 🧩️ A paragraph under construction: runs, split wherever an image or a cell line break interrupts them.
#[derive(Default)]
struct Flow {
    runs: Vec<DocRun>,
    blocks: Vec<DocBlock>,
    underline: bool,
}

impl Flow {
    fn flush(&mut self) {
        let runs = merge_runs(&std::mem::take(&mut self.runs));
        if !runs.is_empty() {
            self.blocks.push(DocBlock::Paragraph { style_id: None, runs });
        }
    }
}

impl Reader<'_> {
    fn image(&mut self, alt: &str, url: &str, title: Option<&str>) -> DocBlock {
        let image_id = match parse_data_uri(url) {
            Some((mime, bytes)) => add_image(&mut self.document.images, title.unwrap_or_default(), &mime, bytes),
            None => {
                self.losses.add(LossKind::ImageDropped, url);
                url.to_string()
            }
        };
        DocBlock::Image { image_id, alt: alt.to_string(), width: None, height: None }
    }

    fn inline(&mut self, inline: &MdInline, style: &RunStyle, flow: &mut Flow, cell: bool) {
        let push = |flow: &mut Flow, text: &str| {
            let underline = flow.underline;
            flow.runs.push(DocRun { text: text.to_string(), style: RunStyle { underline: underline || style.underline, ..style.clone() } });
        };
        match inline {
            MdInline::Text { text } => push(flow, text),
            MdInline::Emphasis { inlines } => inlines.iter().for_each(|inline| self.inline(inline, &RunStyle { italic: true, ..style.clone() }, flow, cell)),
            MdInline::Strong { inlines } => inlines.iter().for_each(|inline| self.inline(inline, &RunStyle { bold: true, ..style.clone() }, flow, cell)),
            MdInline::Code { literal } => {
                let underline = flow.underline;
                flow.runs.push(DocRun { text: literal.clone(), style: RunStyle { underline, font: Some(MONOSPACE.into()), ..style.clone() } });
            }
            MdInline::Link { text, url, title } => {
                if title.is_some() {
                    self.losses.add(LossKind::FormattingDropped, "link title");
                }
                text.iter().for_each(|inline| self.inline(inline, &RunStyle { link: Some(url.clone()), ..style.clone() }, flow, cell));
            }
            MdInline::Image { alt, url, title } => {
                flow.flush();
                let image = self.image(alt, url, title.as_deref());
                flow.blocks.push(image);
            }
            MdInline::SoftBreak => push(flow, " "),
            MdInline::HardBreak => push(flow, "\n"),
            MdInline::HtmlInline { raw } => match raw.to_ascii_lowercase().as_str() {
                "<u>" => flow.underline = true,
                "</u>" => flow.underline = false,
                "<br>" | "<br/>" | "<br />" if cell => flow.flush(),
                "<br>" | "<br/>" | "<br />" => push(flow, "\n"),
                comment if comment.starts_with("<!--") => {}
                _ => {
                    self.losses.add(LossKind::UnsupportedBlock, "inline HTML");
                    push(flow, raw);
                }
            },
        }
    }

    fn flow(&mut self, inlines: &[MdInline], cell: bool) -> Vec<DocBlock> {
        let mut flow = Flow::default();
        inlines.iter().for_each(|inline| self.inline(inline, &RunStyle::default(), &mut flow, cell));
        flow.flush();
        flow.blocks
    }

    fn blocks(&mut self, blocks: &[MdBlock]) -> Vec<DocBlock> {
        let mut out = Vec::new();
        for block in blocks {
            match block {
                MdBlock::Heading { level, inlines } => {
                    let mut runs = Vec::new();
                    let mut rest = Vec::new();
                    for part in self.flow(inlines, false) {
                        match part {
                            DocBlock::Paragraph { runs: more, .. } => runs.extend(more),
                            other => rest.push(other),
                        }
                    }
                    out.push(DocBlock::Heading { level: *level, style_id: None, runs: merge_runs(&runs) });
                    out.extend(rest);
                }
                MdBlock::Paragraph { inlines } => out.extend(self.flow(inlines, false)),
                MdBlock::List { ordered, start, items, .. } => {
                    if start.is_some_and(|start| start != 1) {
                        self.losses.add(LossKind::FormattingDropped, "list start number");
                    }
                    let items = items.iter().map(|item| DocListItem { blocks: self.blocks(item) }).collect();
                    out.push(DocBlock::List { ordered: *ordered, items });
                }
                MdBlock::CodeBlock { info, literal } => out.push(DocBlock::Code { language: info.clone(), text: literal.clone() }),
                MdBlock::BlockQuote { blocks } => {
                    let blocks = self.blocks(blocks);
                    out.push(DocBlock::Quote { blocks });
                }
                MdBlock::ThematicBreak => self.losses.add(LossKind::UnsupportedBlock, "thematic break"),
                MdBlock::HtmlBlock { raw } if raw.trim() == PAGE_BREAK => out.push(DocBlock::PageBreak),
                MdBlock::HtmlBlock { raw } if raw.trim().starts_with("<!--") && raw.trim().ends_with("-->") => {}
                MdBlock::HtmlBlock { raw } => match parse_gfm_table(raw) {
                    Some(rows) => {
                        let rows = rows.iter().map(|cells| DocTableRow { cells: cells.iter().map(|cell| DocTableCell { blocks: self.flow(cell, true) }).collect() }).collect();
                        out.push(DocBlock::Table { rows });
                    }
                    None => self.losses.add(LossKind::UnsupportedBlock, "HTML block"),
                },
            }
        }
        out
    }
}

/// 🔎️ The document of a markdown snapshot.
pub fn document(snapshot: &MdSnapshot, losses: &mut Losses) -> SemioDocumentSnapshot {
    let mut reader = Reader { document: SemioDocumentSnapshot::default(), losses };
    let blocks = reader.blocks(&snapshot.blocks);
    reader.document.blocks = blocks;
    reader.document
}

pub(crate) fn read(body: &str, losses: &mut Losses) -> SemioDocumentSnapshot {
    document(&MdSnapshot { blocks: parse_markdown_blocks(body), ..MdSnapshot::default() }, losses)
}
