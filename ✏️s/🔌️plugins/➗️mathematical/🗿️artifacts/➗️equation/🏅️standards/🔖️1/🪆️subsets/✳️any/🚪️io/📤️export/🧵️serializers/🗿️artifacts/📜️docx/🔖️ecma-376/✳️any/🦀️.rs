//! 📤️ The readable document as a Word document.

use crate::exchange::Format;
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const DOCX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.docx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

pub struct EquationIntoDocx;

impl Serializer<EquationSnapshot> for EquationIntoDocx {
    const INTO: Dialect = DOCX_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoDocx", from, Format::Docx, |bytes| decode_docx(&bytes).map(|docx| IoPayload::Binary(<DocxSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&docx))).map_err(|error| error.to_string()))
    }
}
