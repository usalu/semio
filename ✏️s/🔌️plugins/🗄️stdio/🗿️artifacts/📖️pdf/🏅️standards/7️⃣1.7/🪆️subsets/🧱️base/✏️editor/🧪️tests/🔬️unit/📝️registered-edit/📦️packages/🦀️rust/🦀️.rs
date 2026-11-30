//! 📝️ PDF 1.7 editor registered edits, fonts, images and real-world round trips against both reference readers.

#[cfg(test)]
extern crate semio_os_kernel as store;

#[cfg(test)]
pub(crate) use semio_s_artifact_stdio_pdf_pdf_snapshot_value_tests::standards;

#[cfg(test)]
#[path = "."]
mod editor {
    pub(crate) use semio_s_artifact_stdio_pdf_pdf_snapshot_value_tests::editor::*;

    #[path = "../../🦀️.rs"]
    mod registered_edit_tests;
}
