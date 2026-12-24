//! 🌿️ vcs <- semio table: a table whose columns name `VCS_RECORD_COLUMNS`; its first row becomes the snapshot.

use crate::standards::v1::subsets::any::io::{vcs_from_record, vcs_refused, vcs_warning, VCS_RECORD_COLUMNS};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

pub const TABLE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("table") };

pub struct TableIntoVcs;

impl Deserializer<VcsSnapshot> for TableIntoVcs {
    const FROM: Dialect = TABLE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<VcsSnapshot> {
        let IoPayload::Binary(bytes) = payload else {
            return Err(vcs_refused("expected a binary semio table payload"));
        };
        let table = <SemioTableSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| vcs_refused(error.to_string()))?;
        let row = table.rows.first().ok_or_else(|| vcs_refused("the table has no row"))?;
        let header: Vec<String> = table.columns.iter().map(|column| column.name.clone()).collect();
        let values = header.iter().zip(&row.cells).map(|(name, cell)| match cell {
            SemioValue::Str { value } => Ok(value.clone()),
            SemioValue::Int { lexeme } => Ok(lexeme.clone()),
            _ if !VCS_RECORD_COLUMNS.contains(&name.as_str()) => Ok(String::new()),
            _ => Err(vcs_refused(format!("the `{name}` cell is neither text nor an integer"))),
        }).collect::<Result<Vec<_>, _>>()?;
        let snapshot = vcs_from_record(&header, &values).map_err(vcs_refused)?;
        let mut diagnostics = Vec::new();
        if table.rows.len() > 1 {
            diagnostics.push(vcs_warning("vcs.table.rows", "only the first row becomes the record; the other rows were dropped"));
        }
        if header.iter().any(|name| !VCS_RECORD_COLUMNS.contains(&name.as_str())) {
            diagnostics.push(vcs_warning("vcs.table.columns", "columns that are not record fields were dropped"));
        }
        Ok(IoOutcome { value: snapshot, diagnostics })
    }
}
