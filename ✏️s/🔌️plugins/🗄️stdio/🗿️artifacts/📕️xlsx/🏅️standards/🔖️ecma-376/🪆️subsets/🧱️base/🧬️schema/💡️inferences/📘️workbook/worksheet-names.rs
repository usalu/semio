//! 🏷️ Worksheet names accepted by authored XLSX operations.

use super::{WorksheetTitleCursor, WorksheetTitleStep};

/// 🚦 Why a proposed worksheet name was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetNameError {
    Invalid,
    Duplicate,
}

impl std::fmt::Display for WorksheetNameError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Invalid => "worksheet name is invalid",
            Self::Duplicate => "worksheet name already exists",
        })
    }
}

/// 🔎 Validates the title against the other worksheet names in the same workbook.
pub fn validate_worksheet_name<'a>(name: &str, peers: impl IntoIterator<Item = &'a str>) -> Result<(), WorksheetNameError> {
    if WorksheetTitleCursor::default().advance(name, usize::MAX).1 != WorksheetTitleStep::Valid {
        return Err(WorksheetNameError::Invalid);
    }
    let folded = name.to_lowercase();
    if peers.into_iter().any(|other| other.to_lowercase() == folded) {
        return Err(WorksheetNameError::Duplicate);
    }
    Ok(())
}
