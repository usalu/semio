//! 💬️ Worksheet-owned threaded comment previews with workbook-owned authors.

use super::note_preview::{bounded_text, children, display, one_child, point, related_part, Point};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    inferences::workbook::{PreparedWorksheet, WorksheetVisibility},
    snapshot::XlsxSnapshot,
    vocabulary::{append_escaped_cell_text, attribute_value, column_letter, decode_cell_text, element_matches, namespace_scope_for},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_ui_locale::Locale;
use std::collections::{BTreeMap, BTreeSet};

const THREAD_NS: &str = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments";
const THREAD_REL: &str = "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment";
const THREAD_TYPE: &str = "application/vnd.ms-excel.threadedcomments+xml";
const PERSON_REL: &str = "http://schemas.microsoft.com/office/2017/10/relationships/person";
const PERSON_TYPE: &str = "application/vnd.ms-excel.person+xml";
const MAX_RECORDS: usize = 256;
const MAX_SHOWN: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role { Open, Resolved, Reply }

#[derive(Default)]
pub(super) struct ThreadPreviews<'a> {
    items: Vec<(Point, Option<&'a str>, Role, String)>,
    pub(super) incomplete: bool,
}

impl ThreadPreviews<'_> {
    pub(super) fn len(&self) -> usize { self.items.len() }

    pub(super) fn captions(&self, locale: Locale) -> impl Iterator<Item = String> + '_ {
        self.items.iter().map(move |((row, column), author, role, text)| {
            let address = format!("{}{row}", column_letter(*column));
            let (place, by) = match (locale, role) {
                (Locale::En, Role::Open) => ("Comment at", "by"),
                (Locale::En, Role::Resolved) => ("Resolved comment at", "by"),
                (Locale::En, Role::Reply) => ("Reply at", "by"),
                (Locale::De, Role::Open) => ("Kommentar bei", "von"),
                (Locale::De, Role::Resolved) => ("Erledigter Kommentar bei", "von"),
                (Locale::De, Role::Reply) => ("Antwort bei", "von"),
            };
            let author = author.map(decode_cell_text).map(|name| display(&name, 48));
            match author.as_deref().filter(|name| !name.trim().is_empty()) {
                Some(author) => format!("{place} {address} {by} {author} · {}", display(text, 160)),
                None => format!("{place} {address} · {}", display(text, 160)),
            }
        })
    }
}

struct Message<'a> {
    point: Option<Point>,
    id: String,
    parent: Option<String>,
    person: String,
    text: &'a XmlNode,
    resolved: bool,
}

fn guid(reference: &str) -> Option<String> {
    let literal = reference.strip_prefix('{')?.strip_suffix('}')?;
    if literal.len() != 36 || !literal.bytes().enumerate().all(|(index, byte)| {
        if matches!(index, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
    }) { return None; }
    Some(literal.to_ascii_lowercase())
}

fn attribute<'a>(node: &'a XmlNode, scope: &[(String, String)], name: &str) -> Option<Option<&'a str>> {
    attribute_value(node, scope, &[""], name).ok()
}

fn message<'a>(node: &'a XmlNode, scope: &[(String, String)], id: String) -> Option<Message<'a>> {
    if children(node).len() > 12 { return None; }
    let parent = match attribute(node, scope, "parentId")? { Some(id) => Some(guid(id)?), None => None };
    let point = match attribute(node, scope, "ref")? { Some(reference) => Some(point(reference)?), None => None };
    let person = guid(attribute(node, scope, "personId")??)?;
    let resolved = match attribute(node, scope, "done")?.map(str::trim) {
        None | Some("0" | "false") => false,
        Some("1" | "true") => true,
        _ => return None,
    };
    let (text, _) = one_child(node, scope, THREAD_NS, "text")?;
    if !bounded_text(text) { return None; }
    Some(Message { point, id, parent, person, text, resolved })
}

fn people(root: Option<&XmlNode>) -> BTreeMap<String, &str> {
    let Some(root) = root else { return BTreeMap::new(); };
    let root_scope = namespace_scope_for(&[], root);
    if children(root).len() > MAX_RECORDS || element_matches(root, &root_scope, &[THREAD_NS], "personList") != Ok(true) { return BTreeMap::new(); }
    let mut people = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for person in children(root) {
        let scope = namespace_scope_for(&root_scope, person);
        if element_matches(person, &scope, &[THREAD_NS], "person") != Ok(true) { continue; }
        let Some(id) = attribute(person, &scope, "id").flatten().and_then(guid) else { continue; };
        if !seen.insert(id.clone()) {
            people.remove(&id);
        } else if let Some(name) = attribute(person, &scope, "displayName").flatten().filter(|name| name.len() <= 512) {
            people.insert(id, name);
        }
    }
    people
}

fn project<'a>(threads: &XmlNode, persons: Option<&'a XmlNode>, visible: impl Fn(Point) -> bool) -> ThreadPreviews<'a> {
    let root_scope = namespace_scope_for(&[], threads);
    if children(threads).len() > MAX_RECORDS || element_matches(threads, &root_scope, &[THREAD_NS], "ThreadedComments") != Ok(true) {
        return ThreadPreviews { incomplete: true, ..Default::default() };
    }
    let people = people(persons);
    let mut messages = Vec::new();
    let mut seen = BTreeSet::new();
    let mut duplicate_ids = BTreeSet::new();
    for record in children(threads) {
        let scope = namespace_scope_for(&root_scope, record);
        if element_matches(record, &scope, &[THREAD_NS], "threadedComment") != Ok(true) { continue; }
        let Some(id) = attribute(record, &scope, "id").flatten().and_then(guid) else { continue; };
        if !seen.insert(id.clone()) { duplicate_ids.insert(id.clone()); }
        if let Some(message) = message(record, &scope, id) { messages.push(message); }
    }
    let unique = |message: &&Message<'_>| !duplicate_ids.contains(&message.id);
    let mut roots = BTreeMap::new();
    let mut taken = BTreeSet::new();
    for message in messages.iter().filter(unique).filter(|message| message.parent.is_none()) {
        let Some(point) = message.point.filter(|&point| visible(point)) else { continue; };
        if taken.insert(point) { roots.insert(point, message); } else { roots.remove(&point); }
    }

    let mut result = ThreadPreviews::default();
    for (point, root) in roots {
        let replies = messages.iter().filter(unique).filter(|message| {
            message.parent.as_deref() == Some(root.id.as_str()) && message.point.is_none_or(|reference| reference == point)
        });
        let role = if root.resolved { Role::Resolved } else { Role::Open };
        for (role, message) in std::iter::once((role, root)).chain(replies.map(|reply| (Role::Reply, reply))) {
            let mut text = String::new();
            append_escaped_cell_text(children(message.text), &mut text);
            if text.is_empty() { continue; }
            if result.items.len() == MAX_SHOWN { result.incomplete = true; return result; }
            result.items.push((point, people.get(&message.person).copied(), role, text));
        }
    }
    result
}

pub(super) fn previews<'a>(document: &'a XlsxSnapshot, sheet: &PreparedWorksheet<'_>, rows: &WorksheetVisibility, columns: &WorksheetVisibility) -> ThreadPreviews<'a> {
    let (owner, _) = sheet.source();
    let threads = match related_part(document, owner, THREAD_REL, THREAD_TYPE) {
        Ok(Some(threads)) => threads,
        Ok(None) => return ThreadPreviews::default(),
        Err(()) => return ThreadPreviews { incomplete: true, ..Default::default() },
    };
    let people = document.workbook_part_path().and_then(|owner| related_part(document, &owner, PERSON_REL, PERSON_TYPE).ok().flatten());
    project(threads, people, |(row, column)| rows.visible_at(row - 1).is_some() && columns.visible_at(column).is_some())
}
