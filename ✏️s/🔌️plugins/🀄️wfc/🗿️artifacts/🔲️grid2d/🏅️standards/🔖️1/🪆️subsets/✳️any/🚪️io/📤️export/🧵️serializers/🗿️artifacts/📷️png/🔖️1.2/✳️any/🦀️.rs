//! 📤️ grid2d → png: the board's picture (`io::exchange`) written by the `s.stdio.semio` drawing writer.
//!
//! 🔖 `IoFidelity::Lossy`: a picture, not the problem — there is no png import.

use crate::standards::v1::subsets::any::io::exchange::serialized_picture;
use crate::Grid2dSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};

pub const PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

/// 🖼️ The png picture route.
pub struct Grid2dIntoPng;

impl Serializer<Grid2dSnapshot> for Grid2dIntoPng {
    const INTO: Dialect = PNG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Grid2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
        serialized_picture(from, "png")
    }
}
