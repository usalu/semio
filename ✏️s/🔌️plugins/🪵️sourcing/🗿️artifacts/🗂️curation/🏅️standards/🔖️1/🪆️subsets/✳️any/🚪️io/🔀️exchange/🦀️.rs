//! 🔀️ One file in or out of the curation: the format is its extension, and every format is read into and written from the same [`CurationTables`].

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{csv, json, tsv, xlsx};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
use crate::standards::v1::subsets::any::io::tables::{curated_table, stock_table, CurationTables, TableIssue, CURATION_EXPORT_STDIO_KINDS, CURATION_IMPORT_STDIO_KINDS};
use crate::CurationSnapshot;
use pack::snapshot::ArtifactDsl;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, document_archive_member, encode_document_archive};

/// 📤️ The formats the curation is written in, by file extension.
pub fn export_formats() -> Vec<&'static str> {
    CURATION_EXPORT_STDIO_KINDS.iter().filter_map(|kind| kind.strip_prefix("stdio.")).collect()
}

/// 📎️ The file extensions an import accepts.
pub fn import_extensions() -> Vec<String> {
    CURATION_IMPORT_STDIO_KINDS.iter().filter_map(|kind| kind.strip_prefix("stdio.")).map(|format| format!(".{format}")).collect()
}

/// 📄️ One written file and what its format could not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub issues: Vec<TableIssue>,
}

fn refused(message: impl std::fmt::Display) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message.to_string())
}

/// 📤️ `document` as a `format` file.
pub fn export_file(document: &CurationSnapshot, format: &str) -> Result<ExportedFile, ValueError> {
    let (mime, bytes, issues) = match format {
        "csv" => {
            let (text, issues) = csv::v_rfc4180::any::serialize(document);
            ("text/csv", text.into_bytes(), issues)
        }
        "tsv" => {
            let (text, issues) = tsv::iana::any::serialize(document);
            ("text/tab-separated-values", text.into_bytes(), issues)
        }
        "xlsx" => {
            let (bytes, issues) = xlsx::v_ecma_376::any::serialize_raw_bytes(document)?;
            ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", bytes, issues)
        }
        "json" => ("application/json", json::v_rfc8259::any::serialize_bytes(document).map_err(refused)?, Vec::new()),
        "txt" => ("text/plain", document.print_dsl().into_bytes(), Vec::new()),
        "zip" => ("application/zip", encode_document_archive(document).map_err(refused)?, Vec::new()),
        other => return Err(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("the curation has no \"{other}\" export"))),
    };
    Ok(ExportedFile { name: format!("curation.{format}"), mime, bytes, issues })
}

fn document_tables(document: &CurationSnapshot) -> CurationTables {
    CurationTables { curated: curated_table(document), stock: Some(stock_table(document).0), issues: Vec::new() }
}

fn text(bytes: &[u8]) -> Result<&str, ValueError> {
    std::str::from_utf8(bytes).map_err(refused)
}

/// 📥️ The tables of the file `name` holding `bytes`.
pub fn read_file(name: &str, bytes: &[u8]) -> Result<CurationTables, ValueError> {
    let format = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    Ok(match format.as_str() {
        "csv" => import::csv::v_rfc4180::any::tables(text(bytes)?),
        "tsv" => import::tsv::iana::any::tables(text(bytes)?),
        "xlsx" => import::xlsx::v_ecma_376::any::tables(bytes)?,
        "json" => document_tables(&import::json::v_rfc8259::any::deserialize_bytes(bytes).map_err(refused)?),
        "txt" => document_tables(&CurationSnapshot::parse_dsl(text(bytes)?).map_err(refused)?),
        "zip" => {
            let archive = decode_zip(bytes).map_err(refused)?;
            let member = document_archive_member::<CurationSnapshot>();
            let entry = archive.entries.iter().find(|entry| entry.name == member).ok_or_else(|| refused(format!("the archive has no {member} member")))?;
            document_tables(&CurationSnapshot::parse_dsl(text(&entry.data)?).map_err(refused)?)
        }
        other => return Err(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("the curation does not import \"{other}\" files"))),
    })
}
