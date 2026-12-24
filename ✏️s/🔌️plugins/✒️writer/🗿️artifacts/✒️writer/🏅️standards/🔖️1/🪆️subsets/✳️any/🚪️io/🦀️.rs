//! 🚪️ IO s.writer (1/✳️any) — the declaration tree owns this table (design.md §2/§3). Every foreign
//! leaf below is a real `Serializer<WriterSnapshot>`/`Deserializer<WriterSnapshot>` registered via
//! `serializer_entry`/`deserializer_entry`; the native codec lives unsplit under `📸️snapshot/`,
//! `🔺️diff/`, `🧬️mutations/`, `💡️inferences/` (design.md §1 CORRECTION).

use crate::{WriterMutation, WriterSnapshot, WRITER_DIALECT, WRITER_DOCUMENT_SCHEMA};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};

//#region 🔖️Io
pub fn io() -> IoDeclaration {
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: None, binary: None },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: None, binary: None },
            inferences: None,
            codec: store::bare_artifact_codec::<WriterSnapshot, WriterMutation>(WRITER_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}

pub fn entries() -> &'static [IoEntry] {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            vec![
                deserializer_entry::<WriterSnapshot, import::txt::v_utf_8::any::TxtIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::txt::v_utf_8::any::WriterIntoTxt>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::json::v_rfc8259::any::JsonIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::json::v_rfc8259::any::WriterIntoJson>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::md::v_commonmark::any::MdIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::md::v_commonmark::any::WriterIntoMd>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::pdf::v1_7::any::PdfIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::pdf::v1_7::any::WriterIntoPdf>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::docx::v_ecma_376::any::DocxIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::docx::v_ecma_376::any::WriterIntoDocx>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::semio::v1::document::SemioDocumentIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::semio::v1::document::WriterIntoSemioDocument>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::semio::v1::text::SemioTextIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::semio::v1::text::WriterIntoSemioText>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::html::v_5::any::HtmlIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::html::v_5::any::WriterIntoHtml>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::semio::v1::document::SemioDocumentIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::semio::v1::document::WriterIntoSemioDocument>(WRITER_DIALECT),
                deserializer_entry::<WriterSnapshot, import::semio::v1::text::SemioTextIntoWriter>(WRITER_DIALECT),
                serializer_entry::<WriterSnapshot, export::semio::v1::text::WriterIntoSemioText>(WRITER_DIALECT),
            ]
        })
        .as_slice()
}
/// 📥️ The stdio kinds a writer document is read from.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::WRITER_IMPORT_STDIO_KINDS
}

/// 📤️ The stdio kinds a writer document is written to.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::WRITER_EXPORT_STDIO_KINDS
}
//#endregion 🔖️Io

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;


