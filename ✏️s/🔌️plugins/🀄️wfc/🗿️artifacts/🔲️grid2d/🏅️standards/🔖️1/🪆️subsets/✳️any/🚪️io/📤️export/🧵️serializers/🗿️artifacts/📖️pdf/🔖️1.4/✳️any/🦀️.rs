//! 📤️ grid2d → pdf: the board's picture (`io::exchange`) written by the `s.stdio.semio` drawing writer.
//!
//! 🔖 `IoFidelity::Lossy`: a picture, not the problem — there is no pdf import.

use crate::standards::v1::subsets::any::io::exchange::serialized_picture;
use crate::Grid2dSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};

pub const PDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId::ANY };

/// 🖼️ The pdf picture route.
pub struct Grid2dIntoPdf;

impl Serializer<Grid2dSnapshot> for Grid2dIntoPdf {
    const INTO: Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Grid2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
        serialized_picture(from, "pdf")
    }
}
