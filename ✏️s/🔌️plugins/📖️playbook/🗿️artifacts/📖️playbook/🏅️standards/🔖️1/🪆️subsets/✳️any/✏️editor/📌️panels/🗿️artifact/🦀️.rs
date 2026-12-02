//! 📄️ Playbook play app panel — the artifact tree: every step with the blocks it holds.

use crate::editor::playbook::terminology::PlaybookPlayLabels;
use crate::editor::playbook::{PLAYBOOK_INTERACTION_BLOCKS, PLAYBOOK_INTERACTION_GRANULARITY_BLOCK, PLAYBOOK_INTERACTION_GRANULARITY_STEP, PLAYBOOK_PLAY_APP_ID};
use crate::PlaybookSpec;
use semio_plugin::tree_window_item;
use semio_plugin::{Buildable, HasBase};
use semio_plugin::BuiltNode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const PLAYBOOK_PLAY_BODY_ARTIFACT: &str = "playbook.play.artifact";
pub const PLAYBOOK_PLAY_ARTIFACT_STEPS: &str = "playbook-play-artifact.steps";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(PLAYBOOK_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ Admits one tree text — a label, a description, an icon key or an interaction granularity id.
fn admitted_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "playbook artifact tree text admission failed"))
}

/// 🏷️ A row label: the entity's own name, falling back to its id when it has none.
fn row_label(name: &str, id: &str) -> UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(if name.is_empty() { id } else { name }).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "playbook artifact tree label admission failed"))
}

/// 🕹️ One pick row of the `blocks` domain: its id is the RAW step or block id `playbook_blocks_topology` registers, and
/// `granularity` makes it a target of the tree's one `interactionSelect` binding, so the row binds nothing itself.
fn pick_row(id: &str, name: &str, description: Option<&str>, icon: &str, granularity: &str) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let item = ui::tree_item(row_label(name, id)?).try_id(id).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "playbook artifact tree id admission failed"))?.icon(admitted_text(icon)?).granularity(admitted_text(granularity)?);
    match description.filter(|text| !text.is_empty()) {
        Some(text) => Ok(item.description(admitted_text(text)?)),
        None => Ok(item),
    }
}

/// 🪟️ The artifact tree: one windowed section of steps, each step a windowed group of its blocks. Both levels stamp their
/// real `total` and materialise only the host's slice; an empty playbook shows one placeholder row.
pub fn render(spec: &PlaybookSpec, labels: &PlaybookPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new("playbook-play-artifact")?
        .window_section_or_placeholder(
            windows,
            PLAYBOOK_PLAY_ARTIFACT_STEPS,
            Some(semio_ui_contract::Label::try_from(labels.surface_steps.as_str()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "playbook artifact tree heading admission failed"))?),
            true,
            &spec.steps,
            |step| {
                let item = pick_row(&step.id, &step.title, step.description.as_deref(), "list-ordered", PLAYBOOK_INTERACTION_GRANULARITY_STEP)?;
                tree_window_item(windows, item, &step.id, false, &step.blocks, |block| {
                    pick_row(&block.id, &block.label, Some(&block.kind), "square", PLAYBOOK_INTERACTION_GRANULARITY_BLOCK)?
                        .try_build()
                        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "playbook artifact tree block row admission failed"))
                })
            },
            labels.none_placeholder.as_str(),
        )?
        .interaction_domain(PLAYBOOK_PLAY_APP_ID, PLAYBOOK_INTERACTION_BLOCKS)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
