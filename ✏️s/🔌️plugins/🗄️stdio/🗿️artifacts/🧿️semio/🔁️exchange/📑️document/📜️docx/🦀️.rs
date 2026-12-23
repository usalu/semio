//! 📜️ Documents as a WordprocessingML package: heading, quote and code styles, numbering, tables, drawings and hyperlinks over the docx and OPC codecs.

#[path = "📥️read/🦀️.rs"]
mod import;

pub use import::document;
pub(crate) use import::read;

use crate::{find_image, image_size, merge_runs, DocBlock, DocImage, DocListItem, DocRun, DocTableRow, ExchangeError, LossKind, Losses, SemioDocumentSnapshot, MONOSPACE};
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{DocxSnapshot, DocxXmlPart};
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{MAIN_DOCUMENT_CONTENT_TYPE, MAIN_DOCUMENT_PART, REL_TYPE_STYLES, R_NS, STYLES_CONTENT_TYPE, STYLES_PART, STYLES_REL_TARGET, W_NS};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use semio_s_artifact_stdio_zip::opc::{OpcPackage, OpcTargetMode, RELS_CONTENT_TYPE, REL_TYPE_OFFICE_DOCUMENT};

const NUMBERING_PART: &str = "word/numbering.xml";
const NUMBERING_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml";
const REL_TYPE_NUMBERING: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering";
const REL_TYPE_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const REL_TYPE_HYPERLINK: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";
const DRAWING_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const PICTURE_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const PLACEMENT_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const EMU_PER_PIXEL: f64 = 9525.0;
const MAX_LEVEL: usize = 8;
/// 🔖️ Marks the styles this exporter adds, so that they are not read back as document styles.
const GENERATED_RSID: &str = "5E4D1012";
const QUOTE_COLOR: &str = "8C8C8C";
const QUOTE_STEP: usize = 4;
const AUTO_SIZE: &str = "semio-auto:";
const QUOTE_STYLE: &str = "Quote";
const CODE_STYLE: &str = "SourceCode";
const SEPARATOR_STYLE: &str = "Separator";
const MARKER_STYLE: &str = "ListMarker";
const LINK_STYLE: &str = "Hyperlink";
const VERBATIM_STYLE: &str = "VerbatimChar";

fn element(name: &str, attributes: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attributes.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn leaf(name: &str, attributes: &[(&str, &str)]) -> XmlNode {
    element(name, attributes, Vec::new())
}

fn value(name: &str, value: &str) -> XmlNode {
    leaf(name, &[("w:val", value)])
}

fn xml(root: XmlNode) -> XmlDocument {
    XmlDocument { root: Some(root), doctype: None, declaration: None, prolog: Vec::new(), epilog: Vec::new() }
}

fn hex_color(color: &str) -> Option<String> {
    let color = color.trim().trim_start_matches('#');
    (color.len() == 6 && color.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| color.to_ascii_uppercase())
}

fn text_nodes(text: &str) -> Vec<XmlNode> {
    let mut nodes = Vec::new();
    let mut buffer = String::new();
    let flush = |buffer: &mut String, nodes: &mut Vec<XmlNode>| {
        if !buffer.is_empty() {
            nodes.push(element("w:t", &[("xml:space", "preserve")], vec![XmlNode::Text { text: std::mem::take(buffer) }]));
        }
    };
    for character in text.replace("\r\n", "\n").chars() {
        match character {
            '\n' => {
                flush(&mut buffer, &mut nodes);
                nodes.push(leaf("w:br", &[]));
            }
            '\t' => {
                flush(&mut buffer, &mut nodes);
                nodes.push(leaf("w:tab", &[]));
            }
            character if character.is_control() => {}
            character => buffer.push(character),
        }
    }
    flush(&mut buffer, &mut nodes);
    nodes
}

/// 📍️ Where a block sits: quote depth and, inside a list item, its level and list instance.
#[derive(Clone, Copy, Default)]
struct Place {
    quote: usize,
    item: Option<(usize, usize)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Previous {
    Other,
    Table,
    Quote,
}

struct Writer<'a, 'l> {
    document: &'a SemioDocumentSnapshot,
    losses: &'l mut Losses,
    package: OpcPackage,
    lists: Vec<bool>,
    media: Vec<(&'a str, String)>,
    drawings: usize,
    codes: Vec<String>,
}

impl<'a> Writer<'a, '_> {
    fn properties(&self, style: Option<&str>, place: &mut Place, outline: Option<u8>) -> Vec<XmlNode> {
        let mut properties = Vec::new();
        properties.extend(style.map(|style| value("w:pStyle", style)));
        if let Some((level, number)) = place.item {
            properties.push(element("w:numPr", &[], vec![value("w:ilvl", &level.to_string()), value("w:numId", &number.to_string())]));
            place.item = Some((level, 0));
        }
        if place.quote > 0 {
            let space = (place.quote * QUOTE_STEP).min(31).to_string();
            properties.push(element("w:pBdr", &[], vec![leaf("w:left", &[("w:val", "single"), ("w:sz", "18"), ("w:space", &space), ("w:color", QUOTE_COLOR)])]));
        }
        let indent = place.quote * 360 + place.item.filter(|(_, number)| *number == 0).map_or(0, |(level, _)| (level + 1) * 720);
        if indent > 0 {
            properties.push(leaf("w:ind", &[("w:left", &indent.to_string())]));
        }
        properties.extend(outline.map(|level| value("w:outlineLvl", &(level.saturating_sub(1)).to_string())));
        properties
    }

    fn paragraph(&mut self, style: Option<&str>, place: &mut Place, outline: Option<u8>, content: Vec<XmlNode>) -> XmlNode {
        let properties = self.properties(style, place, outline);
        let mut children = Vec::new();
        if !properties.is_empty() {
            children.push(element("w:pPr", &[], properties));
        }
        children.extend(content);
        element("w:p", &[], children)
    }

    fn run(&mut self, run: &DocRun, linked: bool) -> XmlNode {
        let style = &run.style;
        let monospace = style.font.as_deref() == Some(MONOSPACE);
        let mut properties = Vec::new();
        if monospace {
            properties.push(value("w:rStyle", VERBATIM_STYLE));
        } else if linked {
            properties.push(value("w:rStyle", LINK_STYLE));
        }
        if monospace {
            properties.push(leaf("w:rFonts", &[("w:ascii", "Courier New"), ("w:hAnsi", "Courier New"), ("w:cs", "Courier New")]));
        } else if let Some(font) = &style.font {
            properties.push(leaf("w:rFonts", &[("w:ascii", font), ("w:hAnsi", font), ("w:cs", font)]));
        }
        if style.bold {
            properties.push(leaf("w:b", &[]));
        }
        if style.italic {
            properties.push(leaf("w:i", &[]));
        }
        if let Some(color) = &style.color {
            match hex_color(color) {
                Some(color) => properties.push(value("w:color", &color)),
                None => self.losses.add(LossKind::FormattingDropped, "color"),
            }
        }
        if let Some(size) = style.size.filter(|size| size.is_finite() && *size > 0.0) {
            properties.push(value("w:sz", &((size * 2.0).round() as u64).to_string()));
        }
        if style.underline {
            properties.push(value("w:u", "single"));
        }
        let mut children = Vec::new();
        if !properties.is_empty() {
            children.push(element("w:rPr", &[], properties));
        }
        children.extend(text_nodes(&run.text));
        element("w:r", &[], children)
    }

    fn external(&mut self, rel_type: &str, target: &str) -> String {
        let id = self.package.add_generated_relationship(MAIN_DOCUMENT_PART, rel_type, target);
        if let Some(relationship) = self.package.relationships.relationships_mut(MAIN_DOCUMENT_PART).and_then(|list| list.last_mut()) {
            relationship.target_mode = OpcTargetMode::External;
        }
        id
    }

    fn runs(&mut self, runs: &[DocRun]) -> Vec<XmlNode> {
        let runs = merge_runs(runs);
        let mut out = Vec::new();
        let mut at = 0;
        while at < runs.len() {
            let link = runs[at].style.link.clone();
            let end = at + runs[at..].iter().take_while(|run| run.style.link == link).count();
            let nodes: Vec<XmlNode> = runs[at..end].iter().map(|run| self.run(run, link.is_some())).collect();
            match link.as_deref() {
                None => out.extend(nodes),
                Some(link) => match link.strip_prefix('#') {
                    Some(anchor) => out.push(element("w:hyperlink", &[("w:anchor", anchor)], nodes)),
                    None => {
                        let id = self.external(REL_TYPE_HYPERLINK, link);
                        out.push(element("w:hyperlink", &[("r:id", &id)], nodes));
                    }
                },
            }
            at = end;
        }
        out
    }

    fn media(&mut self, image: &'a DocImage) -> Option<String> {
        if let Some((_, id)) = self.media.iter().find(|(known, _)| *known == image.id) {
            return Some(id.clone());
        }
        let extension = match image.mime.as_str() {
            "image/png" => "png",
            "image/jpeg" => "jpeg",
            "image/gif" => "gif",
            "image/bmp" => "bmp",
            "image/tiff" => "tiff",
            _ => return None,
        };
        let target = format!("media/image{}.{extension}", self.media.len() + 1);
        self.package.content_types.set_default(extension, &image.mime);
        self.package.set_part(&format!("word/{target}"), &image.mime, image.bytes.clone());
        let id = self.package.add_generated_relationship(MAIN_DOCUMENT_PART, REL_TYPE_IMAGE, &target);
        self.media.push((&image.id, id.clone()));
        Some(id)
    }

    fn drawing(&mut self, image_id: &str, alt: &str, width: Option<f64>, height: Option<f64>) -> Option<XmlNode> {
        let image = find_image(self.document, image_id)?;
        let relationship = self.media(image)?;
        self.drawings += 1;
        let (natural_width, natural_height) = image_size(&image.bytes).map_or((96.0, 96.0), |(width, height)| (f64::from(width.max(1)), f64::from(height.max(1))));
        let shown_width = width.unwrap_or_else(|| height.map_or(natural_width, |height| height * natural_width / natural_height));
        let shown_height = height.unwrap_or_else(|| shown_width * natural_height / natural_width);
        let emu = |pixels: f64| ((pixels * EMU_PER_PIXEL).round().max(1.0) as u64).to_string();
        let (across, down) = (emu(shown_width), emu(shown_height));
        let number = self.drawings.to_string();
        let auto = format!("{AUTO_SIZE}{}{}", if width.is_none() { "w" } else { "" }, if height.is_none() { "h" } else { "" });
        let picture = element("pic:pic", &[("xmlns:pic", PICTURE_NS)], vec![
            element("pic:nvPicPr", &[], vec![leaf("pic:cNvPr", &[("id", &number), ("name", image_id)]), leaf("pic:cNvPicPr", &[])]),
            element("pic:blipFill", &[], vec![leaf("a:blip", &[("r:embed", &relationship)]), element("a:stretch", &[], vec![leaf("a:fillRect", &[])])]),
            element("pic:spPr", &[], vec![element("a:xfrm", &[], vec![leaf("a:off", &[("x", "0"), ("y", "0")]), leaf("a:ext", &[("cx", &across), ("cy", &down)])]), element("a:prstGeom", &[("prst", "rect")], vec![leaf("a:avLst", &[])])]),
        ]);
        let inline = element("wp:inline", &[("distT", "0"), ("distB", "0"), ("distL", "0"), ("distR", "0")], vec![
            leaf("wp:extent", &[("cx", &across), ("cy", &down)]),
            leaf("wp:docPr", &[("id", &number), ("name", image_id), ("descr", alt), ("title", &auto)]),
            element("a:graphic", &[("xmlns:a", DRAWING_NS)], vec![element("a:graphicData", &[("uri", PICTURE_NS)], vec![picture])]),
        ]);
        Some(element("w:r", &[], vec![element("w:drawing", &[], vec![inline])]))
    }

    fn table(&mut self, rows: &'a [DocTableRow]) -> XmlNode {
        let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0).max(1);
        let borders = ["top", "left", "bottom", "right", "insideH", "insideV"].iter().map(|side| leaf(&format!("w:{side}"), &[("w:val", "single"), ("w:sz", "4"), ("w:space", "0"), ("w:color", "auto")])).collect();
        let mut children = vec![
            element("w:tblPr", &[], vec![leaf("w:tblW", &[("w:w", "0"), ("w:type", "auto")]), element("w:tblBorders", &[], borders)]),
            element("w:tblGrid", &[], (0..columns).map(|_| leaf("w:gridCol", &[("w:w", &(9000 / columns).to_string())])).collect()),
        ];
        for row in rows {
            let cells = row.cells.iter().map(|cell| {
                let mut content = vec![element("w:tcPr", &[], vec![leaf("w:tcW", &[("w:w", "0"), ("w:type", "auto")])])];
                content.extend(self.blocks(&cell.blocks, Place::default()));
                if cell.blocks.is_empty() || matches!(cell.blocks.last(), Some(DocBlock::Table { .. })) {
                    content.push(leaf("w:p", &[]));
                }
                element("w:tc", &[], content)
            }).collect();
            children.push(element("w:tr", &[], cells));
        }
        element("w:tbl", &[], children)
    }

    fn item(&mut self, item: &'a DocListItem, level: usize, number: usize, quote: usize, out: &mut Vec<XmlNode>) {
        let mut place = Place { quote, item: Some((level, number)) };
        if !matches!(item.blocks.first(), Some(DocBlock::Paragraph { .. } | DocBlock::Heading { .. } | DocBlock::Code { .. } | DocBlock::Image { .. })) {
            let marker = self.paragraph(Some(MARKER_STYLE), &mut place, None, Vec::new());
            out.push(marker);
        }
        let mut previous = Previous::Other;
        for block in &item.blocks {
            self.block(block, &mut place, &mut previous, out);
        }
    }

    fn block(&mut self, block: &'a DocBlock, place: &mut Place, previous: &mut Previous, out: &mut Vec<XmlNode>) {
        let kind = match block {
            DocBlock::Table { .. } => Previous::Table,
            DocBlock::Quote { .. } => Previous::Quote,
            _ => Previous::Other,
        };
        if kind != Previous::Other && kind == *previous {
            let separator = self.paragraph(Some(SEPARATOR_STYLE), &mut Place { quote: place.quote, item: place.item.map(|(level, _)| (level, 0)) }, None, Vec::new());
            out.push(separator);
        }
        *previous = kind;
        match block {
            DocBlock::Paragraph { style_id, runs } => {
                let style = style_id.as_deref().or((place.quote > 0).then_some(QUOTE_STYLE));
                let content = self.runs(runs);
                let node = self.paragraph(style, place, None, content);
                out.push(node);
            }
            DocBlock::Heading { level, style_id, runs } => {
                let level = (*level).clamp(1, 6);
                let builtin = format!("Heading{level}");
                let content = self.runs(runs);
                let node = self.paragraph(Some(style_id.as_deref().unwrap_or(&builtin)), place, style_id.is_some().then_some(level), content);
                out.push(node);
            }
            DocBlock::Code { language, text } => {
                let style = match language.as_deref().filter(|language| !language.is_empty()) {
                    Some(language) => {
                        if !self.codes.iter().any(|known| known == language) {
                            self.codes.push(language.to_string());
                        }
                        format!("{CODE_STYLE}_{language}")
                    }
                    None => CODE_STYLE.to_string(),
                };
                let content = if text.is_empty() { Vec::new() } else { vec![element("w:r", &[], text_nodes(text))] };
                let node = self.paragraph(Some(&style), place, None, content);
                out.push(node);
            }
            DocBlock::Image { image_id, alt, width, height } => {
                let content = match self.drawing(image_id, alt, *width, *height) {
                    Some(drawing) => vec![drawing],
                    None => {
                        self.losses.add(LossKind::ImageDropped, image_id);
                        vec![element("w:r", &[], text_nodes(alt))]
                    }
                };
                let node = self.paragraph(None, place, None, content);
                out.push(node);
            }
            DocBlock::PageBreak => {
                let content = vec![element("w:r", &[], vec![leaf("w:br", &[("w:type", "page")])])];
                let node = self.paragraph(None, place, None, content);
                out.push(node);
            }
            DocBlock::List { ordered, items } => {
                let (level, quote) = (place.item.map_or(0, |(level, _)| level + 1), place.quote);
                if level > MAX_LEVEL {
                    self.losses.add(LossKind::ListFlattened, "");
                }
                self.lists.push(*ordered);
                let number = self.lists.len();
                items.iter().for_each(|item| self.item(item, level.min(MAX_LEVEL), number, quote, out));
            }
            DocBlock::Table { rows } => {
                if place.item.is_some() {
                    self.losses.add(LossKind::ListFlattened, "table");
                }
                if place.quote > 0 {
                    self.losses.add(LossKind::UnsupportedBlock, "quoted table");
                }
                let table = self.table(rows);
                out.push(table);
            }
            DocBlock::Quote { blocks } => {
                if blocks.is_empty() {
                    self.losses.add(LossKind::UnsupportedBlock, "empty quote");
                }
                let mut inner = Place { quote: place.quote + 1, item: place.item };
                let mut previous = Previous::Other;
                blocks.iter().for_each(|block| self.block(block, &mut inner, &mut previous, out));
                place.item = inner.item;
            }
        }
    }

    fn blocks(&mut self, blocks: &'a [DocBlock], mut place: Place) -> Vec<XmlNode> {
        let mut out = Vec::new();
        let mut previous = Previous::Other;
        blocks.iter().for_each(|block| self.block(block, &mut place, &mut previous, &mut out));
        out
    }

    fn styles(&self) -> XmlDocument {
        let own = &self.document.styles;
        let mut styles: Vec<XmlNode> = own.iter().map(|style| {
            let mut children = vec![value("w:name", &style.name)];
            children.extend(style.based_on.as_deref().map(|base| value("w:basedOn", base)));
            element("w:style", &[("w:type", "paragraph"), ("w:styleId", &style.id)], children)
        }).collect();
        let mut add = |kind: &str, id: &str, name: &str, paragraph: Vec<XmlNode>, run: Vec<XmlNode>| {
            if own.iter().any(|style| style.id == id) {
                return;
            }
            let mut children = vec![value("w:name", name), value("w:rsid", GENERATED_RSID), leaf("w:qFormat", &[])];
            if !paragraph.is_empty() {
                children.push(element("w:pPr", &[], paragraph));
            }
            if !run.is_empty() {
                children.push(element("w:rPr", &[], run));
            }
            styles.push(element("w:style", &[("w:type", kind), ("w:styleId", id)], children));
        };
        for (level, size) in (1..=6u8).zip(["32", "28", "26", "24", "22", "22"]) {
            add("paragraph", &format!("Heading{level}"), &format!("heading {level}"), vec![leaf("w:keepNext", &[]), value("w:outlineLvl", &(level - 1).to_string())], vec![leaf("w:b", &[]), value("w:sz", size)]);
        }
        let mono = || leaf("w:rFonts", &[("w:ascii", "Courier New"), ("w:hAnsi", "Courier New"), ("w:cs", "Courier New")]);
        add("paragraph", QUOTE_STYLE, "Quote", Vec::new(), vec![leaf("w:i", &[])]);
        add("paragraph", CODE_STYLE, "Source Code", Vec::new(), vec![mono(), value("w:sz", "18")]);
        for language in &self.codes {
            add("paragraph", &format!("{CODE_STYLE}_{language}"), &format!("Source Code ({language})"), Vec::new(), vec![mono(), value("w:sz", "18")]);
        }
        add("paragraph", SEPARATOR_STYLE, "Separator", Vec::new(), vec![value("w:sz", "4")]);
        add("paragraph", MARKER_STYLE, "List Marker", Vec::new(), Vec::new());
        add("character", LINK_STYLE, "Hyperlink", Vec::new(), vec![value("w:color", "0563C1"), value("w:u", "single")]);
        add("character", VERBATIM_STYLE, "Verbatim Char", Vec::new(), vec![mono()]);
        xml(element("w:styles", &[("xmlns:w", W_NS)], styles))
    }

    fn numbering(&self) -> XmlDocument {
        let definition = |id: &str, ordered: bool| {
            let levels = (0..=MAX_LEVEL).map(|level| {
                let text = if ordered { format!("%{}.", level + 1) } else { ["•", "◦", "▪"][level % 3].to_string() };
                element("w:lvl", &[("w:ilvl", &level.to_string())], vec![
                    value("w:start", "1"),
                    value("w:numFmt", if ordered { "decimal" } else { "bullet" }),
                    value("w:lvlText", &text),
                    element("w:pPr", &[], vec![leaf("w:ind", &[("w:left", &((level + 1) * 720).to_string()), ("w:hanging", "360")])]),
                ])
            }).collect();
            element("w:abstractNum", &[("w:abstractNumId", id)], levels)
        };
        let mut children = vec![definition("0", false), definition("1", true)];
        children.extend(self.lists.iter().enumerate().map(|(index, ordered)| {
            let mut parts = vec![value("w:abstractNumId", if *ordered { "1" } else { "0" })];
            if *ordered {
                parts.extend((0..=MAX_LEVEL).map(|level| element("w:lvlOverride", &[("w:ilvl", &level.to_string())], vec![value("w:startOverride", "1")])));
            }
            element("w:num", &[("w:numId", &(index + 1).to_string())], parts)
        }));
        xml(element("w:numbering", &[("xmlns:w", W_NS)], children))
    }
}

fn part(path: &str, content_type: &str, document: XmlDocument) -> Result<DocxXmlPart, ExchangeError> {
    DocxXmlPart::try_from_document(path.into(), content_type.into(), document).map_err(|error| ExchangeError::new(format!("{error:?}")))
}

/// 📤️ The package snapshot of a document.
pub fn snapshot(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Result<DocxSnapshot, ExchangeError> {
    let mut package = OpcPackage::empty();
    package.content_types.set_default("rels", RELS_CONTENT_TYPE);
    package.content_types.set_default("xml", "application/xml");
    package.content_types.set_override(MAIN_DOCUMENT_PART, MAIN_DOCUMENT_CONTENT_TYPE);
    package.content_types.set_override(STYLES_PART, STYLES_CONTENT_TYPE);
    package.content_types.set_override(NUMBERING_PART, NUMBERING_CONTENT_TYPE);
    package.add_generated_relationship("", REL_TYPE_OFFICE_DOCUMENT, MAIN_DOCUMENT_PART);
    package.add_generated_relationship(MAIN_DOCUMENT_PART, REL_TYPE_STYLES, STYLES_REL_TARGET);
    package.add_generated_relationship(MAIN_DOCUMENT_PART, REL_TYPE_NUMBERING, "numbering.xml");
    let mut writer = Writer { document, losses, package, lists: Vec::new(), media: Vec::new(), drawings: 0, codes: Vec::new() };
    let body = writer.blocks(&document.blocks, Place::default());
    for image in &document.images {
        if !writer.media.iter().any(|(id, _)| *id == image.id) {
            writer.losses.add(LossKind::ImageDropped, &image.id);
        }
    }
    let main = xml(element("w:document", &[("xmlns:w", W_NS), ("xmlns:r", R_NS), ("xmlns:wp", PLACEMENT_NS), ("xmlns:a", DRAWING_NS), ("xmlns:pic", PICTURE_NS)], vec![element("w:body", &[], body)]));
    let parts = vec![part(MAIN_DOCUMENT_PART, MAIN_DOCUMENT_CONTENT_TYPE, main)?, part(STYLES_PART, STYLES_CONTENT_TYPE, writer.styles())?, part(NUMBERING_PART, NUMBERING_CONTENT_TYPE, writer.numbering())?];
    DocxSnapshot::from_parts(writer.package, parts).map_err(|error| ExchangeError::new(format!("{error:?}")))
}

pub(crate) fn write(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Result<Vec<u8>, ExchangeError> {
    encode_docx(&snapshot(document, losses)?).map_err(|error| ExchangeError::new(format!("{error:?}")))
}
