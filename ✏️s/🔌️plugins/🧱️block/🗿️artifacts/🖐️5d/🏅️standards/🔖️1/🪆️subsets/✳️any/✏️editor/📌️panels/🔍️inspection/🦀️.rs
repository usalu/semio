//! 🔍️ Block 5D play app panel — the inspector: the part, the selected grips and grip kinds, and every list the block holds.

use semio_s_artifact_block_5d_model::{color_hex, Block5dGripKind, Block5dGripTemplate, Block5dSnapshot};
use crate::entities;
use crate::terminology::Block5dLabels;
use crate::{block5d_action, ui_label, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
// 🏗️ The contract's own node BUILDERS, reached directly rather than through
// `plugin_app_close_prelude`: that prelude re-exports the SDK's `tree_item(id, label) -> BuiltNode`
// explicitly, which shadows the contract's `tree_item(label) -> TreeItemBuilder` glob — the builder
// is what a field row needs, since it nests its control as a child.
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const BLOCK5D_BODY_INSPECTOR: &str = "block5d.play.inspector";
pub const BLOCK5D_INSPECTOR_SUMMARY: &str = "block5d-play-inspector.summary";
pub const BLOCK5D_INSPECTOR_DETAILS: &str = "block5d-play-inspector.details";
pub const BLOCK5D_INSPECTOR_SELECTION: &str = "block5d-play-inspector.selection";
pub const BLOCK5D_INSPECTOR_REPRESENTATIONS: &str = "block5d-play-inspector.representations";
pub const BLOCK5D_INSPECTOR_RULES: &str = "block5d-play-inspector.rules";
pub const BLOCK5D_INSPECTOR_ATTRIBUTES: &str = "block5d-play-inspector.attributes";
pub const BLOCK5D_INSPECTOR_AUTHORS: &str = "block5d-play-inspector.authors";
/// 🔢️ The most choices a picker lists before it falls back to a text field.
const BLOCK5D_INSPECTOR_CHOICES: usize = 32;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BLOCK5D_BODY_INSPECTOR.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn inspector_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("block5d inspector admission failed at {stage}"))
}

fn ui_value(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| inspector_error("value"))
}

/// 🏷️ Wraps one built control in its labeled field row.
fn field_row(id: &str, label: &str, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| inspector_error("field-id"))?
        .try_children([control])
        .map_err(|_| inspector_error("field-children"))?
        .try_build()
        .map_err(|_| inspector_error("field-build"))
}

/// ✏️ One editable identity row — commits on blur and dispatches `patchPartKind` for `field`.
fn text_field(id: &str, label: &str, value: &str, field: &'static str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block5d_action("patchPartKind", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
    let mut input = ui::input(InputKind::Text)
        .value(ui_value(value)?)
        .commit(ui_value("blur")?)
        .try_id(format!("{id}.input"))
        .map_err(|_| inspector_error("input-id"))?
        .try_label(label)
        .map_err(|_| inspector_error("input-label"))?;
    input = match args {
        Some(args) => input.try_on_with(Trigger::Commit, action, args),
        None => input.try_on(Trigger::Commit, action),
    }
    .map_err(|_| inspector_error("input-binding"))?;
    field_row(id, label, input.try_build().map_err(|_| inspector_error("input-build"))?)
}

/// 🔒️ One read-only row — a disabled text input, no action binding.
fn readonly_field(id: &str, label: &str, value: &str) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(InputKind::Text).value(ui_value(value)?).try_id(format!("{id}.input")).map_err(|_| inspector_error("readonly-id"))?.try_label(label).map_err(|_| inspector_error("readonly-label"))?.disabled(true);
    field_row(id, label, input.try_build().map_err(|_| inspector_error("readonly-build"))?)
}

/// 🧾️ One inspector row recorded as DATA — the summary section's window decides how many of these
/// get built, so a field is never materialised for a viewport that will not show it
/// (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
enum InspectorField<'a> {
    /// ✏️ A `blur`-committed text control bound to `patchPartKind` for `document_field`.
    Text { id: &'a str, label: &'a str, value: &'a str, document_field: &'static str },
    /// 🔒️ A disabled text control, no binding.
    Readonly { id: &'a str, label: &'a str, value: String },
}

fn inspector_row(field: &InspectorField<'_>) -> UiAssemblyResult<BuiltNode> {
    match field {
        InspectorField::Text { id, label, value, document_field } => text_field(id, label, value, *document_field),
        InspectorField::Readonly { id, label, value } => readonly_field(id, label, value.as_str()),
    }
}

/// 🎛️ What one row of the lower sections offers.
enum Control {
    Text(String),
    Number(String),
    Color(String),
    Choice(String, Vec<(String, String)>),
    Readonly(String),
    Button,
}

/// 🧾️ One row recorded as data: its control, the verb it dispatches and the verb's fixed arguments.
struct Row {
    id: String,
    label: String,
    control: Control,
    action: &'static str,
    args: Vec<(&'static str, String)>,
}

impl Row {
    fn field(id: String, label: &str, control: Control, entity: &str, target: &str, field: &str) -> Self {
        Self { id, label: label.to_string(), control, action: "patchEntity", args: vec![("entity", entity.to_string()), ("id", target.to_string()), ("field", field.to_string())] }
    }

    fn part(id: String, label: &str, value: String, field: &str) -> Self {
        Self { id, label: label.to_string(), control: Control::Text(value), action: "patchPartKind", args: vec![("field", field.to_string())] }
    }

    fn button(id: String, label: &str, action: &'static str, args: Vec<(&'static str, String)>) -> Self {
        Self { id, label: label.to_string(), control: Control::Button, action, args }
    }

    fn readonly(id: String, label: &str, value: String) -> Self {
        Self { id, label: label.to_string(), control: Control::Readonly(value), action: "", args: Vec::new() }
    }
}

fn binding(row: &Row) -> UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    let mut args = Vec::with_capacity(row.args.len());
    for (key, value) in &row.args {
        args.push((*key, ui_value_text(value)?));
    }
    block5d_action(row.action, if args.is_empty() { None } else { Some(ui_value_map(args)?) })
}

fn input_row(row: &Row, kind: InputKind, value: &str, trigger: Trigger) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = binding(row)?;
    let mut input = ui::input(kind).value(ui_value(value)?);
    if trigger == Trigger::Commit {
        input = input.commit(ui_value("blur")?);
    }
    let input = input.try_id(format!("{}.input", row.id)).map_err(|_| inspector_error("input-id"))?.try_label(row.label.as_str()).map_err(|_| inspector_error("input-label"))?;
    let input = match args {
        Some(args) => input.try_on_with(trigger, action, args),
        None => input.try_on(trigger, action),
    }
    .map_err(|_| inspector_error("input-binding"))?;
    field_row(&row.id, &row.label, input.try_build().map_err(|_| inspector_error("input-build"))?)
}

fn choice_row(row: &Row, value: &str, choices: &[(String, String)]) -> UiAssemblyResult<BuiltNode> {
    if choices.len() > BLOCK5D_INSPECTOR_CHOICES {
        return input_row(row, InputKind::Text, value, Trigger::Commit);
    }
    let (action, args) = binding(row)?;
    let mut select = ui::select(ui_value(value)?);
    for (item, shown) in choices {
        select = select.try_item(ui_value(item)?, ui_label(shown)?).map_err(|_| inspector_error("select-item"))?;
    }
    let select = select.try_id(format!("{}.input", row.id)).map_err(|_| inspector_error("select-id"))?.try_label(row.label.as_str()).map_err(|_| inspector_error("select-label"))?;
    let select = match args {
        Some(args) => select.try_on_with(Trigger::Change, action, args),
        None => select.try_on(Trigger::Change, action),
    }
    .map_err(|_| inspector_error("select-binding"))?;
    field_row(&row.id, &row.label, select.try_build().map_err(|_| inspector_error("select-build"))?)
}

fn button_row(row: &Row) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = binding(row)?;
    let button = ui::button(ui_label(&row.label)?).try_id(format!("{}.button", row.id)).map_err(|_| inspector_error("button-id"))?;
    let button = match args {
        Some(args) => button.try_on_with(Trigger::Activate, action, args),
        None => button.try_on(Trigger::Activate, action),
    }
    .map_err(|_| inspector_error("button-binding"))?;
    field_row(&row.id, &row.label, button.try_build().map_err(|_| inspector_error("button-build"))?)
}

fn row_node(row: &Row, labels: &Block5dLabels) -> UiAssemblyResult<BuiltNode> {
    match &row.control {
        Control::Text(value) | Control::Number(value) | Control::Color(value) | Control::Choice(value, _) if UiText::try_from_str(value).is_none() => readonly_field(&row.id, &row.label, labels.embedded.as_str()),
        Control::Text(value) => input_row(row, InputKind::Text, value, Trigger::Commit),
        Control::Number(value) => input_row(row, InputKind::Number, value, Trigger::Commit),
        Control::Color(value) => input_row(row, InputKind::Color, value, Trigger::Commit),
        Control::Choice(value, choices) => choice_row(row, value, choices),
        Control::Readonly(value) => readonly_field(&row.id, &row.label, value),
        Control::Button => button_row(row),
    }
}

fn vector_text(value: [f64; 3]) -> String {
    format!("{}, {}, {}", value[0], value[1], value[2])
}

fn optional_number(value: Option<f64>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn swatch(text: &str) -> String {
    color_hex(text).unwrap_or_else(|| "#888888".to_string())
}

fn detail_rows(definition: &Block5dSnapshot, labels: &Block5dLabels) -> Vec<Row> {
    let id = |key: &str| format!("block5d-play-inspector.part.{key}");
    let part = &definition.part_kind;
    let presentation = &definition.part_2d;
    let patch = |key: &str, label: &str, control: Control| Row::field(id(key), label, control, "part", "part", key);
    let shapes = vec![("circle".to_string(), labels.circle.as_str().to_string()), ("rectangle".to_string(), labels.rectangle.as_str().to_string())];
    vec![
        Row::part(id("variant"), labels.variant.as_str(), part.variant.clone().unwrap_or_default(), "variant"),
        Row::part(id("description"), labels.description.as_str(), part.description.clone(), "description"),
        Row::part(id("unit"), labels.unit.as_str(), part.unit.clone().unwrap_or_default(), "unit"),
        Row::part(id("icon"), labels.icon.as_str(), part.icon.clone().unwrap_or_default(), "icon"),
        patch("shape", labels.shape.as_str(), Control::Choice(presentation.shape.clone().unwrap_or_else(|| "circle".to_string()), shapes)),
        patch("radius2d", labels.radius.as_str(), Control::Number(optional_number(presentation.radius))),
        patch("width", labels.width.as_str(), Control::Number(optional_number(presentation.width))),
        patch("height", labels.height.as_str(), Control::Number(optional_number(presentation.height))),
        patch("color2d", labels.color.as_str(), Control::Color(presentation.color.as_deref().map_or_else(|| "#3d7094".to_string(), swatch))),
        patch("scale", labels.scale.as_str(), Control::Text(definition.part_3d.scale.map(vector_text).unwrap_or_default())),
        patch("metaDescription", labels.note.as_str(), Control::Text(definition.meta.description.clone())),
    ]
}

fn kind_choices(definition: &Block5dSnapshot) -> Vec<(String, String)> {
    definition.grip_kinds.iter().take(BLOCK5D_INSPECTOR_CHOICES + 1).map(|kind| (kind.id.clone(), kind.label.clone())).collect()
}

fn grip_rows(rows: &mut Vec<Row>, grip: &Block5dGripTemplate, choices: &[(String, String)], labels: &Block5dLabels) {
    let id = |key: &str| format!("block5d-play-inspector.grip.{}.{key}", grip.id);
    let patch = |key: &str, label: &str, control: Control| Row::field(id(key), label, control, "grip", &grip.id, key);
    rows.push(Row::readonly(id("id"), labels.grip.as_str(), grip.id.clone()));
    rows.push(patch("gripKind", labels.grip_kind.as_str(), Control::Choice(grip.grip_kind.clone(), choices.to_vec())));
    rows.push(patch("angle", labels.angle.as_str(), Control::Number(((grip.angle.to_degrees() * 1000.0).round() / 1000.0).to_string())));
    rows.push(patch("radius2d", labels.plan_radius.as_str(), Control::Number(grip.radius_2d.to_string())));
    rows.push(patch("position", labels.position.as_str(), Control::Text(vector_text(grip.position))));
    rows.push(patch("direction", labels.direction.as_str(), Control::Text(vector_text(grip.direction))));
    rows.push(patch("radius3d", labels.radius.as_str(), Control::Number(grip.radius_3d.to_string())));
    rows.push(Row::button(id("delete"), labels.delete.as_str(), "removeEntity", vec![("entity", "grip".to_string()), ("id", grip.id.clone())]));
}

fn grip_kind_rows(rows: &mut Vec<Row>, kind: &Block5dGripKind, labels: &Block5dLabels) {
    let id = |key: &str| format!("block5d-play-inspector.kind.{}.{key}", kind.id);
    let patch = |key: &str, label: &str, control: Control| Row::field(id(key), label, control, "gripKind", &kind.id, key);
    rows.push(Row::readonly(id("id"), labels.grip_kind.as_str(), kind.id.clone()));
    rows.push(patch("name", labels.name.as_str(), Control::Text(kind.name.clone())));
    rows.push(patch("label", labels.label.as_str(), Control::Text(kind.label.clone())));
    rows.push(patch("color", labels.color.as_str(), Control::Color(swatch(&kind.color))));
    rows.push(patch("defaultRopeKind", labels.rope_kind.as_str(), Control::Text(kind.default_rope_kind.clone())));
    rows.push(Row::button(id("delete"), labels.delete.as_str(), "removeEntity", vec![("entity", "gripKind".to_string()), ("id", kind.id.clone())]));
}

fn selection_rows(definition: &Block5dSnapshot, labels: &Block5dLabels, selected: &[String]) -> Vec<Row> {
    let selected = entities::selection(selected);
    let choices = kind_choices(definition);
    let mut rows = Vec::new();
    for grip in definition.grips.iter().filter(|grip| selected.grips.contains(&grip.id)) {
        grip_rows(&mut rows, grip, &choices, labels);
    }
    for kind in definition.grip_kinds.iter().filter(|kind| selected.kinds.contains(&kind.id)) {
        grip_kind_rows(&mut rows, kind, labels);
    }
    rows
}

fn removal(rows: &mut Vec<Row>, id: String, labels: &Block5dLabels, entity: &str, target: &str) {
    rows.push(Row::button(id, labels.delete.as_str(), "removeEntity", vec![("entity", entity.to_string()), ("id", target.to_string())]));
}

fn copying(rows: &mut Vec<Row>, id: String, labels: &Block5dLabels, entity: &str, target: &str) {
    rows.push(Row::button(id, labels.duplicate.as_str(), "duplicateSelection", vec![("entity", entity.to_string()), ("id", target.to_string())]));
}

fn representation_rows(definition: &Block5dSnapshot, labels: &Block5dLabels) -> Vec<Row> {
    let mut rows = Vec::new();
    for representation in &definition.representations {
        let target = representation.id.as_str();
        let id = |key: &str| format!("block5d-play-inspector.representation.{target}.{key}");
        let patch = |key: &str, label: &str, value: String| Row::field(id(key), label, Control::Text(value), "representation", target, key);
        rows.push(patch("name", labels.name.as_str(), representation.name.clone()));
        rows.push(patch("meshUrl", labels.mesh.as_str(), representation.mesh_url.clone().unwrap_or_default()));
        rows.push(patch("lod", labels.lod.as_str(), representation.lod.clone().unwrap_or_default()));
        rows.push(patch("description", labels.description.as_str(), representation.description.clone()));
        rows.push(patch("addTag", labels.add_tag.as_str(), String::new()));
        for tag in &representation.tags {
            rows.push(Row { id: id(&format!("tag.{tag}")), label: format!("{}: {tag}", labels.delete.as_str()), control: Control::Button, action: "patchEntity", args: vec![("entity", "representation".to_string()), ("id", target.to_string()), ("field", "removeTag".to_string()), ("value", tag.clone())] });
        }
        copying(&mut rows, id("duplicate"), labels, "representation", target);
        removal(&mut rows, id("delete"), labels, "representation", target);
    }
    rows.push(Row::button("block5d-play-inspector.representation.add".to_string(), labels.add_representation.as_str(), "addRepresentation", Vec::new()));
    rows
}

fn rule_rows(definition: &Block5dSnapshot, labels: &Block5dLabels) -> Vec<Row> {
    let choices = kind_choices(definition);
    let answers = vec![("true".to_string(), labels.yes.as_str().to_string()), ("false".to_string(), labels.no.as_str().to_string())];
    let mut rows = Vec::new();
    for rule in &definition.compatibility {
        let target = rule.id.as_str();
        let id = |key: &str| format!("block5d-play-inspector.rule.{target}.{key}");
        let patch = |key: &str, label: &str, control: Control| Row::field(id(key), label, control, "rule", target, key);
        rows.push(patch("source", labels.source.as_str(), Control::Choice(rule.source.clone(), choices.clone())));
        rows.push(patch("target", labels.target.as_str(), Control::Choice(rule.target.clone(), choices.clone())));
        rows.push(patch("bidirectional", labels.both_ways.as_str(), Control::Choice(rule.bidirectional.to_string(), answers.clone())));
        copying(&mut rows, id("duplicate"), labels, "rule", target);
        removal(&mut rows, id("delete"), labels, "rule", target);
    }
    rows.push(Row::button("block5d-play-inspector.rule.add".to_string(), labels.add_rule.as_str(), "addCompatibilityRule", Vec::new()));
    rows
}

fn attribute_rows(definition: &Block5dSnapshot, labels: &Block5dLabels) -> Vec<Row> {
    let mut rows = Vec::new();
    for attribute in &definition.attributes {
        let target = attribute.key.as_str();
        let id = |key: &str| format!("block5d-play-inspector.attribute.{target}.{key}");
        let patch = |key: &str, label: &str, value: String| Row::field(id(key), label, Control::Text(value), "attribute", target, key);
        rows.push(patch("key", labels.key.as_str(), attribute.key.clone()));
        rows.push(patch("value", labels.value.as_str(), attribute.value.clone()));
        rows.push(patch("definition", labels.description.as_str(), attribute.definition.clone().unwrap_or_default()));
        removal(&mut rows, id("delete"), labels, "attribute", target);
    }
    rows.push(Row::button("block5d-play-inspector.attribute.add".to_string(), labels.add_attribute.as_str(), "addAttribute", Vec::new()));
    rows
}

fn author_rows(definition: &Block5dSnapshot, labels: &Block5dLabels) -> Vec<Row> {
    let mut rows = Vec::new();
    for author in &definition.authors {
        let target = author.id.as_str();
        let id = |key: &str| format!("block5d-play-inspector.author.{target}.{key}");
        let patch = |key: &str, label: &str, value: String| Row::field(id(key), label, Control::Text(value), "author", target, key);
        rows.push(patch("name", labels.name.as_str(), author.name.clone()));
        rows.push(patch("email", labels.email.as_str(), author.email.clone().unwrap_or_default()));
        removal(&mut rows, id("delete"), labels, "author", target);
    }
    rows.push(Row::button("block5d-play-inspector.author.add".to_string(), labels.add_author.as_str(), "addAuthor", Vec::new()));
    rows
}

/// 🪟️ Every section is WINDOWED like every other tree container: it stamps its full row count and
/// materialises only the rows its window asks for.
pub fn render(definition: &Block5dSnapshot, labels: &Block5dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_selection(definition, labels, windows, &[])
}

/// 🎯️ The inspector following the live grip selection.
pub fn render_with_selection(definition: &Block5dSnapshot, labels: &Block5dLabels, windows: &TreeWindows<'_>, selected: &[String]) -> UiAssemblyResult<BuiltNode> {
    let fields = [
        InspectorField::Text { id: "block5d-play-inspector.name", label: labels.name.as_str(), value: &definition.part_kind.name, document_field: "name" },
        InspectorField::Text { id: "block5d-play-inspector.label", label: labels.label.as_str(), value: &definition.part_kind.label, document_field: "label" },
        InspectorField::Readonly { id: "block5d-play-inspector.grip-count", label: labels.grips.as_str(), value: definition.grips.len().to_string() },
    ];
    let mut builder = PanelTreeBuilder::new("block5d-play-inspector")?.window_section(windows, BLOCK5D_INSPECTOR_SUMMARY, Some(ui_label(labels.summary.as_str())?), true, &fields, inspector_row)?;
    let sections = [
        (BLOCK5D_INSPECTOR_SELECTION, labels.selection.as_str(), true, selection_rows(definition, labels, selected)),
        (BLOCK5D_INSPECTOR_DETAILS, labels.details.as_str(), false, detail_rows(definition, labels)),
        (BLOCK5D_INSPECTOR_REPRESENTATIONS, labels.representations.as_str(), false, representation_rows(definition, labels)),
        (BLOCK5D_INSPECTOR_RULES, labels.rules.as_str(), false, rule_rows(definition, labels)),
        (BLOCK5D_INSPECTOR_ATTRIBUTES, labels.attributes.as_str(), false, attribute_rows(definition, labels)),
        (BLOCK5D_INSPECTOR_AUTHORS, labels.authors.as_str(), false, author_rows(definition, labels)),
    ];
    for (key, title, open, rows) in &sections {
        if !rows.is_empty() {
            builder = builder.window_section(windows, key, Some(ui_label(title)?), *open, rows, |row| row_node(row, labels))?;
        }
    }
    builder.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
