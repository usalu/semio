//! 📤️ wfc2d → dxf: the board's picture (`io::exchange`) written by the `s.stdio.semio` drawing writer.
//!
//! 🔖 `IoFidelity::Lossy`: a picture, not the problem — there is no dxf import.

use crate::standards::v1::subsets::any::io::exchange::serialized_picture;
use crate::Wfc2dSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};

pub const DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

/// 🖼️ The dxf picture route.
pub struct Wfc2dIntoDxf;

impl Serializer<Wfc2dSnapshot> for Wfc2dIntoDxf {
    const INTO: Dialect = DXF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Wfc2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
        serialized_picture(from, "dxf")
    }
}
