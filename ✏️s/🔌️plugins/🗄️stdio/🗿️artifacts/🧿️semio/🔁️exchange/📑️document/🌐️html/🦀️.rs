//! 🌐️ Documents as an HTML page: semantic elements, inline styles and images as `data:` URIs.

use crate::{add_image, data_uri, find_image, parse_data_uri, DocBlock, DocListItem, DocRun, DocStyle, DocTableCell, DocTableRow, ExchangeError, LossKind, Losses, RunStyle, SemioDocumentSnapshot, MONOSPACE};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::{parse_html_document, write_html_document};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::{HtmlAttr, HtmlNode, HtmlSnapshot, STDIO_HTML_DOCUMENT_SCHEMA};

const PRESERVE: &str = "p,li,td,h1,h2,h3,h4,h5,h6,pre{white-space:pre-wrap}table{border-collapse:collapse}td{border:1px solid #888;padding:2px 6px}";
const GENERATOR: &str = "semio-document";

fn element(name: &str, attributes: Vec<HtmlAttr>, children: Vec<HtmlNode>) -> HtmlNode {
    HtmlNode::Element { name: name.to_string(), attributes, children }
}

fn breaks(text: &str) -> Vec<HtmlNode> {
    let mut nodes = Vec::new();
    for (index, line) in text.replace("\r\n", "\n").split('\n').enumerate() {
        if index > 0 {
            nodes.push(element("br", Vec::new(), Vec::new()));
        }
        if !line.is_empty() {
            nodes.push(HtmlNode::Text { text: line.to_string() });
        }
    }
    nodes
}

fn run_nodes(run: &DocRun) -> Vec<HtmlNode> {
    let style = &run.style;
    let mut nodes = breaks(&run.text);
    let mut wrap = |name: &str, attributes: Vec<HtmlAttr>, nodes: &mut Vec<HtmlNode>| {
        let children = std::mem::take(nodes);
        nodes.push(element(name, attributes, children));
    };
    let monospace = style.font.as_deref() == Some(MONOSPACE);
    let mut css = Vec::new();
    if let Some(color) = &style.color {
        css.push(format!("color:{color}"));
    }
    if let Some(size) = style.size {
        css.push(format!("font-size:{size}pt"));
    }
    if let Some(font) = style.font.as_deref().filter(|_| !monospace) {
        css.push(format!("font-family:{font}"));
    }
    if !css.is_empty() {
        wrap("span", vec![HtmlAttr::new("style", css.join(";"))], &mut nodes);
    }
    if monospace {
        wrap("code", Vec::new(), &mut nodes);
    }
    if style.underline {
        wrap("u", Vec::new(), &mut nodes);
    }
    if style.italic {
        wrap("em", Vec::new(), &mut nodes);
    }
    if style.bold {
        wrap("strong", Vec::new(), &mut nodes);
    }
    if let Some(link) = &style.link {
        wrap("a", vec![HtmlAttr::new("href", link.clone())], &mut nodes);
    }
    nodes
}

fn inline(runs: &[DocRun]) -> Vec<HtmlNode> {
    runs.iter().flat_map(run_nodes).collect()
}

fn styled(style_id: &Option<String>) -> Vec<HtmlAttr> {
    style_id.iter().map(|id| HtmlAttr::new("data-style", id.clone())).collect()
}

struct Writer<'a, 'l> {
    document: &'a SemioDocumentSnapshot,
    losses: &'l mut Losses,
    used: Vec<&'a str>,
}

impl<'a> Writer<'a, '_> {
    fn blocks(&mut self, blocks: &'a [DocBlock]) -> Vec<HtmlNode> {
        blocks.iter().map(|block| self.block(block)).collect()
    }

    fn compact(&mut self, blocks: &'a [DocBlock]) -> Vec<HtmlNode> {
        match blocks {
            [DocBlock::Paragraph { style_id: None, runs }] if !runs.is_empty() => inline(runs),
            _ => self.blocks(blocks),
        }
    }

    fn block(&mut self, block: &'a DocBlock) -> HtmlNode {
        match block {
            DocBlock::Paragraph { style_id, runs } => element("p", styled(style_id), inline(runs)),
            DocBlock::Heading { level, style_id, runs } => element(&format!("h{}", (*level).clamp(1, 6)), styled(style_id), inline(runs)),
            DocBlock::List { ordered, items } => {
                let items = items.iter().map(|item| element("li", Vec::new(), self.compact(&item.blocks))).collect();
                element(if *ordered { "ol" } else { "ul" }, Vec::new(), items)
            }
            DocBlock::Table { rows } => {
                let rows = rows.iter().map(|row| element("tr", Vec::new(), row.cells.iter().map(|cell| element("td", Vec::new(), self.compact(&cell.blocks))).collect())).collect();
                element("table", Vec::new(), vec![element("tbody", Vec::new(), rows)])
            }
            DocBlock::Code { language, text } => {
                let class = language.iter().map(|language| HtmlAttr::new("class", format!("language-{language}"))).collect();
                let mut content = vec![HtmlNode::Text { text: text.clone() }];
                if text.starts_with('\n') {
                    content.insert(0, HtmlNode::Text { text: "\n".into() });
                }
                element("pre", Vec::new(), vec![element("code", class, content)])
            }
            DocBlock::Quote { blocks } => element("blockquote", Vec::new(), self.blocks(blocks)),
            DocBlock::Image { image_id, alt, width, height } => {
                let mut attributes = vec![HtmlAttr::new("alt", alt.clone()), HtmlAttr::new("data-id", image_id.clone())];
                match find_image(self.document, image_id) {
                    Some(image) => {
                        self.used.push(&image.id);
                        attributes.push(HtmlAttr::new("src", data_uri(image)));
                    }
                    None => self.losses.add(LossKind::ImageDropped, image_id),
                }
                attributes.extend(width.map(|width| HtmlAttr::new("width", width.to_string())));
                attributes.extend(height.map(|height| HtmlAttr::new("height", height.to_string())));
                element("img", attributes, Vec::new())
            }
            DocBlock::PageBreak => element("hr", vec![HtmlAttr::new("class", "page-break"), HtmlAttr::new("style", "page-break-after:always")], Vec::new()),
        }
    }
}

/// 📄️ The page snapshot of a document.
pub fn snapshot(document: &SemioDocumentSnapshot, losses: &mut Losses) -> HtmlSnapshot {
    let mut writer = Writer { document, losses, used: Vec::new() };
    let body = writer.blocks(&document.blocks);
    for image in &document.images {
        if !writer.used.contains(&image.id.as_str()) {
            writer.losses.add(LossKind::ImageDropped, &image.id);
        }
    }
    let title = document.blocks.iter().find_map(|block| match block {
        DocBlock::Heading { runs, .. } => Some(crate::run_text(runs)),
        _ => None,
    }).unwrap_or_default();
    let meta = |attributes: Vec<HtmlAttr>| element("meta", attributes, Vec::new());
    let mut head = vec![
        meta(vec![HtmlAttr::new("charset", "utf-8")]),
        meta(vec![HtmlAttr::new("name", "generator"), HtmlAttr::new("content", GENERATOR)]),
        element("title", Vec::new(), vec![HtmlNode::Text { text: title }]),
        element("style", Vec::new(), vec![HtmlNode::Text { text: PRESERVE.into() }]),
    ];
    head.extend(document.styles.iter().map(|style| {
        let mut attributes = vec![HtmlAttr::new("name", "document-style"), HtmlAttr::new("data-id", style.id.clone()), HtmlAttr::new("content", style.name.clone())];
        attributes.extend(style.based_on.as_ref().map(|base| HtmlAttr::new("data-based-on", base.clone())));
        meta(attributes)
    }));
    let root = element("html", Vec::new(), vec![element("head", Vec::new(), head), element("body", Vec::new(), body)]);
    HtmlSnapshot { schema: STDIO_HTML_DOCUMENT_SCHEMA.into(), doctype: Some("DOCTYPE html".into()), root }
}

pub(crate) fn write(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Vec<u8> {
    write_html_document(&snapshot(document, losses)).into_bytes()
}

fn parts(node: &HtmlNode) -> Option<(String, &[HtmlAttr], &[HtmlNode])> {
    match node {
        HtmlNode::Element { name, attributes, children } => Some((name.to_ascii_lowercase(), attributes, children)),
        _ => None,
    }
}

fn attribute<'a>(attributes: &'a [HtmlAttr], name: &str) -> Option<&'a str> {
    attributes.iter().find(|attribute| attribute.name.eq_ignore_ascii_case(name)).and_then(|attribute| attribute.value.as_deref())
}

fn text_content(node: &HtmlNode, out: &mut String) {
    match node {
        HtmlNode::Text { text } => out.push_str(text),
        HtmlNode::Element { name, .. } if name.eq_ignore_ascii_case("br") => out.push('\n'),
        HtmlNode::Element { children, .. } => children.iter().for_each(|child| text_content(child, out)),
        _ => {}
    }
}

fn is_block(name: &str) -> bool {
    matches!(name, "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "table" | "pre" | "blockquote" | "img" | "hr" | "div" | "section" | "article" | "main" | "header" | "footer" | "nav" | "aside" | "figure" | "figcaption")
}

fn css_style(css: &str, mut style: RunStyle, losses: &mut Losses) -> RunStyle {
    for declaration in css.split(';') {
        let Some((property, value)) = declaration.split_once(':') else { continue };
        let value = value.trim();
        match property.trim().to_ascii_lowercase().as_str() {
            "color" => style.color = Some(value.to_string()),
            "font-size" => match value.trim_end_matches("pt").parse() {
                Ok(size) => style.size = Some(size),
                Err(_) => losses.add(LossKind::FormattingDropped, "font-size"),
            },
            "font-family" => style.font = Some(value.trim_matches(['"', '\'']).to_string()),
            "font-weight" => style.bold = value == "bold" || value.parse::<u32>().is_ok_and(|weight| weight >= 600),
            "font-style" => style.italic = value == "italic",
            "text-decoration" => style.underline = value.contains("underline"),
            "white-space" | "page-break-after" => {}
            _ => losses.add(LossKind::FormattingDropped, "style"),
        }
    }
    style
}

struct Reader<'l> {
    document: SemioDocumentSnapshot,
    preserve: bool,
    losses: &'l mut Losses,
}

impl Reader<'_> {
    fn push_text(&self, text: &str, style: &RunStyle, runs: &mut Vec<DocRun>) {
        let text = if self.preserve {
            text.to_string()
        } else {
            let mut collapsed = String::new();
            for character in text.chars() {
                if !character.is_ascii_whitespace() {
                    collapsed.push(character);
                } else if !collapsed.ends_with(' ') && !(collapsed.is_empty() && runs.last().is_none_or(|run| run.text.ends_with([' ', '\n']))) {
                    collapsed.push(' ');
                }
            }
            collapsed
        };
        if !text.is_empty() {
            runs.push(DocRun { text, style: style.clone() });
        }
    }

    fn flush(&mut self, runs: &mut Vec<DocRun>, images: &mut Vec<DocBlock>, out: &mut Vec<DocBlock>) {
        let mut taken = std::mem::take(runs);
        if !self.preserve {
            if let Some(last) = taken.last_mut() {
                last.text.truncate(last.text.trim_end_matches(' ').len());
            }
        }
        taken.retain(|run| !run.text.is_empty());
        if !taken.is_empty() {
            out.push(DocBlock::Paragraph { style_id: None, runs: taken });
        }
        out.append(images);
    }

    fn inline(&mut self, node: &HtmlNode, style: &RunStyle, runs: &mut Vec<DocRun>, images: &mut Vec<DocBlock>) {
        if let HtmlNode::Text { text } = node {
            self.push_text(text, style, runs);
            return;
        }
        let Some((name, attributes, children)) = parts(node) else { return };
        let mut style = style.clone();
        match name.as_str() {
            "br" => runs.push(DocRun { text: "\n".into(), style: style.clone() }),
            "img" => {
                let image = self.image(attributes);
                images.push(image);
            }
            "script" | "style" => return,
            "strong" | "b" => style.bold = true,
            "em" | "i" => style.italic = true,
            "u" | "ins" => style.underline = true,
            "code" | "kbd" | "samp" | "tt" => style.font = Some(MONOSPACE.into()),
            "a" => style.link = attribute(attributes, "href").map(str::to_string),
            "span" | "font" => {}
            _ => self.losses.add(LossKind::FormattingDropped, &name),
        }
        if let Some(css) = attribute(attributes, "style") {
            style = css_style(css, style, self.losses);
        }
        children.iter().for_each(|child| self.inline(child, &style, runs, images));
    }

    fn runs(&mut self, children: &[HtmlNode], images: &mut Vec<DocBlock>) -> Vec<DocRun> {
        let mut runs = Vec::new();
        children.iter().for_each(|child| self.inline(child, &RunStyle::default(), &mut runs, images));
        if !self.preserve {
            if let Some(last) = runs.last_mut() {
                last.text.truncate(last.text.trim_end_matches(' ').len());
            }
            runs.retain(|run| !run.text.is_empty());
        }
        runs
    }

    fn image(&mut self, attributes: &[HtmlAttr]) -> DocBlock {
        let alt = attribute(attributes, "alt").unwrap_or_default().to_string();
        let wanted = attribute(attributes, "data-id").unwrap_or_default();
        let source = attribute(attributes, "src").unwrap_or_default();
        let image_id = match parse_data_uri(source) {
            Some((mime, bytes)) => add_image(&mut self.document.images, wanted, &mime, bytes),
            None => {
                self.losses.add(LossKind::ImageDropped, source);
                if wanted.is_empty() { source.to_string() } else { wanted.to_string() }
            }
        };
        let size = |name| attribute(attributes, name).and_then(|value| value.trim_end_matches("px").parse::<f64>().ok());
        DocBlock::Image { image_id, alt, width: size("width"), height: size("height") }
    }

    fn blocks(&mut self, children: &[HtmlNode]) -> Vec<DocBlock> {
        let mut out = Vec::new();
        let mut runs = Vec::new();
        let mut images = Vec::new();
        for child in children {
            match parts(child) {
                Some((name, attributes, inner)) if is_block(&name) => {
                    self.flush(&mut runs, &mut images, &mut out);
                    self.block(&name, attributes, inner, &mut out);
                }
                _ => self.inline(child, &RunStyle::default(), &mut runs, &mut images),
            }
        }
        self.flush(&mut runs, &mut images, &mut out);
        out
    }

    fn rows(&mut self, children: &[HtmlNode], rows: &mut Vec<DocTableRow>) {
        for child in children {
            let Some((name, _, inner)) = parts(child) else { continue };
            match name.as_str() {
                "tr" => {
                    let mut cells = Vec::new();
                    for cell in inner {
                        let Some((name, attributes, content)) = parts(cell) else { continue };
                        if name != "td" && name != "th" {
                            continue;
                        }
                        if attribute(attributes, "colspan").or(attribute(attributes, "rowspan")).is_some_and(|span| span != "1") {
                            self.losses.add(LossKind::MergedCellsSplit, "table");
                        }
                        cells.push(DocTableCell { blocks: self.blocks(content) });
                    }
                    rows.push(DocTableRow { cells });
                }
                "thead" | "tbody" | "tfoot" => self.rows(inner, rows),
                "caption" => {
                    self.losses.add(LossKind::UnsupportedBlock, "caption");
                }
                _ => {}
            }
        }
    }

    fn block(&mut self, name: &str, attributes: &[HtmlAttr], children: &[HtmlNode], out: &mut Vec<DocBlock>) {
        let style_id = attribute(attributes, "data-style").map(str::to_string);
        let mut images = Vec::new();
        match name {
            "p" => {
                let runs = self.runs(children, &mut images);
                if !runs.is_empty() || images.is_empty() {
                    out.push(DocBlock::Paragraph { style_id, runs });
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = name.as_bytes()[1] - b'0';
                let runs = self.runs(children, &mut images);
                out.push(DocBlock::Heading { level, style_id, runs });
            }
            "ul" | "ol" => {
                let mut items: Vec<DocListItem> = Vec::new();
                for child in children {
                    match parts(child) {
                        Some((tag, _, inner)) if tag == "li" => items.push(DocListItem { blocks: self.blocks(inner) }),
                        Some((tag, attributes, inner)) => {
                            let mut nested = Vec::new();
                            self.block(&tag, attributes, inner, &mut nested);
                            match items.last_mut() {
                                Some(item) => item.blocks.extend(nested),
                                None => items.push(DocListItem { blocks: nested }),
                            }
                        }
                        None => {}
                    }
                }
                out.push(DocBlock::List { ordered: name == "ol", items });
            }
            "table" => {
                let mut rows = Vec::new();
                self.rows(children, &mut rows);
                out.push(DocBlock::Table { rows });
            }
            "pre" => {
                let code = children.iter().find_map(|child| parts(child).filter(|(tag, ..)| tag == "code"));
                let language = code.as_ref().and_then(|(_, attributes, _)| attribute(attributes, "class")).and_then(|class| class.split(' ').find_map(|class| class.strip_prefix("language-"))).map(str::to_string);
                let mut text = String::new();
                children.iter().for_each(|child| text_content(child, &mut text));
                let text = match text.strip_prefix('\n') {
                    Some(rest) if !self.preserve || rest.starts_with('\n') => rest.to_string(),
                    _ => text,
                };
                out.push(DocBlock::Code { language, text });
            }
            "blockquote" => {
                let blocks = self.blocks(children);
                out.push(DocBlock::Quote { blocks });
            }
            "img" => {
                let image = self.image(attributes);
                out.push(image);
            }
            "hr" => {
                if attribute(attributes, "class") == Some("page-break") || attribute(attributes, "style").is_some_and(|style| style.contains("page-break")) {
                    out.push(DocBlock::PageBreak);
                } else {
                    self.losses.add(LossKind::UnsupportedBlock, "hr");
                }
            }
            _ => {
                if attribute(attributes, "style").is_some_and(|style| style.contains("page-break-after")) && children.is_empty() {
                    out.push(DocBlock::PageBreak);
                } else {
                    out.extend(self.blocks(children));
                }
            }
        }
        out.extend(images);
    }
}

/// 🔎️ The document of a page snapshot.
pub fn document(snapshot: &HtmlSnapshot, losses: &mut Losses) -> SemioDocumentSnapshot {
    let mut reader = Reader { document: SemioDocumentSnapshot::default(), preserve: false, losses };
    let mut body = None;
    let mut pending = vec![&snapshot.root];
    while let Some(node) = pending.pop() {
        let Some((name, attributes, children)) = parts(node) else { continue };
        match name.as_str() {
            "body" => body = Some(children),
            "meta" if attribute(attributes, "name") == Some("generator") => reader.preserve = attribute(attributes, "content") == Some(GENERATOR),
            "meta" if attribute(attributes, "name") == Some("document-style") => reader.document.styles.push(DocStyle {
                id: attribute(attributes, "data-id").unwrap_or_default().into(),
                name: attribute(attributes, "content").unwrap_or_default().into(),
                based_on: attribute(attributes, "data-based-on").map(str::to_string),
            }),
            _ => pending.extend(children.iter().rev()),
        }
    }
    let blocks = match body {
        Some(body) => reader.blocks(body),
        None => reader.blocks(std::slice::from_ref(&snapshot.root)),
    };
    reader.document.blocks = blocks;
    reader.document
}

pub(crate) fn read(text: &str, losses: &mut Losses) -> Result<SemioDocumentSnapshot, ExchangeError> {
    let snapshot = parse_html_document(text).map_err(|error| ExchangeError::new(format!("not readable HTML: {error:?}")))?;
    Ok(document(&snapshot, losses))
}
