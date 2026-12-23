//! 📥️ Reads a WordprocessingML package back into blocks: styles, numbering, drawings and hyperlinks.

use super::{AUTO_SIZE, CODE_STYLE, EMU_PER_PIXEL, GENERATED_RSID, NUMBERING_PART, QUOTE_COLOR, QUOTE_STEP, QUOTE_STYLE, VERBATIM_STYLE};
use crate::{add_image, merge_runs, DocBlock, DocListItem, DocRun, DocStyle, DocTableCell, DocTableRow, ExchangeError, LossKind, Losses, RunStyle, SemioDocumentSnapshot, MONOSPACE};
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::document::main_document_path;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcPackage, OpcTargetMode};
use std::collections::HashMap;

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn children(node: &XmlNode) -> &[XmlNode] {
    match node {
        XmlNode::Element { children, .. } => children,
        _ => &[],
    }
}

fn tag(node: &XmlNode) -> &str {
    match node {
        XmlNode::Element { name, .. } => local(name),
        _ => "",
    }
}

fn attribute<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a str> {
    match node {
        XmlNode::Element { attrs, .. } => attrs.iter().find(|attribute| !attribute.name.starts_with("xmlns") && local(&attribute.name) == wanted).map(|attribute| attribute.value.as_str()),
        _ => None,
    }
}

fn child<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a XmlNode> {
    children(node).iter().find(|child| tag(child) == wanted)
}

fn child_value<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a str> {
    child(node, wanted).and_then(|child| attribute(child, "val"))
}

fn descendant<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a XmlNode> {
    children(node).iter().find_map(|child| if tag(child) == wanted { Some(child) } else { descendant(child, wanted) })
}

fn enabled(node: &XmlNode) -> bool {
    !matches!(attribute(node, "val"), Some("0" | "false" | "off" | "none"))
}

#[derive(Default)]
struct Style {
    name: String,
    outline: Option<u8>,
    number: Option<(usize, usize)>,
    generated: bool,
}

fn numbering_of(properties: &XmlNode) -> Option<(usize, Option<usize>)> {
    let numbering = child(properties, "numPr")?;
    let level = child_value(numbering, "ilvl").and_then(|level| level.parse().ok()).unwrap_or(0);
    Some((level, child_value(numbering, "numId").and_then(|number| number.parse().ok())))
}

/// 🧱️ One paragraph or table with the quote depth and list position it was written at.
struct Entry {
    quote: usize,
    list: Option<(usize, usize)>,
    block: Option<DocBlock>,
}

enum Piece {
    Runs(Vec<DocRun>),
    Image(DocBlock),
    PageBreak,
}

struct Reader<'l> {
    document: SemioDocumentSnapshot,
    losses: &'l mut Losses,
    package: OpcPackage,
    main: String,
    styles: HashMap<String, Style>,
    ordered: HashMap<(usize, usize), bool>,
}

impl Reader<'_> {
    fn target(&self, id: &str) -> Option<(String, bool)> {
        let relationship = self.package.relationships_for(&self.main).iter().find(|relationship| relationship.id == id)?;
        let external = relationship.target_mode == OpcTargetMode::External;
        Some((if external { relationship.target.clone() } else { resolve_relationship_target(&self.main, &relationship.target) }, external))
    }

    fn image(&mut self, drawing: &XmlNode) -> Option<DocBlock> {
        let relationship = descendant(drawing, "blip").and_then(|blip| attribute(blip, "embed"))?;
        let (path, external) = self.target(relationship)?;
        if external {
            return None;
        }
        let part = self.package.part(&path)?;
        let (mime, bytes) = (part.content_type.clone(), part.bytes.clone());
        let properties = descendant(drawing, "docPr");
        let name = properties.and_then(|properties| attribute(properties, "name")).unwrap_or_default();
        let alt = properties.and_then(|properties| attribute(properties, "descr")).unwrap_or_default().to_string();
        let auto = properties.and_then(|properties| attribute(properties, "title")).and_then(|title| title.strip_prefix(AUTO_SIZE)).unwrap_or_default().to_string();
        let extent = descendant(drawing, "extent");
        let size = |wanted: &str, flag: char| {
            let emu: f64 = extent.and_then(|extent| attribute(extent, wanted))?.parse().ok()?;
            (!auto.contains(flag)).then(|| (emu / EMU_PER_PIXEL * 100.0).round() / 100.0)
        };
        let (width, height) = (size("cx", 'w'), size("cy", 'h'));
        let image_id = add_image(&mut self.document.images, name, &mime, bytes);
        Some(DocBlock::Image { image_id, alt, width, height })
    }

    fn run(&mut self, node: &XmlNode, link: Option<&str>, pieces: &mut Vec<Piece>) {
        let mut style = RunStyle { link: link.map(str::to_string), ..RunStyle::default() };
        if let Some(properties) = child(node, "rPr") {
            let mut verbatim = false;
            for property in children(properties) {
                match tag(property) {
                    "b" => style.bold = enabled(property),
                    "i" => style.italic = enabled(property),
                    "u" => style.underline = enabled(property),
                    "color" => style.color = attribute(property, "val").filter(|color| *color != "auto").map(|color| format!("#{color}")),
                    "sz" => style.size = attribute(property, "val").and_then(|size| size.parse::<f64>().ok()).map(|size| size / 2.0),
                    "rFonts" => style.font = attribute(property, "ascii").or(attribute(property, "hAnsi")).map(str::to_string),
                    "rStyle" => verbatim = attribute(property, "val") == Some(VERBATIM_STYLE),
                    "szCs" | "bCs" | "iCs" | "lang" | "noProof" => {}
                    _ => self.losses.add(LossKind::FormattingDropped, "run"),
                }
            }
            if verbatim {
                style.font = Some(MONOSPACE.into());
            }
        }
        let mut text = String::new();
        let flush = |text: &mut String, pieces: &mut Vec<Piece>| {
            if text.is_empty() {
                return;
            }
            let run = DocRun { text: std::mem::take(text), style: style.clone() };
            match pieces.last_mut() {
                Some(Piece::Runs(runs)) => runs.push(run),
                _ => pieces.push(Piece::Runs(vec![run])),
            }
        };
        for content in children(node) {
            match tag(content) {
                "t" => children(content).iter().for_each(|node| {
                    if let XmlNode::Text { text: part } | XmlNode::CData { text: part } = node {
                        text.push_str(part);
                    }
                }),
                "tab" => text.push('\t'),
                "cr" => text.push('\n'),
                "noBreakHyphen" => text.push('-'),
                "br" if attribute(content, "type") == Some("page") => {
                    flush(&mut text, pieces);
                    pieces.push(Piece::PageBreak);
                }
                "br" => text.push('\n'),
                "drawing" => {
                    flush(&mut text, pieces);
                    match self.image(content) {
                        Some(image) => pieces.push(Piece::Image(image)),
                        None => self.losses.add(LossKind::ImageDropped, "drawing"),
                    }
                }
                "pict" | "object" => self.losses.add(LossKind::ImageDropped, "object"),
                "footnoteReference" | "endnoteReference" | "commentReference" | "fldChar" | "instrText" | "sym" => self.losses.add(LossKind::UnsupportedBlock, tag(content)),
                _ => {}
            }
        }
        flush(&mut text, pieces);
    }

    fn inline(&mut self, node: &XmlNode, link: Option<&str>, pieces: &mut Vec<Piece>) {
        for content in children(node) {
            match tag(content) {
                "r" => self.run(content, link, pieces),
                "hyperlink" => {
                    let target = match attribute(content, "id").and_then(|id| self.target(id)) {
                        Some((target, _)) => Some(target),
                        None => attribute(content, "anchor").map(|anchor| format!("#{anchor}")),
                    };
                    self.inline(content, target.as_deref(), pieces);
                }
                "ins" | "smartTag" | "sdt" | "sdtContent" | "fldSimple" | "customXml" => self.inline(content, link, pieces),
                _ => {}
            }
        }
    }

    fn paragraph(&mut self, node: &XmlNode, entries: &mut Vec<Entry>) {
        let properties = child(node, "pPr");
        let id = properties.and_then(|properties| child_value(properties, "pStyle")).map(str::to_string);
        let style = id.as_ref().and_then(|id| self.styles.get(id));
        let generated = style.is_some_and(|style| style.generated);
        let name = style.map(|style| style.name.to_ascii_lowercase()).unwrap_or_default();
        let outline = properties.and_then(|properties| child_value(properties, "outlineLvl")).and_then(|level| level.parse::<u8>().ok()).or_else(|| style.and_then(|style| style.outline)).filter(|level| *level < 9);
        let heading = name.strip_prefix("heading ").and_then(|level| level.parse::<u8>().ok()).or_else(|| id.as_deref().and_then(|id| id.strip_prefix("Heading")).and_then(|level| level.parse().ok())).or(outline.map(|level| level + 1));
        let styled_number = style.and_then(|style| style.number);
        let number = match properties.and_then(numbering_of) {
            Some((level, Some(number))) => Some((level, number)),
            Some((level, None)) => styled_number.map(|(_, number)| (level, number)),
            None => styled_number,
        };
        let border = properties.and_then(|properties| child(properties, "pBdr")).and_then(|border| child(border, "left")).filter(|left| attribute(left, "color") == Some(QUOTE_COLOR));
        let quote = border.and_then(|left| attribute(left, "space")).and_then(|space| space.parse::<usize>().ok()).map(|space| space / QUOTE_STEP).unwrap_or_else(|| usize::from(matches!(id.as_deref(), Some(QUOTE_STYLE | "IntenseQuote"))));
        let own_style = id.clone().filter(|_| !generated);

        let mut pieces = Vec::new();
        self.inline(node, None, &mut pieces);
        if id.as_deref() == Some(super::SEPARATOR_STYLE) && generated {
            entries.push(Entry { quote, list: number, block: None });
            return;
        }
        if id.as_deref() == Some(super::MARKER_STYLE) && generated {
            entries.push(Entry { quote, list: number, block: None });
            return;
        }
        let code = id.as_deref().filter(|id| id.starts_with(CODE_STYLE) || *id == "HTMLPreformatted");
        if let Some(code) = code {
            let language = code.strip_prefix(CODE_STYLE).and_then(|rest| rest.strip_prefix('_')).map(str::to_string);
            let text = pieces.iter().map(|piece| match piece {
                Piece::Runs(runs) => runs.iter().map(|run| run.text.as_str()).collect(),
                _ => String::new(),
            }).collect();
            entries.push(Entry { quote, list: number, block: Some(DocBlock::Code { language, text }) });
            return;
        }
        if pieces.is_empty() {
            pieces.push(Piece::Runs(Vec::new()));
        }
        let mut list = number;
        for piece in pieces {
            let block = match piece {
                Piece::Runs(runs) => match heading {
                    Some(level) => DocBlock::Heading { level: level.clamp(1, 6), style_id: own_style.clone(), runs: merge_runs(&runs) },
                    None => DocBlock::Paragraph { style_id: own_style.clone(), runs: merge_runs(&runs) },
                },
                Piece::Image(image) => image,
                Piece::PageBreak => DocBlock::PageBreak,
            };
            entries.push(Entry { quote, list, block: Some(block) });
            list = list.map(|(level, _)| (level, 0));
        }
    }

    fn table(&mut self, node: &XmlNode) -> DocBlock {
        let mut rows = Vec::new();
        for row in children(node).iter().filter(|row| tag(row) == "tr") {
            let mut cells = Vec::new();
            for cell in children(row).iter().filter(|cell| tag(cell) == "tc") {
                if child(cell, "tcPr").is_some_and(|properties| child(properties, "gridSpan").is_some() || child(properties, "vMerge").is_some()) {
                    self.losses.add(LossKind::MergedCellsSplit, "table");
                }
                let mut entries = Vec::new();
                self.body(cell, &mut entries);
                let mut blocks = self.assemble(entries, 0);
                let empty = |block: Option<&DocBlock>| matches!(block, Some(DocBlock::Paragraph { style_id: None, runs }) if runs.is_empty());
                if empty(blocks.last()) && (blocks.len() == 1 || matches!(blocks.get(blocks.len() - 2), Some(DocBlock::Table { .. }))) {
                    blocks.pop();
                }
                cells.push(DocTableCell { blocks });
            }
            rows.push(DocTableRow { cells });
        }
        DocBlock::Table { rows }
    }

    fn body(&mut self, node: &XmlNode, entries: &mut Vec<Entry>) {
        for content in children(node) {
            match tag(content) {
                "p" => self.paragraph(content, entries),
                "tbl" => {
                    let table = self.table(content);
                    entries.push(Entry { quote: 0, list: None, block: Some(table) });
                }
                "sdt" | "sdtContent" | "customXml" | "ins" => self.body(content, entries),
                "sectPr" | "tcPr" | "bookmarkStart" | "bookmarkEnd" | "proofErr" | "del" | "sdtPr" | "sdtEndPr" => {}
                other => self.losses.add(LossKind::UnsupportedBlock, other),
            }
        }
    }

    fn assemble(&mut self, entries: Vec<Entry>, quote: usize) -> Vec<DocBlock> {
        let mut blocks = Vec::new();
        let mut entries = entries.into_iter().peekable();
        while let Some(first) = entries.peek() {
            if first.quote > quote {
                let mut inner = Vec::new();
                while let Some(entry) = entries.next_if(|entry| entry.quote > quote) {
                    inner.push(entry);
                }
                let inner = self.assemble(inner, quote + 1);
                blocks.push(DocBlock::Quote { blocks: inner });
                continue;
            }
            let Some((level, number)) = first.list.filter(|(_, number)| *number > 0) else {
                blocks.extend(entries.next().and_then(|entry| entry.block));
                continue;
            };
            let ordered = self.ordered.get(&(number, level)).copied().unwrap_or(false);
            let mut items = Vec::new();
            while let Some(mut head) = entries.next_if(|entry| entry.quote == quote && entry.list == Some((level, number))) {
                head.list = None;
                let mut own = vec![head];
                while let Some(mut entry) = entries.next_if(|entry| entry.quote >= quote && entry.list.is_some_and(|(deeper, number)| deeper > level || (deeper == level && number == 0))) {
                    if entry.list == Some((level, 0)) {
                        entry.list = None;
                    }
                    own.push(entry);
                }
                items.push(DocListItem { blocks: self.assemble(own, quote) });
            }
            blocks.push(DocBlock::List { ordered, items });
        }
        blocks
    }
}

fn root(snapshot: &DocxSnapshot, path: &str) -> Result<Option<XmlNode>, ExchangeError> {
    match snapshot.xml_part(path) {
        Some(part) => Ok(part.materialize_document_exact().map_err(|error| ExchangeError::new(format!("{error:?}")))?.root),
        None => Ok(None),
    }
}

fn binary(snapshot: &DocxSnapshot) -> Result<OpcPackage, ExchangeError> {
    let owned = snapshot.opc.materialization_owned_bytes().map_err(|error| ExchangeError::new(format!("{error:?}")))?;
    let mut progress = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(owned, &mut progress);
    snapshot.opc.materialize_package(&mut control).map_err(|error| ExchangeError::new(format!("{error:?}")))
}

fn related(package: &OpcPackage, main: &str, suffix: &str) -> Option<String> {
    let relationship = package.relationships_for(main).iter().find(|relationship| relationship.rel_type.ends_with(suffix))?;
    Some(resolve_relationship_target(main, &relationship.target))
}

/// 🔎️ The document of a package snapshot.
pub fn document(snapshot: &DocxSnapshot, losses: &mut Losses) -> Result<SemioDocumentSnapshot, ExchangeError> {
    let main = main_document_path(&snapshot.opc).map_err(|error| ExchangeError::new(format!("{error:?}")))?;
    let package = binary(snapshot)?;
    let mut reader = Reader { document: SemioDocumentSnapshot::default(), losses, styles: HashMap::new(), ordered: HashMap::new(), main: main.clone(), package };

    if let Some(styles) = related(&reader.package, &main, "/styles").map(|path| root(snapshot, &path)).transpose()?.flatten() {
        for style in children(&styles).iter().filter(|style| tag(style) == "style") {
            let Some(id) = attribute(style, "styleId") else { continue };
            let name = child_value(style, "name").unwrap_or(id).to_string();
            let generated = child_value(style, "rsid") == Some(GENERATED_RSID);
            let properties = child(style, "pPr");
            let outline = properties.and_then(|properties| child_value(properties, "outlineLvl")).and_then(|level| level.parse().ok());
            let number = properties.and_then(numbering_of).and_then(|(level, number)| Some((level, number?)));
            if !generated && attribute(style, "type").unwrap_or("paragraph") == "paragraph" {
                reader.document.styles.push(DocStyle { id: id.to_string(), name: name.clone(), based_on: child_value(style, "basedOn").map(str::to_string) });
            }
            reader.styles.insert(id.to_string(), Style { name, outline, number, generated });
        }
    }

    let numbering = related(&reader.package, &main, "/numbering").unwrap_or_else(|| NUMBERING_PART.into());
    if let Some(numbering) = root(snapshot, &numbering)? {
        let mut formats: HashMap<(&str, usize), bool> = HashMap::new();
        for definition in children(&numbering).iter().filter(|node| tag(node) == "abstractNum") {
            let Some(id) = attribute(definition, "abstractNumId") else { continue };
            for level in children(definition).iter().filter(|node| tag(node) == "lvl") {
                let Some(index) = attribute(level, "ilvl").and_then(|index| index.parse().ok()) else { continue };
                formats.insert((id, index), !matches!(child_value(level, "numFmt"), Some("bullet" | "none") | None));
            }
        }
        for instance in children(&numbering).iter().filter(|node| tag(node) == "num") {
            let (Some(number), Some(definition)) = (attribute(instance, "numId").and_then(|number| number.parse::<usize>().ok()), child_value(instance, "abstractNumId")) else { continue };
            for ((id, level), ordered) in &formats {
                if *id == definition {
                    reader.ordered.insert((number, *level), *ordered);
                }
            }
        }
    }

    let tree = root(snapshot, &main)?.ok_or_else(|| ExchangeError::new("main document part missing"))?;
    let body = child(&tree, "body").ok_or_else(|| ExchangeError::new("document body missing"))?;
    let mut entries = Vec::new();
    reader.body(body, &mut entries);
    reader.document.blocks = reader.assemble(entries, 0);
    Ok(reader.document)
}

pub(crate) fn read(bytes: &[u8], losses: &mut Losses) -> Result<SemioDocumentSnapshot, ExchangeError> {
    let snapshot = decode_docx(bytes).map_err(|error| ExchangeError::new(format!("not a readable Word document: {error:?}")))?;
    document(&snapshot, losses)
}
