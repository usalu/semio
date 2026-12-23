//! 📥️ An equation document or a bare LaTeX formula in plain text.

use crate::exchange::Format;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const TXT_DIALECT: Dialect = semio_framework::io_schema::CARRIER_TEXT;

pub struct TxtIntoEquation;

impl Deserializer<EquationSnapshot> for TxtIntoEquation {
    const FROM: Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let IoPayload::Text(text) = payload else {
            return Err(leaf::refusal("TxtIntoEquation", "expected a text payload"));
        };
        leaf::read("TxtIntoEquation", Format::Txt, text.as_bytes())
    }
}
