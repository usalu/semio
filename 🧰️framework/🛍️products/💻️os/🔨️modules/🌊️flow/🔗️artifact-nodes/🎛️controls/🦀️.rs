//! 🎛️ The rows of one node: the fields of a source or output node, the target picker, "new artifact of kind", the typed values of a
//! change, the apply mode and the buttons. Every surface renders the same rows and dispatches `action` with `args`. A row with an
//! `input` is a text field; its key starts with `number:` for a number and with `live:` for a number that applies while typing.

use crate::outputs::{catalogue, json};
use crate::ports::{Descriptor, Field, Label};
use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🔘️ One actionable row of a node.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Row {
    pub key: String,
    pub label: Label,
    pub action: String,
    pub args: DslValue,
    pub active: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
}

/// 🧾️ What a node's rows are made from: the last listing, the kinds that can be created, the target's descriptor, whether the node has created artifacts,
/// whether a write of it is under way and how far that write is, and whether the host is opening its target.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts<'a> {
    pub listing: &'a [DslValue],
    pub kinds: &'a [String],
    pub descriptor: Option<&'a Descriptor>,
    pub owns: bool,
    pub writing: bool,
    pub progress: Option<(u64, u64)>,
    pub opening: bool,
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn row(key: String, en: String, de: String, action: &str, args: Vec<(&str, DslValue)>, active: bool) -> Row {
    Row { key, label: Label { en, de }, action: action.to_string(), args: DslValue::object(args.into_iter().map(|(name, value)| (name.to_string(), value))), active, input: None }
}

fn choose(node: &str, key: String, en: String, de: String, field: &str, value: DslValue, active: bool) -> Row {
    row(key, en, de, "flowArtifactChoose", vec![("widgetId", text(node)), ("field", text(field)), ("value", value)], active)
}

fn string<'a>(value: Option<&'a DslValue>) -> &'a str {
    value.and_then(DslValue::as_str).unwrap_or_default()
}

fn entry(node: &str, key: String, en: &str, de: &str, field: &str, value: Option<&DslValue>) -> Row {
    let shown = value.map_or_else(String::new, |value| value.as_str().map_or_else(|| json(value), str::to_string));
    let mut entry = row(key, en.to_string(), de.to_string(), "patchFlowWidgets", vec![("widgetIds", DslValue::Array(vec![text(node)])), ("field", text(field))], false);
    entry.input = Some(shown);
    entry
}

fn pick(node: &str, field: &str, value: &str, label: &Label, active: bool) -> Row {
    row(format!("{field}:{value}"), label.en.clone(), label.de.clone(), "patchFlowWidgets", vec![("widgetIds", DslValue::Array(vec![text(node)])), ("field", text(field)), ("value", text(value))], active)
}

fn literal(node: &str, params: &DslValue, argument: &Field) -> Option<Row> {
    let Field { id, value_type, label, .. } = argument;
    let held = params.get(id);
    let field = format!("param:{value_type}:{id}");
    match value_type.as_str() {
        "boolean" => {
            let on = held.and_then(DslValue::as_bool) == Some(true);
            let mut toggle = pick(node, &field, if on { "false" } else { "true" }, label, on);
            toggle.key = format!("field:{id}");
            Some(toggle)
        }
        "number" => Some(entry(node, format!("number:{id}"), &label.en, &label.de, &field, held)),
        "text" => Some(entry(node, format!("field:{id}"), &label.en, &label.de, &field, held)),
        _ => None,
    }
}

fn source_rows(node: &str, kind: &str, params: &DslValue) -> Vec<Row> {
    let field = |key: &str, name: &str, en: &str, de: &str| entry(node, format!("{key}:{name}"), en, de, name, params.get(name));
    match kind {
        "inputSlider" => vec![field("field", "label", "Name", "Name"), field("live", "value", "Value", "Wert"), field("number", "min", "Minimum", "Minimum"), field("number", "max", "Maximum", "Maximum"), field("number", "step", "Step", "Schrittweite")],
        "inputNote" => vec![field("field", "text", "Note text", "Notiztext")],
        "inputImage" => vec![field("field", "src", "Image address", "Bildadresse"), row("image".to_string(), "Choose image".to_string(), "Bild wählen".to_string(), "replaceImage", vec![("id", text(node))], false)],
        "variable" => vec![field("field", "name", "Variable name", "Variablenname"), field("field", "schema", "Value type", "Werttyp")],
        _ => Vec::new(),
    }
}

fn export_rows(node: &str, params: &DslValue) -> Vec<Row> {
    let chosen = string(params.get("format"));
    let mut rows: Vec<Row> = catalogue().formats.iter().map(|format| pick(node, "format", &format.id, &format.label, format.id == chosen)).collect();
    rows.push(row("export".to_string(), "Export".to_string(), "Exportieren".to_string(), "flowRunOutput", vec![("widgetId", text(node))], false));
    rows
}

fn action_rows(node: &str, params: &DslValue) -> Vec<Row> {
    let chosen = string(params.get("action"));
    let mut rows: Vec<Row> = catalogue().actions.iter().map(|action| pick(node, "action", &action.id, &action.label, action.id == chosen)).collect();
    let (en, de) = match catalogue().actions.iter().find(|action| action.id == chosen) {
        Some(action) if action.args.is_empty() => ("Run action".to_string(), "Aktion ausführen".to_string()),
        Some(action) => {
            let english: Vec<&str> = action.args.iter().map(|argument| argument.label.en.as_str()).collect();
            let german: Vec<&str> = action.args.iter().map(|argument| argument.label.de.as_str()).collect();
            (format!("Run action (input: {})", english.join(", ")), format!("Aktion ausführen (Eingang: {})", german.join(", ")))
        }
        None => (format!("Unknown action “{chosen}” — choose one above"), format!("Unbekannte Aktion „{chosen}“ — oben eine wählen")),
    };
    rows.push(row("action".to_string(), en, de, "flowRunOutput", vec![("widgetId", text(node))], false));
    rows
}

/// 🧾️ The rows of `node`: `kind` is the operator id or the widget kind, `params` the node's parameters.
pub fn rows(node: &str, kind: &str, params: &DslValue, facts: Facts<'_>) -> Vec<Row> {
    let Facts { listing, kinds, descriptor, owns, writing, progress, opening } = facts;
    let mut rows = Vec::new();
    let button = |key: &str, en: &str, de: &str, action: &str, name: &str| row(key.to_string(), en.to_string(), de.to_string(), action, vec![(name, text(node))], false);
    match kind {
        "outputExport" => return export_rows(node, params),
        "outputAction" => return action_rows(node, params),
        "artifact.read" | "artifact.create" | "artifact.update" => {}
        _ => return source_rows(node, kind, params),
    }
    rows.push(choose(node, "list".into(), "Load artifacts".into(), "Artefakte laden".into(), "list", text(""), false));
    if kind == "artifact.create" {
        let chosen = string(params.get("@kind"));
        if kinds.is_empty() {
            rows.push(choose(node, "kinds:none".into(), "No artifact kind can be created yet — load again".into(), "Noch keine Artefaktart erstellbar — erneut laden".into(), "list", text(""), false));
        }
        rows.extend(kinds.iter().map(|kind| choose(node, format!("kind:{kind}"), format!("New artifact of kind {kind}"), format!("Neues Artefakt der Art {kind}"), "kind", text(kind), kind == chosen)));
        let mut name = choose(node, "name".into(), "Name".into(), "Name".into(), "name", text(""), false);
        name.args = DslValue::object([("widgetId".to_string(), text(node)), ("field".to_string(), text("name"))]);
        name.input = Some(string(params.get("@name")).to_string());
        rows.push(name);
    } else {
        let chosen = string(params.get("@artifact").and_then(|artifact| artifact.get("artifactId")));
        for entry in listing {
            let Some(artifact) = entry.get("artifact") else { continue };
            if kind == "artifact.update" && entry.get("writable").and_then(DslValue::as_bool) == Some(false) {
                continue;
            }
            let id = string(artifact.get("artifactId"));
            let title = format!("{} · {}", string(entry.get("name")), string(artifact.get("kind")));
            rows.push(choose(node, format!("artifact:{id}"), title.clone(), title, "artifact", artifact.clone(), id == chosen));
        }
    }
    if kind != "artifact.read" {
        let chosen = string(params.get("@mutation"));
        rows.extend(descriptor.iter().flat_map(|descriptor| &descriptor.mutations).map(|mutation| {
            let active = mutation.id == chosen;
            let value = if active && kind == "artifact.create" { "" } else { mutation.id.as_str() };
            choose(node, format!("mutation:{}", mutation.id), mutation.label.en.clone(), mutation.label.de.clone(), "mutation", text(value), active)
        }));
    }
    if let Some(descriptor) = descriptor.filter(|_| kind != "artifact.read") {
        let chosen = string(params.get("@mutation"));
        let initial = if kind == "artifact.create" { descriptor.initial.as_slice() } else { &[] };
        let args = descriptor.mutations.iter().find(|mutation| mutation.id == chosen).map_or(&[] as &[Field], |mutation| mutation.args.as_slice());
        rows.extend(initial.iter().chain(args).filter_map(|argument| literal(node, params, argument)));
    }
    if kind != "artifact.read" {
        let live = string(params.get("@apply")) == "live";
        rows.push(choose(node, "live".into(), "Apply live".into(), "Sofort anwenden".into(), "apply", text(if live { "manual" } else { "live" }), live));
        rows.push(button("run", "Run", "Ausführen", "flowArtifactSync", "run"));
    }
    if writing {
        let (writes, schreibt) = if opening { ("Opening to write", "Öffnet zum Schreiben") } else { ("Writing", "Schreibt") };
        let (en, de) = progress.map_or_else(|| (writes.to_string(), schreibt.to_string()), |(done, total)| (format!("{writes} {done}/{total}"), format!("{schreibt} {done}/{total}")));
        rows.push(choose(node, "cancel".into(), format!("{en} — cancel"), format!("{de} — abbrechen"), "cancel", text(""), false));
    }
    if opening && !writing {
        rows.push(choose(node, "cancel-read".into(), "Opening the artifact — cancel".into(), "Artefakt wird geöffnet — abbrechen".into(), "cancel-read", text(""), false));
    }
    if owns {
        rows.push(button("release", "Release created artifacts", "Erzeugte Artefakte freigeben", "flowArtifactRelease", "widgetId"));
    }
    rows
}

/// 📜️ The rows as plain values.
pub fn values(rows: &[Row]) -> DslValue {
    DslValue::Array(rows.iter().map(ToValue::to_value).collect())
}
