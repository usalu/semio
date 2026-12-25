//! 🔍️ Flow play app panel — the active selection's inspector.

use crate::editor::flow::cluster_ports::port_changes;
use crate::editor::flow::commands::patch_flow_widgets::FUNCTION_MODE_LABELS;
use crate::editor::flow::editor_vocabulary::{flow_action, ui_value_list, ui_value_map, ui_value_text};
use crate::editor::flow::internal_actions_and_context_menu::function_widget_mode;
use crate::editor::flow::modes::edit::windows::main::{node_names, widget_disabled};
use crate::editor::flow::terminology::FlowPlayLabels;
use flow::artifact_nodes::{controls, ephemeral, ports};
use flow::FlowEvalSession;
use semio_framework_artifact_flow_flow::neural;
use semio_framework_artifact_flow_flow::Widget;
use semio_framework_value::{DslValue, ToValue as _};
use semio_s_artifact_flow_flow_schema::{FLOW_ANNOTATION_COLORS, FLOW_FRAME_KIND};
use semio_plugin::Locale;
use semio_framework_artifact_flow_flow::{widget_id_for, FlowSnapshotSource};
use semio_plugin::{Buildable, HasBase, HasChildren, Trigger};
use semio_ui_contract::{self as ui, InputKind, Label};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

/// 🏷️ Converts inspector chrome titles into the panel builder's `Label`.
fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.inspection", error))
}

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_INSPECTOR: &str = "flow.play.inspection";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(FLOW_PLAY_BODY_INSPECTOR.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🔍️ Inspects selected widgets from the live graph source.
#[path = "📞️functions/🦀️.rs"]
mod functions;

pub fn render(source: &dyn FlowSnapshotSource, annotations: &str, session: &FlowEvalSession, selection: &[String], labels: &FlowPlayLabels, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let instance = session.instance_identity();
    let widgets: Vec<_> = selection.iter().filter_map(|id| source.widgets().iter().find(|widget| widget_id_for(widget) == id.as_str())).collect();
    let notes = selected_annotations(annotations, selection);
    let rows: Vec<controls::Row> = widgets.iter().flat_map(|widget| node_rows(widget, instance)).chain(notes.iter().flat_map(annotation_rows)).collect();
    let names = node_names(source, locale);
    let listed: Vec<(String, String)> = widgets
        .iter()
        .map(|widget| {
            let id = widget_id_for(widget);
            let at = source.widgets().iter().position(|found| widget_id_for(found) == id);
            (id.to_string(), at.map_or_else(|| id.to_string(), |at| names[at].clone()))
        })
        .chain(notes.iter().map(|note| (note.id.clone(), note.title(locale))))
        .collect();
    let mut builder = PanelTreeBuilder::new("flow-play-inspector")?
        .window_section_or_placeholder(
            windows,
            "flow-play-inspector",
            Some(ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?),
            true,
            &listed,
            |(id, label)| semio_plugin::tree_item(&format!("flow-play-inspector.node.{id}"), label.clone()),
            ui_label(labels.no_selection.as_str())?,
        )?;
    let states: Vec<controls::Row> = widgets.iter().filter_map(|widget| disabled_row(source.widgets(), widget_id_for(widget))).collect();
    if !states.is_empty() {
        let title = semio_plugin::surface_name(locale, "State", "Zustand");
        builder = builder.window_section(windows, "flow-play-inspector.state", Some(ui_label(title)?), true, &states, |row| control_item(row, locale))?;
    }
    let runs: Vec<controls::Row> = widgets.iter().flat_map(|widget| function_rows(source, widget)).collect();
    if !runs.is_empty() {
        let title = semio_plugin::surface_name(locale, "Run", "Ausführung");
        builder = builder.window_section(windows, "flow-play-inspector.run", Some(ui_label(title)?), true, &runs, |row| control_item(row, locale))?;
    }
    builder = functions::append_call_section(builder, source.widgets(), &widgets, locale, windows)?;
    let ports: Vec<controls::Row> = widgets.iter().flat_map(|widget| cluster_port_rows(widget)).collect();
    if !ports.is_empty() {
        let title = semio_plugin::surface_name(locale, "Ports", "Anschlüsse");
        builder = builder.window_section(windows, "flow-play-inspector.ports", Some(ui_label(title)?), true, &ports, |row| control_item(row, locale))?;
    }
    if !rows.is_empty() {
        let title = semio_plugin::surface_name(locale, "Properties", "Eigenschaften");
        builder = builder.window_section(windows, "flow-play-inspector.controls", Some(ui_label(title)?), true, &rows, |row| control_item(row, locale))?;
    }
    let (done, total) = session.evaluation_progress_for_snapshot(source);
    if done < total {
        let title = semio_plugin::surface_name(locale, "Evaluation", "Auswertung");
        builder = builder.window_section(windows, "flow-play-inspector.evaluation", Some(ui_label(title)?), true, &[evaluation_row(done, total, session.evaluation_halted())], |row| control_item(row, locale))?;
    }
    builder.build()
}

struct SelectedAnnotation {
    id: String,
    frame: bool,
    text: String,
    color: String,
}

impl SelectedAnnotation {
    fn title(&self, locale: Locale) -> String {
        let first: String = self.text.lines().next().unwrap_or_default().chars().take(40).collect();
        if !first.is_empty() {
            return first;
        }
        let (en, de) = if self.frame { ("Frame", "Rahmen") } else { ("Comment", "Kommentar") };
        semio_plugin::surface_name(locale, en, de).to_string()
    }
}

/// 🗒️ The selected comments and frames among the canvas annotations `json` lists.
fn selected_annotations(json: &str, selection: &[String]) -> Vec<SelectedAnnotation> {
    let Ok(rows) = semio_framework_pack_json::from_json_str::<DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new() };
    let text = |row: &DslValue, key: &str| row.get(key).and_then(DslValue::as_str).unwrap_or_default().to_string();
    rows.as_array()
        .into_iter()
        .flatten()
        .map(|row| SelectedAnnotation { id: text(row, "id"), frame: text(row, "kind") == FLOW_FRAME_KIND, text: text(row, "text"), color: text(row, "color") })
        .filter(|note| selection.contains(&note.id))
        .collect()
}

const COLOR_NAMES: [(&str, &str); 7] = [("Grey", "Grau"), ("Red", "Rot"), ("Orange", "Orange"), ("Yellow", "Gelb"), ("Green", "Grün"), ("Blue", "Blau"), ("Purple", "Violett")];

/// 🖍️ The text field of a comment or frame and one row per colour, the held one checked.
fn annotation_rows(note: &SelectedAnnotation) -> Vec<controls::Row> {
    let id = note.id.as_str();
    let row = |key: String, en: &str, de: &str, field: &str, value: &str, active: bool, input: Option<String>| {
        let args = [("widgetIds", DslValue::Array(vec![DslValue::String(id.to_string())])), ("field", DslValue::String(field.to_string())), ("value", DslValue::String(value.to_string()))];
        controls::Row { key, label: ports::Label { en: en.to_string(), de: de.to_string() }, action: "patchFlowWidgets".to_string(), args: DslValue::object(args.into_iter().map(|(name, value)| (name.to_string(), value))), active, input }
    };
    let editable = semio_plugin::UiText::try_from_str(&note.text).map(|_| note.text.clone());
    let text = editable.map(|text| row(format!("{id}.text"), if note.frame { "Title" } else { "Text" }, if note.frame { "Titel" } else { "Text" }, "text", &text, false, Some(text.clone())));
    text.into_iter()
        .chain(FLOW_ANNOTATION_COLORS.iter().zip(COLOR_NAMES).map(|(color, (en, de))| row(format!("{id}.color.{color}"), en, de, "color", color, *color == note.color, None)))
        .collect()
}

fn fields<const COUNT: usize>(entries: [(&str, DslValue); COUNT]) -> DslValue {
    DslValue::object(entries.into_iter().map(|(name, value)| (name.to_string(), value)))
}

fn node_rows(widget: &Widget, instance: u64) -> Vec<controls::Row> {
    let id = widget_id_for(widget);
    let listing = ephemeral::listing(instance);
    let kinds = ephemeral::kinds(instance).unwrap_or_default();
    let facts = controls::Facts { listing: &listing, kinds: &kinds, ..Default::default() };
    let text = |value: &str| DslValue::String(value.to_string());
    let rows = match widget {
        Widget::Neuron { neuron_kind, params, .. } => {
            let params = params.to_value();
            let records = params.get("$applied").and_then(DslValue::as_str).unwrap_or_default();
            let descriptor = ephemeral::descriptor(instance, id);
            let writing = records.contains("\"pending\":{");
            let (progress, opening) = ephemeral::with_memory(instance, |memory| (memory.progress, if writing { memory.opening_write } else { memory.opening.contains(id) }));
            controls::rows(id, neuron_kind, &params, controls::Facts { descriptor: descriptor.as_ref(), owns: records.contains("\"owned\":true") && records.contains("\"artifactId\":\""), writing, progress, opening, ..facts })
        }
        Widget::InputSlider { label, value, min, max, step, .. } => controls::rows(id, "inputSlider", &fields([("label", text(label)), ("value", DslValue::float(*value)), ("min", DslValue::float(*min)), ("max", DslValue::float(*max)), ("step", DslValue::float(*step))]), facts),
        Widget::InputNote { text: note, .. } => controls::rows(id, "inputNote", &fields([("text", text(note))]), facts),
        Widget::InputImage { src, .. } => controls::rows(id, "inputImage", &fields([("src", text(src))]), facts),
        Widget::Variable { name, schema, .. } => controls::rows(id, "variable", &fields([("name", text(name)), ("schema", text(schema))]), facts),
        Widget::OutputExport { format, .. } => controls::rows(id, "outputExport", &fields([("format", text(format))]), facts),
        Widget::OutputAction { action, .. } => controls::rows(id, "outputAction", &fields([("action", text(action))]), facts),
        _ => Vec::new(),
    };
    rows.into_iter().map(|row| controls::Row { key: format!("{id}.{}", row.key), ..row }).collect()
}



/// 🔁️ How a cluster or a `call` node runs its body: one row per mode, the active one checked, and the round limit of `repeat`.
fn function_rows(source: &dyn FlowSnapshotSource, widget: &Widget) -> Vec<controls::Row> {
    let id = widget_id_for(widget);
    let (Some(mode), Widget::Cluster { params, .. } | Widget::Neuron { params, .. }) = (function_widget_mode(source, id), widget) else {
        return Vec::new();
    };
    let row = |key: String, english: &str, german: &str, field: &str, value: &str, active: bool, input: Option<String>| {
        let args = [("widgetIds", DslValue::Array(vec![DslValue::String(id.to_string())])), ("field", DslValue::String(field.to_string())), ("value", DslValue::String(value.to_string()))];
        controls::Row { key, label: ports::Label { en: english.to_string(), de: german.to_string() }, action: "patchFlowWidgets".to_string(), args: DslValue::object(args.into_iter().map(|(name, value)| (name.to_string(), value))), active, input }
    };
    let mut rows: Vec<controls::Row> = FUNCTION_MODE_LABELS.iter().map(|(value, english, german)| row(format!("{id}.mode.{value}"), english, german, "mode", value, *value == mode, None)).collect();
    if mode == "repeat" {
        let rounds = match params.get("maximum").and_then(|value| value.as_atom()) {
            Some(neural::Atom::Integer(rounds)) => *rounds as usize,
            _ => neural::DEFAULT_REPEAT_ROUNDS,
        }
        .to_string();
        rows.push(row(format!("{id}.maximum"), "Times or round limit", "Anzahl oder Rundengrenze", "maximum", &rounds, false, Some(rounds.clone())));
    }
    rows
}

/// 📴️ The row that turns an operator, `call` or cluster node off and on, checked while it is off.
fn disabled_row(widgets: &[Widget], id: &str) -> Option<controls::Row> {
    let off = widget_disabled(widgets, id)?;
    let args = [("widgetIds", DslValue::Array(vec![DslValue::String(id.to_string())])), ("field", DslValue::String("disabled".to_string())), ("value", DslValue::String((!off).to_string()))];
    Some(controls::Row { key: format!("{id}.disabled"), label: ports::Label { en: "Disabled".to_string(), de: "Deaktiviert".to_string() }, action: "patchFlowWidgets".to_string(), args: DslValue::object(args.into_iter().map(|(name, value)| (name.to_string(), value))), active: off, input: None })
}

/// ⏳️ The one evaluation action that applies now, with the progress it speaks of.
fn evaluation_row(done: usize, total: usize, halted: bool) -> controls::Row {
    let (action, en, de) = if halted {
        ("evaluate", format!("Evaluate again ({} not computed)", total - done), format!("Erneut auswerten ({} nicht berechnet)", total - done))
    } else {
        ("flowEvalCancel", format!("Cancel evaluation ({done} of {total} computed)"), format!("Auswertung abbrechen ({done} von {total} berechnet)"))
    };
    controls::Row { key: "evaluation".to_string(), label: ports::Label { en, de }, action: action.to_string(), args: DslValue::object(std::iter::empty::<(String, DslValue)>()), active: false, input: None }
}

/// 🔌️ The inputs and outputs of a cluster: a name field per port, and rows to add, retype, reorder and remove.
fn cluster_port_rows(widget: &Widget) -> Vec<controls::Row> {
    let Widget::Cluster { id, tree, .. } = widget else {
        return Vec::new();
    };
    port_changes(tree)
        .into_iter()
        .map(|change| {
            let args = [("widgetIds", DslValue::Array(vec![DslValue::String(id.clone())])), ("field", DslValue::String(change.field.clone())), ("value", DslValue::String(change.value.clone()))];
            let key = format!("{id}.{}", change.field).replace(':', ".") + &if change.typed { String::new() } else { format!(".{}", change.value) };
            controls::Row { key, label: ports::Label { en: change.english, de: change.german }, action: "patchFlowWidgets".to_string(), args: DslValue::object(args.into_iter().map(|(name, value)| (name.to_string(), value))), active: false, input: change.typed.then_some(change.value) }
        })
        .collect()
}

/// 🔘️ One row as a keyboard-reachable tree item that dispatches its action.
fn control_item(row: &controls::Row, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut args = Vec::new();
    for (key, value) in row.args.as_object().unwrap_or_default() {
        if key.as_str() == "widgetIds" {
            let ids = value.as_array().into_iter().flatten().filter_map(DslValue::as_str).map(ui_value_text).collect::<UiAssemblyResult<Vec<_>>>()?;
            args.push(("widgetIds", ui_value_list(ids)?));
            continue;
        }
        let key = match key.as_str() {
            "widgetId" => "widgetId",
            "field" => "field",
            "value" => "value",
            "run" => "run",
            "id" => "id",
            _ => continue,
        };
        args.push((key, ui_value_text(value.as_str().map_or_else(|| semio_framework_pack_json::to_json_string(value), str::to_string))?));
    }
    let label = if locale == Locale::De { &row.label.de } else { &row.label.en };
    let label = if row.active { format!("✓ {label}") } else { label.clone() };
    let id = format!("flow-play-inspector.control.{}", row.key);
    let (action, args) = flow_action(&row.action, Some(ui_value_map(args)?))?;
    let Some(value) = row.input.as_deref() else { return semio_plugin::tree_item_with_action(id, label, None, (action, args)) };
    let refused = |error: &str| PluginAssemblyError::new("ui.inspection", error);
    let value = semio_plugin::UiText::try_from_str(value).ok_or_else(|| refused("input value"))?;
    let blur = semio_plugin::UiText::try_from_str("blur").ok_or_else(|| refused("input commit"))?;
    let live = row.key.contains(".live:");
    let kind = if live || row.key.contains(".number:") { InputKind::Number } else { InputKind::Text };
    let control = ui::input(kind).value(value);
    let control = if live { control } else { control.commit(blur) };
    let control = control.try_id(format!("{id}.input")).map_err(|_| refused("input id"))?.try_label(label.as_str()).map_err(|_| refused("input label"))?;
    let trigger = if live { Trigger::Change } else { Trigger::Commit };
    let control = control.try_on_with(trigger, action, args.ok_or_else(|| refused("input arguments"))?).map_err(|_| refused("input binding"))?.try_build().map_err(|_| refused("input build"))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(id).map_err(|_| refused("item id"))?.try_child(control).map_err(|_| refused("item control"))?.try_build().map_err(|_| refused("item build"))
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
