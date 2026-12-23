//! 📤️ The readable document as CommonMark.

use crate::exchange::Format;
use semio_s_artifact_stdio_md::MdSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const MD_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.md", standard: StandardId("commonmark"), subset: SubsetId::ANY };

pub struct EquationIntoMd;

impl Serializer<EquationSnapshot> for EquationIntoMd {
    const INTO: Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoMd", from, Format::Md, |bytes| String::from_utf8(bytes).map_err(|error| error.to_string()).map(|text| IoPayload::Binary(<MdSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&MdSnapshot::from_text(&text)))))
    }
}
