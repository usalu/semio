//! 🧱 PDF page editor base layer: model, geometry, content operators and shared measurements.

use semio_s_artifact_stdio_pdf_mut_family_8::standards::v1_7::subsets::base::schema::mutations::{
    insert_object::InsertObject, set_font::SetFont, set_object_value::SetObjectValue, PdfMutation,
};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfProgram, ObjRef, PdfDictEntry, PdfFont, PdfLineCap, PdfLineJoin, PdfFontKind, PdfFormXObject, PdfMatrix, PdfObject, PdfOp, PdfPage, PdfShadingKind, PdfTextArrayItem, PdfTextString, PdfToUnicode, PdfToUnicodeMapping, PDF_IDENTITY_MATRIX};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_plugin::Fault;
use semio_ui_locale::Locale;
use semio_s_artifact_stdio_pdf_editor_document::*;
use serde_json::{json, Value};

#[path = "../../../🧱️model/🦀️.rs"]
mod model;
pub use self::model::*;

#[path = "../../../🗣️labels/🦀️.rs"]
mod labels;
pub use self::labels::*;

#[path = "../../../🧅️layers/🦀️.rs"]
mod layers;
pub use self::layers::*;

#[path = "../../../🧮️content-ops/🦀️.rs"]
mod content_ops;
pub use self::content_ops::*;

#[path = "../../../🔤️metrics/🦀️.rs"]
mod metrics;
pub use self::metrics::*;

#[path = "../../../🧭️geometry/🦀️.rs"]
mod geometry;
pub use self::geometry::*;

#[path = "../../../🧰️arguments/🦀️.rs"]
mod arguments;
pub use self::arguments::*;

#[path = "../../../📝️form-widgets/🦀️.rs"]
mod form_widgets;
pub use self::form_widgets::*;
#[path = "../../../🖌️graphics/🦀️.rs"]
mod graphics;
pub use self::graphics::*;
