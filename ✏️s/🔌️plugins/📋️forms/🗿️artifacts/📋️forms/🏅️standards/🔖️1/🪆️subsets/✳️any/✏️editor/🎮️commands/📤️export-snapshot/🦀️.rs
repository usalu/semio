//! 📤️ Back the form up as the saved `.forms` text, as JSON or as a ZIP archive, with or without its responses. Whatever
//! is written here, `importForm` reads.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::standards::v1::subsets::any::io::text::snapshot as forms_dsl;
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-snapshot")]
pub struct ExportSnapshot {
    /// 🗂️ `forms` (the default), `json`, `zip`, `answers` for the answer file or `link` to copy a link that opens the form.
    #[value(default)]
    pub format: String,
    /// 📨️ Whether the saved responses travel along; they do unless refused.
    #[value(default)]
    pub responses: Option<bool>,
    /// 📨️ The one submission an answer file holds; all of them without it.
    #[value(default)]
    pub response: Option<String>,
}

#[derive(ToValue)]
struct AnswerFile {
    schema: &'static str,
    responses: Vec<crate::schema::response::FormsResponse>,
}

/// 🔗️ Asks the shell to copy a link to this page that carries the form and none of its submissions.
fn link(subject: &FormsSnapshot) -> Emit<FormMutation, FormsConfigMutation> {
    use semio_plugin::kernel::ClipboardFragment;
    let dsl_text = super::open_shared_link::sharing::envelope(subject.title.clone(), subject.definition.clone());
    let media_type = semio_plugin::MediaType { class: semio_plugin::MediaClass::Data, form: semio_plugin::MediaForm::Value };
    let label = subject.title.clone().unwrap_or_else(|| subject.id.clone());
    Emit::effect(Effect::ClipboardWrite { fragment: ClipboardFragment { schema: "semio.launch-link/v1".into(), media_type, dsl_text, pack_bytes: None, source_app: "s.forms.forms@1/*#editor".into(), label } })
}

/// 🧵️ Gathers one response per advance, so a large backup reports progress and can be cancelled.
pub struct BackupExport {
    subject: Option<FormsSnapshot>,
    copied: usize,
}

impl BackupExport {
    pub fn new(snapshot: &FormsSnapshot) -> Self {
        let mut subject = snapshot.clone();
        subject.responses = Vec::new();
        subject.results = crate::forms_results_child(&[]);
        Self { subject: Some(subject), copied: 0 }
    }

    pub fn work_items(snapshot: &FormsSnapshot) -> usize {
        snapshot.responses.len().saturating_add(1)
    }

    pub fn advance(&mut self, payload: &ExportSnapshot, snapshot: &FormsSnapshot) -> Result<Option<Emit<FormMutation, FormsConfigMutation>>, Fault> {
        let Some(subject) = self.subject.as_mut() else { return Err(Fault::from("forms-export-terminal")) };
        if payload.responses.unwrap_or(true) {
            if let Some(response) = snapshot.responses.get(self.copied) {
                subject.responses.push(response.clone());
                self.copied += 1;
                return Ok(None);
            }
            subject.results = snapshot.results.clone();
        }
        let subject = self.subject.take().expect("checked backup subject");
        download(payload, &subject).map(Some)
    }

    pub fn cancel(&mut self) {
        self.subject = None;
    }

    pub fn is_empty(&self) -> bool {
        self.subject.is_none()
    }
}

/// 📦️ The download of one prepared document; nothing larger than an import reads is written.
pub fn download(payload: &ExportSnapshot, subject: &FormsSnapshot) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let base64 = || Some(semio_plugin::kernel::MEDIA_EXPORT_BASE64_ENCODING.to_string());
    if payload.format == "link" { return Ok(link(subject)); }
    let (extension, mime, size, data, encoding) = match payload.format.as_str() {
        "" | "forms" => {
            let text = forms_dsl::print_dsl(subject);
            ("forms", "text/plain;charset=utf-8", text.len(), text, None)
        }
        "json" => {
            let text = semio_framework_pack_json::to_json_string(subject);
            ("json", "application/json", text.len(), text, None)
        }
        "zip" => {
            let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_document_archive(subject).map_err(|_| Fault::from("forms-export-zip-failed"))?;
            ("zip", "application/zip", bytes.len(), semio_framework_io_base64::base64_standard_encode(&bytes), base64())
        }
        "answers" => {
            let responses: Vec<_> = subject.responses.iter().filter(|response| payload.response.as_ref().is_none_or(|id| &response.id == id)).cloned().collect();
            if responses.is_empty() { return Err(Fault::from("forms-export-no-answers")); }
            let text = semio_framework_pack_json::to_json_string(&AnswerFile { schema: "forms.answers", responses });
            ("answers.json", "application/json", text.len(), text, None)
        }
        _ => return Err(Fault::from("forms-export-format-invalid")),
    };
    if size > super::import_form::plan::IMPORT_FILE_MAXIMUM_BYTES { return Err(Fault::from("forms-export-too-large")); }
    Ok(Emit::effect(Effect::DownloadMediaExport { filename: format!("{}.{extension}", subject.id), mime_type: mime.into(), data, encoding }))
}

pub fn handle(payload: &ExportSnapshot, doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let mut export = BackupExport::new(doc.snapshot);
    loop {
        if let Some(emit) = export.advance(payload, doc.snapshot)? { return Ok(emit); }
    }
}
