//! 📥️ `id,label,x,y` rows as graph nodes.

use crate::exchange;
use semio_s_artifact_stdio_csv::CsvSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

pub struct CsvIntoEquation;

impl Deserializer<EquationSnapshot> for CsvIntoEquation {
    const FROM: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let bytes = leaf::binary("CsvIntoEquation", payload)?;
        let csv = <CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| leaf::refusal("CsvIntoEquation", error))?;
        exchange::from_csv(&csv).map(leaf::imported).map_err(|error| leaf::refusal("CsvIntoEquation", error))
    }
}
