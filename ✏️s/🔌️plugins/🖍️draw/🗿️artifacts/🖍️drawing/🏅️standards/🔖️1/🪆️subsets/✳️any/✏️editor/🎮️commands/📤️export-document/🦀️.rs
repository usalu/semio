//! 📤️ Declares owned PNG, SVG, PDF, DXF, DWG, TXT and JSON downloads through the retained export command route.

use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, MediaClass, MediaForm, MediaType, NoConfig, NoConfigMutation};
use semio_plugin::kernel::ClipboardFragment;

/// 📄️ The default when the palette dispatches the verb without arguments.
pub const DEFAULT_EXPORT_FORMAT: &str = "pdf";

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-document")]
pub struct ExportDocument {
    pub format: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub transparent: Option<bool>,
    /// 🔍️ PNG pixels per artboard unit, used for every side that names no pixel count.
    pub scale: Option<f64>,
    /// ✂️ PNG, SVG and PDF contain only the selected layers, cropped to their extent.
    pub selection: Option<bool>,
    /// 📋️ SVG or PNG goes to the system clipboard instead of a download: the selected layers, or the whole drawing without a selection.
    pub clipboard: Option<bool>,
}
impl Default for ExportDocument{fn default()->Self{Self{format:DEFAULT_EXPORT_FORMAT.into(),width:None,height:None,transparent:None,scale:None,selection:None,clipboard:None}}}

/// 📋️ The clipboard fragment of rendered bytes: SVG markup as plain text every application reads, PNG as a raster image.
pub fn clipboard_fragment(format: &str, bytes: Vec<u8>) -> Result<ClipboardFragment, Fault> {
    let refused = |message: &str| semio_s_artifact_draw_drawing_model::drawing_fault(message);
    let (schema, media_type, dsl_text, pack_bytes) = match format {
        "svg" => ("text.plain", MediaType { class: MediaClass::Text, form: MediaForm::Document }, String::from_utf8(bytes).map_err(|_| Fault::new(FaultOrigin::App, FaultCode::new("drawing.internal.invariant"), "Drawing SVG is not UTF-8"))?, None),
        "png" => ("drawing.image.v1", MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, String::new(), Some(bytes)),
        _ => return Err(Fault::from("drawing.export.clipboard-format")),
    };
    Ok(ClipboardFragment { schema: schema.into(), media_type, dsl_text, pack_bytes, source_app: semio_s_artifact_draw_drawing_editor_interaction::DRAWING_PLAY_CONTROLLER_ID.into(), label: format.to_ascii_uppercase() })
}

pub const EXPORT_STEM_BYTES: usize = 256;

/// 📎️ Writes the bounded ASCII filename stem into the caller's original buffer.
pub fn export_stem_in<'a>(document: &DrawingSnapshot, buffer: &'a mut [u8; EXPORT_STEM_BYTES]) -> &'a str {
    let source = if document.id.chars().take(EXPORT_STEM_BYTES).all(char::is_whitespace) { document.title.as_ref() } else { Some(&document.id) };
    let mut length = 0;
    for ch in source.into_iter().flat_map(|text| text.chars().take(EXPORT_STEM_BYTES)) {
        buffer[length] = if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') { ch as u8 } else { b'-' };
        length += 1;
    }
    let stem = std::str::from_utf8(&buffer[..length]).unwrap().trim_matches(['-', '.']);
    if stem.is_empty() { "drawing" } else { stem }
}

/// 🏷️ Returns an owned filename stem for callers without an original output buffer.
pub fn export_stem(document: &DrawingSnapshot) -> String {
    export_stem_in(document, &mut [0; EXPORT_STEM_BYTES]).into()
}

pub fn handle(
    _payload: &ExportDocument,
    _doc: &ArtifactView<'_, DrawingSnapshot>,
    _cfg: &ConfigView<'_, NoConfig>,
    _session: &mut semio_s_artifact_draw_drawing_editor_tool::DrawingSession,
) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    Err(Fault::new(FaultOrigin::App,FaultCode::new("drawing.export.owned-route-required"),"Drawing export requires its registered owned command factory"))
}
