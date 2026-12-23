//! 📋️ forms <- tsv — a definition or responses table (`tables::merge_grids` into an empty form); what the file cannot carry is reported as
//! warnings (`IoFidelity::Lossy`).
use crate::standards::v1::subsets::any::io::tables;
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

pub const TSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

pub struct TsvIntoForms;

impl Deserializer<FormsSnapshot> for TsvIntoForms {
    const FROM: Dialect = TSV_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<FormsSnapshot> {
        let invalid = |message: String| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
        let IoPayload::Binary(bytes) = payload else {
            return Err(invalid("TsvIntoForms: expected a binary tsv payload".to_string()));
        };
        let table = <semio_s_artifact_stdio_tsv::TsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(error.to_string()))?;
        let rows = table.records;
        tables::imported_snapshot(tables::merge_grids(&FormsSnapshot::default(), &[(String::new(), rows)]))
    }
}
