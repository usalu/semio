//! 🧾️ The one-record table csv, tsv and xlsx carry: a header naming [`VCS_RECORD_COLUMNS`] and one value row, merged into a document by column name.

use crate::VcsSnapshot;
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use std::fmt;

/// 🧾️ The column names of the record — every field of the snapshot, `tags` joined with `;`.
pub const VCS_RECORD_COLUMNS: [&str; 6] = ["schema", "title", "counter", "notes", "status", "tags"];

/// 🧾️ The snapshot as the values of [`VCS_RECORD_COLUMNS`], in order.
pub fn vcs_record(from: &VcsSnapshot) -> [String; 6] {
    [from.schema.clone(), from.title.clone(), from.counter.to_string(), from.notes.clone(), from.status.clone(), from.tags.join(";")]
}

/// 📤️ The header and value row of an export, with what a `;`-joined tag list cannot keep apart.
pub fn vcs_table(from: &VcsSnapshot) -> (Vec<Vec<String>>, Vec<VcsTableIssue>) {
    let issues = from.tags.iter().filter(|tag| tag.contains(';')).map(|tag| VcsTableIssue::SemicolonInTag { tag: tag.clone() }).collect();
    (vec![VCS_RECORD_COLUMNS.map(String::from).to_vec(), vcs_record(from).to_vec()], issues)
}

/// 🚩️ One thing a table could not carry or an import could not use; `row` is the spreadsheet row, the header being row 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VcsTableIssue {
    UnknownColumn { column: String },
    DuplicateColumn { column: String },
    NoValueRow,
    IgnoredRow { row: usize },
    InvalidCounter { row: usize, value: String },
    FixedSchema { value: String },
    DuplicateTag { tag: String },
    SemicolonInTag { tag: String },
    ControlCharacter { column: String },
}

impl VcsTableIssue {
    /// 🪪️ The stable diagnostic code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownColumn { .. } => "vcs.table.unknown-column",
            Self::DuplicateColumn { .. } => "vcs.table.duplicate-column",
            Self::NoValueRow => "vcs.table.no-value-row",
            Self::IgnoredRow { .. } => "vcs.table.ignored-row",
            Self::InvalidCounter { .. } => "vcs.table.invalid-counter",
            Self::FixedSchema { .. } => "vcs.table.fixed-schema",
            Self::DuplicateTag { .. } => "vcs.table.duplicate-tag",
            Self::SemicolonInTag { .. } => "vcs.table.semicolon-in-tag",
            Self::ControlCharacter { .. } => "vcs.table.control-character",
        }
    }

    /// 🔢️ The spreadsheet row the issue names, when it names one.
    pub fn row(&self) -> Option<usize> {
        match self {
            Self::IgnoredRow { row } | Self::InvalidCounter { row, .. } => Some(*row),
            _ => None,
        }
    }
}

impl fmt::Display for VcsTableIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownColumn { column } => write!(f, "unknown column `{column}` was ignored"),
            Self::DuplicateColumn { column } => write!(f, "column `{column}` appears twice; the first one counts"),
            Self::NoValueRow => write!(f, "the table has no value row"),
            Self::IgnoredRow { row } => write!(f, "row {row} was ignored: a vcs document is one row"),
            Self::InvalidCounter { row, value } => write!(f, "row {row}: counter `{value}` is not a whole number and was kept"),
            Self::FixedSchema { value } => write!(f, "the schema `{value}` cannot be changed and was kept"),
            Self::DuplicateTag { tag } => write!(f, "tag `{tag}` appears twice and was taken once"),
            Self::SemicolonInTag { tag } => write!(f, "tag `{tag}` contains `;` and reads back as several tags"),
            Self::ControlCharacter { column } => write!(f, "column `{column}` held tabs or line breaks, written as spaces"),
        }
    }
}

/// 🩺️ The issue as the warning an io hop carries; the span's line is the spreadsheet row.
pub fn vcs_table_diagnostic(issue: &VcsTableIssue) -> Diagnostic {
    let row = issue.row().and_then(|row| u32::try_from(row).ok()).unwrap_or(1);
    Diagnostic { code: FaultCode::new(issue.code()), severity: Severity::Warning, span: TextSpan::at(row, 1), message: issue.to_string(), expected: None, scope: FaultScope::default() }
}

/// 🚫️ A table naming none of the record's columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoKnownColumn;

impl fmt::Display for NoKnownColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the table names none of the columns {}", VCS_RECORD_COLUMNS.join(", "))
    }
}

/// 🧹️ A document read from outside, held to what mutations can reach: the schema stays and each tag counts once.
pub fn conform_vcs_import(current: &VcsSnapshot, mut next: VcsSnapshot) -> (VcsSnapshot, Vec<VcsTableIssue>) {
    let mut issues = Vec::new();
    if next.schema != current.schema {
        issues.push(VcsTableIssue::FixedSchema { value: std::mem::replace(&mut next.schema, current.schema.clone()) });
    }
    let mut tags: Vec<String> = Vec::with_capacity(next.tags.len());
    for tag in std::mem::take(&mut next.tags) {
        if tags.contains(&tag) {
            issues.push(VcsTableIssue::DuplicateTag { tag });
        } else {
            tags.push(tag);
        }
    }
    next.tags = tags;
    (next, issues)
}

/// 📥️ Merges a table (`rows[i]` is spreadsheet row `i + 1`) into `current`: columns are matched by name, absent ones keep their value.
pub fn merge_vcs_table(current: &VcsSnapshot, rows: &[Vec<String>]) -> Result<(VcsSnapshot, Vec<VcsTableIssue>), NoKnownColumn> {
    let header = rows.first().map(Vec::as_slice).unwrap_or_default();
    let mut columns: [Option<usize>; 6] = [None; 6];
    let mut issues = Vec::new();
    for (at, name) in header.iter().enumerate().filter(|(_, name)| !name.is_empty()) {
        match VCS_RECORD_COLUMNS.iter().position(|column| column == name) {
            None => issues.push(VcsTableIssue::UnknownColumn { column: name.clone() }),
            Some(field) if columns[field].is_some() => issues.push(VcsTableIssue::DuplicateColumn { column: name.clone() }),
            Some(field) => columns[field] = Some(at),
        }
    }
    if columns.iter().all(Option::is_none) {
        return Err(NoKnownColumn);
    }
    let mut values = rows.iter().enumerate().skip(1).filter(|(_, row)| row.iter().any(|cell| !cell.is_empty()));
    let Some((index, row)) = values.next() else {
        issues.push(VcsTableIssue::NoValueRow);
        return Ok((current.clone(), issues));
    };
    let cell = |field: usize| columns[field].map(|at| row.get(at).cloned().unwrap_or_default());
    let mut next = current.clone();
    next.schema = cell(0).unwrap_or(next.schema);
    next.title = cell(1).unwrap_or(next.title);
    if let Some(value) = cell(2) {
        match value.trim().parse() {
            Ok(counter) => next.counter = counter,
            Err(_) => issues.push(VcsTableIssue::InvalidCounter { row: index + 1, value }),
        }
    }
    next.notes = cell(3).unwrap_or(next.notes);
    next.status = cell(4).unwrap_or(next.status);
    if let Some(value) = cell(5) {
        next.tags = value.split(';').filter(|tag| !tag.is_empty()).map(String::from).collect();
    }
    issues.extend(values.map(|(index, _)| VcsTableIssue::IgnoredRow { row: index + 1 }));
    Ok((next, issues))
}
