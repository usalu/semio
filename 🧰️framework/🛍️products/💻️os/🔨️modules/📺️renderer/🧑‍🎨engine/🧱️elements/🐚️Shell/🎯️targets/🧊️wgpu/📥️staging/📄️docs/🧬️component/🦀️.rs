//! 📄️ `shell-docs` component structs: `DocumentState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

#[path = "📋️paste-text.rs"]
mod paste_text;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📋️native-clipboard/🦀️.rs"]
mod native_clipboard;
#[cfg(not(target_arch = "wasm32"))]
pub use native_clipboard::NativeWorkspaceClipboard;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📋️workspace-paste.rs"]
mod workspace_paste;
#[cfg(not(target_arch = "wasm32"))]
pub use workspace_paste::WorkspacePasteRequest;

/// 📄️ `DocumentState`: the active session, per-window documents, spawned apps and document identities.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `docs`.
pub struct DocumentState {
    pub session: Option<ActiveSession>,
    pub workspace_clipboard: Option<semio_framework::kernel::ClipboardFragment>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_clipboard: NativeWorkspaceClipboard,
    #[cfg(not(target_arch = "wasm32"))]
    pub workspace_paste: Option<WorkspacePasteRequest>,
    pub window_ui: HashMap<String, UiDocumentLease>,
    pub panel_documents: HashMap<String, UiDocumentLease>,
    pub spawned_ui: Option<UiDocumentLease>,
    pub spawned_session: Option<ActiveSession>,
    pub app_document_identities: semio_renderer_wgpu_media_slots::DocumentIdentityRegistry,
    pub closing_documents: ShellDocumentRetirementRegistry,
    /// 🎬️ Each live window instance's projected Actions pane document — see
    /// `//#region 🎬️WindowActionsAndSearchPanes`.
    pub window_actions_documents: HashMap<String, UiDocumentLease>,
    /// 🔎️ Each live window instance's projected Search pane document — the same region's twin.
    pub window_search_documents: HashMap<String, UiDocumentLease>,
    /// 🔀️ Each live World window instance's retained Projection tree — the bottom-right Pane body.
    pub window_projection_documents: HashMap<String, UiDocumentLease>,
    /// 📏️ Each live window instance's projected Measures overlay document — see `//#region 📏️WindowMeasures`.
    pub window_measures_documents: HashMap<String, UiDocumentLease>,
    /// 🏷️ The active program's published `labels` section, React's `windowUi.appLabelsOverlay`: the navbar example select reads its example labels from it.
    pub app_labels_overlay: semio_framework::manifest::AppLabelsOverlay,
}

impl DocumentState {
    /// 📋️ Resolves the Paste fragment while preserving the original invocation and its placement.
    pub fn bind_workspace_paste(&self, invocation: &mut semio_framework::manifest::CommandInvocation) -> Result<(), &'static str> {
        use semio_framework_value::{DslValue, ToValue};
        if invocation.address.command_id != "paste" { return Ok(()); }
        let platform_text = invocation.arguments.remove("systemText");
        if invocation.arguments.contains_key("fragment") { return Ok(()); }
        let retained = self.workspace_clipboard.as_ref();
        let fragment = match platform_text {
            None => retained.map(ToValue::to_value),
            Some(DslValue::String(text)) if text.is_empty() => retained.map(ToValue::to_value),
            Some(DslValue::String(text)) => {
                if text.len() > semio_framework::kernel::CLIPBOARD_TEXT_MAX_BYTES {
                    return Err("clipboard.external-text-limit");
                }
                if let Some(retained) = retained.filter(|fragment| paste_text::same_clipboard_text(&fragment.dsl_text, &text)) {
                    Some(retained.to_value())
                } else {
                    Some(DslValue::object([
                        ("schema".into(), DslValue::String("text.plain".into())),
                        ("mediaType".into(), semio_framework::MediaType {
                            class: semio_framework::MediaClass::Text,
                            form: semio_framework::MediaForm::Document,
                        }.to_value()),
                        ("dslText".into(), DslValue::String(text)),
                        ("sourceApp".into(), DslValue::String("system-clipboard".into())),
                        ("label".into(), DslValue::String(String::new())),
                    ]))
                }
            }
            Some(_) => return Err("clipboard.external-text-invalid"),
        };
        if let Some(fragment) = fragment {
            invocation.arguments.insert("fragment".into(), fragment);
        }
        Ok(())
    }
}
