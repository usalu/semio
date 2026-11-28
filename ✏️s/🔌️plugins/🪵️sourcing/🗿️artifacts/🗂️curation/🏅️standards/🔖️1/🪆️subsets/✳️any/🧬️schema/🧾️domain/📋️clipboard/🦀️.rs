//! 📋️ The sourcing clipboard packet both surfaces share: the viewer's `copy` and the editor's `copy`/`cut` author it from the selected stock kinds, the editor's `paste` decodes it. The copied kinds travel as `(objectId, count)` pairs.

use crate::{CuratedItem, CurationSnapshot};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment};
use semio_plugin::{MediaClass, MediaForm, MediaType};

pub const SOURCING_CLIPBOARD_SCHEMA: &str = "sourcing.clipboard.v1";
pub const SOURCING_CLIPBOARD_MAX_ITEMS: usize = 4096;
pub const SOURCING_CLIPBOARD_MAX_ID_BYTES: usize = 256;

/// 🧺️ The clipboard packet: one pair per copied kind.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourcingClipboard {
    pub schema: String,
    pub items: Vec<CuratedItem>,
}

pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::Kit, form: MediaForm::Kit }
}

/// 📋️ The selected kinds in stock order, each with its curated count — a selected kind that is not curated yet stands for one unit. `source_app` names the surface that copied.
pub fn copy_fragment(document: &CurationSnapshot, selected_ids: &[String], source_app: &str) -> Result<ClipboardFragment, ClipboardError> {
    let items: Vec<CuratedItem> = document
        .stock_extra
        .iter()
        .filter(|kind| selected_ids.contains(&kind.id))
        .map(|kind| CuratedItem { object_id: kind.id.clone(), count: super::curated_count(document, &kind.id).max(1) })
        .collect();
    if items.is_empty() {
        return Err(ClipboardError::EmptySelection);
    }
    let label = format!("{} kinds / Arten", items.len());
    let text = semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&SourcingClipboard { schema: SOURCING_CLIPBOARD_SCHEMA.into(), items }));
    Ok(ClipboardFragment { schema: SOURCING_CLIPBOARD_SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: None, source_app: source_app.into(), label })
}
