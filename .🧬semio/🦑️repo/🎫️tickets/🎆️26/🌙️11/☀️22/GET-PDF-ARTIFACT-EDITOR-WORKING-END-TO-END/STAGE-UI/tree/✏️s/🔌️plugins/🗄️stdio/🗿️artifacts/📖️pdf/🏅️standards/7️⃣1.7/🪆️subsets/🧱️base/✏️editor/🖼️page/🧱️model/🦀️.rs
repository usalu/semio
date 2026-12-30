//! 🧱️ PDF page editor model: window and body ids, the page action table, the object kinds and the page edit value.

use super::*;

//#region 🧱️Model
pub const WINDOW_KIND_ID: &str = "pdf.page";
pub const BODY_KEY: &str = "pdf.page";
pub const INSPECTOR_WINDOW_KIND_ID: &str = "pdf.object";
pub const INSPECTOR_BODY_KEY: &str = "pdf.object";

pub const OBJECT_DOMAIN: &str = "objects";

const PAGE_ACTIONS: &[&str] = &[
    "find",
    "print",
    "bring-to-front",
    "send-to-back",
    "bring-forward",
    "send-backward",
    "duplicate-selection",
    "set-replacement",
    "text-selection",
    "presence-pointer",
    "presence-pointer-leave",
    "presence-caret",
    "presence-caret-clear",
    "edit-text",
    "commit-text-edit",
    "cancel-text-edit",
    "nudge-left",
    "nudge-right",
    "nudge-up",
    "nudge-down",
    "nudge-left-far",
    "nudge-right-far",
    "nudge-up-far",
    "nudge-down-far",
    "zoom-in",
    "zoom-out",
    "fit-page",
    "fit-width",
    "actual-size",
    "go-to-page",
    "previous-page",
    "next-page",
    "set-query",
    "continue-find",
    "toggle-match-case",
    "next-hit",
    "previous-hit", "set-placement", "cancel-placement", "delete-selection", "show-page-range",
    "set-entry",
    "create-annotation",
    "fill-form-field",
    "replace-page",
    "replace-page-pick",
    "merge-document",
    "edit-outline",
    "edit-pages",
    "attachment",
    "toggle-layer",
    "check-signatures",
    "go-to-target",
    "merge-pick",
    "show-comparison",
    "go-to-change",
    "set-comment-offset",
    "compare-pick",
    "compare-document",
    "set-alt-text",
    "font-pick",
    "embed-font",
    "extract-pages",
    "remove-signatures",
    "create-form-field",
    "protect-document",
    "remove-protection",
    "export-document",
    "optimise-copy",
    "print-document",
    "apply-redactions",
    "remove-hidden-information",
    "set-text",
    "crop-pages",
    "stamp-pages",
    "remove-stamps",
    "set-tool-option",
    "draw-ink",
    "crop-tool",
    "apply-crop",
    "reset-crop",
    "apply-stamp",
    "remove-page-stamps",
    "toggle-shortcuts",
    "toggle-spread",
    "toggle-cover",
    "toggle-presentation",
    "move",
    "resize",
    "delete",
    "set-fill",
    "set-stroke",
    "insert-text",
    "insert-rectangle",
    "insert-line",
    "insert-ellipse",
    "arrange-objects",
    "save-image",
    "set-text-style",
    "set-text-block",
    "replace-match",
    "replace-all",
    "insert-image",
    "insert-page",
    "remove-page",
    "move-page",
    "set-page-size",
    "set-info",
    "set-annotation",
    "set-image",
    "set-font",
    "set-font-size",
    "set-outline",
    "set-page-rotation",
    "set-page-box",
    "set-page-user-unit",
    "set-language",
    "set-page-layout",
    "set-page-mode",
    "set-optional-content",
    "set-embedded-file",
    "remove-embedded-file",
    "set-named-destination",
    "remove-named-destination",
    "set-page-label",
    "set-mark-info",
    "set-metadata",
    "set-viewer-preferences",
    "set-encryption",
    "set-output-intent",
    "set-form-field",
    "set-open-action",
    "set-document-id",
    "set-font-reference",
    "set-graphics-state",
    "set-pattern",
    "set-color-space",
    "set-properties",
    "set-font-metrics",
    "set-image-mask",
    "set-form-content",
    "set-page-transition",
    "set-catalog-entry",
    "set-trailer-entry",
    "set-annotation-appearance",
    "set-glyph",
    "set-indirect-object",
    "set-mesh-reference",
    "set-info-field",
    "set-page-extra",
    "set-annotation-style",
    "set-annotation-border",
    "set-annotation-markup",
    "set-form-settings",
    "set-extra-entry",
    "set-annotation-kind",
    "set-field-data",
    "set-resource-detail",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "canvasDoubleClick",
    "transform-objects",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Text,
    Vector,
    Image,
    Form,
    Shading,
    Annotation,
}

impl ObjectKind {
    pub fn letter(self) -> char {
        match self {
            Self::Text => 't',
            Self::Vector => 'v',
            Self::Image => 'i',
            Self::Form => 'f',
            Self::Shading => 's',
            Self::Annotation => 'a',
        }
    }
}

/// 🎯 One paintable, addressable detail on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct PageObject {
    pub id: String,
    pub page: usize,
    pub kind: ObjectKind,
    pub start: usize,
    pub end: usize,
    pub ctm: PdfMatrix,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub text: String,
    pub font: String,
    pub font_size: f64,
    pub text_placement: Option<Box<TextPlacement>>,
    pub fill: [f64; 3],
    pub stroke: [f64; 3],
    pub line_width: f64,
    pub vector_stroke: VectorStroke,
    pub path: Vec<VectorSegment>,
    pub clip_quads: std::sync::Arc<Vec<ClipQuad>>,
    pub clip_paths: std::sync::Arc<Vec<PathClip>>,
    pub text_transform: PdfMatrix,
    pub quad: [(f64, f64); 4],
    pub form_graphics: Option<Graphics>,
    pub transparency: Transparency,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextPlacement {
    pub matrix: PdfMatrix,
    pub line: PdfMatrix,
    pub next_origin: (f64, f64),
    pub rise: f64,
    pub render_mode: u32,
    pub horizontal_scale: f64,
    pub char_spacing: f64,
    pub word_spacing: f64,
}

pub use semio_s_artifact_stdio_pdf_page_coordinates::{ClipQuad, VectorSegment, VectorStroke};

/// ✏️ One end-user edit, already checked against the action's required arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfPageEdit {
    pub action: String,
    pub payload: String,
}

/// 🏷️ Stable action id for the command log.
pub fn static_action(action: &str) -> &'static str {
    PAGE_ACTIONS.iter().copied().find(|candidate| *candidate == action).unwrap_or("page-edit")
}

/// 🧭 Whether `action` is a page-editor command rather than snapshot details or `set-page`.
pub fn is_page_action(action: &str) -> bool {
    PAGE_ACTIONS.contains(&action)
}
//#endregion 🧱️Model
