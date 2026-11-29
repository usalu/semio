//! 📄️ VCS play app panel — the document tree: checkpoints and alternatives of the seeded history.

use crate::editor::vcs::terminology::VcsPlayLabels;
use crate::editor::vcs::{ui_fixed_label, ui_value_map, ui_value_text, VCS_INTERACTION_HISTORY, VCS_PLAY_APP_ID};
use semio_plugin::plugin_app_close_prelude::RowActionPlacement;
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item_desc;
use semio_plugin::HistoryView;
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
pub const VCS_PLAY_BODY_ARTIFACT: &str = "vcs.play.artifact";
pub const VCS_GRANULARITY_COMMIT: &str = "commit";
pub const VCS_GRANULARITY_ALTERNATIVE: &str = "alternative";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(VCS_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🌳️ One plain entity row of the history domain: it carries its `granularity` so the tree's one `interactionSelect`
/// selects it, names the entity in its ONE row target and offers the whole-artifact `verb` (a command, it moves
/// this viewer's head) only as a per-entity row action — the row's own activation stays selection.
fn history_entity_row(id: String, label: &str, description: String, icon: &str, granularity: &str, args: semio_plugin::UiValue, command_label: &str, command_icon: &str, command: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = tree_item_desc(id, label, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(UiText::try_from_str(icon).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "vcs history icon admission failed"))?);
        props.granularity = Some(UiText::try_from_str(granularity).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "vcs history granularity admission failed"))?);
        props.target = Some(row_target(VCS_PLAY_APP_ID, Some(args), None)?);
        props.row_actions.try_push(row_action(command_icon, command_label, command, RowActionPlacement::Row)?).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "vcs history row action admission failed"))?;
    }
    Ok(node)
}

/// 🌳️ Builds the document tree's checkpoint + alternative entity sections from `HistoryView` alone — the
/// swimlane graph's own `HistoryColumn`s carry everything needed (checkpoint id/description/timestamp,
/// and which alternative ids reference each row); alternative rows are labeled by id since
/// `HistoryColumn` doesn't carry alternative display names.
///
/// 🕹️ The tree is bound to the "history" interaction domain (`VCS_INTERACTION_HISTORY`): checkpoint rows are
/// keyed by their BARE checkpoint id, the id the swimlane graph selects, so both surfaces share one selection.
/// `checkoutCheckpoint`/`switchAlternative` change the whole artifact's head, so they are commands offered as
/// per-entity row actions, never as the row's activation.
///
/// 🪟️ Commit history is unbounded by construction, so both sections are windowed: the host's
/// `TreeWindows` decide the materialised slice while `window.total` always reports the full history.
pub fn render(history: &HistoryView, labels: &VcsPlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let builder = PanelTreeBuilder::new("vcs-play-document")?;
    let checkpoints: Vec<_> = history.columns.iter().rev().collect();
    let mut alternative_ids: Vec<&str> = Vec::new();
    for column in &history.columns {
        for alternative_id in &column.alternative_ids {
            if !alternative_ids.iter().any(|candidate| *candidate == alternative_id.as_str()) {
                alternative_ids.push(alternative_id.as_str());
            }
        }
    }
    builder
        .window_section_or_placeholder(
            windows,
            "vcs-play-document.checkpoints",
            Some(ui_fixed_label(labels.artifact)?),
            true,
            &checkpoints,
            |column| {
                history_entity_row(
                    column.checkpoint_id.clone(),
                    column.description.as_deref().unwrap_or(column.checkpoint_id.as_str()),
                    column.timestamp.clone(),
                    "git-commit",
                    VCS_GRANULARITY_COMMIT,
                    ui_value_map([("checkpointId", ui_value_text(&column.checkpoint_id)?)])?,
                    labels.checkout.as_str(),
                    "history",
                    "checkoutCheckpoint",
                )
            },
            labels.no_checkpoints.as_str(),
        )?
        .window_section(windows, "vcs-play-document.alternatives", Some(ui_fixed_label(labels.alternatives)?), true, &alternative_ids, |alternative_id| {
            let count = history.columns.iter().filter(|column| column.alternative_ids.iter().any(|candidate| candidate.as_str() == *alternative_id)).count();
            history_entity_row(
                format!("vcs-play-document.alternative.{alternative_id}"),
                alternative_id,
                format!("{count} {}", labels.checkpoints.as_str()),
                "git-branch",
                VCS_GRANULARITY_ALTERNATIVE,
                ui_value_map([("alternativeId", ui_value_text(alternative_id)?)])?,
                labels.switch_alternative.as_str(),
                "git-branch",
                "switchAlternative",
            )
        })?
        .interaction_domain(VCS_PLAY_APP_ID, VCS_INTERACTION_HISTORY)?
        .build()
}
//#endregion 🔖️Render


