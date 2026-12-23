//! 📂️ Pick a file, read it through the io registry and hold a preview of the change. A backup too large to hold is picked
//! again to apply.

#[path = "🧭plan/🦀️.rs"]
pub mod plan;

use crate::forms_config::{FormsConfig, FormsConfigMutation, ReplaceConfig};
use crate::{op::FormMutation, FormsSnapshot};
use plan::{ImportPreview, IMPORT_ACCEPT, IMPORT_FILE_MAXIMUM_BYTES, IMPORT_PENDING_MAXIMUM_BYTES};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};

pub const IMPORT_FORM_ACTION: &str = "importForm";

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-form")]
pub struct ImportForm {
    /// 📄️ The picked file as a data URL; empty opens the file picker.
    #[value(default)]
    pub payload: String,
    #[value(default)]
    pub name: String,
    /// 🔏️ The digest of an already previewed file that is applied as soon as it arrives.
    #[value(default)]
    pub expected: String,
}

/// 📂️ The file picker of an import; `expected` names a previewed file.
pub fn picker(expected: &str) -> Effect {
    let args = (!expected.is_empty()).then(|| semio_framework_value::DslValue::Object(vec![("expected".to_string(), semio_framework_value::DslValue::String(expected.to_string()))]));
    Effect::RequestFileOpen { req: RequestId(0x666f_726d), accept: IMPORT_ACCEPT.into(), read_as: Some("dataUrl".into()), import_action: IMPORT_FORM_ACTION.into(), args, multiple: false, max_file_bytes: Some(IMPORT_FILE_MAXIMUM_BYTES as u32) }
}

/// 🎚️ The configuration with the import slot set.
pub fn holding(config: &FormsConfig, preview: String, document: String) -> FormsConfigMutation {
    FormsConfigMutation::ReplaceConfig(ReplaceConfig { config: FormsConfig { import_preview: preview, import_document: document, ..config.clone() } })
}

const DECODE_SLICE: usize = 64 * 1024;

enum RunStage {
    Start,
    Decode { offset: usize, bytes: Vec<u8>, hash: u64 },
    Read { reader: plan::ImportReader, digest: String },
    Plan { plan: Box<plan::ImportPlan>, digest: String, applying: bool, size: usize },
    Finished,
}

/// 📶️ What one turn of an import did: a stage still working, or the finished command.
pub enum ImportTurn {
    Working(&'static str),
    Done(Emit<FormMutation, FormsConfigMutation>),
}

/// 🧵️ Decodes, reads and plans a picked file in turns, so each turn shows progress and the run can be cancelled; nothing
/// is published before the last turn.
pub struct ImportRun {
    stage: RunStage,
}

impl Default for ImportRun {
    fn default() -> Self {
        Self { stage: RunStage::Start }
    }
}

impl ImportRun {
    /// ⏱️ A ceiling on the turns a payload of this length takes: slices of the text, then one per submission twice.
    pub fn work_items(payload_bytes: usize) -> usize {
        payload_bytes / 16 + 16
    }

    pub fn cancel(&mut self) {
        self.stage = RunStage::Finished;
    }

    pub fn is_empty(&self) -> bool {
        matches!(self.stage, RunStage::Start | RunStage::Finished)
    }

    pub fn advance(&mut self, payload: &ImportForm, snapshot: &FormsSnapshot, config: &FormsConfig) -> Result<ImportTurn, Fault> {
        let invalid = || Fault::from("forms-import-payload-invalid");
        match std::mem::replace(&mut self.stage, RunStage::Finished) {
            RunStage::Start if payload.payload.is_empty() => Ok(ImportTurn::Done(Emit::effect(picker(&payload.expected)))),
            RunStage::Start => {
                let offset = match payload.payload.strip_prefix("data:") {
                    Some(url) => payload.payload.len() - url.split_once(";base64,").ok_or_else(invalid)?.1.len(),
                    None => 0,
                };
                self.stage = RunStage::Decode { offset, bytes: Vec::new(), hash: plan::DIGEST_SEED };
                Ok(ImportTurn::Working("receiving"))
            }
            RunStage::Decode { offset, mut bytes, hash } => {
                let encoded = payload.payload.starts_with("data:");
                let mut end = offset.saturating_add(DECODE_SLICE).min(payload.payload.len());
                while !payload.payload.is_char_boundary(end) { end += 1; }
                let slice = &payload.payload[offset..end];
                let decoded = if encoded { semio_framework_io_base64::base64_standard_decode(slice).map_err(|_| invalid())? } else { slice.as_bytes().to_vec() };
                let hash = plan::digest(hash, &decoded);
                bytes.extend_from_slice(&decoded);
                self.stage = if end < payload.payload.len() { RunStage::Decode { offset: end, bytes, hash } } else { RunStage::Read { reader: plan::ImportReader::new(&payload.name, bytes), digest: format!("{hash:016x}") } };
                Ok(ImportTurn::Working("receiving"))
            }
            RunStage::Read { mut reader, digest } => match reader.advance() {
                plan::Reading::Working(stage) => {
                    self.stage = RunStage::Read { reader, digest };
                    Ok(ImportTurn::Working(stage))
                }
                plan::Reading::Done(Err(problem)) => {
                    let preview = ImportPreview { name: payload.name.clone(), digest, problem: Some(problem), summary: None };
                    Ok(ImportTurn::Done(Emit::config(vec![holding(config, plan::encode(&preview), String::new())])))
                }
                plan::Reading::Done(Ok(incoming)) => {
                    let applying = payload.expected == digest;
                    let size = payload.payload.len();
                    self.stage = RunStage::Plan { plan: Box::new(plan::ImportPlan::new(snapshot, incoming, applying)), digest, applying, size };
                    Ok(ImportTurn::Working("planning"))
                }
            },
            RunStage::Plan { mut plan, digest, applying, size } => {
                if plan.advance() {
                    self.stage = RunStage::Plan { plan, digest, applying, size };
                    return Ok(ImportTurn::Working("planning"));
                }
                if applying {
                    return Ok(ImportTurn::Done(Emit { artifact_mutations: plan.operations, config_mutations: vec![holding(config, String::new(), String::new())], ..Default::default() }));
                }
                let document = Some(size).filter(|size| *size <= IMPORT_PENDING_MAXIMUM_BYTES * 2).map(|_| plan::encode(&plan.incoming)).filter(|text| text.len() <= IMPORT_PENDING_MAXIMUM_BYTES).unwrap_or_default();
                let preview = ImportPreview { name: payload.name.clone(), digest, problem: None, summary: Some(plan.summary) };
                Ok(ImportTurn::Done(Emit::config(vec![holding(config, plan::encode(&preview), document)])))
            }
            RunStage::Finished => Err(Fault::from("forms-import-terminal")),
        }
    }
}

pub fn handle(payload: &ImportForm, doc: &ArtifactView<'_, FormsSnapshot>, cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    let mut run = ImportRun::default();
    loop {
        if let ImportTurn::Done(emit) = run.advance(payload, doc.snapshot, cfg.snapshot)? { return Ok(emit); }
    }
}
