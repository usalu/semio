//! 📄️ Block 5D play app panel — the document tree: grip-kind catalog + rim-grip templates, selectable.

use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::terminology::Block5dLabels;
use crate::entities;
use crate::{block5d_action, ui_label, ui_value_map, ui_value_text, BLOCK5D_GRANULARITY_GRIP, BLOCK5D_GRANULARITY_GRIP_KIND, BLOCK5D_GRANULARITY_REPRESENTATION, BLOCK5D_INTERACTION_GRIP, BLOCK5D_PLAY_APP_ID};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{row_action, row_target, Buildable, HasBase, HasChildren, RowActionPlacement};
use semio_ui_contract as ui;
use semio_plugin::tree_item_desc;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

//#region 🔖️Constants
pub const BLOCK5D_BODY_ARTIFACT: &str = "block5d.play.artifact";
pub const BLOCK5D_DOCUMENT_GRIP_KINDS: &str = "block5d-play-document.grip-kinds";
pub const BLOCK5D_DOCUMENT_GRIPS: &str = "block5d-play-document.grips";
pub const BLOCK5D_DOCUMENT_REPRESENTATIONS: &str = "block5d-play-document.representations";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(BLOCK5D_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🧾️ One pick row: what it shows, the entity its menu acts on and, while selected, the field renamed in place.
struct PickRow<'a> {
    entity: &'static str,
    id: &'a str,
    label: &'a str,
    description: Option<String>,
    icon: &'static str,
    granularity: &'static str,
    rename: Option<(&'static str, &'a str)>,
}

fn ui_text(value: &str) -> semio_plugin::UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| tree_error("text"))
}

fn tree_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("block5d tree admission failed at {stage}"))
}

fn entry_args(entity: &str, id: &str, field: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut args = vec![("entity", ui_value_text(entity)?), ("id", ui_value_text(id)?)];
    if let Some(field) = field {
        args.push(("field", ui_value_text(field)?));
    }
    ui_value_map(args)
}

/// ✏️ The rename field of a selected row, committed on blur through `patchEntity`.
fn rename_field(row: &PickRow<'_>, field: &str, value: &str, label: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let (action, args) = block5d_action("patchEntity", Some(entry_args(row.entity, row.id, Some(field))?))?;
    let input = ui::input(InputKind::Text)
        .value(ui_text(value)?)
        .commit(ui_text("blur")?)
        .try_id(format!("block5d-play-document.{}.{}.rename", row.entity, row.id))
        .map_err(|_| tree_error("rename-id"))?
        .try_label(label)
        .map_err(|_| tree_error("rename-label"))?;
    match args {
        Some(args) => input.try_on_with(Trigger::Commit, action, args),
        None => input.try_on(Trigger::Commit, action),
    }
    .map_err(|_| tree_error("rename-binding"))?
    .try_build()
    .map_err(|_| tree_error("rename-build"))
}

/// 🕹️ One pick row of the `grip` domain: the raw canonical target id and its `granularity` for the tree's one
/// `interactionSelect`, duplicate and delete in its menu, and a rename field while it is selected.
fn pick_row(row: PickRow<'_>, selected: bool, labels: &Block5dLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let target = format!("{}:{}", row.entity, row.id);
    let mut node = tree_item_desc(target, ui_label(row.label)?, row.description.clone())?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(ui_text(row.icon)?);
        props.granularity = Some(ui_text(row.granularity)?);
        for (icon, label, verb) in [("copy", labels.duplicate.as_str(), "duplicateSelection"), ("trash-2", labels.delete.as_str(), "removeEntity")] {
            props.row_actions.try_push(row_action(icon, label, verb, RowActionPlacement::Menu)?).map_err(|_| tree_error("row-action"))?;
        }
        props.target = Some(row_target(BLOCK5D_PLAY_APP_ID, Some(entry_args(row.entity, row.id, None)?), None)?);
    }
    match row.rename.filter(|_| selected) {
        Some((field, value)) => node.try_with_children([rename_field(&row, field, value, labels.name.as_str())?]).map_err(|_| tree_error("rename-child")),
        None => Ok(node),
    }
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: item ids are the SAME canonical
/// `gripKind:{id}`/`grip:{id}`/`representation:{id}` targets `Block5dPlayApp::interaction_topology` declares for the
/// `grip` domain — the framework stamps this tree's selection/hover presence from that domain
/// (`.interaction_domain`) and prunes stale ids through that same topology.
pub fn render(definition: &Block5dSnapshot, labels: &Block5dLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_with_selection(definition, labels, windows, &[])
}

/// 🎯️ The tree with a rename field under every selected grip kind and representation.
pub fn render_with_selection(definition: &Block5dSnapshot, labels: &Block5dLabels, windows: &TreeWindows<'_>, selected_ids: &[String]) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let kinds: std::collections::HashMap<&str, &str> = definition.grip_kinds.iter().map(|kind| (kind.id.as_str(), kind.label.as_str())).collect();
    let selected = entities::selection(selected_ids);
    let mut tree = PanelTreeBuilder::new("block5d-play-document")?
        .window_section_or_placeholder(
            windows,
            BLOCK5D_DOCUMENT_GRIP_KINDS,
            Some(ui_label(labels.grip_kinds.as_str())?),
            true,
            &definition.grip_kinds,
            |kind| pick_row(PickRow { entity: "gripKind", id: &kind.id, label: &kind.label, description: Some(kind.color.clone()), icon: "circle", granularity: BLOCK5D_GRANULARITY_GRIP_KIND, rename: Some(("label", &kind.label)) }, selected.kinds.contains(&kind.id), labels),
            ui_label(labels.no_grip_kinds.as_str())?,
        )?
        .window_section_or_placeholder(
            windows,
            BLOCK5D_DOCUMENT_GRIPS,
            Some(ui_label(labels.grips.as_str())?),
            true,
            &definition.grips,
            |grip| pick_row(PickRow { entity: "grip", id: &grip.id, label: kinds.get(grip.grip_kind.as_str()).copied().unwrap_or(grip.grip_kind.as_str()), description: Some(format!("{} · {:.0}°", grip.id, grip.angle.to_degrees())), icon: "circle-dot", granularity: BLOCK5D_GRANULARITY_GRIP, rename: None }, false, labels),
            ui_label(labels.no_grips.as_str())?,
        )?;
    if !definition.representations.is_empty() {
        tree = tree.window_section(
            windows,
            BLOCK5D_DOCUMENT_REPRESENTATIONS,
            Some(ui_label(labels.representations.as_str())?),
            true,
            &definition.representations,
            |representation| pick_row(PickRow { entity: "representation", id: &representation.id, label: if representation.name.is_empty() { &representation.id } else { &representation.name }, description: representation.lod.clone(), icon: "box", granularity: BLOCK5D_GRANULARITY_REPRESENTATION, rename: Some(("name", &representation.name)) }, selected.representations.contains(&representation.id), labels),
        )?;
    }
    tree.interaction_domain(BLOCK5D_PLAY_APP_ID, BLOCK5D_INTERACTION_GRIP)?.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
