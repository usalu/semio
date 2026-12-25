//! 🚨️ The findings list as a windowed tree section: activating a row selects the entities it names. The results
//! window shows the run's findings, the inspection panel those of the stored model.

use crate::editor_commands::{ui_label, ENERGY_MODEL_EDITOR_CONTROLLER_ID};
use crate::editor_interaction::catalogue::findings::cache::{self, RevisionKey};
use crate::editor_interaction::catalogue::findings::{FindingRow, Note};
use crate::editor_interaction::ENERGY_MODEL_INTERACTION_DOMAIN;
use crate::results::ledger::LedgerFigures;
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase};
use semio_plugin::{row_target, BuiltNode, PanelTreeBuilder, PluginAssemblyError, TreeWindows, UiAssemblyResult, UiMapBuilder, UiText, UiValue, INTERACTION_SELECT_ACTION_ID};
use semio_ui_contract as ui;
use semio_ui_locale::Locale;

const RUN_ROOT: &str = "energy.results.findings";

fn error(reason: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("energy.findings", reason)
}

fn select_args(targets: &str, additive: bool) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| error("ui.value.map"))?;
    for (key, value) in [("domainId", ENERGY_MODEL_INTERACTION_DOMAIN), ("merge", if additive { "additive" } else { "replace" }), ("method", "pick"), ("targets", targets)] {
        let value = UiText::try_from_str(value).ok_or_else(|| error("ui.value.text"))?;
        map.push(key.to_string(), UiValue::Text(value)).map_err(|_| error("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

fn row_node(id: &str, row: &FindingRow) -> UiAssemblyResult<BuiltNode> {
    let mut item = ui::tree_item(ui::Label(UiText::clipped(&row.label)));
    if !row.description.is_empty() {
        item = item.description(UiText::clipped(&row.description));
    }
    let mut item = item.try_id(id).map_err(|_| error("ui.node.id"))?;
    if let Some(selection) = &row.selection {
        item = item.target(row_target(ENERGY_MODEL_EDITOR_CONTROLLER_ID, Some(select_args(&selection.targets, selection.additive)?), Some(INTERACTION_SELECT_ACTION_ID))?);
    }
    item.try_build().map_err(|_| error("ui.node.build"))
}

fn windowed(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, id: &str, title: &str, default_open: bool, rows: &[FindingRow]) -> UiAssemblyResult<PanelTreeBuilder> {
    builder.window_indexed_section(windows, id, Some(ui_label(title)?), default_open, rows.len(), |at| row_node(&format!("{id}.{at}"), &rows[at]))
}

/// 🧾️ The `Notes` body of the results window: what this run ignored or approximated.
pub fn run_tree(figures: &LedgerFigures, snapshot: &EnergyModelSnapshot, key: Option<&RevisionKey>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let notes: Vec<Note<'_>> = figures.approximations.iter().map(|note| Note { code: &note.code, ignored: note.ignored, entities: &note.entities }).collect();
    let listed = cache::run_listing(key, snapshot, &notes, &figures.ignored_outputs, figures.synthetic_weather, ui::UI_TEXT_MAX_BYTES, locale);
    let title = format!("{} ({})", if locale == Locale::De { "Befunde" } else { "Findings" }, listed.count);
    windowed(PanelTreeBuilder::new(RUN_ROOT)?, windows, &format!("{RUN_ROOT}.list"), &title, true, &listed.rows)?.build()
}

/// 🔮️ The inspection panel's section before a run; absent when the model has no finding.
pub fn model_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, id: &str, snapshot: &EnergyModelSnapshot, key: Option<&RevisionKey>, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let listed = cache::model_listing(key, snapshot, ui::UI_TEXT_MAX_BYTES, locale);
    if listed.count == 0 {
        return Ok(builder);
    }
    let title = format!("{} ({})", if locale == Locale::De { "Grenzen der Simulation" } else { "Simulation limits" }, listed.count);
    windowed(builder, windows, id, &title, false, &listed.rows)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
