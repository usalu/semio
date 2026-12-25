//! 🧵️ `s.bim.model@1/*` → `s.stdio.xml@1.0/*`: the registered serializer leaf over the writer of the parent module.

use super::*;

/// 🌡️ The gbXML serializer of the BIM model.
pub struct ModelIntoGbxml;

impl Serializer<ModelSnapshot> for ModelIntoGbxml {
    const INTO: Dialect = XML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        macro_rules! original {
            ($native:expr) => {
                $native.scoped_stage(|native| serialize_checked(from, |progress| match progress {
                    Progress::Check => native.checkpoint(),
                    Progress::Begin(total) => native.begin_stage(total),
                    Progress::Complete => native.step(),
                }))
            };
        }
        match control.direction() {
            IoNativeDirection::Decode => original!(control.decode()?),
            IoNativeDirection::Encode => original!(control.encode()?),
        }
    }
}

enum Progress {
    Check,
    Begin(usize),
    Complete,
}

fn serialize_checked(model: &ModelSnapshot, mut progress: impl FnMut(Progress) -> Result<(), ValueError>) -> IoResult<IoPayload> {
    let invalid = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("ModelIntoGbxml: {message}")));
    progress(Progress::Check)?;
    let inferred = ModelInferenceSession::default().probe_checked::<GBXML_FIELDS, _>(model, || progress(Progress::Check))?
        .map_err(|error| invalid(error.to_string()))?;
    let mut export = StagedGbxml::new();
    progress(Progress::Begin(STAGES.len() + 1))?;
    let (text, notes) = loop {
        let result = export.step_checked(model, &inferred, &mut || progress(Progress::Check))?.transpose().map_err(invalid)?;
        progress(Progress::Complete)?;
        if let Some(result) = result {
            break result;
        }
    };
    let diagnostics = notes.into_iter()
        .map(|note| semio_framework_diagnostic::Diagnostic { code: semio_framework_diagnostic::FaultCode::new("bim.gbxml.export.skipped"), severity: semio_framework_diagnostic::Severity::Warning, span: Default::default(), message: semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::bilingual(&note), expected: None, scope: Default::default() })
        .collect();
    Ok(IoOutcome { value: IoPayload::Text(text), diagnostics })
}
