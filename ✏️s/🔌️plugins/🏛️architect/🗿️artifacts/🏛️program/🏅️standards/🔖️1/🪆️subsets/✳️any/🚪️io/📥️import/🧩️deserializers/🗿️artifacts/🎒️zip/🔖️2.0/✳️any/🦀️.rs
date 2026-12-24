//! 🎒️ program ← zip — the inverse of the sibling export: one `<table>.json` array of rows per program table.
use crate::standards::v1::subsets::any::io::tables::{import_records, TableImport, TableRecord};
use crate::standards::v1::subsets::any::schema::kernel::PluginError;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_zip::ZipSnapshot;

pub fn register() {}

/// 📥️ The composition route: the file imported into an empty program.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<ProgramSnapshot, semio_framework_diagnostic::TextError> {
    import(&ProgramSnapshot::default(), bytes).map(|import| import.snapshot).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("program←zip: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub fn import(program: &ProgramSnapshot, bytes: &[u8]) -> Result<TableImport, PluginError> {
    let archive = if bytes.starts_with(&store::semio_format::BINARY_MAGIC) {
        <ZipSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| PluginError::Csv(error.to_string()))?
    } else {
        semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::decode_zip(bytes).map_err(|error| PluginError::Csv(error.into_value_error().to_string()))?
    };
    let mut records = Vec::new();
    for entry in &archive.entries {
        let Some(table) = entry.name.strip_suffix(".json") else { return Err(PluginError::Csv(format!("unexpected archive entry: {}", entry.name))) };
        let rows = std::str::from_utf8(&entry.data).ok().and_then(|text| semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok());
        let Some(rows) = rows.as_ref().and_then(DslValue::as_array) else { return Err(PluginError::Csv(format!("{} is not a JSON array", entry.name))) };
        records.extend(rows.iter().enumerate().map(|(index, value)| TableRecord { table: table.to_string(), row: index + 1, value: value.clone() }));
    }
    if records.is_empty() {
        return Err(PluginError::Csv("the archive holds no program table".into()));
    }
    Ok(import_records(program, records))
}
