//! 📤️ Download the definition or responses table as csv or tsv, both tables as xlsx, or the whole form as json or zip.
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, ViewModel};
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::{export_file, TableFile, TableIssue};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-table")]
pub struct ExportTable {
    pub format: String,
    #[value(default)]
    pub table: Option<String>,
}

/// 📏️ How many issues a notice spells out before counting the rest.
pub const NOTICE_ISSUES: usize = 20;

/// 📣️ The notice naming what a file or table could not carry, in the window's language; a headless run has no presentation context.
pub fn notice(name: &str, issues: &[TableIssue], view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !issues.is_empty())?;
    let german = view.locale == semio_ui_locale::Locale::De;
    let mut lines: Vec<String> = issues.iter().take(NOTICE_ISSUES).map(|issue| if german { issue.de.clone() } else { issue.en.clone() }).collect();
    if issues.len() > NOTICE_ISSUES {
        let rest = issues.len() - NOTICE_ISSUES;
        lines.push(if german { format!("{rest} weitere Meldungen") } else { format!("{rest} more messages") });
    }
    Some(Effect::Notify { message: format!("{name}: {}", lines.join("; ")) })
}

/// 📤️ The download of one exported file, with the notice of what it does not hold; binary files travel as base64.
pub fn download(file: TableFile, issues: &[TableIssue], view: Option<&ViewModel>) -> Emit<FormMutation, FormsConfigMutation> {
    let notice = notice(&file.name, issues, view);
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (semio_framework_io_base64::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let mut emit = Emit::effect(Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.into(), data, encoding });
    emit.effects.extend(notice);
    emit
}

/// 🚨️ The stable fault of a refused format or table.
pub fn fault(issue: TableIssue) -> Fault {
    Fault::from(format!("forms-table-export-invalid: {}", issue.en))
}

pub fn handle(payload: &ExportTable, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let (file, issues) = export_file(doc.snapshot, &payload.format, payload.table.as_deref()).map_err(fault)?;
    Ok(download(file, &issues, None))
}
