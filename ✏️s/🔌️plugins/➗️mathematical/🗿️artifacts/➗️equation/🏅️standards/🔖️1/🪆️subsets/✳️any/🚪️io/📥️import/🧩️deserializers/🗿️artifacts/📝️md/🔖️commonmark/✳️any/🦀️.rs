//! 📥️ An equation document written in CommonMark.

use crate::exchange::Format;
use semio_s_artifact_stdio_md::MdSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const MD_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.md", standard: StandardId("commonmark"), subset: SubsetId::ANY };

pub struct MdIntoEquation;

impl Deserializer<EquationSnapshot> for MdIntoEquation {
    const FROM: Dialect = MD_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let bytes = leaf::binary("MdIntoEquation", payload)?;
        let md = <MdSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| leaf::refusal("MdIntoEquation", error))?;
        leaf::read("MdIntoEquation", Format::Md, md.to_text().as_bytes())
    }
}
