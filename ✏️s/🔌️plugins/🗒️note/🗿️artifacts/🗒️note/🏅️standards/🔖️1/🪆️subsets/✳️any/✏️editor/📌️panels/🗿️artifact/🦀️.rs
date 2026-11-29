//! 📄️ Note play app panel — the document tree: the artifact's blocks and nothing else; creation is the whole-artifact `addBlock` verb.

use crate::editor::note::terminology::NotePlayLabels;
use crate::editor::note::support::{ui_label, NOTE_INTERACTION_BLOCKS, NOTE_INTERACTION_GRANULARITY, NOTE_PLAY_CONTROLLER_ID};
use crate::schema::{block_icon, block_kind, block_name, block_tree_row_id, block_visible};
use crate::{NoteBlockNode, NoteSnapshot};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::tree_window_item;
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
use semio_ui_contract as ui;

//#region 🔖️Constants
pub const NOTE_PLAY_BODY_ARTIFACT: &str = "note.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(NOTE_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: item ids are the SAME canonical
/// `note-play-block:{id}` targets `NotePlayApp::interaction_topology` declares for the "blocks"
/// domain — the framework stamps this tree's selection/hover presence from that domain
/// (`.interaction_domain`) and prunes stale ids through that same topology, so no per-item click
/// action is declared here anymore (clicks are translated into `interactionSelect` generically)?.
///
/// 🪟️ A `Group` nests through [`tree_window_item`], so every level of a recursively nested document
/// carries its own host window and stamps its own `total` — no level can overflow its parent's slots.
fn block_tree_item(block: &NoteBlockNode, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let row_id = block_tree_row_id(block);
    let item = ui::tree_item(ui_label(block_name(block))?)
        .try_id(&row_id)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "note block id admission failed"))?
        .description(UiText::try_from_str(block_kind(block)).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "note block kind admission failed"))?)
        .icon(UiText::try_from_str(block_icon(block_kind(block))).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "note block icon admission failed"))?)
        .granularity(UiText::try_from_str(NOTE_INTERACTION_GRANULARITY).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "note block granularity admission failed"))?)
        .draggable(true)
        .dimmed(!block_visible(block));
    match block {
        NoteBlockNode::Group { children, .. } => tree_window_item(windows, item, &row_id, true, children, |child| block_tree_item(child, windows)),
        _ => item.try_build().map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "note block row admission failed")),
    }
}

/// 🧰️ The artifact tree holds only block rows (or the one empty-state hint): block creation is the
/// whole-artifact `addBlock` verb, reachable from the palette and menus, never a tree row.
pub fn render(document: &NoteSnapshot, labels: &NotePlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new("note-play-blocks")?
        .window_section_or_placeholder(windows, "note-play-blocks.blocks", Some(ui_label(labels.artifact.as_str())?), true, &document.blocks, |block| block_tree_item(block, windows), ui_label(labels.document_empty.as_str())?)?
        .interaction_domain(NOTE_PLAY_CONTROLLER_ID, NOTE_INTERACTION_BLOCKS)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
