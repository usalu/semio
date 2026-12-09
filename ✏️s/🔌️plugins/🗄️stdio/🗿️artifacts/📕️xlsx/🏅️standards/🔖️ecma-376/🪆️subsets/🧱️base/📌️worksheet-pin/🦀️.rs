//! 📌️ Local worksheet choice for a single spreadsheet grid.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

#[path = "🧬️mutations/🦀️.rs"]
mod mutations;

#[path = "🎚️config.rs"]
pub mod config;
#[path = "🎛️control.rs"]
pub mod control;
#[path = "🔁️lifecycle.rs"]
pub mod lifecycle;
#[path = "🪟️windows.rs"]
pub mod windows;

/// 📌️ A fixed workbook relationship, or the navigator when no relationship is pinned.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    semio_framework_value::ToValue,
    semio_framework_value::FromValue,
    semio_framework_value::RetireOwned,
    semio_framework_value::RetainedClone,
    semio_framework_dsl_record_derive::DslRecord,
    semio_framework_dsl_record_derive::DslReceiving,
    semio_framework_value::NativeReceive,
    semio_os_kernel::DslArtifact,
)]
#[dsl(layout = "lines")]
#[artifact(id = "stdio.xlsx.worksheet-pin")]
#[value(rename_all = "camelCase", default)]
pub struct WorksheetPin {
    pub relationship_id: Option<String>,
}

/// 🧭️ Resolves a valid pin, then navigator selection, then the first worksheet in workbook order.
pub fn resolve(index: &[(String, String)], pin: Option<&WorksheetPin>, navigator: Option<&str>) -> Option<usize> {
    let position = |id: &str| index.iter().position(|(relationship, _)| relationship == id);
    pin.and_then(|pin| pin.relationship_id.as_deref()).and_then(position).or_else(|| navigator.and_then(position)).or_else(|| (!index.is_empty()).then_some(0))
}

pub const SHEETS_DOMAIN: &str = "worksheets";

/// 👁️ Resolves the sheet displayed by this window from its pin and the shared navigator.
pub fn displayed_index(index: &[(String, String)], pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>) -> Option<usize> {
    let selection = interaction.selection(SHEETS_DOMAIN);
    resolve(index, pin, selection.ids.first().map(String::as_str))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
