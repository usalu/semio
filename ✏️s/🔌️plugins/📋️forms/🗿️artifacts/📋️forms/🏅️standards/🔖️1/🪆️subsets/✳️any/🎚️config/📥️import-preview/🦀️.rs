//! 📥️ The preview of a picked import file the form configuration holds between the pick and the decision: the import
//! command writes it, the document panel shows it.

use semio_framework_value_derive::{FromValue, ToValue};

/// ❌️ Why a file was refused and where: a spreadsheet row or text line, a column, or a document path.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct ImportProblem {
    pub code: String,
    pub line: u32,
    pub column: u32,
    pub path: String,
}

impl ImportProblem {
    pub fn new(code: &str) -> Self {
        Self { code: code.to_string(), ..Default::default() }
    }
    pub fn at(code: &str, line: u32, column: u32) -> Self {
        Self { line, column, ..Self::new(code) }
    }
    pub fn path(code: &str, path: impl Into<String>) -> Self {
        Self { path: path.into(), ..Self::new(code) }
    }
}

/// 🔍️ What applying an import changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct ImportSummary {
    pub title: bool,
    pub settings: bool,
    pub pages_added: u32,
    pub pages_removed: u32,
    pub questions_added: u32,
    pub questions_removed: u32,
    pub questions_changed: u32,
    pub responses_added: u32,
    pub responses_present: u32,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

impl ImportSummary {
    pub fn changes_nothing(&self) -> bool {
        !self.title && !self.settings && self.pages_added + self.pages_removed + self.questions_added + self.questions_removed + self.questions_changed + self.responses_added == 0
    }
}

/// 🗃️ The preview the form configuration holds between the pick and the decision.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct ImportPreview {
    pub name: String,
    pub digest: String,
    pub problem: Option<ImportProblem>,
    pub summary: Option<ImportSummary>,
}
