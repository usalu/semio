//! 🖱️ What a person reaches in the control of one picker: the entries of its select, or every row of its windowed list, opened page by page the way the host streams it.

use super::*;
use std::collections::BTreeSet;

const BODY: &str = "norm.picker-reach";
const PAGE: u32 = 16;

fn gather(node: &serde_json::Value, rows: &str, into: &mut BTreeSet<String>) {
    if node["component"]["type"] == "select" {
        into.extend(node["component"]["items"].as_array().into_iter().flatten().filter_map(|item| item["value"].as_str()).map(str::to_owned));
    }
    if node["key"].as_str().is_some_and(|key| key.starts_with(rows)) {
        into.extend(node["component"]["target"]["args"]["value"].as_str().map(str::to_owned));
    }
    node["children"].as_array().into_iter().flatten().for_each(|child| gather(child, rows, into));
}

fn inside<T>(windows: &semio_plugin::TreeWindows<'_>, lists: &[String], build: &mut dyn FnMut() -> UiAssemblyResult<T>) -> UiAssemblyResult<T> {
    match lists.split_first() {
        None => build(),
        Some((list, rest)) => windows.within(list, || inside(windows, rest, build)),
    }
}

/// 📜️ The option values a click can commit from the control of `field` for its stored `value`, in a row that stands inside the open lists `enclosing`, outermost first.
pub fn reachable(field: &FieldView, value: &semio_framework_value::DslValue, row_id: &str, enclosing: &[String]) -> UiAssemblyResult<BTreeSet<String>> {
    let (FieldControl::Choice(options) | FieldControl::EntityRef { options, .. }) = &field.control else { return Ok(BTreeSet::new()) };
    let list = choice_list_key(row_id);
    let node_key = enclosing.iter().chain([&list]).cloned().collect::<Vec<_>>().join(semio_plugin::TREE_WINDOW_PATH_SEPARATOR);
    let mut reached = BTreeSet::new();
    for offset in (0..options.len() as u32).step_by(PAGE as usize) {
        let request = semio_plugin::TreeWindowRequest { body_key: BODY.into(), node_key: node_key.clone(), open: Some(true), offset, rows: PAGE };
        let host = semio_plugin::ViewModel { tree_windows: vec![request], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let windows = semio_plugin::TreeWindows::for_body(&host, BODY);
        for node in inside(&windows, enclosing, &mut || field_controls(field, value, row_id, "norm.picker-reach", semio_ui_locale::Locale::En, &windows))? {
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).map_err(|_| ui_error("ui.picker-reach.projection"))?;
            gather(&serde_json::from_str(&json).map_err(|_| ui_error("ui.picker-reach.json"))?, &format!("{list}.option."), &mut reached);
        }
    }
    Ok(reached)
}
