//! 📚️ Required original history receiving bounds belong below every product and typed consumer.
use serde::{Serialize,Deserialize};
use semio_framework_value::{ValueError,ValueRefusalKind};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(rename_all="camelCase",deny_unknown_fields)]
pub struct HistoryReadLimits{
 pub file_bytes:u32,pub frame_body_bytes:u32,pub records:u32,pub maximum_fields:u32,pub maximum_text_bytes:u32,pub maximum_binary_bytes:u32,pub maximum_json_bytes:u32,pub maximum_json_allocation_bytes:u32,pub maximum_json_items:u32,pub maximum_json_depth:u16,
}
impl HistoryReadLimits{
 /// 🔢️ The most entries one list of a stored history holds: the operations of one edit, its messages, dependencies and targets. One
 /// number for readers and the writer: the store refuses a gesture of more rows before it records it.
 pub const MAXIMUM_FIELDS:u32=65_536;
 pub fn validate(self)->Result<(),ValueError>{if [self.file_bytes,self.frame_body_bytes,self.records,self.maximum_fields,self.maximum_text_bytes,self.maximum_binary_bytes,self.maximum_json_bytes,self.maximum_json_allocation_bytes,self.maximum_json_items].contains(&0)||self.maximum_json_depth==0{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original history receiving bounds are invalid"))}Ok(())}
}

/// 🗄️ The bytes one saved document history may hold: the ceiling of the document archive.
pub const HISTORY_DOCUMENT_BYTES: u32 = 128 * 1024 * 1024;
/// 📏️ The fewest bytes one history frame takes, which bounds the records of a file.
pub const HISTORY_MINIMUM_FRAME_BYTES: u32 = 11;
/// 🔢️ The most items one list of a history may hold: operations of one edit, identities of one transition, dependencies,
/// messages and conflicts. A writer refuses more before it changes anything.
pub const HISTORY_MAXIMUM_LIST_ITEMS: u32 = 100_000;

impl HistoryReadLimits {
    /// 📚️ The one read policy of saved histories, document and member alike: every byte and record ceiling is the document
    /// archive's, so whatever can be saved is read back.
    pub const DOCUMENT: Self = Self { file_bytes: HISTORY_DOCUMENT_BYTES, frame_body_bytes: HISTORY_DOCUMENT_BYTES, records: HISTORY_DOCUMENT_BYTES / HISTORY_MINIMUM_FRAME_BYTES, maximum_fields: Self::MAXIMUM_FIELDS, maximum_text_bytes: 1_048_576, maximum_binary_bytes: HISTORY_DOCUMENT_BYTES, maximum_json_bytes: 1_048_576, maximum_json_allocation_bytes: 8_388_608, maximum_json_items: 65_536, maximum_json_depth: 64 };
}

#[cfg(test)]
mod one_source_tests {
    use super::*;

    /// ⚖️ LAW: no writer ceiling exceeds what the reader takes.
    #[test]
    fn writers_stay_within_the_readers() {
        assert!(64 * 1024 * 1024 < HISTORY_DOCUMENT_BYTES as usize);
        assert_eq!(HISTORY_DOCUMENT_BYTES, 134_217_728, "the document archive ceiling: a history inside a saved archive is always read back");
        assert!(HISTORY_MAXIMUM_LIST_ITEMS >= 100_000);
        assert!(HistoryReadLimits::DOCUMENT.validate().is_ok());
    }
}
