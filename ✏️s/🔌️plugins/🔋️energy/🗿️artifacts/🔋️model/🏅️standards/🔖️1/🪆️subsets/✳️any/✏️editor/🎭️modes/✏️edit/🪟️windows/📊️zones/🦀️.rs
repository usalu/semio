//! 📊️ Energy model editor — `zones` window: a real, directly editable table of every `crate::model::
//! Model` zone, built from the framework `TableWindowKit` (contract §2.6) — the same row/column shape
//! `crate::energy_zones_table_from_model` already derives for the artifact's own
//! composed `zones` child, kept in lockstep by hand (both read straight off `crate::model::Zone`).

use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::app::{TableView, TableWindowKit, WindowKit};
use semio_plugin::ActionArgDef;
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
fn command(id: &str, en: &str, de: &str, args: Vec<ActionArgDef>) -> CommandDefinition {
    CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation).with_args(args)
}

/// 🆕️ `create-zone` — a command of the artifact: a table cell can retarget an existing row but can never add one, and the `mod+shift+n` keybinding that reaches it fires whichever window is active.
pub fn create_zone_command() -> CommandDefinition {
    command(
        "create-zone",
        "Create zone",
        "Zone anlegen",
        vec![
            ActionArgDef::text("name", LocalizedLabel::native("Name", "Bezeichnung")).required(),
            ActionArgDef::number("volumeM3", LocalizedLabel::native("Volume (m³)", "Volumen (m³)")).required(),
            ActionArgDef::number("multiplier", LocalizedLabel::native("Multiplier", "Multiplikator")),
            ActionArgDef::toggle("conditioned", LocalizedLabel::native("Conditioned", "Konditioniert")),
        ],
    )
}

/// ✏️ `rename-zone` — likewise a command of the artifact, reachable from every window.
pub fn rename_zone_command() -> CommandDefinition {
    command("rename-zone", "Rename zone", "Zone umbenennen", vec![ActionArgDef::number("zone", LocalizedLabel::native("Zone id", "Zonen-Id")).required(), ActionArgDef::text("newName", LocalizedLabel::native("New name", "Neuer Name")).required()])
}

/// 📊️ Nothing left: both authored verbs are commands of the artifact (see above), and the kit's own `set-cell` is
/// this window's by construction. The list stays as the seam a future table-only verb would use.
pub fn actions() -> Vec<ActionDefinition> {
    Vec::new()
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor` — the
/// kit's own `set-cell` action is kept and this window's authored verbs appended; `delete-zone` is a command of the artifact.
pub fn definition() -> WindowKindDefinition {
    let kit = TableWindowKit::editable_window_kind();
    let mut actions = kit.actions.clone();
    actions.extend(self::actions());
    WindowKindDefinition { label: LocalizedLabel::native("Zones", "Zonen"), icon_id: "table-2".into(), actions, ..kit }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🗣️ The column headers in the reader's language, in row order.
pub fn columns(locale: semio_plugin::Locale) -> Vec<String> {
    match locale {
        semio_plugin::Locale::En => ["Id", "Name", "Volume (m³)", "Multiplier", "Conditioned", "Part of total floor area"],
        semio_plugin::Locale::De => ["Id", "Bezeichnung", "Volumen (m³)", "Multiplikator", "Konditioniert", "Zählt zur Gesamtfläche"],
    }
    .map(str::to_string)
    .to_vec()
}

fn yes_no(value: bool, locale: semio_plugin::Locale) -> String {
    match (value, locale) {
        (true, semio_plugin::Locale::En) => "Yes",
        (false, semio_plugin::Locale::En) => "No",
        (true, semio_plugin::Locale::De) => "Ja",
        (false, semio_plugin::Locale::De) => "Nein",
    }
    .to_string()
}

/// ✏️ Real `EnergyModelSnapshot -> UiNode`: one row per `crate::model::Zone` with its id, name, volume, multiplier,
/// conditioning and floor area participation, headers and values in the reader's language.
pub fn render(document: &EnergyModelSnapshot, system: crate::editor_config::display_units::UnitSystem, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let model = document.model.read();
    let rows = model.zones.iter().map(|zone| vec![zone.id.0.to_string(), zone.name.get().clone(), crate::editor_results::report::entry((system.convert(crate::editor_config::display_units::Dimension::Volume, zone.volume_m3) * 100.0).round() / 100.0, locale), zone.multiplier.to_string(), yes_no(zone.conditioned, locale), yes_no(zone.part_of_total_floor_area, locale)]).collect();
    let mut headers = columns(locale);
    let symbol = system.symbol(crate::editor_config::display_units::Dimension::Volume);
    headers[2] = headers[2].replace("(m³)", &format!("({symbol})"));
    TableWindowKit::render(&TableView { columns: headers, rows }, locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
