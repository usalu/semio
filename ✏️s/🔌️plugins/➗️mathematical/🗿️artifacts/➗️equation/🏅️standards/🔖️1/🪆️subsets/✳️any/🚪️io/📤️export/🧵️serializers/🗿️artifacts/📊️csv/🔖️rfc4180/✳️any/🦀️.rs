//! 📤️ The graph nodes as `id,label,x,y` rows.

use crate::exchange;
use semio_framework::io_schema::IoOutcome;
use semio_s_artifact_stdio_csv::CsvSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::{equation_carrier_snapshot, EquationSnapshot};

pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId::ANY };

pub struct EquationIntoCsv;

impl Serializer<EquationSnapshot> for EquationIntoCsv {
    const INTO: Dialect = CSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (table, losses) = exchange::to_csv(&equation_carrier_snapshot(from));
        Ok(IoOutcome { value: IoPayload::Binary(<CsvSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&table)), diagnostics: leaf::diagnostics(&losses) })
    }
}
