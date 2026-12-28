//! 🧿️ The conversion-graph edges between `s.note.note` and the `s.stdio.semio@v1` document and drawing hubs.
//!
//! The note canvas is x right, y down, one unit per pixel; a block's rotation is in degrees, clockwise on screen about its
//! top-left corner. Ink points are relative to their block, group children are placed in canvas coordinates.

use crate::schema::{block_visible, create_note_id, NoteIdOwner};
use crate::standards::v1::subsets::any::io::note_document_bounds;
use crate::standards::v1::subsets::any::io::text::snapshot::empty_note_snapshot;
use crate::{NoteBlockNode, NoteImageAsset, NoteSnapshot, NoteTableCell, NoteTextParagraph, NoteTextRun};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioQuaternion, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::{DocBlock, DocImage, DocListItem, DocRun, DocStyle, DocTableCell, DocTableRow, RunStyle, SemioDocumentSnapshot, STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, flatten_segments, semio_transform_affine, transform_point, Affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, DrawingSourceTextMetadata, DrawingSourceTextSize, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use std::collections::BTreeSet;

/// 📑️ The document hub dialect.
pub const DOCUMENT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };
/// 🖊️ The drawing hub dialect.
pub const DRAWING_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };

const TITLE_STYLE: &str = "title";
const HEADING_SIZES: [f64; 6] = [32.0, 28.0, 24.0, 20.0, 18.0, 16.0];
const BODY_SIZE: f64 = 18.0;
const BULLETED: &str = "Bulleted list";
const NUMBERED: &str = "Numbered list";
const CODE: &str = "Code";
const IMAGE: &str = "Image";
const MATH: &str = "math";
const MATH_INLINE: &str = "math-inline";
const PROSE_WIDTH: f64 = 600.0;
const BLOCK_GAP: f64 = 16.0;

//#region 🔖️Losses
/// ⚠️ The diagnostics of one conversion, one per kind of information left behind.
#[derive(Default)]
struct Losses(Vec<Diagnostic>);

impl Losses {
    fn add(&mut self, code: &'static str, en: &str, de: &str) {
        if !self.0.iter().any(|held| held.code.as_str() == code) {
            self.0.push(Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{en} | {de}"), expected: None, scope: FaultScope::default() });
        }
    }
}
//#endregion 🔖️Losses

//#region 🔖️Shared
fn plain_run(text: &str) -> NoteTextRun {
    NoteTextRun { text: text.into(), bold: None, italic: None, underline: None, link: None }
}

fn lines_of(text: &str) -> Vec<NoteTextParagraph> {
    text.split('\n').map(|line| NoteTextParagraph { runs: vec![plain_run(line)] }).collect()
}

fn joined(paragraphs: &[NoteTextParagraph]) -> String {
    paragraphs.iter().map(|paragraph| paragraph.runs.iter().map(|run| run.text.as_str()).collect::<String>()).collect::<Vec<_>>().join("\n")
}

fn text_block(id: String, name: &str, [x, y, width, height]: [f64; 4], rotation: f64, paragraphs: &[NoteTextParagraph], font_size: f64, font_weight: &str) -> NoteBlockNode {
    NoteBlockNode::Text { content: crate::note_text_child_record(&id, paragraphs), id, name: name.into(), x, y, width, height, rotation, visible: true, locked: false, font_size, font_weight: font_weight.into(), align: "left".into() }
}

fn data_uri(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", semio_framework_value::base64_standard_encode(bytes))
}

/// 🖼️ The raw bytes of an image asset held as a base64 data URI.
fn asset_bytes(asset: &NoteImageAsset) -> Option<Vec<u8>> {
    let (header, payload) = asset.data.strip_prefix("data:")?.split_once(',')?;
    header.ends_with(";base64").then(|| semio_framework_value::base64_standard_decode(payload).ok()).flatten().filter(|bytes| !bytes.is_empty())
}

/// 🚩️ What neither hub can hold of a note: its settings, links, block state and unused assets.
fn note_wide_losses(note: &NoteSnapshot, losses: &mut Losses) {
    let empty = empty_note_snapshot();
    let settings = |held: &NoteSnapshot| (held.grid_visible, held.grid_spacing, held.grid_subdivisions, held.grid_opacity, held.snap_enabled, held.snap_grid_spacing, held.pencil_width, held.eraser_radius);
    if settings(note) != settings(&empty) {
        losses.add("note.hub.settings-dropped", "grid, snapping and tool settings are left out", "Raster-, Fang- und Werkzeugeinstellungen werden weggelassen");
    }
    if note.linked_artifact.is_some() {
        losses.add("note.hub.link-dropped", "the linked artifact is left out", "das verknüpfte Artefakt wird weggelassen");
    }
    let used: BTreeSet<&str> = crate::schema::flatten_blocks(&note.blocks).into_iter().filter_map(|block| match block { NoteBlockNode::Image { image_key, .. } => Some(image_key.as_str()), _ => None }).collect();
    if note.assets.keys().any(|key| !used.contains(key.as_str())) {
        losses.add("note.hub.unused-assets-dropped", "assets no block shows are left out", "Medien, die kein Block zeigt, werden weggelassen");
    }
    if note.assets.values().any(|asset| asset.width.is_some() || asset.height.is_some()) {
        losses.add("note.hub.image-natural-size-dropped", "the pixel sizes stated for images are left out", "die angegebenen Pixelmaße der Bilder werden weggelassen");
    }
}

/// 👁️ Whether `block` is converted at all, reporting what its flags lose.
fn kept(block: &NoteBlockNode, losses: &mut Losses) -> bool {
    if !block_visible(block) {
        losses.add("note.hub.hidden-blocks-dropped", "hidden blocks are left out", "ausgeblendete Blöcke werden weggelassen");
        return false;
    }
    if crate::schema::block_locked(block) {
        losses.add("note.hub.locks-dropped", "block locks are left out", "Blocksperren werden weggelassen");
    }
    true
}
//#endregion 🔖️Shared

//#region 🔖️NoteToDocument
struct DocumentWriter<'a> {
    note: &'a NoteSnapshot,
    document: SemioDocumentSnapshot,
    losses: Losses,
    prose_size: Option<f64>,
}

impl DocumentWriter<'_> {
    fn runs(paragraph: &NoteTextParagraph, size: Option<f64>, bold: bool) -> Vec<DocRun> {
        paragraph.runs.iter().map(|run| DocRun { text: run.text.clone(), style: RunStyle { bold: bold || run.bold == Some(true), italic: run.italic == Some(true), underline: run.underline == Some(true), size, font: None, color: None, link: run.link.clone() } }).collect()
    }

    fn text(&mut self, name: &str, paragraphs: &[NoteTextParagraph], font_size: f64, font_weight: &str, align: &str) {
        let previous = self.prose_size.take();
        if align != "left" {
            self.losses.add("note.document.alignment-dropped", "text alignment is left out", "die Textausrichtung wird weggelassen");
        }
        if !matches!(font_weight, "normal" | "bold") {
            self.losses.add("note.document.font-weight-dropped", "font weights other than normal and bold are left out", "Schriftstärken außer normal und fett werden weggelassen");
        }
        let bold = font_weight == "bold";
        let size = (font_size != BODY_SIZE).then_some(font_size);
        if let Some(level) = name.strip_prefix("Heading ").and_then(|level| level.parse::<u8>().ok()).filter(|level| (1..=6).contains(level)) {
            if bold && paragraphs.len() == 1 && font_size == HEADING_SIZES[usize::from(level - 1)] {
                self.document.blocks.push(DocBlock::Heading { level, style_id: None, runs: Self::runs(&paragraphs[0], None, false) });
                return;
            }
        }
        if name == BULLETED || name == NUMBERED {
            let items = paragraphs.iter().map(|paragraph| DocListItem { blocks: vec![DocBlock::Paragraph { style_id: None, runs: Self::runs(paragraph, size, bold) }] }).collect();
            self.document.blocks.push(DocBlock::List { ordered: name == NUMBERED, items });
            return;
        }
        if name == CODE && !bold {
            if paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| run.bold.is_some() || run.italic.is_some() || run.underline.is_some() || run.link.is_some()) || size.is_some() {
                self.losses.add("note.document.code-formatting-dropped", "formatting inside code is left out", "Formatierungen im Quelltext werden weggelassen");
            }
            self.document.blocks.push(DocBlock::Code { language: None, text: joined(paragraphs) });
            return;
        }
        if previous == Some(font_size) {
            self.losses.add("note.document.text-boundaries-merged", "adjacent text blocks run together as paragraphs", "benachbarte Textblöcke gehen als Absätze ineinander über");
        }
        self.document.blocks.extend(paragraphs.iter().map(|paragraph| DocBlock::Paragraph { style_id: None, runs: Self::runs(paragraph, size, bold) }));
        self.prose_size = Some(font_size);
    }

    fn blocks(&mut self, blocks: &[NoteBlockNode]) {
        for block in blocks {
            if !kept(block, &mut self.losses) {
                continue;
            }
            self.losses.add("note.document.layout-dropped", "positions, sizes, rotations, block ids and block names are left out", "Positionen, Größen, Drehungen, Blockkennungen und Blocknamen werden weggelassen");
            if !matches!(block, NoteBlockNode::Text { .. }) {
                self.prose_size = None;
            }
            match block {
                NoteBlockNode::Text { name, content, font_size, font_weight, align, .. } => self.text(name, &crate::note_block_text(content), *font_size, font_weight, align),
                NoteBlockNode::Table { columns, rows, .. } => {
                    let cell = |content: &str| DocTableCell { blocks: if content.is_empty() { Vec::new() } else { content.split('\n').map(DocBlock::paragraph).collect() } };
                    let header = (!columns.is_empty()).then(|| DocTableRow { cells: columns.iter().map(|column| cell(column)).collect() });
                    let body = rows.iter().map(|row| DocTableRow { cells: row.iter().map(|held| cell(&held.content)).collect() });
                    self.document.blocks.push(DocBlock::Table { rows: header.into_iter().chain(body).collect() });
                }
                NoteBlockNode::Math { tex, display_mode, .. } => self.document.blocks.push(DocBlock::Code { language: Some(if *display_mode { MATH } else { MATH_INLINE }.into()), text: tex.clone() }),
                NoteBlockNode::Image { name, image_key, width, height, .. } => {
                    let Some((mime, bytes)) = self.note.assets.get(image_key).and_then(|asset| asset_bytes(asset).map(|bytes| (asset.mime.clone(), bytes))) else {
                        self.losses.add("note.document.image-unreadable", "an image without readable embedded data is left out", "ein Bild ohne lesbare eingebettete Daten wird weggelassen");
                        continue;
                    };
                    if !self.document.images.iter().any(|image| image.id == *image_key) {
                        self.document.images.push(DocImage { id: image_key.clone(), mime, bytes });
                    }
                    let alt = if name == IMAGE { String::new() } else { name.clone() };
                    self.document.blocks.push(DocBlock::Image { image_id: image_key.clone(), alt, width: Some(*width), height: Some(*height) });
                }
                NoteBlockNode::Ink { .. } => self.losses.add("note.document.ink-dropped", "ink strokes are left out", "Tintenstriche werden weggelassen"),
                NoteBlockNode::Group { children, .. } => {
                    self.losses.add("note.document.groups-flattened", "groups are dissolved into their blocks", "Gruppen werden in ihre Blöcke aufgelöst");
                    self.blocks(children);
                }
            }
        }
    }
}

/// 📤️ The note as a document, with a diagnostic for every kind of information the document cannot hold.
pub fn note_to_document(note: &NoteSnapshot) -> (SemioDocumentSnapshot, Vec<Diagnostic>) {
    let document = SemioDocumentSnapshot { schema: STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA.into(), styles: Vec::new(), images: Vec::new(), blocks: Vec::new() };
    let mut writer = DocumentWriter { note, document, losses: Losses::default(), prose_size: None };
    if let Some(title) = &note.title {
        writer.document.styles.push(DocStyle { id: TITLE_STYLE.into(), name: "Title".into(), based_on: None });
        writer.document.blocks.push(DocBlock::Heading { level: 1, style_id: Some(TITLE_STYLE.into()), runs: vec![DocRun::plain(title.clone())] });
    }
    note_wide_losses(note, &mut writer.losses);
    writer.blocks(&note.blocks);
    (writer.document, writer.losses.0)
}
//#endregion 🔖️NoteToDocument

//#region 🔖️DocumentToNote
struct NoteWriter<'a> {
    document: &'a SemioDocumentSnapshot,
    note: NoteSnapshot,
    losses: Losses,
    ids: NoteIdOwner,
    cursor: f64,
    prose: Vec<NoteTextParagraph>,
    prose_size: f64,
    shown: BTreeSet<&'a str>,
}

impl<'a> NoteWriter<'a> {
    fn place(&mut self, width: f64, height: f64) -> [f64; 4] {
        let frame = [0.0, self.cursor, width, height];
        self.cursor += height + BLOCK_GAP;
        frame
    }

    fn push_text(&mut self, name: &str, paragraphs: &[NoteTextParagraph], font_size: f64, font_weight: &str) {
        let id = create_note_id(&mut self.ids, "text");
        let lines = paragraphs.len().max(1) as f64;
        let frame = self.place(PROSE_WIDTH, lines * font_size * 1.4);
        self.note.blocks.push(text_block(id, name, frame, 0.0, paragraphs, font_size, font_weight));
    }

    fn flush(&mut self) {
        if !self.prose.is_empty() {
            let paragraphs = std::mem::take(&mut self.prose);
            self.push_text("Text", &paragraphs, self.prose_size, "normal");
        }
    }

    /// ✍️ One paragraph and the single size its runs state.
    fn paragraph(&mut self, runs: &[DocRun]) -> (NoteTextParagraph, Option<f64>) {
        let size = runs.iter().find_map(|run| run.style.size);
        if runs.iter().any(|run| run.style.size != size) {
            self.losses.add("note.document.run-sizes-merged", "one text block has one font size", "ein Textblock hat nur eine Schriftgröße");
        }
        if runs.iter().any(|run| run.style.font.is_some() || run.style.color.is_some()) {
            self.losses.add("note.document.run-font-dropped", "run fonts and colours are left out", "Schriftarten und Textfarben werden weggelassen");
        }
        let flag = |set: bool| set.then_some(true);
        let runs = runs.iter().map(|run| NoteTextRun { text: run.text.clone(), bold: flag(run.style.bold), italic: flag(run.style.italic), underline: flag(run.style.underline), link: run.style.link.clone() }).collect();
        (NoteTextParagraph { runs }, size)
    }

    fn named_style(&mut self, style_id: &Option<String>) {
        if style_id.is_some() {
            self.losses.add("note.document.named-styles-dropped", "named styles are left out", "Formatvorlagen werden weggelassen");
        }
    }

    /// 🔤️ The text of a block that note can only hold as plain cell content.
    fn cell_text(&mut self, blocks: &[DocBlock]) -> String {
        let mut lines = Vec::new();
        for block in blocks {
            match block {
                DocBlock::Paragraph { style_id, runs } => {
                    self.named_style(style_id);
                    if runs.iter().any(|run| run.style != RunStyle::default()) {
                        self.losses.add("note.document.cell-formatting-dropped", "formatting inside table cells is left out", "Formatierungen in Tabellenzellen werden weggelassen");
                    }
                    lines.push(runs.iter().map(|run| run.text.as_str()).collect::<String>());
                }
                other => {
                    self.losses.add("note.document.cell-structure-dropped", "table cells hold text only, other content keeps at most its text", "Tabellenzellen enthalten nur Text, andere Inhalte behalten höchstens ihren Text");
                    match other {
                        DocBlock::Heading { runs, .. } => lines.push(runs.iter().map(|run| run.text.as_str()).collect::<String>()),
                        DocBlock::Code { text, .. } => lines.push(text.clone()),
                        DocBlock::Quote { blocks } => lines.push(self.cell_text(blocks)),
                        DocBlock::List { items, .. } => items.iter().for_each(|item| lines.push(self.cell_text(&item.blocks))),
                        DocBlock::Table { rows } => rows.iter().flat_map(|row| &row.cells).for_each(|cell| lines.push(self.cell_text(&cell.blocks))),
                        DocBlock::Image { alt, .. } => lines.push(alt.clone()),
                        DocBlock::Paragraph { .. } | DocBlock::PageBreak => {}
                    }
                }
            }
        }
        lines.join("\n")
    }

    fn block(&mut self, block: &'a DocBlock) {
        if let DocBlock::Paragraph { style_id, runs } = block {
            self.named_style(style_id);
            let (paragraph, size) = self.paragraph(runs);
            let size = size.unwrap_or(BODY_SIZE);
            if size != self.prose_size {
                self.flush();
            }
            self.prose_size = size;
            self.prose.push(paragraph);
            return;
        }
        self.flush();
        match block {
            DocBlock::Heading { level, style_id, runs } => {
                self.named_style(style_id);
                if !(1..=6).contains(level) {
                    self.losses.add("note.document.heading-level-clamped", "heading levels are limited to 1 to 6", "Überschriftenebenen werden auf 1 bis 6 begrenzt");
                }
                let level = (*level).clamp(1, 6);
                let (paragraph, size) = self.paragraph(runs);
                if size.is_some() {
                    self.losses.add("note.document.heading-size-replaced", "a heading takes the size of its level", "eine Überschrift erhält die Größe ihrer Ebene");
                }
                self.push_text(&format!("Heading {level}"), &[paragraph], HEADING_SIZES[usize::from(level - 1)], "bold");
            }
            DocBlock::List { ordered, items } => {
                if items.iter().all(|item| matches!(item.blocks.as_slice(), [DocBlock::Paragraph { .. }])) && !items.is_empty() {
                    let mut size = BODY_SIZE;
                    let mut paragraphs = Vec::new();
                    for item in items {
                        let [DocBlock::Paragraph { style_id, runs }] = item.blocks.as_slice() else { continue };
                        self.named_style(style_id);
                        let (paragraph, held) = self.paragraph(runs);
                        size = held.unwrap_or(size);
                        paragraphs.push(paragraph);
                    }
                    self.losses.add("note.document.list-markers-hidden", "note shows list items as plain lines without markers", "die Notiz zeigt Listeneinträge als Zeilen ohne Aufzählungszeichen");
                    self.push_text(if *ordered { NUMBERED } else { BULLETED }, &paragraphs, size, "normal");
                } else {
                    self.losses.add("note.document.list-flattened", "nested or empty lists are dissolved into their blocks", "verschachtelte oder leere Listen werden in ihre Blöcke aufgelöst");
                    for item in items {
                        item.blocks.iter().for_each(|block| self.block(block));
                    }
                }
            }
            DocBlock::Table { rows } => {
                let mut texts: Vec<Vec<String>> = rows.iter().map(|row| row.cells.iter().map(|cell| self.cell_text(&cell.blocks)).collect()).collect();
                let width = texts.iter().map(Vec::len).max().unwrap_or(0);
                texts.iter_mut().for_each(|row| row.resize(width, String::new()));
                let mut texts = texts.into_iter();
                let columns = texts.next().unwrap_or_default();
                let rows: Vec<Vec<NoteTableCell>> = texts.map(|row| row.into_iter().map(|content| NoteTableCell { content }).collect()).collect();
                let id = create_note_id(&mut self.ids, "table");
                let [x, y, width, height] = self.place(PROSE_WIDTH, 32.0 * (rows.len() + 1) as f64);
                self.note.blocks.push(NoteBlockNode::Table { id, name: "Table".into(), x, y, width, height, rotation: 0.0, visible: true, locked: false, columns, rows });
            }
            DocBlock::Code { language, text } => match language.as_deref() {
                Some(MATH | MATH_INLINE) => {
                    let id = create_note_id(&mut self.ids, "math");
                    let [x, y, width, height] = self.place(200.0, 80.0);
                    self.note.blocks.push(NoteBlockNode::Math { id, name: "Math".into(), x, y, width, height, rotation: 0.0, visible: true, locked: false, tex: text.clone(), display_mode: language.as_deref() == Some(MATH) });
                }
                held => {
                    if held.is_some() {
                        self.losses.add("note.document.code-language-dropped", "the code language is left out", "die Programmiersprache des Quelltexts wird weggelassen");
                    }
                    self.losses.add("note.document.code-as-text", "note shows code as ordinary text", "die Notiz zeigt Quelltext als gewöhnlichen Text");
                    self.push_text(CODE, &lines_of(text), BODY_SIZE, "normal");
                }
            },
            DocBlock::Quote { blocks } => {
                self.losses.add("note.document.quote-flattened", "quotations are dissolved into their blocks", "Zitate werden in ihre Blöcke aufgelöst");
                blocks.iter().for_each(|block| self.block(block));
                self.flush();
            }
            DocBlock::Image { image_id, alt, width, height } => {
                let document = self.document;
                let Some(image) = document.images.iter().find(|image| image.id == *image_id && !image.mime.is_empty() && !image.bytes.is_empty()) else {
                    self.losses.add("note.document.image-unreadable", "an image without embedded data is left out", "ein Bild ohne eingebettete Daten wird weggelassen");
                    return;
                };
                if self.shown.insert(image.id.as_str()) {
                    self.note.assets.cold_insert(image.id.clone(), NoteImageAsset { mime: image.mime.clone(), data: data_uri(&image.mime, &image.bytes), width: None, height: None });
                }
                if width.is_none() || height.is_none() {
                    self.losses.add("note.document.image-size-assumed", "an image without a stated size is placed at 240 by 160", "ein Bild ohne Größenangabe wird mit 240 mal 160 platziert");
                }
                let id = create_note_id(&mut self.ids, "image");
                let [x, y, width, height] = self.place(width.unwrap_or(240.0), height.unwrap_or(160.0));
                let name = if alt.is_empty() { IMAGE.into() } else { alt.clone() };
                self.note.blocks.push(NoteBlockNode::Image { id, name, x, y, width, height, rotation: 0.0, visible: true, locked: false, image_key: image.id.clone() });
            }
            DocBlock::PageBreak => self.losses.add("note.document.page-breaks-dropped", "page breaks are left out", "Seitenumbrüche werden weggelassen"),
            DocBlock::Paragraph { .. } => {}
        }
    }
}

/// 📥️ The smallest note holding `document`, with a diagnostic for every loss and for the positions it assigns.
pub fn document_to_note(document: &SemioDocumentSnapshot) -> (NoteSnapshot, Vec<Diagnostic>) {
    let ids = NoteIdOwner::new(format!("document-import:{}", document.blocks.len()), 0);
    let mut writer = NoteWriter { document, note: empty_note_snapshot(), losses: Losses::default(), ids, cursor: 0.0, prose: Vec::new(), prose_size: BODY_SIZE, shown: BTreeSet::new() };
    let mut body = document.blocks.as_slice();
    if let [DocBlock::Heading { level: 1, style_id: Some(style), runs }, rest @ ..] = body {
        if style == TITLE_STYLE {
            if runs.iter().any(|run| run.style != RunStyle::default()) {
                writer.losses.add("note.document.title-formatting-dropped", "the title is plain text", "der Titel ist reiner Text");
            }
            writer.note.title = Some(runs.iter().map(|run| run.text.as_str()).collect());
            body = rest;
        }
    }
    if document.styles.iter().any(|style| style.id != TITLE_STYLE) {
        writer.losses.add("note.document.named-styles-dropped", "named styles are left out", "Formatvorlagen werden weggelassen");
    }
    body.iter().for_each(|block| writer.block(block));
    writer.flush();
    if document.images.iter().any(|image| !writer.shown.contains(image.id.as_str())) {
        writer.losses.add("note.document.unused-images-dropped", "images no block shows are left out", "Bilder, die kein Block zeigt, werden weggelassen");
    }
    if !writer.note.blocks.is_empty() {
        writer.losses.add("note.document.layout-assigned", "the document states no positions, blocks are stacked from top to bottom", "das Dokument nennt keine Positionen, Blöcke werden von oben nach unten gestapelt");
    }
    if !writer.note.blocks.is_empty() || writer.note.title.is_some() {
        writer.note.id = create_note_id(&mut writer.ids, "note");
    }
    (writer.note, writer.losses.0)
}
//#endregion 🔖️DocumentToNote

//#region 🔖️NoteToDrawing
struct DrawingWriter<'a> {
    note: &'a NoteSnapshot,
    styles: Vec<DrawStyle>,
    losses: Losses,
}

impl DrawingWriter<'_> {
    fn style(&mut self, fill: Option<SemioRgba>, stroke: Option<SemioRgba>, stroke_width: Option<f64>) -> String {
        let name = format!("note-style-{}", self.styles.len());
        self.styles.push(DrawStyle { name: name.clone(), fill, stroke, stroke_width, opacity: None, paint: None });
        name
    }

    fn label(value: String, x: f64, y: f64, size: f64) -> DrawNode {
        let metadata = DrawingSourceTextSize::unitless(size).ok().map(|size| DrawingSourceTextMetadata { family: None, size: Some(size), transform: None });
        DrawNode::Text { value, at: SemioPoint2 { x, y }, style: None, metadata }
    }

    fn table(&mut self, width: f64, height: f64, columns: &[String], rows: &[Vec<NoteTableCell>]) -> Option<DrawNode> {
        let header = (!columns.is_empty()).then(|| columns.iter().map(String::as_str).collect::<Vec<_>>());
        let lines: Vec<Vec<&str>> = header.into_iter().chain(rows.iter().map(|row| row.iter().map(|cell| cell.content.as_str()).collect())).collect();
        let across = lines.iter().map(Vec::len).max().unwrap_or(0);
        if across == 0 {
            self.losses.add("note.drawing.empty-blocks-dropped", "blocks with nothing to draw are left out", "Blöcke ohne zeichenbaren Inhalt werden weggelassen");
            return None;
        }
        self.losses.add("note.drawing.table-drawn", "a table is drawn as lines and texts", "eine Tabelle wird als Linien und Texte gezeichnet");
        let (column, row) = (width / across as f64, height / lines.len() as f64);
        let segment = |from: [f64; 2], to: [f64; 2]| [PathSegment::MoveTo { to: SemioPoint2 { x: from[0], y: from[1] } }, PathSegment::LineTo { to: SemioPoint2 { x: to[0], y: to[1] } }];
        let segments = (0..=lines.len()).flat_map(|line| segment([0.0, line as f64 * row], [width, line as f64 * row])).chain((0..=across).flat_map(|line| segment([line as f64 * column, 0.0], [line as f64 * column, height]))).collect();
        let grid = self.style(None, Some(SemioRgba { r: 0.5, g: 0.5, b: 0.5, a: 1.0 }), Some(1.0));
        let mut children = vec![DrawNode::Path { segments, style: Some(grid) }];
        for (line, cells) in lines.iter().enumerate() {
            for (index, content) in cells.iter().enumerate().filter(|(_, content)| !content.is_empty()) {
                children.push(Self::label((*content).to_string(), index as f64 * column + 4.0, line as f64 * row + row.min(14.0), 14.0));
            }
        }
        Some(DrawNode::Group { transform: SemioTransform::identity(), children })
    }

    fn leaf(&mut self, block: &NoteBlockNode) -> Option<DrawNode> {
        match block {
            NoteBlockNode::Text { content, font_size, font_weight, align, .. } => {
                let paragraphs = crate::note_block_text(content);
                if font_weight != "normal" || align != "left" || paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| run.bold.is_some() || run.italic.is_some() || run.underline.is_some() || run.link.is_some()) {
                    self.losses.add("note.drawing.text-formatting-dropped", "bold, italic, underline, links, weight and alignment of text are left out", "Fett, Kursiv, Unterstreichung, Links, Schriftstärke und Ausrichtung von Text werden weggelassen");
                }
                self.losses.add("note.drawing.text-box-dropped", "the width and height of text boxes are left out", "Breite und Höhe der Textrahmen werden weggelassen");
                Some(Self::label(joined(&paragraphs), 0.0, *font_size, *font_size))
            }
            NoteBlockNode::Image { image_key, width, height, .. } => {
                let held = self.note.assets.get(image_key).and_then(|asset| asset_bytes(asset).map(|bytes| (asset.mime.clone(), bytes)));
                let Some((mime, bytes)) = held else {
                    self.losses.add("note.drawing.image-unreadable", "an image without readable embedded data is left out", "ein Bild ohne lesbare eingebettete Daten wird weggelassen");
                    return None;
                };
                Some(DrawNode::Image { at: SemioPoint2::default(), width: *width, height: *height, mime, bytes })
            }
            NoteBlockNode::Ink { points, stroke_width, color, .. } => {
                let [first, rest @ ..] = points.as_slice() else {
                    self.losses.add("note.drawing.empty-blocks-dropped", "blocks with nothing to draw are left out", "Blöcke ohne zeichenbaren Inhalt werden weggelassen");
                    return None;
                };
                if rest.is_empty() {
                    self.losses.add("note.drawing.dots-dropped", "ink strokes of one point are left out", "Tintenstriche aus einem Punkt werden weggelassen");
                    return None;
                }
                let mut segments = vec![PathSegment::MoveTo { to: SemioPoint2 { x: first[0], y: first[1] } }];
                segments.extend(rest.iter().map(|point| PathSegment::LineTo { to: SemioPoint2 { x: point[0], y: point[1] } }));
                let stroke = SemioRgba { r: color[0] as f32, g: color[1] as f32, b: color[2] as f32, a: color[3] as f32 };
                let style = self.style(None, Some(stroke), Some(*stroke_width));
                Some(DrawNode::Path { segments, style: Some(style) })
            }
            NoteBlockNode::Table { width, height, columns, rows, .. } => self.table(*width, *height, columns, rows),
            NoteBlockNode::Math { tex, .. } => {
                self.losses.add("note.drawing.math-as-source", "a formula is drawn as its TeX source", "eine Formel wird als ihr TeX-Quelltext gezeichnet");
                Some(Self::label(tex.clone(), 0.0, BODY_SIZE, BODY_SIZE))
            }
            NoteBlockNode::Group { .. } => None,
        }
    }

    fn nodes(&mut self, blocks: &[NoteBlockNode]) -> Vec<DrawNode> {
        let mut nodes = Vec::new();
        for block in blocks {
            if !kept(block, &mut self.losses) {
                continue;
            }
            self.losses.add("note.drawing.identities-dropped", "block ids and names are left out", "Blockkennungen und Blocknamen werden weggelassen");
            let (x, y, rotation) = match block {
                NoteBlockNode::Text { x, y, rotation, .. } | NoteBlockNode::Image { x, y, rotation, .. } | NoteBlockNode::Table { x, y, rotation, .. } | NoteBlockNode::Math { x, y, rotation, .. } | NoteBlockNode::Ink { x, y, rotation, .. } | NoteBlockNode::Group { x, y, rotation, .. } => (*x, *y, *rotation),
            };
            if let NoteBlockNode::Group { children, .. } = block {
                if rotation != 0.0 {
                    self.losses.add("note.drawing.group-rotation-dropped", "the rotation of a group is left out", "die Drehung einer Gruppe wird weggelassen");
                }
                let children = self.nodes(children);
                nodes.push(DrawNode::Group { transform: SemioTransform::identity(), children });
                continue;
            }
            let Some(leaf) = self.leaf(block) else { continue };
            let half = rotation.to_radians() / 2.0;
            let transform = SemioTransform { translation: SemioPoint3 { x, y, z: 0.0 }, rotation: SemioQuaternion { x: 0.0, y: 0.0, z: half.sin(), w: half.cos() }, scale: SemioPoint3 { x: 1.0, y: 1.0, z: 1.0 } };
            nodes.push(DrawNode::Group { transform, children: vec![leaf] });
        }
        nodes
    }
}

/// 📤️ The note as a drawing of one layer, with a diagnostic for every kind of information the drawing cannot hold.
pub fn note_to_drawing(note: &NoteSnapshot) -> (SemioDrawingSnapshot, Vec<Diagnostic>) {
    let (width, height) = note_document_bounds(note);
    let mut writer = DrawingWriter { note, styles: Vec::new(), losses: Losses::default() };
    if note.title.is_some() {
        writer.losses.add("note.drawing.title-dropped", "the title is left out", "der Titel wird weggelassen");
    }
    note_wide_losses(note, &mut writer.losses);
    let children = writer.nodes(&note.blocks);
    let layers = vec![DrawLayer { id: "0".into(), name: "note".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }];
    let drawing = SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width: f64::from(width), height: f64::from(height), background: None }, styles: writer.styles, layers };
    (drawing, writer.losses.0)
}
//#endregion 🔖️NoteToDrawing

//#region 🔖️DrawingToNote
/// 📐️ Rotation in degrees and axis scales of an affine map, reporting what a block frame cannot take.
fn frame_of(m: &Affine, losses: &mut Losses) -> (f64, f64, f64) {
    let across = m[0].hypot(m[1]);
    let down = m[2].hypot(m[3]);
    if (m[0] * m[2] + m[1] * m[3]).abs() > 1e-9 * across * down || m[0] * m[3] - m[1] * m[2] < 0.0 {
        losses.add("note.drawing.skew-dropped", "skew and mirroring of texts and images are left out", "Scherung und Spiegelung von Texten und Bildern werden weggelassen");
    }
    (m[1].atan2(m[0]).to_degrees(), across, down)
}

fn extent(points: impl Iterator<Item = [f64; 2]>) -> Option<[f64; 4]> {
    points.fold(None, |found, [x, y]| Some(found.map_or([x, y, x, y], |[left, top, right, bottom]: [f64; 4]| [left.min(x), top.min(y), right.max(x), bottom.max(y)])))
}

struct DrawingReader<'a> {
    drawing: &'a SemioDrawingSnapshot,
    note: NoteSnapshot,
    losses: Losses,
    ids: NoteIdOwner,
    images: usize,
}

impl DrawingReader<'_> {
    fn node(&mut self, node: &DrawNode, m: &Affine, out: &mut Vec<NoteBlockNode>) {
        match node {
            DrawNode::Group { transform, children } => {
                let m = compose_affine(m, &semio_transform_affine(transform));
                if let [only] = children.as_slice() {
                    if !matches!(only, DrawNode::Group { .. }) {
                        return self.node(only, &m, out);
                    }
                }
                let mut inner = Vec::new();
                children.iter().for_each(|child| self.node(child, &m, &mut inner));
                out.push(self.group("Group", true, inner));
            }
            DrawNode::Path { segments, style } => self.path(segments, style.as_deref(), m, out),
            DrawNode::Text { value, at, style, metadata } => {
                let own = metadata.as_ref().and_then(|metadata| metadata.transform);
                let m = own.map_or(*m, |own| compose_affine(m, &own.as_array()));
                let [x, y] = transform_point(&m, [at.x, at.y]);
                let (rotation, _, scale) = frame_of(&m, &mut self.losses);
                let stated = metadata.as_ref().and_then(|metadata| metadata.size.as_ref()).and_then(DrawingSourceTextSize::as_unitless);
                if stated.is_none() {
                    self.losses.add("note.drawing.text-size-assumed", "a text without a plain size is set at 16", "ein Text ohne einfache Größenangabe wird in Größe 16 gesetzt");
                }
                if metadata.as_ref().is_some_and(|metadata| metadata.family.is_some()) {
                    self.losses.add("note.drawing.font-family-dropped", "font families are left out", "Schriftfamilien werden weggelassen");
                }
                let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
                if self.style(style.as_deref()).is_some_and(|style| style.fill.is_some_and(|fill| fill != black) || style.stroke.is_some() || style.paint.is_some()) {
                    self.losses.add("note.drawing.text-paint-dropped", "text colours and outlines are left out", "Textfarben und Textkonturen werden weggelassen");
                }
                let size = stated.unwrap_or(16.0) * scale;
                let (sin, cos) = rotation.to_radians().sin_cos();
                let paragraphs = lines_of(value);
                let longest = value.split('\n').map(|line| line.chars().count()).max().unwrap_or(0) as f64;
                let frame = [x + sin * size, y - cos * size, (longest * size * 0.6).max(size), paragraphs.len() as f64 * size * 1.4];
                self.losses.add("note.drawing.text-box-estimated", "the drawing states no text box, its size is estimated", "die Zeichnung nennt keinen Textrahmen, seine Größe wird geschätzt");
                let id = create_note_id(&mut self.ids, "text");
                out.push(text_block(id, "Text", frame, rotation, &paragraphs, size, "normal"));
            }
            DrawNode::Image { at, width, height, mime, bytes } => {
                if mime.is_empty() || bytes.is_empty() {
                    self.losses.add("note.drawing.image-unreadable", "an image without embedded data is left out", "ein Bild ohne eingebettete Daten wird weggelassen");
                    return;
                }
                let [x, y] = transform_point(m, [at.x, at.y]);
                let (rotation, across, down) = frame_of(m, &mut self.losses);
                self.images += 1;
                let image_key = format!("image-{}", self.images);
                self.note.assets.cold_insert(image_key.clone(), NoteImageAsset { mime: mime.clone(), data: data_uri(mime, bytes), width: None, height: None });
                let id = create_note_id(&mut self.ids, "image");
                out.push(NoteBlockNode::Image { id, name: IMAGE.into(), x, y, width: width * across, height: height * down, rotation, visible: true, locked: false, image_key });
            }
        }
    }

    fn style(&self, name: Option<&str>) -> Option<DrawStyle> {
        name.and_then(|name| self.drawing.styles.iter().find(|style| style.name == name)).cloned()
    }

    /// 🖋️ One ink stroke per subpath of the outline.
    fn path(&mut self, segments: &[PathSegment], style: Option<&str>, m: &Affine, out: &mut Vec<NoteBlockNode>) {
        let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
        let held = self.style(style);
        let scale = (m[0] * m[3] - m[1] * m[2]).abs().sqrt();
        let fill = held.as_ref().map_or(Some(black), |style| style.fill.or_else(|| style.paint.as_ref().and_then(|paint| paint.gradient.as_ref()).and_then(|gradient| gradient.stops.first()).map(|stop| stop.color)));
        let (color, width) = match (held.as_ref().and_then(|style| style.stroke), fill) {
            (Some(stroke), fill) => {
                if fill.is_some() {
                    self.losses.add("note.drawing.fills-dropped", "filled areas keep only their outline", "gefüllte Flächen behalten nur ihren Umriss");
                }
                (stroke, held.as_ref().and_then(|style| style.stroke_width).unwrap_or(1.0) * scale)
            }
            (None, Some(fill)) => {
                self.losses.add("note.drawing.fills-dropped", "filled areas keep only their outline", "gefüllte Flächen behalten nur ihren Umriss");
                (fill, 1.0)
            }
            (None, None) => {
                self.losses.add("note.drawing.invisible-shapes-dropped", "shapes without stroke or fill are left out", "Formen ohne Kontur und Füllung werden weggelassen");
                return;
            }
        };
        if held.as_ref().and_then(|style| style.paint.as_ref()).is_some_and(|paint| !paint.is_plain()) {
            self.losses.add("note.drawing.paint-dropped", "gradients, dashes, caps, joins and clips are left out", "Verläufe, Strichmuster, Linienenden, Verbindungen und Beschnitte werden weggelassen");
        }
        if segments.iter().any(|segment| !matches!(segment, PathSegment::MoveTo { .. } | PathSegment::LineTo { .. } | PathSegment::Close)) {
            self.losses.add("note.drawing.curves-flattened", "curves and arcs become polylines", "Kurven und Bögen werden zu Linienzügen");
        }
        let alpha = color.a * held.as_ref().and_then(|style| style.opacity).unwrap_or(1.0);
        let color = [color.r, color.g, color.b, alpha].map(f64::from);
        let subpaths = flatten_segments(segments, scale.max(1.0));
        if subpaths.is_empty() {
            self.losses.add("note.drawing.empty-shapes-dropped", "shapes without any line are left out", "Formen ohne jede Linie werden weggelassen");
        }
        for (mut points, closed) in subpaths {
            if closed {
                points.push(points[0]);
            }
            let points: Vec<[f64; 2]> = points.into_iter().map(|point| transform_point(m, point)).collect();
            let Some([left, top, right, bottom]) = extent(points.iter().copied()) else { continue };
            let points = points.into_iter().map(|[x, y]| [x - left, y - top]).collect();
            let id = create_note_id(&mut self.ids, "stroke");
            out.push(NoteBlockNode::Ink { id, name: "Ink".into(), x: left, y: top, width: (right - left).max(1.0), height: (bottom - top).max(1.0), rotation: 0.0, visible: true, locked: false, points, stroke_width: width, color });
        }
    }

    fn group(&mut self, name: &str, visible: bool, children: Vec<NoteBlockNode>) -> NoteBlockNode {
        let corners = children.iter().flat_map(|child| {
            let (x, y, width, height) = crate::schema::block_bounds(child);
            [[x, y], [x + width, y + height]]
        });
        let [left, top, right, bottom] = extent(corners).unwrap_or_default();
        let id = create_note_id(&mut self.ids, "group");
        NoteBlockNode::Group { id, name: name.into(), x: left, y: top, width: right - left, height: bottom - top, rotation: 0.0, visible, locked: false, children }
    }

    fn layer(&mut self, layer: &DrawLayer) -> Vec<NoteBlockNode> {
        let mut blocks = Vec::new();
        match &layer.root {
            DrawNode::Group { transform, children } => {
                let m = semio_transform_affine(transform);
                children.iter().for_each(|child| self.node(child, &m, &mut blocks));
            }
            leaf => self.node(leaf, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut blocks),
        }
        blocks
    }
}

fn hide(block: &mut NoteBlockNode) {
    match block {
        NoteBlockNode::Text { visible, .. } | NoteBlockNode::Image { visible, .. } | NoteBlockNode::Table { visible, .. } | NoteBlockNode::Math { visible, .. } | NoteBlockNode::Ink { visible, .. } | NoteBlockNode::Group { visible, .. } => *visible = false,
    }
}

/// 📥️ The smallest note holding `drawing`: paths as ink, texts and images in place, with a diagnostic for every loss.
pub fn drawing_to_note(drawing: &SemioDrawingSnapshot) -> (NoteSnapshot, Vec<Diagnostic>) {
    let ids = NoteIdOwner::new(format!("drawing-import:{}", drawing.layers.len()), 0);
    let mut reader = DrawingReader { drawing, note: empty_note_snapshot(), losses: Losses::default(), ids, images: 0 };
    if let [layer] = drawing.layers.as_slice() {
        let mut blocks = reader.layer(layer);
        if !layer.visible {
            blocks.iter_mut().for_each(hide);
        }
        reader.note.blocks = blocks;
    } else {
        for layer in &drawing.layers {
            reader.losses.add("note.drawing.layers-grouped", "layers become groups", "Ebenen werden zu Gruppen");
            let blocks = reader.layer(layer);
            let group = reader.group(&layer.name, layer.visible, blocks);
            reader.note.blocks.push(group);
        }
    }
    if drawing.canvas.background.is_some() {
        reader.losses.add("note.drawing.background-dropped", "the background colour is left out", "die Hintergrundfarbe wird weggelassen");
    }
    let (width, height) = note_document_bounds(&reader.note);
    if drawing.canvas.width > 0.0 && drawing.canvas.height > 0.0 && (drawing.canvas.width.round() != f64::from(width) || drawing.canvas.height.round() != f64::from(height)) {
        reader.losses.add("note.drawing.canvas-size-dropped", "a note has no fixed canvas size", "eine Notiz hat keine feste Seitengröße");
    }
    if !reader.note.blocks.is_empty() {
        reader.note.id = create_note_id(&mut reader.ids, "note");
    }
    (reader.note, reader.losses.0)
}
//#endregion 🔖️DrawingToNote

//#region 🔖️Edges
fn refused(message: impl Into<String>) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.into()))
}

fn hub_bytes(payload: &IoPayload) -> Result<&[u8], IoError> {
    match payload {
        IoPayload::Binary(bytes) => Ok(bytes),
        IoPayload::Text(_) => Err(refused("a hub payload is binary | die Nutzlast eines Hubformats ist binär")),
    }
}

/// 📤️ `s.note.note` → `s.stdio.semio@v1/document`.
pub struct NoteIntoDocument;

impl Serializer<NoteSnapshot> for NoteIntoDocument {
    const INTO: Dialect = DOCUMENT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &NoteSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (document, diagnostics) = note_to_document(from);
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&document)), diagnostics })
    }
}

/// 📥️ `s.stdio.semio@v1/document` → `s.note.note`.
pub struct DocumentIntoNote;

impl Deserializer<NoteSnapshot> for DocumentIntoNote {
    const FROM: Dialect = DOCUMENT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<NoteSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let document = <SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::decode_pack(hub_bytes(payload)?).map_err(|error| refused(format!("{error:?}")))?;
        let (note, diagnostics) = document_to_note(&document);
        Ok(IoOutcome { value: note, diagnostics })
    }
}

/// 📤️ `s.note.note` → `s.stdio.semio@v1/drawing`.
pub struct NoteIntoDrawing;

impl Serializer<NoteSnapshot> for NoteIntoDrawing {
    const INTO: Dialect = DRAWING_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &NoteSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (drawing, diagnostics) = note_to_drawing(from);
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&drawing)), diagnostics })
    }
}

/// 📥️ `s.stdio.semio@v1/drawing` → `s.note.note`.
pub struct DrawingIntoNote;

impl Deserializer<NoteSnapshot> for DrawingIntoNote {
    const FROM: Dialect = DRAWING_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<NoteSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let drawing = <SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(hub_bytes(payload)?).map_err(|error| refused(format!("{error:?}")))?;
        let (note, diagnostics) = drawing_to_note(&drawing);
        Ok(IoOutcome { value: note, diagnostics })
    }
}
//#endregion 🔖️Edges

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
