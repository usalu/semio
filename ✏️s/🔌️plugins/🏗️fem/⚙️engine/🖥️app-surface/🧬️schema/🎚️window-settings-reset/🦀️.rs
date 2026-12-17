//! 🎚️ Exact-window reset command shared by both FEM editors.

use semio_plugin::{Fault, FaultCode, FaultOrigin, ViewModel};
use semio_ui_locale::LocalizedLabel;

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "reset-window-settings")]
pub struct ResetWindowSettings {
    pub window_id: Option<String>,
}

impl ResetWindowSettings {
    /// 🎯️ Resolves the named or addressed window against the current view's exact roster.
    pub fn target<'a>(&'a self, view: Option<&'a ViewModel>, model: &'static str, results: &'static str) -> Result<(&'a str, &'static str), Fault> {
        let required = || Fault::new(FaultOrigin::App, FaultCode::new("fem.window.required"), "Choose a FEM window to reset.");
        let view = view.ok_or_else(required)?;
        let id = self.window_id.as_deref().or(view.window_id.as_deref()).ok_or_else(required)?;
        let window = view.window_instances.iter().find(|window| window.id == id)
            .ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("fem.window.stale"), "The addressed window has closed."))?;
        let kind = if window.window_kind_id == model { model } else if window.window_kind_id == results { results }
            else { return Err(Fault::new(FaultOrigin::App, FaultCode::new("fem.window.kind"), "Choose a FEM model or results window.")); };
        Ok((id, kind))
    }
}

/// 🏷️ Provides the action label in supported interface languages.
pub fn window_reset_label() -> LocalizedLabel {
    LocalizedLabel::native("Reset Window Settings", "Fenstereinstellungen zurücksetzen")
}

/// 📣️ Localizes exact-window reset refusals.
pub fn window_reset_fault_notices() -> [(&'static str, LocalizedLabel); 3] {
    [
        ("fem.window.required", LocalizedLabel::native("Choose a FEM window to reset.", "Wähle ein FEM-Fenster zum Zurücksetzen.")),
        ("fem.window.stale", LocalizedLabel::native("The addressed window has closed.", "Das gewählte Fenster wurde geschlossen.")),
        ("fem.window.kind", LocalizedLabel::native("Choose a FEM model or results window.", "Wähle ein FEM-Modell- oder Ergebnisfenster.")),
    ]
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
