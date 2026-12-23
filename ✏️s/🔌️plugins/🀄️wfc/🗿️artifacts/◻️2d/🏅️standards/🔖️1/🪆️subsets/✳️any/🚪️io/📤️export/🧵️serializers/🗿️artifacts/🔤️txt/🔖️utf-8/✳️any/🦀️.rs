//! 📤️ txt export via framework `io_mechanism::serialize_dsl_txt` (UTF-8 DSL carrier).

use crate::Wfc2dSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{serialize_dsl_txt, ArchiveChildren, IoRunControl, Serializer};

pub const TXT_DIALECT: Dialect = semio_framework::io_schema::CARRIER_TEXT;

/// 📤️ The txt route.
pub struct Wfc2dIntoTxt;

impl Serializer<Wfc2dSnapshot> for Wfc2dIntoTxt {
    const INTO: Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &Wfc2dSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        serialize_dsl_txt(from)
    }
}
