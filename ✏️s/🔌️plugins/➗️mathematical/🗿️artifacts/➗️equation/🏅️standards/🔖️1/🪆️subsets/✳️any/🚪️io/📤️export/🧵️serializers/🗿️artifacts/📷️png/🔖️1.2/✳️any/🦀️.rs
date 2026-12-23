//! 📤️ The equation drawn as PNG.

use crate::exchange::Format;
use semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

pub struct EquationIntoPng;

impl Serializer<EquationSnapshot> for EquationIntoPng {
    const INTO: Dialect = PNG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoPng", from, Format::Png, |bytes| decode_png(&bytes).map(|png| IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&png))))
    }
}
