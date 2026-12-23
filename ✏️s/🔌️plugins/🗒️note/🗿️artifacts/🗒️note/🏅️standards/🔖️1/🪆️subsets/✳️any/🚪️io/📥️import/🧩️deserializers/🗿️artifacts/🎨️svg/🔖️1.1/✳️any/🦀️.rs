//! 🚪️ note <- svg — the drawing hub's SVG reader followed by the drawing -> note edge, so each step exists once. Shapes
//! become ink strokes, texts and embedded images stay in place; both steps report what they adjust or leave out.

use crate::standards::v1::subsets::any::io::semio_hubs::drawing_to_note;
use semio_s_artifact_note_note_schema::NoteSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_framework_diagnostic::{Diagnostic, FaultScope, Severity, TextSpan};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing_import::decode_drawing;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };

pub struct SvgIntoNote;

impl Deserializer<NoteSnapshot> for SvgIntoNote {
    const FROM: Dialect = SVG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<NoteSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let refused = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let IoPayload::Text(xml) = payload else {
            return Err(refused("SvgIntoNote: expected a text svg payload".to_string()));
        };
        let drawing = decode_drawing(xml.as_bytes(), SemioDrawingFormat::Svg).map_err(|error| refused(format!("SvgIntoNote: {error}")))?;
        let mut diagnostics: Vec<Diagnostic> = drawing.notices.into_iter().map(|notice| Diagnostic { code: notice.code, severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{} | {}", notice.text.en, notice.text.de), expected: None, scope: FaultScope::default() }).collect();
        let (note, losses) = drawing_to_note(&drawing.value);
        diagnostics.extend(losses);
        Ok(IoOutcome { value: note, diagnostics })
    }
}
