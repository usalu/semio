//! 📝️ Bounded text previews for worksheet-owned notes.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    inferences::workbook::{PreparedWorksheet, WorksheetVisibility},
    snapshot::XlsxSnapshot,
    vocabulary::{append_escaped_cell_text, attribute_value, column_index, column_letter, column_letters_of, element_matches, namespace_scope_for, rich_string_text, SML_NS, SML_NS_STRICT, XLSX_MAX_COLUMN, XLSX_MAX_ROW},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcTargetMode};
use semio_ui_locale::Locale;
use std::collections::{BTreeMap, BTreeSet};

const NOTE_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml";
const LEGACY_NOTES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const STRICT_NOTES: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/comments";
const MAX_PART_RELATIONSHIPS: usize = 512;
const MAX_RECORDS: usize = 256;
const MAX_SHOWN: usize = 4;
const MAX_NODES: usize = 128;
const MAX_TEXT: usize = 4096;

pub(super) type Point = (u32, u32);

#[derive(Default)]
pub(super) struct NotePreviews {
    items: Vec<(Point, String, String)>,
    pub(super) incomplete: bool,
}

impl NotePreviews {
    pub(super) fn len(&self) -> usize { self.items.len() }

    pub(super) fn captions(&self, locale: Locale) -> impl Iterator<Item = String> + '_ {
        self.items.iter().map(move |((row, column), author, text)| {
            let address = format!("{}{row}", column_letter(*column));
            let (place, by) = match locale { Locale::En => ("Note at", "by"), Locale::De => ("Notiz bei", "von") };
            if author.trim().is_empty() { format!("{place} {address} · {}", display(text, 160)) }
            else { format!("{place} {address} {by} {} · {}", display(author, 48), display(text, 160)) }
        })
    }
}

pub(super) fn display(value: &str, max_bytes: usize) -> String {
    let mut result = String::new();
    for character in value.chars() {
        let character = if matches!(character, '\n' | '\r' | '\t') { ' ' }
            else if character.is_control() || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { '\u{fffd}' }
            else { character };
        if result.len() + character.len_utf8() > max_bytes { result.push('…'); break; }
        result.push(character);
    }
    result
}

pub(super) fn children(node: &XmlNode) -> &[XmlNode] {
    match node { XmlNode::Element { children, .. } => children, _ => &[] }
}

pub(super) fn bounded_text(node: &XmlNode) -> bool {
    fn fits(node: &XmlNode, depth: u8, nodes: &mut usize, bytes: &mut usize) -> Option<()> {
        *nodes = nodes.checked_sub(1)?;
        match node {
            XmlNode::Element { name, attrs, children } => {
                if depth == 0 { return None; }
                *bytes = bytes.checked_sub(name.len())?;
                for attr in attrs {
                    *nodes = nodes.checked_sub(1)?;
                    *bytes = bytes.checked_sub(attr.name.len())?.checked_sub(attr.value.len())?;
                }
                for child in children { fits(child, depth - 1, nodes, bytes)?; }
            }
            XmlNode::Text { text } | XmlNode::CData { text } => *bytes = bytes.checked_sub(text.len())?,
            _ => {}
        }
        Some(())
    }
    let mut nodes = MAX_NODES;
    let mut bytes = MAX_TEXT;
    fits(node, 8, &mut nodes, &mut bytes).is_some()
}

pub(super) fn point(reference: &str) -> Option<Point> {
    if reference.len() > 10 { return None; }
    let letters = column_letters_of(reference);
    let digits = reference.strip_prefix(letters)?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let row = digits.parse::<u32>().ok()?;
    let column = column_index(letters)?;
    ((1..=XLSX_MAX_ROW).contains(&row) && column <= XLSX_MAX_COLUMN).then_some((row, column))
}

fn modern_placeholder(author: &str) -> bool {
    let Some((_, tail)) = author.split_once("tc={") else { return false; };
    let Some((id, _)) = tail.split_once('}') else { return false; };
    id.len() == 36 && id.bytes().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
    })
}

pub(super) fn one_child<'a, 'scope>(
    parent: &'a XmlNode, scope: &'scope [(String, String)], namespace: &str, name: &str,
) -> Option<(&'a XmlNode, std::borrow::Cow<'scope, [(String, String)]>)> {
    let mut matches = children(parent).iter().filter_map(|child| {
        let scope = namespace_scope_for(scope, child);
        (element_matches(child, &scope, &[namespace], name) == Ok(true)).then_some((child, scope))
    });
    let matched = matches.next()?;
    matches.next().is_none().then_some(matched)
}

fn project(root: &XmlNode, namespace: &str, visible: impl Fn(Point) -> bool) -> NotePreviews {
    let bad = || NotePreviews { incomplete: true, ..Default::default() };
    let scope = namespace_scope_for(&[], root);
    if children(root).len() > 12 || element_matches(root, &scope, &[namespace], "comments") != Ok(true) { return bad(); }
    let Some((authors, author_scope)) = one_child(root, &scope, namespace, "authors") else { return bad(); };
    let Some((comments, comment_scope)) = one_child(root, &scope, namespace, "commentList") else { return bad(); };
    if children(authors).len() > MAX_RECORDS || children(comments).len() > MAX_RECORDS { return bad(); }
    let authors: Vec<_> = children(authors).iter().filter_map(|author| {
        let scope = namespace_scope_for(&author_scope, author);
        (element_matches(author, &scope, &[namespace], "author") == Ok(true)).then_some(author)
    }).collect();
    let mut items = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut incomplete = false;
    for comment in children(comments) {
        let scope = namespace_scope_for(&comment_scope, comment);
        if element_matches(comment, &scope, &[namespace], "comment") != Ok(true) { continue; }
        let reference = attribute_value(comment, &scope, &[""], "ref").ok().flatten().and_then(point);
        let Some(reference) = reference.filter(|&point| visible(point)) else { continue; };
        if !seen.insert(reference) {
            items.remove(&reference);
            incomplete = true;
            continue;
        }
        let entry = (|| {
            let id = attribute_value(comment, &scope, &[""], "authorId").ok()??.trim().parse::<usize>().ok()?;
            let author = authors.get(id)?;
            if !bounded_text(author) || children(comment).len() > 12 { return None; }
            let mut author_text = String::new();
            append_escaped_cell_text(children(author), &mut author_text);
            if modern_placeholder(&author_text) { return None; }
            let (text, _) = one_child(comment, &scope, namespace, "text")?;
            if !bounded_text(text) { return None; }
            let text = rich_string_text(text, &scope, namespace).ok()?;
            (!text.is_empty()).then_some((author_text, text))
        })();
        if let Some((author, text)) = entry {
            items.insert(reference, (author, text));
        }
    }
    incomplete |= items.len() > MAX_SHOWN;
    let items = items.into_iter().take(MAX_SHOWN).map(|(point, (author, text))| (point, author, text)).collect();
    NotePreviews { items, incomplete }
}

pub(super) fn related_part<'a>(document: &'a XlsxSnapshot, owner: &str, relationship: &str, content_type: &str) -> Result<Option<&'a XmlNode>, ()> {
    let relationships = document.opc.relationships_for(owner);
    if relationships.len() > MAX_PART_RELATIONSHIPS { return Err(()); }
    let mut matching = relationships.iter().filter(|entry| entry.rel_type == relationship);
    let Some(part) = matching.next() else { return Ok(None); };
    if matching.next().is_some() || part.target_mode != OpcTargetMode::Internal || part.target.len() > MAX_TEXT { return Err(()); }
    let path = resolve_relationship_target(owner, &part.target);
    let part = document.xml_part(&path).ok_or(())?;
    if !part.content_type.eq_ignore_ascii_case(content_type) { return Err(()); }
    part.document.root.as_ref().map(Some).ok_or(())
}

pub(super) fn previews(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>, rows: &WorksheetVisibility, columns: &WorksheetVisibility) -> NotePreviews {
    let (owner, sheet_root) = sheet.source();
    let scope = namespace_scope_for(&[], sheet_root);
    let (namespace, relationship) = if element_matches(sheet_root, &scope, &[SML_NS_STRICT], "worksheet") == Ok(true) {
        (SML_NS_STRICT, STRICT_NOTES)
    } else { (SML_NS, LEGACY_NOTES) };
    match related_part(document, owner, relationship, NOTE_CONTENT_TYPE) {
        Ok(Some(root)) => project(root, namespace, |(row, column)| rows.visible_at(row - 1).is_some() && columns.visible_at(column).is_some()),
        Ok(None) => NotePreviews::default(),
        Err(()) => NotePreviews { incomplete: true, ..Default::default() },
    }
}
