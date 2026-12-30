//! 🔍️ Block 3D play app panel — the inspector: the object kind's identity fields, active-representation
//! select, plus a vortex count.

use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexTemplate};
use semio_s_artifact_block_3d_editor_terminology::Block3dLabels;
use semio_s_artifact_block_3d_editor_commands::metadata;
use crate::{block3d_action, ui_label, ui_value_list, ui_value_map, ui_value_text};
use semio_plugin::Buildable;
use semio_plugin::BuiltNode;
use semio_plugin::HasBase;
use semio_plugin::HasChildren;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::Trigger;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract::{self as ui, InputKind};

//#region 🔖️Constants
pub const BLOCK3D_BODY_INSPECTOR: &str = "block3d.play.inspector";
pub const BLOCK3D_INSPECTOR_SUMMARY: &str = "block3d-play-inspector.summary";
pub const BLOCK3D_INSPECTOR_DETAILS: &str = "block3d-play-inspector.details";
pub const BLOCK3D_INSPECTOR_SELECTION: &str = "block3d-play-inspector.selection";
pub const BLOCK3D_INSPECTOR_METADATA: &str = "block3d-play-inspector.metadata";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(BLOCK3D_BODY_INSPECTOR.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn inspector_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("block3d inspector admission failed at {stage}"))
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

/// ✏️ One editable identity row — commits on blur and dispatches `patchObjectKind` for `field`.
fn text_field(id: &str, label: &str, value: &str, field: &'static str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block3d_action("patchObjectKind", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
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

/// 🎨️ The `#rrggbb` swatch of an authored kind colour, grey when the text names none.
pub fn swatch(text: &str) -> String {
    let color = ui::parse_ui_color_hex(text).or_else(|| semio_ui_contract_colour::spaces::parse_colour(text).ok().map(|parsed| [parsed.rgb[0], parsed.rgb[1], parsed.rgb[2], parsed.alpha]));
    color.map_or_else(|| "#888888".to_string(), |color| ui::ui_color_hex(&color, false))
}

/// 🎚️ One row of the selection section: a `blur`-committed control bound to `action` for `field` of the selected rows.
fn selection_field(id: &str, label: &str, value: &str, action: &str, ids: &[&str], field: &str, choices: &[(String, String)]) -> UiAssemblyResult<BuiltNode> {
    let mut args = vec![("field", ui_value_text(field)?)];
    args.push(match action {
        "patchVortex" => ("ids", ui_value_list(ids.iter().map(ui_value_text).collect::<UiAssemblyResult<Vec<_>>>()?)?),
        _ => ("id", ui_value_text(ids.first().copied().unwrap_or_default())?),
    });
    let (action, args) = block3d_action(action, Some(ui_value_map(args)?))?;
    let control = if choices.is_empty() {
        let mut input = ui::input(if field == "kindColor" { InputKind::Color } else { InputKind::Text })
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
        input.try_build().map_err(|_| inspector_error("input-build"))?
    } else {
        let mut select = ui::select(ui_value(value)?);
        for (choice, name) in choices {
            select = select.try_item(ui_value(choice)?, ui_label(name)?).map_err(|_| inspector_error("select-item"))?;
        }
        select = select.try_id(format!("{id}.input")).map_err(|_| inspector_error("select-id"))?.try_label(label).map_err(|_| inspector_error("select-label"))?;
        select = match args {
            Some(args) => select.try_on_with(Trigger::Change, action, args),
            None => select.try_on(Trigger::Change, action),
        }
        .map_err(|_| inspector_error("select-binding"))?;
        select.try_build().map_err(|_| inspector_error("select-build"))?
    };
    field_row(id, label, control)
}

/// 🧾️ One selection row as data.
struct SelectionField {
    id: &'static str,
    label: String,
    value: String,
    action: &'static str,
    field: &'static str,
    choices: Vec<(String, String)>,
}

fn decimal(value: f64) -> String {
    format!("{}", (value * 1_000_000.0).round() / 1_000_000.0)
}

/// 🕹️ The editable fields of the selected connection points, else of the selected representation, and the ids they edit.
fn selection_fields<'a>(definition: &'a Block3dSnapshot, selected: &[String], labels: &Block3dLabels) -> (Vec<&'a str>, Vec<SelectionField>) {
    let row = |id: &'static str, label: &str, value: String, action: &'static str, field: &'static str| SelectionField { id, label: label.to_string(), value, action, field, choices: Vec::new() };
    let vortices: Vec<_> = definition.vortices.iter().filter(|vortex| selected.iter().any(|id| id.strip_prefix("vortex:") == Some(vortex.id.as_str()))).collect();
    if let Some(first) = vortices.first() {
        let shared = |value: String, of: &dyn Fn(&Block3dVortexTemplate) -> String| if vortices.iter().all(|vortex| of(vortex) == value) { value } else { String::new() };
        let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(definition);
        let mut kind = row("block3d-play-inspector.kind", labels.kind.as_str(), shared(first.vortex_kind.clone(), &|vortex| vortex.vortex_kind.clone()), "patchVortex", "vortexKind");
        kind.choices = kinds.iter().map(|kind| (kind.id.clone(), kind.label.clone())).collect();
        let mut fields = vec![kind, row("block3d-play-inspector.radius", labels.radius.as_str(), shared(decimal(first.radius), &|vortex| decimal(vortex.radius)), "patchVortex", "radius")];
        if vortices.len() == 1 {
            fields.push(row("block3d-play-inspector.vortex-label", labels.label.as_str(), first.label.clone().unwrap_or_default(), "patchVortex", "label"));
            for (axis, id, label, field) in [(0, "block3d-play-inspector.x", labels.position_x.as_str(), "x"), (1, "block3d-play-inspector.y", labels.position_y.as_str(), "y"), (2, "block3d-play-inspector.z", labels.position_z.as_str(), "z")] {
                fields.push(row(id, label, decimal(first.position[axis]), "patchVortex", field));
            }
            for (axis, id, label, field) in [(0, "block3d-play-inspector.direction-x", labels.direction_x.as_str(), "directionX"), (1, "block3d-play-inspector.direction-y", labels.direction_y.as_str(), "directionY"), (2, "block3d-play-inspector.direction-z", labels.direction_z.as_str(), "directionZ")] {
                fields.push(row(id, label, decimal(first.direction[axis]), "patchVortex", field));
            }
        }
        for kind in kinds.iter().filter(|kind| kind.id == first.vortex_kind && vortices.iter().all(|vortex| vortex.vortex_kind == kind.id)) {
            fields.push(row("block3d-play-inspector.kind-name", labels.kind_name.as_str(), kind.name.clone(), "patchVortex", "kindName"));
            fields.push(row("block3d-play-inspector.kind-label", labels.kind_label.as_str(), kind.label.clone(), "patchVortex", "kindLabel"));
            fields.push(row("block3d-play-inspector.kind-color", labels.kind_color.as_str(), swatch(&kind.color), "patchVortex", "kindColor"));
            fields.push(row("block3d-play-inspector.kind-cable", labels.kind_cable.as_str(), kind.default_cable_kind.clone(), "patchVortex", "kindCableKind"));
        }
        return (vortices.iter().map(|vortex| vortex.id.as_str()).collect(), fields);
    }
    let representation = definition.representations.iter().find(|representation| selected.iter().any(|id| id.strip_prefix("surface:") == Some(representation.id.as_str())));
    representation.map_or_else(Default::default, |representation| {
        (vec![representation.id.as_str()], vec![
            row("block3d-play-inspector.representation-name", labels.name.as_str(), representation.name.clone(), "patchRepresentation", "name"),
            row("block3d-play-inspector.representation-lod", labels.lod.as_str(), representation.lod.clone().unwrap_or_default(), "patchRepresentation", "lod"),
            row("block3d-play-inspector.representation-description", labels.description.as_str(), representation.description.clone(), "patchRepresentation", "description"),
        ])
    })
}

/// 🗃️ One metadata line: `key` names the held row (empty: a new one), committing an empty line removes it.
struct MetadataField {
    id: String,
    label: String,
    value: String,
    field: &'static str,
    representation: String,
    key: String,
}

fn metadata_fields(definition: &Block3dSnapshot, representation: Option<&str>, labels: &Block3dLabels) -> Vec<MetadataField> {
    let row = |id: String, label: &str, value: String, field: &'static str, representation: &str, key: &str| MetadataField { id: format!("block3d-play-inspector.{id}"), label: label.to_string(), value, field, representation: representation.to_string(), key: key.to_string() };
    let mut fields = vec![row("meta-description".into(), labels.meta_description.as_str(), definition.meta.description.clone(), metadata::META_DESCRIPTION, "", "")];
    if let Some(representation) = definition.representations.iter().find(|candidate| Some(candidate.id.as_str()) == representation).or_else(|| definition.representations.first()) {
        fields.extend(representation.tags.iter().enumerate().map(|(index, tag)| row(format!("tag-{index}"), labels.tag.as_str(), tag.clone(), metadata::TAG, &representation.id, tag)));
        fields.push(row("tag-new".into(), labels.add_tag.as_str(), String::new(), metadata::TAG, &representation.id, ""));
    }
    fields.extend(definition.authors.iter().enumerate().map(|(index, author)| row(format!("author-{index}"), labels.author.as_str(), metadata::author_line(author), metadata::AUTHOR, "", &author.id)));
    fields.push(row("author-new".into(), labels.add_author.as_str(), String::new(), metadata::AUTHOR, "", ""));
    fields.extend(definition.attributes.iter().enumerate().map(|(index, attribute)| row(format!("attribute-{index}"), labels.attribute.as_str(), metadata::attribute_line(attribute), metadata::ATTRIBUTE, "", &attribute.key)));
    fields.push(row("attribute-new".into(), labels.add_attribute.as_str(), String::new(), metadata::ATTRIBUTE, "", ""));
    fields.extend(definition.compatibility.iter().enumerate().map(|(index, rule)| row(format!("rule-{index}"), labels.rule.as_str(), metadata::rule_line(rule), metadata::RULE, "", &rule.id)));
    fields.push(row("rule-new".into(), labels.add_rule.as_str(), String::new(), metadata::RULE, "", ""));
    fields
}

fn metadata_field(field: &MetadataField) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block3d_action("patchMetadata", Some(ui_value_map([("field", ui_value_text(field.field)?), ("id", ui_value_text(&field.representation)?), ("key", ui_value_text(&field.key)?)])?))?;
    let mut input = ui::input(InputKind::Text)
        .value(ui_value(&field.value)?)
        .commit(ui_value("blur")?)
        .try_id(format!("{}.input", field.id))
        .map_err(|_| inspector_error("input-id"))?
        .try_label(&field.label)
        .map_err(|_| inspector_error("input-label"))?;
    input = match args {
        Some(args) => input.try_on_with(Trigger::Commit, action, args),
        None => input.try_on(Trigger::Commit, action),
    }
    .map_err(|_| inspector_error("input-binding"))?;
    field_row(&field.id, &field.label, input.try_build().map_err(|_| inspector_error("input-build"))?)
}

/// 🔒️ One read-only row — a disabled text input, no action binding.
fn readonly_field(id: &str, label: &str, value: &str) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(InputKind::Text).value(ui_value(value)?).try_id(format!("{id}.input")).map_err(|_| inspector_error("readonly-id"))?.try_label(label).map_err(|_| inspector_error("readonly-label"))?.disabled(true);
    field_row(id, label, input.try_build().map_err(|_| inspector_error("readonly-build"))?)
}

/// 🧱️ The active-representation picker — one item per document representation.
fn representation_field(definition: &Block3dSnapshot, active_representation_id: Option<&str>, label: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = block3d_action("setActiveRepresentation", None)?;
    let mut select = ui::select(ui_value(active_representation_id.unwrap_or_default())?);
    for representation in &definition.representations {
        select = select.try_item(ui_value(&representation.id)?, ui_label(&representation.name)?).map_err(|_| inspector_error("select-item"))?;
    }
    select = select.try_id("block3d-play-inspector.representation").map_err(|_| inspector_error("select-id"))?.try_label(label).map_err(|_| inspector_error("select-label"))?;
    select = match args {
        Some(args) => select.try_on_with(Trigger::Change, action, args),
        None => select.try_on(Trigger::Change, action),
    }
    .map_err(|_| inspector_error("select-binding"))?;
    field_row("block3d-play-inspector.representation-field", label, select.try_build().map_err(|_| inspector_error("select-build"))?)
}

/// 🧾️ One inspector row recorded as DATA — the summary section's window decides how many of these
/// get built, so a field is never materialised for a viewport that will not show it
/// (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
enum InspectorField<'a> {
    /// ✏️ A `blur`-committed text control bound to `patchObjectKind` for `document_field`.
    Text { id: &'a str, label: &'a str, value: &'a str, document_field: &'static str },
    /// 🧱️ The active-representation picker, built from the live document.
    Representation { label: &'a str },
    /// 🔒️ A disabled text control, no binding.
    Readonly { id: &'a str, label: &'a str, value: String },
}

/// 🪟️ The inspector's one summary section is WINDOWED like every other tree container: it stamps its
/// full field count and materialises only the rows its window asks for.
pub fn render(definition: &Block3dSnapshot, active_representation_id: Option<&str>, selected: &[String], labels: &Block3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let fields = [
        InspectorField::Text { id: "block3d-play-inspector.name", label: labels.name.as_str(), value: &definition.object_kind.name, document_field: "name" },
        InspectorField::Text { id: "block3d-play-inspector.label", label: labels.label.as_str(), value: &definition.object_kind.label, document_field: "label" },
        InspectorField::Representation { label: labels.representation.as_str() },
        InspectorField::Readonly { id: "block3d-play-inspector.vortex-count", label: labels.vortices.as_str(), value: definition.vortices.len().to_string() },
    ];
    let (ids, selection) = selection_fields(definition, selected, labels);
    let mut tree = PanelTreeBuilder::new("block3d-play-inspector")?;
    if !selection.is_empty() {
        let title = format!("{}: {}", labels.selected_count.as_str(), ids.len());
        tree = tree.window_section(windows, BLOCK3D_INSPECTOR_SELECTION, Some(ui_label(title)?), true, &selection, |field| {
            selection_field(field.id, &field.label, &field.value, field.action, &ids, field.field, &field.choices)
        })?;
    }
    let mesh = definition.representations.iter().find(|representation| selected.iter().any(|id| id.strip_prefix("surface:") == Some(representation.id.as_str()))).and_then(|representation| representation.mesh_url.as_deref());
    let details = [
        InspectorField::Text { id: "block3d-play-inspector.variant", label: labels.variant.as_str(), value: definition.object_kind.variant.as_deref().unwrap_or_default(), document_field: "variant" },
        InspectorField::Text { id: "block3d-play-inspector.description", label: labels.description.as_str(), value: &definition.object_kind.description, document_field: "description" },
    ];
    let mesh = mesh.map(|url| InspectorField::Readonly { id: "block3d-play-inspector.mesh", label: labels.mesh.as_str(), value: if url.starts_with("data:") { format!("GLB, {} kB", url.len() * 3 / 4 / 1000) } else { url.to_string() } });
    let details: Vec<InspectorField<'_>> = details.into_iter().chain(mesh).collect();
    tree = tree.window_section(windows, BLOCK3D_INSPECTOR_SUMMARY, Some(ui_label(labels.summary.as_str())?), true, &fields, |field| match field {
        InspectorField::Text { id, label, value, document_field } => text_field(id, label, value, *document_field),
        InspectorField::Representation { label } => representation_field(definition, active_representation_id.or_else(|| definition.representations.first().map(|representation| representation.id.as_str())), label),
        InspectorField::Readonly { id, label, value } => readonly_field(id, label, value.as_str()),
    })?;
    let tagged = selected.iter().find_map(|id| id.strip_prefix("surface:")).or(active_representation_id);
    let metadata = metadata_fields(definition, tagged, labels);
    tree = tree.window_section(windows, BLOCK3D_INSPECTOR_METADATA, Some(ui_label(labels.metadata.as_str())?), false, &metadata, metadata_field)?;
    tree.window_section(windows, BLOCK3D_INSPECTOR_DETAILS, Some(ui_label(labels.details.as_str())?), false, &details, |field| match field {
        InspectorField::Text { id, label, value, document_field } => text_field(id, label, value, *document_field),
        InspectorField::Representation { label } => representation_field(definition, active_representation_id, label),
        InspectorField::Readonly { id, label, value } => readonly_field(id, label, value.as_str()),
    })?
    .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
