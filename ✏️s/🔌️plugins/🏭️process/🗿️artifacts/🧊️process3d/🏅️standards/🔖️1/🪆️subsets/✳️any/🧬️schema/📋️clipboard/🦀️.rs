//! 📋️ Shared process-step clipboard format for read-only viewers and editors.

use crate::{snapshot::ProcessStep, PROCESS3D_CLIPBOARD_SCHEMA};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment};

/// 🎨️ The media type accepted by process-step paste.
pub fn media_type() -> semio_plugin::MediaType {
    semio_plugin::MediaType { class: semio_plugin::MediaClass::Computation, form: semio_plugin::MediaForm::Procedure }
}

/// 📋️ Serializes an ordered, nonempty sequence without changing its steps.
pub fn copy_fragment(steps: &[ProcessStep]) -> Result<ClipboardFragment, ClipboardError> {
    if steps.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    Ok(ClipboardFragment { schema: PROCESS3D_CLIPBOARD_SCHEMA.into(), media_type: media_type(), dsl_text: semio_framework_pack_json::to_json_string(steps), pack_bytes: None, source_app: "process3d".into(), label: format!("{} steps", steps.len()) })
}
