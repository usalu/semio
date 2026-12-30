//! 📚️ Architect catalogue panel — the action shortcuts and the register index.
//!
//! 🪟️ Both sections are **virtualised**. The 66-entry `REGISTER_IDS` roster is ONE `registers` section
//! spanning the whole index — the `.chunks(UI_FIXED_LIST_ITEMS)`-into-"Registers 1–32"/"33–64"/"65–66"
//! idiom is deleted — and the shortcut roster is windowed the same way, so neither depends on the
//! fixed-children cap.

use crate::editor::architect::catalog::{register_name, REGISTER_IDS};
use crate::editor::architect::editor_vocabulary::ui_label;
use crate::editor::architect::editor_vocabulary::{architect_action, ui_value_map, ui_value_text};
use semio_plugin::{surface_name, tree_item_with_action, Locale};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const ARCHITECT_BODY_CATALOGUE: &str = "architect.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🏛️ Stitched into the app manifest by `crate::editor::architect::create_architect_app`.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(ARCHITECT_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 📚️ One shortcut's argument value, kept literal so the whole roster is a `const` slice a window can
/// index — the `UiValue`s themselves are arena-credited and built per materialised row only.
enum ShortcutArg {
    Text(&'static str),
    Null,
}

/// 📚️ One catalogue shortcut: the app action a click dispatches, with its own argument map — a
/// catalogue row is never a pick target, so it keeps its binding.
struct Shortcut {
    id: &'static str,
    labels: (&'static str, &'static str),
    action: &'static str,
    args: &'static [(&'static str, ShortcutArg)],
}

pub const SHORTCUTS: &[Shortcut] = &[
    Shortcut { id: "architect-catalogue.add-item", labels: ("Add space", "Raum hinzufügen"), action: "addRegisterItem", args: &[("registerId", ShortcutArg::Text("elements")), ("template", ShortcutArg::Null)] },
    Shortcut { id: "architect-catalogue.validate", labels: ("Run validation", "Prüfung starten"), action: "runValidation", args: &[] },
    Shortcut { id: "architect-catalogue.analysis", labels: ("Run gap analysis", "Lückenanalyse starten"), action: "runAnalysis", args: &[("analysisKind", ShortcutArg::Text("gap"))] },
    Shortcut { id: "architect-catalogue.report", labels: ("Generate summary report", "Kurzbericht erstellen"), action: "runReport", args: &[("reportKind", ShortcutArg::Text("executiveSummary"))] },
    Shortcut { id: "architect-catalogue.export", labels: ("Export program", "Raumprogramm exportieren"), action: "exportProgram", args: &[] },
    Shortcut { id: "architect-catalogue.import", labels: ("Import program file", "Raumprogramm importieren"), action: "importProgramRequest", args: &[] },
    Shortcut { id: "architect-catalogue.export-csv", labels: ("Export registers as CSV", "Register als CSV exportieren"), action: "exportProgram", args: &[("format", ShortcutArg::Text("csv"))] },
];

fn shortcut_row(shortcut: &Shortcut, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let args = if shortcut.args.is_empty() {
        None
    } else {
        let mut entries = Vec::with_capacity(shortcut.args.len());
        for (key, value) in shortcut.args {
            entries.push((*key, match value {
                ShortcutArg::Text(text) => ui_value_text(text)?,
                ShortcutArg::Null => UiValue::Null,
            }));
        }
        Some(ui_value_map(entries)?)
    };
    tree_item_with_action(shortcut.id, ui_label(surface_name(locale, shortcut.labels.0, shortcut.labels.1))?, None, architect_action(shortcut.action, args)?)
}

pub fn render(windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    PanelTreeBuilder::new("architect-catalogue")?
        .window_section(windows, "architect-catalogue.actions", Some(ui_label(surface_name(locale, "Actions", "Aktionen"))?), true, SHORTCUTS, |shortcut| shortcut_row(shortcut, locale))?
        .window_section(windows, "architect-catalogue.registers", Some(ui_label(surface_name(locale, "Registers", "Register"))?), true, REGISTER_IDS, |register| {
            let args = ui_value_map([("registerId", ui_value_text(register)?)])?;
            tree_item_with_action(format!("architect-catalogue.register.{register}"), ui_label(register_name(register, locale))?, None, architect_action("selectRegister", Some(args))?)
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
