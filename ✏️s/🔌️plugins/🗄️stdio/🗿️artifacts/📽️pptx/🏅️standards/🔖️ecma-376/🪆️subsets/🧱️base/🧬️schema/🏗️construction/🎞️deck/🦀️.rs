//! 🎞️ Whole PresentationML decks as data: text boxes, placeholders, pictures, tables and speaker notes written into a package
//! with its media, relationship and notes parts, and read back from any package.
//!
//! @see https://ecma-international.org/publications-and-standards/standards/ecma-376/

use super::minimal::{build_minimal_pptx, theme_document};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{PptxPresentation, PptxSnapshot, PptxTransform, PptxXmlPart};
use semio_s_artifact_stdio_pptx_base_vocabulary::vocabulary::{attr, A_NS, PRESENTATION_PART, P_NS, REL_TYPE_SLIDE, REL_TYPE_SLIDE_LAYOUT, REL_TYPE_SLIDE_MASTER, REL_TYPE_THEME, R_NS, SLIDE_CONTENT_TYPE, SLIDE_LAYOUT_PART, SLIDE_MASTER_PART, THEME_CONTENT_TYPE};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use semio_s_artifact_stdio_zip::opc::{OpcPart, OpcRelationship, OpcTargetMode};

/// 📐️ Width of the written slides in EMU (16:9).
pub const SLIDE_WIDTH: i64 = 12_192_000;
/// 📐️ Height of the written slides in EMU (16:9).
pub const SLIDE_HEIGHT: i64 = 6_858_000;

const NOTES_SLIDE_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml";
const NOTES_MASTER_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.presentationml.notesMaster+xml";
const REL_TYPE_NOTES_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide";
const REL_TYPE_NOTES_MASTER: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesMaster";
const REL_TYPE_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const REL_TYPE_HYPERLINK: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";
const TABLE_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/table";
const NOTES_MASTER_PART: &str = "ppt/notesMasters/notesMaster1.xml";
const NOTES_THEME_PART: &str = "ppt/theme/theme2.xml";
const COLOR_MAP: [(&str, &str); 12] = [("bg1", "lt1"), ("tx1", "dk1"), ("bg2", "lt2"), ("tx2", "dk2"), ("accent1", "accent1"), ("accent2", "accent2"), ("accent3", "accent3"), ("accent4", "accent4"), ("accent5", "accent5"), ("accent6", "accent6"), ("hlink", "hlink"), ("folHlink", "folHlink")];
const TITLE_FRAME: PptxTransform = PptxTransform { x: 838_200, y: 365_125, cx: 10_515_600, cy: 1_325_563 };
const BODY_FRAME: PptxTransform = PptxTransform { x: 838_200, y: 1_825_625, cx: 10_515_600, cy: 4_351_338 };

/// ✍️ One run of text; `size` in hundredths of a point, `color` as six hexadecimal digits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub size: Option<u32>,
    pub font: Option<String>,
    pub color: Option<String>,
    pub link: Option<String>,
}

/// 🔘️ What precedes a paragraph: nothing, a bullet, a number, or the indent of a continued list item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeckMarker {
    #[default]
    Plain,
    Bullet,
    Number,
    Continuation,
}

/// 📄️ One paragraph at a list level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckParagraph {
    pub level: u8,
    pub marker: DeckMarker,
    pub runs: Vec<DeckRun>,
}

/// 🧩️ One shape of a slide.
#[derive(Clone, Debug, PartialEq)]
pub enum DeckShape {
    Text { frame: PptxTransform, placeholder: Option<String>, paragraphs: Vec<DeckParagraph> },
    Picture { frame: PptxTransform, name: String, content_type: String, bytes: Vec<u8> },
    Table { frame: PptxTransform, rows: Vec<Vec<Vec<DeckParagraph>>> },
}

/// 🖼️ One slide with its speaker notes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckSlide {
    pub shapes: Vec<DeckShape>,
    pub notes: Vec<DeckParagraph>,
}

/// 🕳️ Something a read package holds that the deck view does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckSkip {
    pub slide: usize,
    pub what: DeckSkipped,
}

/// 🏷️ The kinds of content a read can pass over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckSkipped {
    Graphic,
    Connector,
    Group,
    MergedCells,
    LinkedPicture,
    MissingFrame,
    TemplateContent,
}

/// 📥️ The deck of a package and what it passed over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckRead {
    pub slides: Vec<DeckSlide>,
    pub skipped: Vec<DeckSkip>,
}

fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs, children }
}

fn leaf(name: &str, attrs: Vec<XmlAttr>) -> XmlNode {
    element(name, attrs, Vec::new())
}

fn wrap(name: &str, children: Vec<XmlNode>) -> XmlNode {
    element(name, Vec::new(), children)
}

fn document(root: XmlNode) -> XmlDocument {
    XmlDocument { root: Some(root), prolog: Vec::new(), epilog: Vec::new(), doctype: None, declaration: None }
}

fn namespaced(name: &str, children: Vec<XmlNode>) -> XmlDocument {
    document(element(name, vec![attr("xmlns:a", A_NS), attr("xmlns:p", P_NS), attr("xmlns:r", R_NS)], children))
}

fn relationship(id: usize, rel_type: &str, target: impl Into<String>, target_mode: OpcTargetMode) -> OpcRelationship {
    OpcRelationship { id: format!("rId{id}"), rel_type: rel_type.into(), target: target.into(), target_mode }
}

fn offsets(prefix: &str, frame: &PptxTransform) -> XmlNode {
    element(&format!("{prefix}:xfrm"), Vec::new(), vec![leaf("a:off", vec![attr("x", &frame.x.to_string()), attr("y", &frame.y.to_string())]), leaf("a:ext", vec![attr("cx", &frame.cx.max(0).to_string()), attr("cy", &frame.cy.max(0).to_string())])])
}

fn rectangle() -> XmlNode {
    element("a:prstGeom", vec![attr("prst", "rect")], vec![wrap("a:avLst", Vec::new())])
}

/// 🔗️ The relationships one slide-like part collects while its XML is written.
#[derive(Default)]
struct Links {
    relationships: Vec<OpcRelationship>,
}

impl Links {
    fn add(&mut self, rel_type: &str, target: impl Into<String>, mode: OpcTargetMode) -> String {
        let next = relationship(self.relationships.len() + 1, rel_type, target, mode);
        let id = next.id.clone();
        self.relationships.push(next);
        id
    }
}

fn run_xml(run: &DeckRun, links: &mut Links) -> Vec<XmlNode> {
    let mut attrs = Vec::new();
    if let Some(size) = run.size {
        attrs.push(attr("sz", &size.clamp(100, 400_000).to_string()));
    }
    for (name, on) in [("b", run.bold), ("i", run.italic)] {
        if on {
            attrs.push(attr(name, "1"));
        }
    }
    if run.underline {
        attrs.push(attr("u", "sng"));
    }
    let mut properties = Vec::new();
    if let Some(color) = &run.color {
        properties.push(wrap("a:solidFill", vec![leaf("a:srgbClr", vec![attr("val", color)])]));
    }
    if let Some(font) = &run.font {
        properties.push(leaf("a:latin", vec![attr("typeface", font)]));
    }
    if let Some(link) = &run.link {
        let id = links.add(REL_TYPE_HYPERLINK, link.clone(), OpcTargetMode::External);
        properties.push(leaf("a:hlinkClick", vec![attr("r:id", &id)]));
    }
    let styled = !attrs.is_empty() || !properties.is_empty();
    let mut nodes = Vec::new();
    for (index, line) in run.text.split('\n').enumerate() {
        if index > 0 {
            nodes.push(leaf("a:br", Vec::new()));
        }
        let mut children = Vec::new();
        if styled {
            children.push(element("a:rPr", attrs.clone(), properties.clone()));
        }
        children.push(wrap("a:t", vec![XmlNode::Text { text: line.to_string() }]));
        nodes.push(wrap("a:r", children));
    }
    nodes
}

fn paragraph_xml(paragraph: &DeckParagraph, links: &mut Links) -> XmlNode {
    let mut children = Vec::new();
    let level = paragraph.level.min(8);
    let mut attrs = Vec::new();
    let marker = match paragraph.marker {
        DeckMarker::Plain => None,
        DeckMarker::Bullet => Some(leaf("a:buChar", vec![attr("char", "•")])),
        DeckMarker::Number => Some(leaf("a:buAutoNum", vec![attr("type", "arabicPeriod")])),
        DeckMarker::Continuation => Some(leaf("a:buNone", Vec::new())),
    };
    if marker.is_some() {
        attrs.push(attr("marL", &(342_900 * (i64::from(level) + 1)).to_string()));
        attrs.push(attr("indent", if paragraph.marker == DeckMarker::Continuation { "0" } else { "-342900" }));
    }
    if level > 0 {
        attrs.push(attr("lvl", &level.to_string()));
    }
    if marker.is_some() || level > 0 {
        children.push(element("a:pPr", attrs, marker.into_iter().collect()));
    }
    if paragraph.runs.is_empty() {
        children.push(leaf("a:endParaRPr", Vec::new()));
    }
    for run in &paragraph.runs {
        children.extend(run_xml(run, links));
    }
    wrap("a:p", children)
}

fn text_body(name: &str, paragraphs: &[DeckParagraph], links: &mut Links) -> XmlNode {
    let mut children = vec![leaf("a:bodyPr", Vec::new()), leaf("a:lstStyle", Vec::new())];
    if paragraphs.is_empty() {
        children.push(wrap("a:p", Vec::new()));
    }
    children.extend(paragraphs.iter().map(|paragraph| paragraph_xml(paragraph, links)));
    wrap(name, children)
}

fn identity(id: u32, name: &str) -> XmlNode {
    leaf("p:cNvPr", vec![attr("id", &id.to_string()), attr("name", name)])
}

fn group_tree(shapes: Vec<XmlNode>) -> XmlNode {
    let mut children = vec![wrap("p:nvGrpSpPr", vec![identity(1, ""), wrap("p:cNvGrpSpPr", Vec::new()), wrap("p:nvPr", Vec::new())]), wrap("p:grpSpPr", Vec::new())];
    children.extend(shapes);
    wrap("p:cSld", vec![wrap("p:spTree", children)])
}

fn text_shape(id: u32, name: &str, placeholder: Option<(&str, Option<u32>)>, frame: Option<&PptxTransform>, paragraphs: &[DeckParagraph], links: &mut Links) -> XmlNode {
    let application = placeholder.map(|(kind, index)| {
        let mut attrs = vec![attr("type", kind)];
        if let Some(index) = index {
            attrs.push(attr("idx", &index.to_string()));
        }
        leaf("p:ph", attrs)
    });
    let shape_properties = match frame {
        Some(frame) if placeholder.is_some() => vec![offsets("a", frame)],
        Some(frame) => vec![offsets("a", frame), rectangle()],
        None => Vec::new(),
    };
    wrap(
        "p:sp",
        vec![
            wrap("p:nvSpPr", vec![identity(id, name), leaf("p:cNvSpPr", if placeholder.is_none() { vec![attr("txBox", "1")] } else { Vec::new() }), wrap("p:nvPr", application.into_iter().collect())]),
            wrap("p:spPr", shape_properties),
            text_body("p:txBody", paragraphs, links),
        ],
    )
}

fn picture_shape(id: u32, name: &str, frame: &PptxTransform, embed: &str) -> XmlNode {
    wrap(
        "p:pic",
        vec![
            wrap("p:nvPicPr", vec![identity(id, name), wrap("p:cNvPicPr", Vec::new()), wrap("p:nvPr", Vec::new())]),
            wrap("p:blipFill", vec![leaf("a:blip", vec![attr("r:embed", embed)]), wrap("a:stretch", vec![leaf("a:fillRect", Vec::new())])]),
            wrap("p:spPr", vec![offsets("a", frame), rectangle()]),
        ],
    )
}

fn table_shape(id: u32, frame: &PptxTransform, rows: &[Vec<Vec<DeckParagraph>>], links: &mut Links) -> Result<XmlNode, String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    if columns == 0 {
        return Err("a table needs at least one row and one column".into());
    }
    let width = (frame.cx / columns as i64).max(0).to_string();
    let height = (frame.cy / rows.len() as i64).max(0).to_string();
    let mut table = vec![leaf("a:tblPr", vec![attr("firstRow", "1"), attr("bandRow", "1")]), wrap("a:tblGrid", (0..columns).map(|_| leaf("a:gridCol", vec![attr("w", &width)])).collect())];
    for row in rows {
        let cells = (0..columns).map(|column| wrap("a:tc", vec![text_body("a:txBody", row.get(column).map(Vec::as_slice).unwrap_or_default(), links), leaf("a:tcPr", Vec::new())])).collect();
        table.push(element("a:tr", vec![attr("h", &height)], cells));
    }
    Ok(wrap(
        "p:graphicFrame",
        vec![
            wrap("p:nvGraphicFramePr", vec![identity(id, &format!("Table {id}")), wrap("p:cNvGraphicFramePr", Vec::new()), wrap("p:nvPr", Vec::new())]),
            offsets("p", frame),
            wrap("a:graphic", vec![element("a:graphicData", vec![attr("uri", TABLE_URI)], vec![wrap("a:tbl", table)])]),
        ],
    ))
}

fn media_extension(content_type: &str) -> Option<&'static str> {
    match content_type {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpeg"),
        "image/gif" => Some("gif"),
        "image/bmp" => Some("bmp"),
        "image/tiff" => Some("tiff"),
        _ => None,
    }
}

/// 🖼️ Whether a picture of this media type can be embedded.
pub fn embeds_picture(content_type: &str) -> bool {
    media_extension(content_type).is_some()
}

fn color_map(name: &str) -> XmlNode {
    leaf(name, COLOR_MAP.iter().map(|(key, value)| attr(key, value)).collect())
}

fn level_style(name: &str, size: &str, bullet: bool) -> XmlNode {
    let properties = |level: usize| {
        let mut attrs = vec![attr("marL", &(if bullet { 342_900 * (level as i64 + 1) } else { 0 }).to_string()), attr("indent", if bullet { "-342900" } else { "0" })];
        attrs.push(attr("algn", "l"));
        let marker = if bullet { leaf("a:buChar", vec![attr("char", "•")]) } else { leaf("a:buNone", Vec::new()) };
        element(&format!("a:lvl{}pPr", level + 1), attrs, vec![marker, element("a:defRPr", vec![attr("sz", size)], vec![wrap("a:solidFill", vec![leaf("a:schemeClr", vec![attr("val", "tx1")])]), leaf("a:latin", vec![attr("typeface", "+mn-lt")])])])
    };
    wrap(name, (0..if bullet { 9 } else { 1 }).map(properties).collect())
}

fn layout_shapes() -> Vec<XmlNode> {
    let mut links = Links::default();
    vec![text_shape(2, "Title 1", Some(("title", None)), Some(&TITLE_FRAME), &[], &mut links), text_shape(3, "Body 2", Some(("body", Some(1))), Some(&BODY_FRAME), &[], &mut links)]
}

fn master_document() -> XmlDocument {
    namespaced(
        "p:sldMaster",
        vec![
            group_tree(layout_shapes()),
            color_map("p:clrMap"),
            wrap("p:sldLayoutIdLst", vec![leaf("p:sldLayoutId", vec![attr("id", "2147483649"), attr("r:id", "rId1")])]),
            wrap("p:txStyles", vec![level_style("p:titleStyle", "4400", false), level_style("p:bodyStyle", "2400", true), level_style("p:otherStyle", "1800", false)]),
        ],
    )
}

fn layout_document() -> XmlDocument {
    let mut layout = namespaced("p:sldLayout", vec![group_tree(layout_shapes()), wrap("p:clrMapOvr", vec![leaf("a:masterClrMapping", Vec::new())])]);
    if let Some(XmlNode::Element { attrs, .. }) = &mut layout.root {
        attrs.push(attr("type", "obj"));
        attrs.push(attr("preserve", "1"));
    }
    layout
}

fn notes_master_document() -> XmlDocument {
    let mut links = Links::default();
    let body = text_shape(2, "Notes Placeholder 1", Some(("body", Some(1))), Some(&PptxTransform { x: 685_800, y: 4_400_550, cx: 5_486_400, cy: 3_600_450 }), &[], &mut links);
    namespaced("p:notesMaster", vec![group_tree(vec![body]), color_map("p:clrMap")])
}

fn presentation_document(slides: usize, notes: bool) -> XmlDocument {
    let mut children = vec![wrap("p:sldMasterIdLst", vec![leaf("p:sldMasterId", vec![attr("id", "2147483648"), attr("r:id", "rId1")])])];
    if notes {
        children.push(wrap("p:notesMasterIdLst", vec![leaf("p:notesMasterId", vec![attr("r:id", "rId3")])]));
    }
    if slides > 0 {
        children.push(wrap("p:sldIdLst", (0..slides).map(|index| leaf("p:sldId", vec![attr("id", &(256 + index).to_string()), attr("r:id", &format!("rId{}", index + 4))])).collect()));
    }
    children.push(leaf("p:sldSz", vec![attr("cx", &SLIDE_WIDTH.to_string()), attr("cy", &SLIDE_HEIGHT.to_string())]));
    children.push(leaf("p:notesSz", vec![attr("cx", "6858000"), attr("cy", "9144000")]));
    namespaced("p:presentation", children)
}

fn put_xml(parts: &mut Vec<PptxXmlPart>, path: &str, content_type: &str, value: XmlDocument) {
    match parts.iter_mut().find(|part| part.path == path) {
        Some(part) => part.document = value,
        None => parts.push(PptxXmlPart { path: path.into(), content_type: content_type.into(), document: value }),
    }
}

/// 🏗️ Writes a deck as a complete package: presentation, master, layout, theme, slides, media and notes parts.
pub fn build_deck_pptx(slides: &[DeckSlide]) -> Result<PptxSnapshot, String> {
    let mut snapshot = build_minimal_pptx(PptxPresentation::default());
    let notes = slides.iter().any(|slide| !slide.notes.is_empty());
    let content_type = |parts: &[PptxXmlPart], path: &str| parts.iter().find(|part| part.path == path).map(|part| part.content_type.clone()).ok_or_else(|| format!("missing part {path}"));
    let (presentation_type, master_type, layout_type) = (content_type(&snapshot.xml_parts, PRESENTATION_PART)?, content_type(&snapshot.xml_parts, SLIDE_MASTER_PART)?, content_type(&snapshot.xml_parts, SLIDE_LAYOUT_PART)?);
    put_xml(&mut snapshot.xml_parts, PRESENTATION_PART, &presentation_type, presentation_document(slides.len(), notes));
    put_xml(&mut snapshot.xml_parts, SLIDE_MASTER_PART, &master_type, master_document());
    put_xml(&mut snapshot.xml_parts, SLIDE_LAYOUT_PART, &layout_type, layout_document());
    let mut presentation = vec![relationship(1, REL_TYPE_SLIDE_MASTER, "slideMasters/slideMaster1.xml", OpcTargetMode::Internal), relationship(2, REL_TYPE_THEME, "theme/theme1.xml", OpcTargetMode::Internal)];
    if notes {
        presentation.push(relationship(3, REL_TYPE_NOTES_MASTER, "notesMasters/notesMaster1.xml", OpcTargetMode::Internal));
        put_xml(&mut snapshot.xml_parts, NOTES_MASTER_PART, NOTES_MASTER_CONTENT_TYPE, notes_master_document());
        put_xml(&mut snapshot.xml_parts, NOTES_THEME_PART, THEME_CONTENT_TYPE, theme_document());
        snapshot.opc.relationships.replace_owner(NOTES_MASTER_PART.to_string(), vec![relationship(1, REL_TYPE_THEME, "../theme/theme2.xml", OpcTargetMode::Internal)]);
    }
    let mut media = 0;
    for (index, slide) in slides.iter().enumerate() {
        let number = index + 1;
        let path = format!("ppt/slides/slide{number}.xml");
        let mut links = Links::default();
        links.add(REL_TYPE_SLIDE_LAYOUT, "../slideLayouts/slideLayout1.xml", OpcTargetMode::Internal);
        let mut shapes = Vec::new();
        for (position, shape) in slide.shapes.iter().enumerate() {
            let id = position as u32 + 2;
            shapes.push(match shape {
                DeckShape::Text { frame, placeholder, paragraphs } => {
                    let name = if placeholder.is_some() { format!("Placeholder {id}") } else { format!("TextBox {id}") };
                    let placeholder = placeholder.as_deref().map(|kind| (kind, (!matches!(kind, "title" | "ctrTitle")).then_some(id - 1)));
                    text_shape(id, &name, placeholder, Some(frame), paragraphs, &mut links)
                }
                DeckShape::Picture { frame, name, content_type, bytes } => {
                    let extension = media_extension(content_type).ok_or_else(|| format!("a slide cannot embed {content_type:?}"))?;
                    media += 1;
                    let target = format!("ppt/media/image{media}.{extension}");
                    snapshot.opc.content_types.set_default(extension, content_type);
                    snapshot.opc.parts.push(OpcPart { path: target, content_type: content_type.clone(), bytes: bytes.clone() });
                    let embed = links.add(REL_TYPE_IMAGE, format!("../media/image{media}.{extension}"), OpcTargetMode::Internal);
                    picture_shape(id, name, frame, &embed)
                }
                DeckShape::Table { frame, rows } => table_shape(id, frame, rows, &mut links)?,
            });
        }
        if !slide.notes.is_empty() {
            let notes_path = format!("ppt/notesSlides/notesSlide{number}.xml");
            links.add(REL_TYPE_NOTES_SLIDE, format!("../notesSlides/notesSlide{number}.xml"), OpcTargetMode::Internal);
            let mut notes_links = Links::default();
            notes_links.add(REL_TYPE_NOTES_MASTER, "../notesMasters/notesMaster1.xml", OpcTargetMode::Internal);
            notes_links.add(REL_TYPE_SLIDE, format!("../slides/slide{number}.xml"), OpcTargetMode::Internal);
            let body = text_shape(2, "Notes Placeholder 1", Some(("body", Some(1))), None, &slide.notes, &mut notes_links);
            put_xml(&mut snapshot.xml_parts, &notes_path, NOTES_SLIDE_CONTENT_TYPE, namespaced("p:notes", vec![group_tree(vec![body]), wrap("p:clrMapOvr", vec![leaf("a:masterClrMapping", Vec::new())])]));
            snapshot.opc.relationships.replace_owner(notes_path, notes_links.relationships);
        }
        put_xml(&mut snapshot.xml_parts, &path, SLIDE_CONTENT_TYPE, namespaced("p:sld", vec![group_tree(shapes), wrap("p:clrMapOvr", vec![leaf("a:masterClrMapping", Vec::new())])]));
        snapshot.opc.relationships.replace_owner(path, links.relationships);
        presentation.push(relationship(index + 4, REL_TYPE_SLIDE, format!("slides/slide{number}.xml"), OpcTargetMode::Internal));
    }
    snapshot.opc.relationships.replace_owner(PRESENTATION_PART.to_string(), presentation);
    snapshot.xml_parts.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    for part in &snapshot.xml_parts {
        snapshot.opc.content_types.set_override(&part.path, &part.content_type);
    }
    Ok(snapshot)
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn children(node: &XmlNode) -> &[XmlNode] {
    match node {
        XmlNode::Element { children, .. } => children,
        _ => &[],
    }
}

fn is(node: &XmlNode, wanted: &str) -> bool {
    matches!(node, XmlNode::Element { name, .. } if local(name) == wanted)
}

fn child<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a XmlNode> {
    children(node).iter().find(|candidate| is(candidate, wanted))
}

fn path<'a>(node: &'a XmlNode, steps: &[&str]) -> Option<&'a XmlNode> {
    steps.iter().try_fold(node, |node, step| child(node, step))
}

fn value<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a str> {
    match node {
        XmlNode::Element { attrs, .. } => attrs.iter().find(|candidate| candidate.name == wanted).map(|found| found.value.as_str()),
        _ => None,
    }
}

fn reference<'a>(node: &'a XmlNode, wanted: &str) -> Option<&'a str> {
    match node {
        XmlNode::Element { attrs, .. } => attrs.iter().find(|candidate| candidate.name.split_once(':').is_some_and(|(prefix, local)| prefix != "xmlns" && local == wanted)).map(|found| found.value.as_str()),
        _ => None,
    }
}

fn flag(node: &XmlNode, wanted: &str) -> bool {
    matches!(value(node, wanted), Some("1" | "true"))
}

fn text_of(node: &XmlNode) -> String {
    match node {
        XmlNode::Text { text } | XmlNode::CData { text } => text.clone(),
        XmlNode::Element { children, .. } => children.iter().map(text_of).collect(),
        _ => String::new(),
    }
}

fn resolve(owner: &str, target: &str) -> String {
    let mut segments: Vec<&str> = if target.starts_with('/') { Vec::new() } else { owner.split('/').collect() };
    segments.pop();
    for segment in target.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    segments.join("/")
}

struct Reader<'a> {
    snapshot: &'a PptxSnapshot,
    skipped: Vec<DeckSkip>,
    slide: usize,
}

impl Reader<'_> {
    fn root(&self, part: &str) -> Option<&XmlNode> {
        self.snapshot.xml_parts.iter().find(|candidate| candidate.path == part)?.document.root.as_ref()
    }

    fn related(&self, owner: &str, suffix: &str) -> Option<String> {
        self.snapshot.opc.relationships_for(owner).iter().find(|relationship| relationship.target_mode == OpcTargetMode::Internal && relationship.rel_type.ends_with(suffix)).map(|relationship| resolve(owner, &relationship.target))
    }

    fn target(&self, owner: &str, id: &str) -> Option<&OpcRelationship> {
        self.snapshot.opc.relationships_for(owner).iter().find(|relationship| relationship.id == id)
    }

    fn skip(&mut self, what: DeckSkipped) {
        self.skipped.push(DeckSkip { slide: self.slide, what });
    }

    fn run(&self, owner: &str, node: &XmlNode) -> DeckRun {
        let mut run = DeckRun { text: child(node, "t").map(text_of).unwrap_or_default(), ..DeckRun::default() };
        if let Some(properties) = child(node, "rPr") {
            run.bold = flag(properties, "b");
            run.italic = flag(properties, "i");
            run.underline = value(properties, "u").is_some_and(|style| style != "none");
            run.size = value(properties, "sz").and_then(|size| size.parse().ok());
            run.font = child(properties, "latin").and_then(|latin| value(latin, "typeface")).filter(|face| !face.starts_with('+')).map(str::to_string);
            run.color = path(properties, &["solidFill", "srgbClr"]).and_then(|color| value(color, "val")).map(str::to_string);
            run.link = child(properties, "hlinkClick").and_then(|link| reference(link, "id")).and_then(|id| self.target(owner, id)).filter(|relationship| relationship.target_mode == OpcTargetMode::External).map(|relationship| relationship.target.clone());
        }
        run
    }

    fn paragraphs(&self, owner: &str, body: &XmlNode, inherits_bullets: bool) -> Vec<DeckParagraph> {
        let nodes: Vec<&XmlNode> = children(body).iter().filter(|node| is(node, "p")).collect();
        if nodes.len() == 1 && children(nodes[0]).is_empty() {
            return Vec::new();
        }
        nodes
            .into_iter()
            .map(|node| {
                let mut paragraph = DeckParagraph::default();
                let properties = child(node, "pPr");
                paragraph.level = properties.and_then(|properties| value(properties, "lvl")).and_then(|level| level.parse().ok()).unwrap_or(0);
                let mut joins = false;
                for item in children(node) {
                    let XmlNode::Element { name, .. } = item else { continue };
                    match local(name) {
                        "r" | "fld" => {
                            let run = self.run(owner, item);
                            match paragraph.runs.last_mut().filter(|_| joins) {
                                Some(last) if DeckRun { text: String::new(), ..last.clone() } == DeckRun { text: String::new(), ..run.clone() } => last.text.push_str(&run.text),
                                Some(last) => {
                                    last.text.push('\n');
                                    paragraph.runs.push(run);
                                }
                                None => paragraph.runs.push(run),
                            }
                            joins = false;
                        }
                        "br" => joins = true,
                        _ => {}
                    }
                }
                paragraph.marker = match properties {
                    Some(properties) if child(properties, "buChar").is_some() || child(properties, "buBlip").is_some() => DeckMarker::Bullet,
                    Some(properties) if child(properties, "buAutoNum").is_some() => DeckMarker::Number,
                    Some(properties) if child(properties, "buNone").is_some() && value(properties, "marL").is_some() => DeckMarker::Continuation,
                    Some(properties) if child(properties, "buNone").is_some() => DeckMarker::Plain,
                    _ if inherits_bullets && !paragraph.runs.is_empty() => DeckMarker::Bullet,
                    _ => DeckMarker::Plain,
                };
                paragraph
            })
            .collect()
    }

    fn frame(node: Option<&XmlNode>) -> Option<PptxTransform> {
        let node = node?;
        let number = |part: &str, key: &str| child(node, part).and_then(|found| value(found, key)).and_then(|text| text.parse::<i64>().ok());
        Some(PptxTransform { x: number("off", "x")?, y: number("off", "y")?, cx: number("ext", "cx")?, cy: number("ext", "cy")? })
    }

    fn placeholder(shape: &XmlNode) -> Option<(String, Option<String>)> {
        let properties = children(shape).iter().find_map(|child_node| child(child_node, "nvPr"))?;
        let placeholder = child(properties, "ph")?;
        Some((value(placeholder, "type").unwrap_or("body").to_string(), value(placeholder, "idx").map(str::to_string)))
    }

    fn inherited_frame(&self, slide_part: &str, wanted: &(String, Option<String>)) -> Option<PptxTransform> {
        let layout = self.related(slide_part, "/slideLayout")?;
        let master = self.related(&layout, "/slideMaster");
        [Some(layout), master].into_iter().flatten().find_map(|part| {
            let tree = path(self.root(&part)?, &["cSld", "spTree"])?;
            let shapes: Vec<(&XmlNode, (String, Option<String>))> = children(tree).iter().filter_map(|shape| Some((shape, Self::placeholder(shape)?))).collect();
            let found = shapes.iter().find(|(_, key)| wanted.1.is_some() && key.1 == wanted.1).or_else(|| shapes.iter().find(|(_, key)| key.0 == wanted.0))?;
            Self::frame(path(found.0, &["spPr", "xfrm"]))
        })
    }

    fn shapes(&mut self, part: &str, tree: &XmlNode, shapes: &mut Vec<DeckShape>) {
        for node in children(tree) {
            let XmlNode::Element { name, .. } = node else { continue };
            match local(name) {
                "sp" => {
                    let placeholder = Self::placeholder(node);
                    let frame = Self::frame(path(node, &["spPr", "xfrm"])).or_else(|| placeholder.as_ref().and_then(|wanted| self.inherited_frame(part, wanted)));
                    let inherits = placeholder.as_ref().is_some_and(|(kind, _)| matches!(kind.as_str(), "body" | "obj"));
                    let paragraphs = child(node, "txBody").map(|body| self.paragraphs(part, body, inherits)).unwrap_or_default();
                    if placeholder.is_none() && child(node, "txBody").is_none() {
                        self.skip(DeckSkipped::Graphic);
                        continue;
                    }
                    if frame.is_none() {
                        self.skip(DeckSkipped::MissingFrame);
                    }
                    shapes.push(DeckShape::Text { frame: frame.unwrap_or_default(), placeholder: placeholder.map(|(kind, _)| kind), paragraphs });
                }
                "pic" => {
                    let embed = path(node, &["blipFill", "blip"]).and_then(|blip| reference(blip, "embed"));
                    let media = embed.and_then(|id| self.target(part, id)).filter(|relationship| relationship.target_mode == OpcTargetMode::Internal).map(|relationship| resolve(part, &relationship.target));
                    let Some(found) = media.and_then(|media| self.snapshot.opc.part(&media)) else {
                        self.skip(DeckSkipped::LinkedPicture);
                        continue;
                    };
                    let title = path(node, &["nvPicPr", "cNvPr"]).and_then(|identity| value(identity, "name")).unwrap_or_default();
                    let frame = Self::frame(path(node, &["spPr", "xfrm"]));
                    let (name, content_type, bytes) = (title.to_string(), found.content_type.clone(), found.bytes.clone());
                    if frame.is_none() {
                        self.skip(DeckSkipped::MissingFrame);
                    }
                    shapes.push(DeckShape::Picture { frame: frame.unwrap_or_default(), name, content_type, bytes });
                }
                "graphicFrame" => {
                    let Some(table) = path(node, &["graphic", "graphicData", "tbl"]) else {
                        self.skip(DeckSkipped::Graphic);
                        continue;
                    };
                    let mut merged = false;
                    let rows = children(table)
                        .iter()
                        .filter(|row| is(row, "tr"))
                        .map(|row| {
                            children(row)
                                .iter()
                                .filter(|cell| is(cell, "tc"))
                                .map(|cell| {
                                    merged |= ["gridSpan", "rowSpan", "hMerge", "vMerge"].iter().any(|key| value(cell, key).is_some());
                                    child(cell, "txBody").map(|body| self.paragraphs(part, body, false)).unwrap_or_default()
                                })
                                .collect()
                        })
                        .collect();
                    if merged {
                        self.skip(DeckSkipped::MergedCells);
                    }
                    shapes.push(DeckShape::Table { frame: Self::frame(child(node, "xfrm")).unwrap_or_default(), rows });
                }
                "grpSp" => {
                    self.skip(DeckSkipped::Group);
                    self.shapes(part, node, shapes);
                }
                "cxnSp" => self.skip(DeckSkipped::Connector),
                "AlternateContent" | "contentPart" => self.skip(DeckSkipped::Graphic),
                _ => {}
            }
        }
    }

    fn notes(&self, slide_part: &str) -> Vec<DeckParagraph> {
        let Some(part) = self.related(slide_part, "/notesSlide") else { return Vec::new() };
        let Some(tree) = self.root(&part).and_then(|root| path(root, &["cSld", "spTree"])) else { return Vec::new() };
        children(tree)
            .iter()
            .filter(|shape| Self::placeholder(shape).is_some_and(|(kind, _)| kind == "body"))
            .filter_map(|shape| child(shape, "txBody"))
            .flat_map(|body| self.paragraphs(&part, body, false))
            .collect()
    }
}

/// 📥️ Reads every slide of a package, in presentation order.
pub fn read_deck_pptx(snapshot: &PptxSnapshot) -> Result<DeckRead, String> {
    let presentation = semio_s_artifact_stdio_pptx_base_vocabulary::vocabulary::resolve_office_document_relationship(&snapshot.opc).ok_or("the package has no officeDocument relationship")?;
    let mut reader = Reader { snapshot, skipped: Vec::new(), slide: 0 };
    let root = reader.root(&presentation).ok_or("the package has no presentation part")?;
    let parts: Vec<String> = match child(root, "sldIdLst") {
        Some(list) => children(list)
            .iter()
            .filter(|node| is(node, "sldId"))
            .map(|node| reference(node, "id").and_then(|id| reader.target(&presentation, id)).map(|relationship| resolve(&presentation, &relationship.target)).ok_or_else(|| "a slide reference does not resolve".to_string()))
            .collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    let mut slides = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        reader.slide = index;
        let tree = reader.root(part).and_then(|root| path(root, &["cSld", "spTree"])).ok_or_else(|| format!("slide part {part} has no shape tree"))?.clone();
        let mut shapes = Vec::new();
        reader.shapes(part, &tree, &mut shapes);
        slides.push(DeckSlide { shapes, notes: reader.notes(part) });
    }
    let template = snapshot.xml_parts.iter().filter(|part| part.content_type.ends_with(".slideMaster+xml") || part.content_type.ends_with(".slideLayout+xml")).filter_map(|part| path(part.document.root.as_ref()?, &["cSld", "spTree"]));
    for tree in template {
        if children(tree).iter().any(|shape| (is(shape, "pic") || is(shape, "graphicFrame") || is(shape, "grpSp") || is(shape, "sp")) && Reader::placeholder(shape).is_none()) {
            reader.skipped.push(DeckSkip { slide: 0, what: DeckSkipped::TemplateContent });
        }
    }
    Ok(DeckRead { slides, skipped: reader.skipped })
}
