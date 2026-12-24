//! 🗂️ The formats the export offers, one row of each leaf in menu order.

pub use crate::export::serializers::artifacts::dwg::v_ac1018::any::DWG_EXPORT;
pub use crate::export::serializers::artifacts::dxf::v_r12::any::DXF_EXPORT;
pub use crate::export::serializers::artifacts::json::v_rfc8259::any::JSON_EXPORT;
pub use crate::export::serializers::artifacts::pdf::v1_4::any::PDF_EXPORT;
pub use crate::export::serializers::artifacts::png::v1_2::any::PNG_EXPORT;
pub use crate::export::serializers::artifacts::svg::v1_1::any::SVG_EXPORT;
pub use crate::export::serializers::artifacts::txt::v_utf_8::any::TXT_EXPORT;
pub use crate::export::writer::{bilingual_line, DrawingWriter, ExportFormat, ExportSource, ExportedFile, Notice, Noticed, WriterStep};

/// 🗂️ The offered formats in menu order.
pub const EXPORT_FORMATS: &[ExportFormat] = &[SVG_EXPORT, PDF_EXPORT, PNG_EXPORT, DXF_EXPORT, DWG_EXPORT, JSON_EXPORT, TXT_EXPORT];
