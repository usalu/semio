//! 🔀️ Real files in and out of a vcs document: the bytes of each format of `VCS_EXPORT_STDIO_KINDS`, composed from the stdio codecs.

use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{csv::v_rfc4180::any::csv_text, json::v_rfc8259::any::serialize_bytes, tsv::v_iana::any::tsv_text, xlsx::v_ecma_376::any::xlsx_workbook};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{csv::v_rfc4180::any::csv_rows, json::v_rfc8259::any::deserialize_bytes, tsv::v_iana::any::tsv_rows, xlsx::v_ecma_376::any::xlsx_rows};
use crate::standards::v1::subsets::any::io::table::{conform_vcs_import, merge_vcs_table, vcs_table, VcsTableIssue};
use crate::VcsSnapshot;
use pack::snapshot::ArtifactDsl;
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, document_archive_member, encode_document_archive};
use std::fmt;

/// 📎️ The file extensions a vcs document is exported to and imported from.
pub const VCS_FILE_EXTENSIONS: [&str; 6] = ["csv", "tsv", "xlsx", "json", "txt", "zip"];

/// 📄️ One exported file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VcsFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

/// 🚫️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VcsFileError {
    UnknownFormat(String),
    Unreadable(String),
    NoKnownColumn,
}

impl fmt::Display for VcsFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFormat(format) => write!(f, "unknown vcs file format `{format}`"),
            Self::Unreadable(detail) => write!(f, "the file cannot be read: {detail}"),
            Self::NoKnownColumn => fmt::Display::fmt(&crate::standards::v1::subsets::any::io::table::NoKnownColumn, f),
        }
    }
}

fn unreadable(error: impl fmt::Display) -> VcsFileError {
    VcsFileError::Unreadable(error.to_string())
}

/// 📤️ The document as one file of `format`, with what that format cannot hold.
pub fn export_vcs_file(snapshot: &VcsSnapshot, format: &str) -> Result<(VcsFile, Vec<VcsTableIssue>), VcsFileError> {
    let (rows, mut issues) = vcs_table(snapshot);
    let (mime, bytes) = match format {
        "csv" => ("text/csv", csv_text(&rows).into_bytes()),
        "tsv" => {
            let (text, replaced) = tsv_text(&rows);
            issues.extend(replaced);
            ("text/tab-separated-values", text.into_bytes())
        }
        "xlsx" => ("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", encode_xlsx(&xlsx_workbook(rows)).map_err(unreadable)?),
        "json" => ("application/json", serialize_bytes(snapshot).map_err(unreadable)?),
        "txt" => ("text/plain", snapshot.print_dsl().into_bytes()),
        "zip" => ("application/zip", encode_document_archive(snapshot).map_err(unreadable)?),
        other => return Err(VcsFileError::UnknownFormat(other.into())),
    };
    if !matches!(format, "csv" | "tsv" | "xlsx") {
        issues.clear();
    }
    Ok((VcsFile { name: format!("vcs.{format}"), mime, bytes }, issues))
}

/// 📥️ The document that results from importing the file `name` into `current`, with what could not be used.
pub fn import_vcs_file(current: &VcsSnapshot, name: &str, bytes: &[u8]) -> Result<(VcsSnapshot, Vec<VcsTableIssue>), VcsFileError> {
    let format = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    let text = || std::str::from_utf8(bytes).map(|text| text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(unreadable);
    let table = |rows: Vec<Vec<String>>| -> Result<(VcsSnapshot, Vec<VcsTableIssue>), VcsFileError> {
        let (next, mut issues) = merge_vcs_table(current, &rows).map_err(|_| VcsFileError::NoKnownColumn)?;
        let (next, conformed) = conform_vcs_import(current, next);
        issues.extend(conformed);
        Ok((next, issues))
    };
    let whole = |next: VcsSnapshot| Ok(conform_vcs_import(current, next));
    match format.as_str() {
        "csv" => table(csv_rows(text()?)),
        "tsv" => table(tsv_rows(text()?)),
        "xlsx" => table(xlsx_rows(&decode_xlsx(bytes).map_err(unreadable)?).map_err(unreadable)?),
        "json" => whole(deserialize_bytes(bytes).map_err(unreadable)?),
        "txt" => whole(VcsSnapshot::parse_dsl(text()?).map_err(unreadable)?),
        "zip" => {
            let archive = decode_zip(bytes).map_err(unreadable)?;
            let member = document_archive_member::<VcsSnapshot>();
            let entry = archive.entries.iter().find(|entry| entry.name == member).ok_or_else(|| unreadable(format!("the archive has no {member} member")))?;
            whole(VcsSnapshot::parse_dsl(std::str::from_utf8(&entry.data).map_err(unreadable)?).map_err(unreadable)?)
        }
        _ => Err(VcsFileError::UnknownFormat(format)),
    }
}
