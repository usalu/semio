//! 📥️ txt import via framework `io_mechanism::deserialize_dsl_txt` (UTF-8 DSL carrier).

use crate::Wfc2dSnapshot;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{deserialize_dsl_txt, Deserializer, IoRunControl};

pub const TXT_DIALECT: Dialect = semio_framework::io_schema::CARRIER_TEXT;

/// 📥️ The txt route.
pub struct TxtIntoWfc2d;

impl Deserializer<Wfc2dSnapshot> for TxtIntoWfc2d {
    const FROM: Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<Wfc2dSnapshot> {
        deserialize_dsl_txt(payload)
    }
}
