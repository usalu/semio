//! 🎚️ The picker law of the norm editors: every choice a picker offers can be reached in the properties window, goes through the real `setField` command, and the document and the window are read back.

use super::*;
use semio_framework_value::{DslValue, ToValue};
use std::collections::BTreeSet;

#[path = "🖱️reach/🦀️.rs"]
mod reach;

/// 🍃️ The scalar leaves of a document tree as inspector paths; rows that name themselves by neither an id nor a key are alike, so the first one stands for all of them.
fn leaves(value: &DslValue, path: &str, into: &mut Vec<String>) {
    match value {
        DslValue::Object(entries) => entries.iter().for_each(|(key, child)| leaves(child, &if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, into)),
        DslValue::Array(rows) => {
            for (index, row) in rows.iter().enumerate() {
                match object_id_field(row).filter(|id| validate_path_element_id(id).is_ok()) {
                    Some(id) => leaves(row, &format!("{path}[id={id}]"), into),
                    None if index == 0 || row_key_field(row).is_some() => leaves(row, &format!("{path}[{index}]"), into),
                    None => {}
                }
            }
        }
        DslValue::Null | DslValue::Bool(_) | DslValue::Number(_) | DslValue::String(_) | DslValue::Bytes(_) => into.push(path.to_owned()),
    }
}

/// 🏷️ A path without its row selectors: `walls[id=W1].use` is `walls[].use`.
fn template(path: &str) -> String {
    path.split('[').enumerate().map(|(at, part)| if at == 0 { part.to_owned() } else { format!("[]{}", part.split_once(']').map_or("", |(_, rest)| rest)) }).collect()
}

/// 🎛️ The options the editor `A` offers at `path` of the document tree `root`, unless the field is no picker or cannot be edited.
fn offered<A: NormRetainedEditor>(path: &str, root: &DslValue) -> Option<&'static [NormFieldChoice]> {
    resolve_row_meta(path, root, Some(A::inspector_field_meta())).filter(|spec| !spec.read_only)?.choices()
}

/// 🪟️ The lists of the properties window that are open around the row at `path`, outermost first: the document, then every object, collection and row on the way.
fn enclosing(path: &str) -> Vec<String> {
    let mut selector = false;
    let ends = path.char_indices().filter_map(|(at, character)| {
        let ends = !selector && matches!(character, '.' | '[');
        selector = character == '[' || (selector && character != ']');
        ends.then_some(at)
    });
    std::iter::once(0).chain(ends).map(|end| inputs_section_id(&path[..end])).collect()
}

/// 🚪️ The choices of the picker at `path` that nobody can reach in the properties window of the document tree `root`.
fn out_of_reach<A: NormRetainedEditor>(path: &str, choices: &[NormFieldChoice], stored: &DslValue, root: &DslValue) -> Vec<String> {
    let view = field_view(path, stored, root, Locale::En, Some(A::inspector_field_meta()), UnitSystem::Si);
    match reach::reachable(&view, stored, &format!("norm-inputs.{path}"), &enclosing(path)) {
        Err(error) => vec![format!("{path} does not render: {error:?}")],
        Ok(reached) => {
            let missing: Vec<&str> = choices.iter().map(|choice| choice.value).filter(|value| !reached.contains(*value)).collect();
            if missing.is_empty() { Vec::new() } else { vec![format!("{path} offers {} choices, the window does not reach {missing:?}", choices.len())] }
        }
    }
}

/// 🖱️ The document tree after a click on the option `choice` of the picker at `path`.
fn pick<A: NormRetainedEditor>(document: &A::Snapshot, path: &str, choice: &str, apply: &impl Fn(&A::Snapshot, &A::Mutation) -> Result<A::Snapshot, String>) -> Result<DslValue, String> {
    let mut args = Some(DslValue::object([("path".to_owned(), DslValue::String(path.to_owned())), ("value".to_owned(), DslValue::String(choice.to_owned()))]));
    let command = A::command_from_action("setField", &mut args, &mut None).map_err(|fault| format!("{fault:?}"))?;
    let (history, config) = (semio_plugin::HistoryView::empty(), NoConfig::default());
    let emitted = A::dispatch_retained(&command, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).map_err(|fault| format!("{fault:?}"))?;
    let mut held: Option<A::Snapshot> = None;
    for mutation in &emitted.artifact_mutations {
        held = Some(apply(held.as_ref().unwrap_or(document), mutation)?);
    }
    Ok(held.as_ref().unwrap_or(document).to_value())
}

/// 🔎️ What is wrong with the pickers of `document` not yet in `seen`: a choice the window does not reach, a refused choice, a stored value that is not the picked one, or a window that does not show the label of the stored value. One choice of an optional field may clear it.
pub fn document_findings<A: NormRetainedEditor>(document: &A::Snapshot, seen: &mut BTreeSet<(String, Vec<&'static str>)>, apply: impl Fn(&A::Snapshot, &A::Mutation) -> Result<A::Snapshot, String>) -> Vec<String> {
    let (mut paths, mut findings) = (Vec::new(), Vec::new());
    let tree = document.to_value();
    leaves(&tree, "", &mut paths);
    for path in paths {
        let Some(choices) = offered::<A>(&path, &tree) else { continue };
        if !seen.insert((template(&path), choices.iter().map(|choice| choice.value).collect())) {
            continue;
        }
        findings.extend(out_of_reach::<A>(&path, choices, get_value_at_path(&tree, &path).unwrap_or(&DslValue::Null), &tree));
        let mut clearing = Vec::new();
        for choice in choices {
            let after = match pick::<A>(document, &path, choice.value, &apply) {
                Ok(after) => after,
                Err(error) => {
                    findings.push(format!("{path} refuses '{}': {error}", choice.value));
                    continue;
                }
            };
            let stored = get_value_at_path(&after, &path).cloned().unwrap_or(DslValue::Null);
            if stored == DslValue::Null {
                clearing.push(choice.value);
                continue;
            }
            for (locale, label) in [(Locale::En, choice.label_en), (Locale::De, choice.label_de)] {
                let view = field_view(&path, &stored, &after, locale, Some(A::inspector_field_meta()), UnitSystem::Si);
                let shown = picked_label(&view, &stored);
                if shown.as_deref() != Some(label) {
                    findings.push(format!("{path} = '{}' is stored as {stored:?} and shown as {shown:?} instead of '{label}'", choice.value));
                }
            }
        }
        if clearing.len() > 1 {
            findings.push(format!("{path} is cleared by {clearing:?}"));
        }
    }
    findings
}

/// 🧬️ What is wrong with the pickers of typed fields no document in `seen` holds, judged by the window and the declared mutation input: every choice must be reachable and a clean value of the input, except one that clears an optional field.
pub fn schema_findings<A: NormRetainedEditor>(seen: &BTreeSet<(String, Vec<&'static str>)>) -> Vec<String> {
    let rules = A::inspector_rules();
    let mut findings = Vec::new();
    for rule in rules.set_field.iter().filter(|rule| !rule.value.is_empty() && !seen.iter().any(|(path, _)| path == rule.path)) {
        let path = rule.path.replace("[]", "[0]");
        let Some(choices) = offered::<A>(&path, &DslValue::Null) else { continue };
        findings.extend(out_of_reach::<A>(&path, choices, &DslValue::Null, &DslValue::object([])));
        let optional = rules.declared_leaf::<A::Snapshot, A::Mutation>(&path).is_some_and(|(_, nullable)| nullable) || rules.set_field.iter().any(|other| other.path == rule.path && other.value.is_empty());
        let refused: Vec<String> = choices.iter().filter_map(|choice| rules.picked_value::<A::Snapshot, A::Mutation>(&path, choice.value).err()).collect();
        if refused.len() > usize::from(optional) {
            findings.extend(refused);
        }
    }
    findings
}
