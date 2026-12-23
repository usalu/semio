//! 📤️ The readable document as a PDF.

use crate::exchange::Format;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const PDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };

pub struct EquationIntoPdf;

impl Serializer<EquationSnapshot> for EquationIntoPdf {
    const INTO: Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoPdf", from, Format::Pdf, |bytes| decode_pdf(&bytes).map(|pdf| IoPayload::Binary(<PdfSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&pdf))).map_err(|error| error.to_string()))
    }
}
