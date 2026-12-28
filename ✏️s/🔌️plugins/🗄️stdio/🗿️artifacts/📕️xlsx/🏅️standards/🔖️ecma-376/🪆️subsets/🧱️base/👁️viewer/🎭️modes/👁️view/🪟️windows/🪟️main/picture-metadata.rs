//! 🖼️ Bounded worksheet picture anchor metadata for accessible preview fallbacks.

#[path = "picture-raster.rs"]
mod picture_raster;

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::PreparedWorksheet, snapshot::XlsxSnapshot, vocabulary::{attribute_value, column_letter, element_matches, namespace_scope, R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, XLSX_MAX_COLUMN, XLSX_MAX_ROW}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcTargetMode};
use semio_ui_locale::Locale;

const SHEET_NS: [&str; 2] = [SML_NS, SML_NS_STRICT];
pub(super) const DRAWING_NS: [&str; 2] = ["http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing", "http://purl.oclc.org/ooxml/drawingml/spreadsheetDrawing"];
pub(super) const MAIN_NS: [&str; 2] = ["http://schemas.openxmlformats.org/drawingml/2006/main", "http://purl.oclc.org/ooxml/drawingml/main"];
pub(super) const REL_NS: [&str; 2] = [R_NS, R_NS_STRICT];
const DRAWING_REL: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing", "http://purl.oclc.org/ooxml/officeDocument/relationships/drawing"];
const IMAGE_REL: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships/image", "http://purl.oclc.org/ooxml/officeDocument/relationships/image"];
pub(super) const MAX_ANCHORS: usize = 128;
const MAX_PICTURES: usize = 4;

/// 📍 An authored cell marker and signed offsets in English metric units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureMarker { pub row: u32, pub column: u32, pub column_offset_emu: i64, pub row_offset_emu: i64 }

/// 🖼️ A worksheet anchor, description, and optional authored extent.
pub struct Picture { pub row: Option<u32>, pub column: Option<u32>, pub absolute: Option<(i64, i64)>, pub crop_not_shown: bool, pub transform_not_shown: bool, pub name: String, pub width_emu: Option<u64>, pub height_emu: Option<u64>, pub start: Option<PictureMarker>, pub end: Option<PictureMarker>, media_path: Option<String> }

pub(super) fn children(node: &XmlNode) -> &[XmlNode] { match node { XmlNode::Element { children, .. } => children, _ => &[] } }

pub(super) fn child<'a>(node: &'a XmlNode, scope: &[(String, String)], namespaces: &[&str], name: &str) -> Option<(&'a XmlNode, Vec<(String, String)>)> {
    children(node).iter().find_map(|child| {
        let next = namespace_scope(scope, child);
        element_matches(child, &next, namespaces, name).ok().filter(|matches| *matches).map(|_| (child, next))
    })
}

pub(super) fn number(node: &XmlNode, scope: &[(String, String)], name: &str) -> Option<u32> {
    let (node, _) = child(node, scope, &DRAWING_NS, name)?;
    children(node).iter().find_map(|value| match value { XmlNode::Text { text } | XmlNode::CData { text } => text.trim().parse().ok(), _ => None })
}

fn marker(node: &XmlNode, scope: &[(String, String)]) -> Option<PictureMarker> {
    if children(node).len() > 16 { return None; }
    let integer = |name| {
        let mut found = None;
        for child in children(node) {
            let next = namespace_scope(scope, child);
            if !element_matches(child, &next, &DRAWING_NS, name).ok()? { continue; }
            let value = match children(child) { [XmlNode::Text { text }] | [XmlNode::CData { text }] => text.trim().parse::<i64>().ok()?, _ => return None };
            if found.replace(value).is_some() { return None; }
        }
        found
    };
    let column = u32::try_from(integer("col")?).ok()?;
    let row = u32::try_from(integer("row")?).ok()?.checked_add(1)?;
    let column_offset_emu = integer("colOff")?;
    let row_offset_emu = integer("rowOff")?;
    if column > XLSX_MAX_COLUMN || row > XLSX_MAX_ROW || !(-27_273_042_329_600..=27_273_042_316_900).contains(&column_offset_emu) || !(-27_273_042_329_600..=27_273_042_316_900).contains(&row_offset_emu) { return None; }
    Some(PictureMarker { row, column, column_offset_emu, row_offset_emu })
}

fn anchor_marker(anchor: &XmlNode, scope: &[(String, String)], name: &str) -> Option<PictureMarker> {
    if children(anchor).len() > 128 { return None; }
    let mut found = None;
    for child in children(anchor) {
        let next = namespace_scope(scope, child);
        if !element_matches(child, &next, &DRAWING_NS, name).ok()? { continue; }
        if found.is_some() { return None; }
        found = Some(marker(child, &next)?);
    }
    found
}

fn bounded_name(value: &str) -> String {
    let mut name = String::new();
    for character in value.chars() {
        let character = if character.is_control() || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}') { '\u{fffd}' } else { character };
        if name.len() + character.len_utf8() > 64 { name.push('…'); break; }
        name.push(character);
    }
    name
}

fn crop_not_shown(fill: &XmlNode, scope: &[(String, String)]) -> bool {
    if children(fill).len() > 128 { return true; }
    let mut found = false;
    for node in children(fill) {
        let next = namespace_scope(scope, node);
        match element_matches(node, &next, &MAIN_NS, "srcRect") { Ok(true) => {}, Ok(false) => continue, Err(_) => return true }
        if found { return true; }
        found = true;
        let XmlNode::Element { attrs, children, .. } = node else { return true };
        if attrs.len() > 16 || !children.is_empty() || attrs.iter().any(|attr| attr.name.len() > 64 || attr.value.len() > 64 || !matches!(attr.name.as_str(), "l" | "t" | "r" | "b" | "xmlns") && !attr.name.starts_with("xmlns:")) { return true; }
        for name in ["l", "t", "r", "b"] {
            if attrs.iter().filter(|attr| attr.name == name).count() > 1 { return true; }
            match attribute_value(node, &next, &[""], name) {
                Ok(None) => {},
                Ok(Some(value)) => match value.strip_suffix('%').unwrap_or(value).parse::<f64>() {
                    Ok(number) if number.is_finite() && number == 0.0 => {},
                    _ => return true,
                },
                Err(_) => return true,
            }
        }
    }
    false
}

fn transform_not_shown(shape: &XmlNode, scope: &[(String, String)]) -> bool {
    if children(shape).len() > 128 { return true; }
    let mut found = false;
    for node in children(shape) {
        let next = namespace_scope(scope, node);
        match element_matches(node, &next, &MAIN_NS, "xfrm") { Ok(true) => {}, Ok(false) => continue, Err(_) => return true }
        if found { return true; }
        found = true;
        let XmlNode::Element { attrs, .. } = node else { return true };
        if attrs.len() > 16 || attrs.iter().any(|attr| attr.name.len() > 64 || attr.value.len() > 64 || !matches!(attr.name.as_str(), "rot" | "flipH" | "flipV" | "xmlns") && !attr.name.starts_with("xmlns:")) { return true; }
        for name in ["rot", "flipH", "flipV"] {
            if attrs.iter().filter(|attr| attr.name == name).count() > 1 { return true; }
            match attribute_value(node, &next, &[""], name) {
                Ok(None) => {},
                Ok(Some(value)) if name == "rot" => match value.parse::<i64>() { Ok(angle) if angle % 21_600_000 == 0 => {}, _ => return true },
                Ok(Some("0" | "false")) => {},
                _ => return true,
            }
        }
    }
    false
}

fn picture(document: &XlsxSnapshot, drawing_path: &str, anchor: &XmlNode, scope: &[(String, String)]) -> Option<Picture> {
    let is_absolute = element_matches(anchor, scope, &DRAWING_NS, "absoluteAnchor").ok()?;
    let (row, column, absolute) = if is_absolute {
        if children(anchor).len() > 128 { return None; }
        let mut position = None;
        let mut extents = 0;
        for node in children(anchor) {
            let node_scope = namespace_scope(scope, node);
            if element_matches(node, &node_scope, &DRAWING_NS, "ext").ok()? { extents += 1; }
            if !element_matches(node, &node_scope, &DRAWING_NS, "pos").ok()? { continue; }
            let coordinate = |name| attribute_value(node, &node_scope, &[""], name).ok().flatten()?.parse::<i64>().ok().filter(|value| (-27_273_042_329_600..=27_273_042_316_900).contains(value));
            if position.replace((coordinate("x")?, coordinate("y")?)).is_some() { return None; }
        }
        if extents != 1 { return None; }
        (None, None, Some(position?))
    } else {
        let (from, from_scope) = child(anchor, scope, &DRAWING_NS, "from")?;
        let column = number(from, &from_scope, "col")?;
        let row = number(from, &from_scope, "row")?.checked_add(1)?;
        if column > XLSX_MAX_COLUMN || row > XLSX_MAX_ROW { return None; }
        (Some(row), Some(column), None)
    };
    let (picture, picture_scope) = child(anchor, scope, &DRAWING_NS, "pic")?;
    let crop_not_shown = child(picture, &picture_scope, &DRAWING_NS, "blipFill").is_some_and(|(fill, scope)| crop_not_shown(fill, &scope));
    let transform_not_shown = child(picture, &picture_scope, &DRAWING_NS, "spPr").is_some_and(|(shape, scope)| transform_not_shown(shape, &scope));
    let media_path = (|| {
        let (fill, fill_scope) = child(picture, &picture_scope, &DRAWING_NS, "blipFill")?;
        let (blip, blip_scope) = child(fill, &fill_scope, &MAIN_NS, "blip")?;
        let id = attribute_value(blip, &blip_scope, &REL_NS, "embed").ok().flatten()?;
        let mut relations = document.opc.relationships_for(drawing_path).iter().filter(|relation| relation.id == id);
        let relation = relations.next()?;
        if relations.next().is_some() || !IMAGE_REL.contains(&relation.rel_type.as_str()) || relation.target_mode != OpcTargetMode::Internal { return None; }
        let path = resolve_relationship_target(drawing_path, &relation.target);
        document.opc.part_bytes(&path)?;
        Some(path)
    })();
    let (properties, properties_scope) = child(picture, &picture_scope, &DRAWING_NS, "nvPicPr")?;
    let (properties, properties_scope) = child(properties, &properties_scope, &DRAWING_NS, "cNvPr")?;
    let name = attribute_value(properties, &properties_scope, &[""], "descr").ok().flatten().filter(|name| !name.is_empty())
        .or_else(|| attribute_value(properties, &properties_scope, &[""], "name").ok().flatten()).map(bounded_name).unwrap_or_default();
    let extent = child(anchor, scope, &DRAWING_NS, "ext");
    let size = |name| extent.as_ref().and_then(|(node, scope)| attribute_value(node, scope, &[""], name).ok().flatten()).and_then(|value| value.parse::<u64>().ok()).filter(|value| *value > 0);
    if is_absolute && [size("cx"), size("cy")].into_iter().any(|value| !value.is_some_and(|value| value <= 27_273_042_316_900)) { return None; }
    let start = anchor_marker(anchor, scope, "from");
    let end = if element_matches(anchor, scope, &DRAWING_NS, "twoCellAnchor").ok()? { anchor_marker(anchor, scope, "to") } else { None };
    Some(Picture { row, column, absolute, crop_not_shown, transform_not_shown, name, width_emu: size("cx"), height_emu: size("cy"), start, end, media_path })
}

/// 🧭 Resolves the selected worksheet's internal drawing without fetching external resources.
pub(super) fn drawing<'a>(document: &'a XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> Option<(String, &'a XmlNode)> {
    let (path, root) = sheet.source();
    let root_scope = namespace_scope(&[], root);
    let (drawing, scope) = child(root, &root_scope, &SHEET_NS, "drawing")?;
    let id = attribute_value(drawing, &scope, &REL_NS, "id").ok().flatten()?;
    let mut relations = document.opc.relationships_for(path).iter().filter(|relation| relation.id == id && DRAWING_REL.contains(&relation.rel_type.as_str()) && relation.target_mode == OpcTargetMode::Internal);
    let relation = relations.next()?;
    if relations.next().is_some() { return None; }
    let target = resolve_relationship_target(path, &relation.target);
    let root = document.xml_part(&target).and_then(|part| part.document.root.as_ref())?;
    let root_scope = namespace_scope(&[], root);
    if !element_matches(root, &root_scope, &DRAWING_NS, "wsDr").unwrap_or(false) { return None; }
    Some((target, root))
}

/// 📦️ A bounded picture sequence and drawing-scan status.
#[derive(Default)]
pub struct PicturePreviews { pub items: Vec<Picture>, pub more: bool, pub scan_truncated: bool }

/// 🖼 Reads bounded embedded-picture metadata from the worksheet drawing.
pub fn previews(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> PicturePreviews {
    let Some((target, root)) = drawing(document, sheet) else { return PicturePreviews::default() };
    let root_scope = namespace_scope(&[], root);
    let mut candidates = children(root).iter().take(MAX_ANCHORS).filter_map(|anchor| {
        let scope = namespace_scope(&root_scope, anchor);
        if !["oneCellAnchor", "twoCellAnchor", "absoluteAnchor"].iter().any(|name| element_matches(anchor, &scope, &DRAWING_NS, name).unwrap_or(false)) { return None; }
        picture(document, &target, anchor, &scope)
    });
    let items = candidates.by_ref().take(MAX_PICTURES).collect();
    let more = candidates.next().is_some();
    PicturePreviews { items, more, scan_truncated: children(root).len() > MAX_ANCHORS }
}

/// 🖼️ Reads the admitted picture items without their overflow status.
pub fn pictures(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> Vec<Picture> { previews(document, sheet).items }

/// 🖼️ Encodes a bounded embedded raster for the window resource route.
pub fn raster_source(document: &XlsxSnapshot, picture: &Picture) -> Option<String> {
    let part = document.opc.part(picture.media_path.as_deref()?)?;
    let mime = picture_raster::media_type(&part.content_type, &part.bytes)?;
    Some(format!("data:{mime};base64,{}", semio_s_artifact_stdio_contract::base64_standard(&part.bytes)))
}

/// 🗣 Reports the worksheet anchor and whether a separate preview is available.
pub fn caption(picture: &Picture, locale: Locale, displayed: bool) -> String {
    let name = if picture.name.is_empty() { match locale { Locale::En => "Unnamed", Locale::De => "Unbenannt" } } else { &picture.name };
    let offset = |value: i64| {
        if value == 0 { return "0 px".to_owned(); }
        if value % 9525 == 0 { return format!("{:+} px", value / 9525); }
        let number = format!("{:+.2}", value as f64 / 9525.0);
        format!("≈{} px", if locale == Locale::De { number.replace('.', ",") } else { number })
    };
    let position = |marker: &PictureMarker| {
        let address = format!("{}{}", column_letter(marker.column), marker.row);
        if marker.column_offset_emu == 0 && marker.row_offset_emu == 0 { return address; }
        let label = if locale == Locale::De { "Versatz" } else { "offset" };
        format!("{address} ({label} x {}, y {})", offset(marker.column_offset_emu), offset(marker.row_offset_emu))
    };
    let placement = if let Some((x, y)) = picture.absolute {
        let label = if locale == Locale::De { "an absoluter Position" } else { "at absolute position" };
        format!("{label} x {}, y {}", offset(x), offset(y))
    } else {
        let address = picture.start.as_ref().map(&position).unwrap_or_else(|| format!("{}{}", column_letter(picture.column.expect("cell column")), picture.row.expect("cell row")));
        match (&picture.start, &picture.end, locale) {
            (Some(_), Some(end), Locale::En) => format!("from {address} to {}", position(end)),
            (Some(_), Some(end), Locale::De) => format!("von {address} bis {}", position(end)),
            (_, _, Locale::En) => format!("at {address}"),
            (_, _, Locale::De) => format!("bei {address}"),
        }
    };
    let size = picture.width_emu.zip(picture.height_emu).map(|(width, height)| format!("{} × {} px; ", width.saturating_add(4762) / 9525, height.saturating_add(4762) / 9525)).unwrap_or_default();
    let status = match (locale, displayed, picture.crop_not_shown, picture.transform_not_shown) {
        (Locale::En, true, true, true) => "source preview below; crop and rotation or flip not shown",
        (Locale::De, true, true, true) => "Quellvorschau unten; Zuschnitt und Drehung oder Spiegelung nicht dargestellt",
        (Locale::En, true, true, false) => "source preview below; crop not shown",
        (Locale::De, true, true, false) => "Quellvorschau unten; Zuschnitt nicht dargestellt",
        (Locale::En, true, false, true) => "source preview below; rotation or flip not shown",
        (Locale::De, true, false, true) => "Quellvorschau unten; Drehung oder Spiegelung nicht dargestellt",
        (Locale::En, true, false, false) => "preview below",
        (Locale::De, true, false, false) => "Vorschau unten",
        (Locale::En, false, _, _) => "not displayed",
        (Locale::De, false, _, _) => "nicht dargestellt",
    };
    match locale { Locale::En => format!("Picture {placement}: {name} ({size}{status})"), Locale::De => format!("Bild {placement}: {name} ({size}{status})") }
}
