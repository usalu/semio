//! 🎁️ The bundles of the selected zones: one verb per bundle, followed by its entries with their sources.

use super::*;
use crate::editor_commands::APPLY_LIBRARY_BUNDLE_ACTION_ID;
use crate::editor_interaction::catalogue::bundles::{self, Bundle};

enum Line {
    Apply(&'static Bundle),
    Entry(&'static Bundle, &'static library::Item),
}

pub(in super::super) fn section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, selection: &[String], locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let zones = bundles::selected_zones(view, selection).len();
    if zones == 0 {
        return Ok(builder);
    }
    let lines: Vec<Line> = bundles::bundles().iter().flat_map(|bundle| std::iter::once(Line::Apply(bundle)).chain(bundle.entries().map(move |item| Line::Entry(bundle, item)))).collect();
    let title = format!("{} ({zones})", say(locale, "Bundles for the selected zones", "Pakete für die ausgewählten Zonen"));
    builder.window_section(windows, &format!("{ROOT}.bundles"), Some(ui_label(&title)?), false, &lines, |line| match line {
        Line::Apply(bundle) => {
            let replaces = say(locale, "Replaces these settings of the selected zones in one undo step.", "Ersetzt diese Einstellungen der ausgewählten Zonen in einem Rückgängig-Schritt.");
            verb_row(&format!("{ROOT}.bundles.{}", bundle.bundle), bundle.label.get(locale), Some(clipped(replaces)), APPLY_LIBRARY_BUNDLE_ACTION_ID, &[("bundle", &bundle.bundle), ("language", language(locale)), ("zones", "")])
        }
        Line::Entry(bundle, item) => {
            let mut source = format!("{} {}", say(locale, "Source:", "Quelle:"), item.source);
            if let Some(note) = &item.note {
                source = format!("{source} {}", note.get(locale));
            }
            tree_item_desc(format!("{ROOT}.bundles.{}.{}", bundle.bundle, item.item), semio_ui_contract::Label(UiText::clipped(item.label.get(locale))), Some(clipped(&source)))
        }
    })
}
