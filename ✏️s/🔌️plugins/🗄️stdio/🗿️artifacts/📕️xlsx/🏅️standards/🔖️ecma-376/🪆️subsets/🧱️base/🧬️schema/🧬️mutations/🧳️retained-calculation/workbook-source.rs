//! 📚 Binds shared original workbook selection to the canonical XLSX part type.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
pub use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{StoreWorkbookSource, WorkbookProjectionReceipt};
pub(crate) use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{project_store_field, projection_quote};

pub type WorkbookPart<'a> =
    semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::WorkbookPart<'a, XlsxXmlPart>;
