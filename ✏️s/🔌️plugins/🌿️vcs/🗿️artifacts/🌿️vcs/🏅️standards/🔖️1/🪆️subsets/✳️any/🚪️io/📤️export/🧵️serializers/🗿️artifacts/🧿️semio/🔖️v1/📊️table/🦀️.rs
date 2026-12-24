//! 🌿️ vcs -> semio table: the snapshot as a one-row table of `VCS_RECORD_COLUMNS`, the same shape csv and xlsx carry.

use crate::standards::v1::subsets::any::io::{vcs_record, vcs_warning, VCS_RECORD_COLUMNS};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot, STDIO_SEMIOTABLE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;

pub const TABLE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("table") };

pub struct VcsIntoTable;

impl Serializer<VcsSnapshot> for VcsIntoTable {
    const INTO: Dialect = TABLE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &VcsSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let kind = |name: &str| if name == "counter" { SemioTableCellKind::Int } else { SemioTableCellKind::Str };
        let columns = VCS_RECORD_COLUMNS.iter().map(|name| SemioTableColumn { name: (*name).into(), kind: kind(name) }).collect();
        let cells = VCS_RECORD_COLUMNS.iter().zip(vcs_record(from)).map(|(name, text)| if *name == "counter" { SemioValue::Int { lexeme: text } } else { SemioValue::Str { value: text } }).collect();
        let table = SemioTableSnapshot { schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(), columns, rows: vec![SemioTableRow { cells }] };
        let split = from.tags.iter().any(|tag| tag.contains(';')) || matches!(from.tags.as_slice(), [only] if only.is_empty());
        let diagnostics = if split { vec![vcs_warning("vcs.table.tags", "the tags cell joins with `;`, so these tags do not read back")] } else { Vec::new() };
        Ok(IoOutcome { value: IoPayload::Binary(<SemioTableSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&table)), diagnostics })
    }
}
