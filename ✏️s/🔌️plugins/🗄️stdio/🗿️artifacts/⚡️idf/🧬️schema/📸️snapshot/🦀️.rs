//! 📸️ The EnergyPlus input document as positional objects with their comments.
use semio_framework_value_derive::{FromValue, ToValue};

/// 🏷️ The document schema identity of an IDF snapshot.
pub const DOCUMENT_SCHEMA: &str = "stdio.idf";

/// 🔡️ One positional token with the comments that surround it.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdfField {
    pub value: String,
    pub leading_comments: Vec<String>,
    pub comment: Option<String>,
}

/// 🧱️ One object: its class name followed by its fields in authored order.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdfObject {
    pub class: IdfField,
    pub fields: Vec<IdfField>,
}

/// 📸️ The whole input file.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdfSnapshot {
    pub schema: String,
    pub objects: Vec<IdfObject>,
    pub trailing_comments: Vec<String>,
}

impl Default for IdfSnapshot {
    fn default() -> Self {
        Self { schema: DOCUMENT_SCHEMA.into(), objects: Vec::new(), trailing_comments: Vec::new() }
    }
}
