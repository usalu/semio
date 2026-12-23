//! 📥️ An equation document written in Word.

use crate::exchange::Format;
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const DOCX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.docx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct DocxIntoEquation;

impl Deserializer<EquationSnapshot> for DocxIntoEquation {
    const FROM: Dialect = DOCX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let bytes = leaf::binary("DocxIntoEquation", payload)?;
        let docx = <DocxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| leaf::refusal("DocxIntoEquation", error))?;
        let file = encode_docx(&docx).map_err(|error| leaf::refusal("DocxIntoEquation", error))?;
        leaf::read("DocxIntoEquation", Format::Docx, &file)
    }
}
