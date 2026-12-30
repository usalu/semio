//! 📜️ The list law of the signature windows: a norm hands over its windows and the document lists they show, and every window stays inside the node budget and reaches every entry with 0, 1, 33 and 200 entries, in the editor and the read-only app, in English and German.

use super::*;
use semio_framework_value::{DslValue, FromValue, ToValue};
use std::collections::BTreeSet;

/// 🔢️ The lengths every list is drawn with: empty, single, one more than a fixed list holds, and far more than one surface holds.
pub const COUNTS: [usize; 4] = [0, 1, semio_ui_contract::UI_FIXED_LIST_ITEMS + 1, 200];

const PAGE: usize = 16;

/// 📜️ One list of a signature window: the window `role`, the document list at `path`, the key of the scrolling list (for a list inside an entry its window path: the keys of the enclosing lists and entries before it, joined by `TREE_WINDOW_PATH_SEPARATOR`) and the key prefix of its entries; `{body}` in a key stands for the body key.
#[derive(Clone, Copy, Debug)]
pub struct SignatureList<'l> {
    pub role: &'l str,
    pub path: &'l str,
    pub list: &'l str,
    pub entry: &'l str,
}

/// 🪟️ How a norm draws its signature windows: the body key of a role in the editor or the read-only app, what a paint needs of a document (its report), and the paint.
pub struct SignatureWindows<'w, D, P> {
    pub body: &'w dyn Fn(&str, bool) -> String,
    pub prepare: &'w dyn Fn(D) -> P,
    pub draw: &'w dyn Fn(&P, &str, Locale, bool, &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode>,
}

fn stretched<D: ToValue + FromValue>(document: &D, path: &str, count: usize) -> D {
    let mut tree = document.to_value();
    let Ok(DslValue::Array(rows)) = get_value_at_path(&tree, path) else { panic!("{path} is a list") };
    let first = rows.first().unwrap_or_else(|| panic!("{path} holds an entry to repeat")).clone();
    let rows = (0..count).map(|index| {
        let mut row = first.clone();
        let DslValue::Object(fields) = &mut row else { panic!("{path} holds objects") };
        let id = fields.iter_mut().find(|(key, _)| key == "id").unwrap_or_else(|| panic!("the entries of {path} have an id"));
        id.1 = DslValue::String(entry_id(index));
        row
    }).collect();
    set_value_at_path(&mut tree, path, DslValue::Array(rows)).unwrap_or_else(|error| panic!("{path}: {error}"));
    D::from_value(tree).unwrap_or_else(|error| panic!("{path} with {count} entries: {error:?}"))
}

fn entry_id(index: usize) -> String {
    format!("entry-{index}")
}

fn nodes(node: &serde_json::Value) -> usize {
    1 + node["children"].as_array().map_or(0, |children| children.iter().map(nodes).sum())
}

fn find<'n>(node: &'n serde_json::Value, key: &str) -> Option<&'n serde_json::Value> {
    if node["key"] == key { Some(node) } else { node["children"].as_array()?.iter().find_map(|child| find(child, key)) }
}

/// ⚖️ The findings of one window with one list of `count` entries.
fn findings<D, P>(windows: &SignatureWindows<'_, D, P>, painted: &P, list: &SignatureList<'_>, count: usize, locale: Locale, editor: bool) -> Vec<String> {
    let body = (windows.body)(list.role, editor);
    let (key, entry) = (list.list.replace("{body}", &body), list.entry.replace("{body}", &body));
    let name = format!("{} with {count} entries of {} ({locale:?}, editor {editor})", list.role, list.path);
    let paint = |asked: Option<(usize, usize)>| -> Result<serde_json::Value, String> {
        let _arena = law_ui_arena();
        let mut view = semio_plugin::ViewModel::new(locale, Terminology::Native);
        view.tree_windows.extend(asked.map(|(offset, rows)| semio_plugin::TreeWindowRequest { body_key: body.clone(), node_key: key.clone(), open: Some(true), offset: offset as u32, rows: rows as u32 }));
        let node = (windows.draw)(painted, &body, locale, editor, &view).map_err(|fault| format!("{name} does not render: {fault:?}"))?;
        let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).map_err(|error| format!("{name}: {error}"))?;
        let tree: serde_json::Value = serde_json::from_str(&text).map_err(|error| format!("{name}: {error}"))?;
        match nodes(&tree) {
            held if held > semio_ui_contract::UI_DOCUMENT_NODES => Err(format!("{name} holds {held} of {} nodes at {asked:?}", semio_ui_contract::UI_DOCUMENT_NODES)),
            _ => Ok(tree),
        }
    };
    let walk = || -> Result<(), String> {
        paint(None)?;
        let (mut offset, mut rows, mut total, mut reached) = (0, PAGE, count, BTreeSet::new());
        while offset < total {
            let tree = paint(Some((offset, rows)))?;
            let section = find(&tree, key.rsplit(semio_plugin::TREE_WINDOW_PATH_SEPARATOR).next().unwrap_or(&key)).ok_or_else(|| format!("{name} has no list {key}"))?;
            let window = &section["component"]["window"];
            total = window["total"].as_u64().ok_or_else(|| format!("{name}: {key} is no scrolling list"))? as usize;
            let shown: Vec<&str> = section["children"].as_array().into_iter().flatten().filter_map(|row| row["key"].as_str()).collect();
            let next = window["offset"].as_u64().unwrap_or(0) as usize + shown.len();
            if shown.is_empty() || (next <= offset && shown.len() >= rows) {
                return Err(format!("{name} stops at row {offset} of {total}"));
            }
            (offset, rows) = (offset.max(next), rows.min(shown.len()));
            reached.extend(shown.into_iter().filter_map(|row| row.strip_prefix(&entry)).map(str::to_owned));
        }
        let missing: Vec<String> = (0..count).map(entry_id).filter(|id| !reached.contains(id)).collect();
        if missing.is_empty() { Ok(()) } else { Err(format!("{name} never shows {} entries, first {}", missing.len(), missing[0])) }
    };
    walk().err().into_iter().collect()
}

/// ⚖️ Every finding of the list law for the `lists` of a norm; empty when the law holds.
pub fn signature_window_findings<D: ToValue + FromValue, P>(document: &D, windows: &SignatureWindows<'_, D, P>, lists: &[SignatureList<'_>]) -> Vec<String> {
    let mut found = Vec::new();
    for list in lists {
        for count in COUNTS {
            let painted = (windows.prepare)(stretched(document, list.path, count));
            for (locale, editor) in [(Locale::En, true), (Locale::De, false)] {
                found.extend(findings(windows, &painted, list, count, locale, editor));
            }
        }
    }
    found
}
