//! 🔍️ Block 2D play app panel — the inspector: the selected handles and kinds, the node kind's identity and shape, its
//! compatibility rules, attributes and authors.

use semio_s_artifact_block_2d_model::{block2d_color, block2d_is_rectangle, Block2dSnapshot};
use crate::edits::Selection;
use crate::terminology::Block2dLabels;
use crate::{block2d_action, ui_label, ui_text, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_ui_contract::{button, input, select};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item;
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

//#region 🔖️Constants
pub const BLOCK2D_BODY_INSPECTOR: &str = "block2d.play.inspector";
pub const BLOCK2D_INSPECTOR_SUMMARY: &str = "block2d-play-inspector.summary";
pub const BLOCK2D_INSPECTOR_SELECTION: &str = "block2d-play-inspector.selection";
pub const BLOCK2D_INSPECTOR_SHAPE: &str = "block2d-play-inspector.shape-section";
pub const BLOCK2D_INSPECTOR_RULES: &str = "block2d-play-inspector.rules";
pub const BLOCK2D_INSPECTOR_ATTRIBUTES: &str = "block2d-play-inspector.attributes";
pub const BLOCK2D_INSPECTOR_AUTHORS: &str = "block2d-play-inspector.authors";
/// ✋️ The most selected handles, and the most selected kinds, the inspector edits at once.
const SELECTION_LIMIT: usize = 32;
/// 🔗️ The most missing compatibility rules offered as buttons.
const RULE_OFFER_LIMIT: usize = 64;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BLOCK2D_BODY_INSPECTOR.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn admission(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", stage)
}

/// ✍️ One editable identity field: a `blur`-committed text control bound to `patchNodeKind` with the
/// document field name as its only argument (the React interpreter merges `{ value }` at commit).
fn text_field(id: &str, label: &str, value: &str, document_field: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block2d_action("patchNodeKind", Some(ui_value_map([("field", ui_value_text(document_field)?)])?))?;
    let control = input(InputKind::Text).value(ui_text(value)?).commit(ui_text("blur")?).try_id(format!("{id}.input")).map_err(|_| admission("block2d inspector control id admission failed"))?.try_label(label).map_err(|_| admission("block2d inspector control label admission failed"))?;
    let control = match args {
        Some(args) => control.try_on_with(Trigger::Commit, action, args),
        None => control.try_on(Trigger::Commit, action),
    }
    .map_err(|_| admission("block2d inspector control binding admission failed"))?
    .try_build()
    .map_err(|_| admission("block2d inspector control admission failed"))?;
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| admission("block2d inspector field id admission failed"))?
        .try_child(control)
        .map_err(|_| admission("block2d inspector field child admission failed"))?
        .try_build()
        .map_err(|_| admission("block2d inspector field admission failed"))
}

/// 🧾️ One inspector row recorded as DATA — the summary section's window decides how many of these
/// get built, so a field is never materialised for a viewport that will not show it
/// (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
enum InspectorField<'a> {
    /// ✍️ A `blur`-committed text control bound to `patchNodeKind` for `document_field`.
    Text { id: &'a str, label: &'a str, value: &'a str, document_field: &'a str },
    /// 🔒️ A read-only `"{label}: {value}"` row with no control and no binding.
    Readonly { id: &'a str, text: String },
}

fn inspector_row(field: &InspectorField<'_>) -> UiAssemblyResult<BuiltNode> {
    match field {
        InspectorField::Text { id, label, value, document_field } => text_field(id, label, value, document_field),
        InspectorField::Readonly { id, text } => tree_item(*id, text.as_str()),
    }
}

/// 🎛️ One control row, built only when its section's window shows it.
enum Row<'a> {
    /// ✍️ A `blur`-committed text control; the typed text is merged into `args` as `value`.
    Edit { id: String, label: &'a str, value: String, action: &'static str, args: Vec<(&'static str, &'a str)> },
    /// 🎨️ A colour picker committed like a text control.
    Colour { id: String, label: &'a str, value: String, action: &'static str, args: Vec<(&'static str, &'a str)> },
    /// 🔽️ A single choice among `(value, label)` options.
    Choice { id: String, label: &'a str, value: String, action: &'static str, args: Vec<(&'static str, &'a str)>, options: Vec<(&'a str, &'a str)> },
    /// 🔘️ A button that sends `args`.
    Press { id: String, label: String, action: &'static str, args: Vec<(&'static str, &'a str)> },
}

fn arguments(args: &[(&'static str, &str)]) -> UiAssemblyResult<semio_plugin::UiValue> {
    ui_value_map(args.iter().map(|(key, value)| Ok((*key, ui_value_text(value)?))).collect::<UiAssemblyResult<Vec<_>>>()?)
}

fn wrapped(id: &str, label: &str, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(id)
        .map_err(|_| admission("block2d inspector field id admission failed"))?
        .try_child(control)
        .map_err(|_| admission("block2d inspector field child admission failed"))?
        .try_build()
        .map_err(|_| admission("block2d inspector field admission failed"))
}

/// ✍️ A `blur`-committed control of `kind`; the committed value is merged into `args` as `value`.
fn committed(kind: InputKind, id: &str, label: &str, value: &str, action: &str, args: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block2d_action(action, Some(arguments(args)?))?;
    let control = input(kind).value(ui_text(value)?).commit(ui_text("blur")?).try_id(format!("{id}.input")).map_err(|_| admission("block2d inspector control id admission failed"))?.try_label(label).map_err(|_| admission("block2d inspector control label admission failed"))?;
    let control = control.try_on_with(Trigger::Commit, action, args.ok_or_else(|| admission("block2d inspector control arguments missing"))?).map_err(|_| admission("block2d inspector control binding admission failed"))?.try_build().map_err(|_| admission("block2d inspector control admission failed"))?;
    wrapped(id, label, control)
}

fn control_row(row: &Row<'_>) -> UiAssemblyResult<BuiltNode> {
    match row {
        Row::Edit { id, label, value, action, args } => committed(InputKind::Text, id, label, value, action, args),
        Row::Colour { id, label, value, action, args } => committed(InputKind::Color, id, label, value, action, args),
        Row::Choice { id, label, value, action, args, options } => {
            let (action, args) = block2d_action(action, Some(arguments(args)?))?;
            let mut control = select(ui_text(value)?).try_id(format!("{id}.input")).map_err(|_| admission("block2d inspector choice id admission failed"))?.try_label(*label).map_err(|_| admission("block2d inspector choice label admission failed"))?;
            for (value, label) in options {
                control = control.try_item(ui_text(value)?, ui_label(label)?).map_err(|_| admission("block2d inspector choice option admission failed"))?;
            }
            let control = control.try_on_with(Trigger::Change, action, args.ok_or_else(|| admission("block2d inspector choice arguments missing"))?).map_err(|_| admission("block2d inspector choice binding admission failed"))?.try_build().map_err(|_| admission("block2d inspector choice admission failed"))?;
            wrapped(id, label, control)
        }
        Row::Press { id, label, action, args } => {
            let (action, args) = block2d_action(action, Some(arguments(args)?))?;
            let control = button(ui_label(label)?).try_id(format!("{id}.button")).map_err(|_| admission("block2d inspector button id admission failed"))?.try_on_with(Trigger::Activate, action, args.ok_or_else(|| admission("block2d inspector button arguments missing"))?).map_err(|_| admission("block2d inspector button binding admission failed"))?.try_build().map_err(|_| admission("block2d inspector button admission failed"))?;
            wrapped(id, label, control)
        }
    }
}

const PREFIX: &str = "block2d-play-inspector";

/// 🎨️ The `#rrggbb` a colour picker shows for an authored colour, or `fallback` for a text that names none.
fn swatch(text: &str, fallback: &str) -> String {
    block2d_color(text).map_or_else(|| fallback.to_string(), |color| semio_ui_contract::ui_color_hex(&color, false))
}

fn selection_rows<'a>(document: &'a Block2dSnapshot, labels: &'a Block2dLabels, selection: &'a Selection) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    let kinds: Vec<(&str, &str)> = document.handle_kinds.iter().take(SELECTION_LIMIT).map(|kind| (kind.id.as_str(), kind.label.as_str())).collect();
    for handle in document.handles.iter().filter(|handle| selection.handles.contains(&handle.id)).take(SELECTION_LIMIT) {
        let id = handle.id.as_str();
        rows.push(Row::Choice { id: format!("{PREFIX}.handle.{id}.kind"), label: labels.kind.as_str(), value: handle.handle_kind.clone(), action: "patchHandle", args: vec![("id", id), ("field", "kind")], options: kinds.clone() });
        rows.push(Row::Edit { id: format!("{PREFIX}.handle.{id}.angle"), label: labels.angle.as_str(), value: format!("{}", (handle.angle.to_degrees() * 100.0).round() / 100.0), action: "patchHandle", args: vec![("id", id), ("field", "angle")] });
        rows.push(Row::Edit { id: format!("{PREFIX}.handle.{id}.radius"), label: labels.distance.as_str(), value: format!("{}", (handle.radius * 10_000.0).round() / 10_000.0), action: "patchHandle", args: vec![("id", id), ("field", "radius")] });
        rows.push(Row::Press { id: format!("{PREFIX}.handle.{id}.remove"), label: format!("{}: {} {}", labels.remove.as_str(), kinds.iter().find(|(kind, _)| *kind == handle.handle_kind).map_or("", |(_, label)| *label), document.handles.iter().position(|row| row.id == handle.id).map_or(1, |index| index + 1)), action: "removeHandle", args: vec![("id", id)] });
    }
    for kind in document.handle_kinds.iter().filter(|kind| selection.kinds.contains(&kind.id)).take(SELECTION_LIMIT) {
        let id = kind.id.as_str();
        for (field, label, value) in [("label", labels.label.as_str(), &kind.label), ("name", labels.name.as_str(), &kind.name)] {
            rows.push(Row::Edit { id: format!("{PREFIX}.kind.{id}.{field}"), label, value: value.clone(), action: "patchHandleKind", args: vec![("id", id), ("field", field)] });
        }
        rows.push(Row::Colour { id: format!("{PREFIX}.kind.{id}.color"), label: labels.color.as_str(), value: swatch(&kind.color, "#cccccc"), action: "patchHandleKind", args: vec![("id", id), ("field", "color")] });
        rows.push(Row::Edit { id: format!("{PREFIX}.kind.{id}.wire"), label: labels.wire_kind.as_str(), value: kind.default_wire_kind.clone(), action: "patchHandleKind", args: vec![("id", id), ("field", "wire")] });
        rows.push(Row::Press { id: format!("{PREFIX}.kind.{id}.remove"), label: format!("{}: {}", labels.remove.as_str(), kind.label), action: "removeHandleKind", args: vec![("id", id)] });
    }
    rows
}

fn shape_rows<'a>(document: &'a Block2dSnapshot, labels: &'a Block2dLabels) -> Vec<Row<'a>> {
    let shape = &document.presentation;
    let rectangle = block2d_is_rectangle(shape);
    let number = |value: Option<f64>| value.map_or_else(String::new, |value| value.to_string());
    let mut rows = vec![Row::Choice { id: format!("{PREFIX}.shape"), label: labels.shape.as_str(), value: if rectangle { "rectangle" } else { "circle" }.into(), action: "patchNodeKind", args: vec![("field", "shape")], options: vec![("circle", labels.circle.as_str()), ("rectangle", labels.rectangle.as_str())] }];
    let field = |field: &'static str, label: &'a str, value: String| -> Row<'a> { Row::Edit { id: format!("{PREFIX}.{field}"), label, value, action: "patchNodeKind", args: vec![("field", field)] } };
    if rectangle {
        rows.push(field("width", labels.width.as_str(), number(shape.width)));
        rows.push(field("height", labels.height.as_str(), number(shape.height)));
    } else {
        rows.push(field("radius", labels.radius.as_str(), number(shape.radius)));
    }
    rows.push(Row::Colour { id: format!("{PREFIX}.color"), label: labels.color.as_str(), value: swatch(shape.color.as_deref().unwrap_or_default(), "#4d80b3"), action: "patchNodeKind", args: vec![("field", "color")] });
    rows.push(field("iconKind", labels.icon_kind.as_str(), shape.icon_kind.clone().unwrap_or_default()));
    rows.push(field("icon", labels.icon.as_str(), document.node_kind.icon.clone().unwrap_or_default()));
    rows.push(field("unit", labels.unit.as_str(), document.node_kind.unit.clone().unwrap_or_default()));
    rows.push(field("metaDescription", labels.document_description.as_str(), document.meta.description.clone()));
    rows
}

fn rule_rows<'a>(document: &'a Block2dSnapshot, labels: &'a Block2dLabels) -> Vec<Row<'a>> {
    let name = |id: &'a str| -> &'a str { document.handle_kinds.iter().find(|kind| kind.id == id).map_or(id, |kind| kind.label.as_str()) };
    let mut rows: Vec<Row<'a>> = document.compatibility.iter().map(|rule| Row::Press { id: format!("{PREFIX}.rule.{}", rule.id), label: format!("{}: {} \u{2194} {}", labels.remove.as_str(), name(&rule.source), name(&rule.target)), action: "removeCompatibilityRule", args: vec![("id", rule.id.as_str())] }).collect();
    let ruled = |source: &str, target: &str| document.compatibility.iter().any(|rule| (rule.source == source && rule.target == target) || (rule.source == target && rule.target == source));
    let open = document.handle_kinds.iter().enumerate().flat_map(|(at, source)| document.handle_kinds[at..].iter().map(move |target| (source, target))).filter(|(source, target)| !ruled(&source.id, &target.id));
    rows.extend(open.take(RULE_OFFER_LIMIT).map(|(source, target)| Row::Press { id: format!("{PREFIX}.rule-offer.{}.{}", source.id, target.id), label: format!("{}: {} \u{2194} {}", labels.add_rule.as_str(), source.label, target.label), action: "addCompatibilityRule", args: vec![("source", source.id.as_str()), ("target", target.id.as_str())] }));
    rows
}

fn attribute_rows<'a>(document: &'a Block2dSnapshot, labels: &'a Block2dLabels) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    for (at, attribute) in document.attributes.iter().enumerate() {
        let key = attribute.key.as_str();
        rows.push(Row::Edit { id: format!("{PREFIX}.attribute.{at}.key"), label: labels.key.as_str(), value: attribute.key.clone(), action: "patchAttribute", args: vec![("key", key), ("field", "key")] });
        rows.push(Row::Edit { id: format!("{PREFIX}.attribute.{at}.value"), label: labels.value.as_str(), value: attribute.value.clone(), action: "patchAttribute", args: vec![("key", key), ("field", "value")] });
        rows.push(Row::Press { id: format!("{PREFIX}.attribute.{at}.remove"), label: format!("{}: {}", labels.remove.as_str(), attribute.key), action: "patchAttribute", args: vec![("key", key), ("field", "remove")] });
    }
    rows.push(Row::Press { id: format!("{PREFIX}.attribute-add"), label: labels.add_attribute.as_str().to_string(), action: "patchAttribute", args: vec![("field", "add")] });
    rows
}

fn author_rows<'a>(document: &'a Block2dSnapshot, labels: &'a Block2dLabels) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    for author in &document.authors {
        let id = author.id.as_str();
        rows.push(Row::Edit { id: format!("{PREFIX}.author.{id}.name"), label: labels.name.as_str(), value: author.name.clone(), action: "patchAuthor", args: vec![("id", id), ("field", "name")] });
        rows.push(Row::Edit { id: format!("{PREFIX}.author.{id}.email"), label: labels.email.as_str(), value: author.email.clone().unwrap_or_default(), action: "patchAuthor", args: vec![("id", id), ("field", "email")] });
        rows.push(Row::Press { id: format!("{PREFIX}.author.{id}.remove"), label: format!("{}: {}", labels.remove.as_str(), author.name), action: "patchAuthor", args: vec![("id", id), ("field", "remove")] });
    }
    rows.push(Row::Press { id: format!("{PREFIX}.author-add"), label: labels.add_author.as_str().to_string(), action: "patchAuthor", args: vec![("field", "add")] });
    rows
}

pub fn render(definition: &Block2dSnapshot, labels: &Block2dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    render_selected(definition, labels, windows, &Selection::default())
}

/// 🪟️ Every section is WINDOWED like every other tree container: it stamps its full row count and materialises only the
/// rows its window asks for. The selected handles and handle kinds come first.
pub fn render_selected(definition: &Block2dSnapshot, labels: &Block2dLabels, windows: &TreeWindows<'_>, selection: &Selection) -> UiAssemblyResult<BuiltNode> {
    let fields = [
        InspectorField::Text { id: "block2d-play-inspector.name", label: labels.name.as_str(), value: &definition.node_kind.name, document_field: "name" },
        InspectorField::Text { id: "block2d-play-inspector.label", label: labels.label.as_str(), value: &definition.node_kind.label, document_field: "label" },
        InspectorField::Text { id: "block2d-play-inspector.variant", label: labels.variant.as_str(), value: definition.node_kind.variant.as_deref().unwrap_or(""), document_field: "variant" },
        InspectorField::Text { id: "block2d-play-inspector.description", label: labels.description.as_str(), value: &definition.node_kind.description, document_field: "description" },
        InspectorField::Readonly { id: "block2d-play-inspector.handle-count", text: format!("{}: {}", labels.handles.as_str(), definition.handles.len()) },
    ];
    let mut tree = PanelTreeBuilder::new("block2d-play-inspector")?;
    let selected = selection_rows(definition, labels, selection);
    if !selected.is_empty() {
        tree = tree.window_section(windows, BLOCK2D_INSPECTOR_SELECTION, Some(ui_label(labels.selection.as_str())?), true, &selected, control_row)?;
    }
    tree.window_section(windows, BLOCK2D_INSPECTOR_SUMMARY, Some(ui_label(labels.summary.as_str())?), true, &fields, inspector_row)?
        .window_section(windows, BLOCK2D_INSPECTOR_SHAPE, Some(ui_label(labels.shape.as_str())?), true, &shape_rows(definition, labels), control_row)?
        .window_section(windows, BLOCK2D_INSPECTOR_RULES, Some(ui_label(labels.rules.as_str())?), false, &rule_rows(definition, labels), control_row)?
        .window_section(windows, BLOCK2D_INSPECTOR_ATTRIBUTES, Some(ui_label(labels.attributes.as_str())?), false, &attribute_rows(definition, labels), control_row)?
        .window_section(windows, BLOCK2D_INSPECTOR_AUTHORS, Some(ui_label(labels.authors.as_str())?), false, &author_rows(definition, labels), control_row)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
