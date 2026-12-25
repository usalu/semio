//! 🏅️ Standard root of `s.nest.nest2d`: the artifact kind the document belongs to.

use crate::schema::snapshot::NEST_2D_DOCUMENT_SCHEMA;
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

/// 🏷️ The media types of the native codec.
pub const NEST_2D_MIMES: &[&str] = &["application/vnd.semio.nest2d+json"];
/// 🏷️ The file extensions of the native codec.
pub const NEST_2D_EXTENSIONS: &[&str] = &["nest2d"];

/// 🗿️ The `2d.nest2d` artifact kind.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "2d.nest2d".into(),
        label: semio_ui_locale::LocalizedLabel::native("2D nesting", "2D-Verschachtelung"),
        source_format: NEST_2D_DOCUMENT_SCHEMA.into(),
        component_kind: "nest2d".into(),
        dimension: "2d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Design },
        schema: NEST_2D_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: crate::io::export_stdio_kinds().iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: crate::io::import_stdio_kinds().iter().map(|kind| (*kind).into()).collect(),
    }
}
