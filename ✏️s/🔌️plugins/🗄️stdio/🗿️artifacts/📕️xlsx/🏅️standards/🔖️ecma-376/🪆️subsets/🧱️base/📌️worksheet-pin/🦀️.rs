//! 📌️ Local worksheet choice for a single spreadsheet grid.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

#[path = "🧬️mutations/🦀️.rs"]
mod mutations;

#[path = "🎚️config.rs"]
pub mod config;
#[path = "🎛️control.rs"]
pub mod control;
#[path = "open-link.rs"]
pub mod open_link;
#[path = "open-link-source.rs"]
mod open_link_source;
#[path = "open-link-job.rs"]
pub mod open_link_job;
#[path = "🔁️lifecycle.rs"]
pub mod lifecycle;
#[path = "🪟️windows.rs"]
pub mod windows;

#[path = "viewer-visible.rs"]
pub mod viewer_visible;

/// 👁️ Returns only visible sheets while retaining their workbook relationship identities.
pub fn viewer_worksheets(snapshot: &semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot) -> Result<Vec<(String, String)>, semio_plugin::PluginAssemblyError> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{project_worksheet_index, project_worksheet_visibility};
    let index = project_worksheet_index(snapshot).map_err(|error| semio_plugin::PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    let visible = project_worksheet_visibility(snapshot).map_err(|error| semio_plugin::PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
    if index.len() != visible.len() { return Err(semio_plugin::PluginAssemblyError::new("xlsx.projection", "worksheet visibility does not match the workbook index")); }
    Ok(viewer_visible::visible_indices(&visible, index.len()).into_iter().map(|position| index[position].clone()).collect())
}

/// 🧭 Resolves a visible viewer sheet to its physical workbook index.
pub fn viewer_displayed_index(snapshot: &semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot, index: &[(String, String)], pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>) -> Option<usize> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{project_initial_worksheet, project_worksheet_visibility};
    let visible = project_worksheet_visibility(snapshot).ok()?;
    let navigator = interaction.selection(SHEETS_DOMAIN);
    viewer_visible::resolve(index, &visible, pin.and_then(|pin| pin.relationship_id.as_deref()), navigator.ids.first().map(String::as_str), project_initial_worksheet(snapshot).ok().flatten())
}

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

/// 🧭️ Resolves a valid pin, then navigator selection, then the supplied workbook fallback.
pub fn resolve(index: &[(String, String)], pin: Option<&WorksheetPin>, navigator: Option<&str>, fallback: Option<usize>) -> Option<usize> {
    let position = |id: &str| index.iter().position(|(relationship, _)| relationship == id);
    pin.and_then(|pin| pin.relationship_id.as_deref()).and_then(position).or_else(|| navigator.and_then(position)).or_else(|| fallback.filter(|position| *position < index.len()))
}

pub const SHEETS_DOMAIN: &str = "worksheets";

/// 👁️ Resolves the sheet displayed by this window from its pin and the shared navigator.
pub fn displayed_index(snapshot: &semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot, index: &[(String, String)], pin: Option<&WorksheetPin>, interaction: &semio_plugin::app::InteractionView<'_>) -> Option<usize> {
    let selection = interaction.selection(SHEETS_DOMAIN);
    resolve(index, pin, selection.ids.first().map(String::as_str), None).or_else(|| {
        let fallback = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_initial_worksheet(snapshot).ok().flatten();
        fallback.filter(|position| *position < index.len()).or_else(|| (!index.is_empty()).then_some(0))
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
