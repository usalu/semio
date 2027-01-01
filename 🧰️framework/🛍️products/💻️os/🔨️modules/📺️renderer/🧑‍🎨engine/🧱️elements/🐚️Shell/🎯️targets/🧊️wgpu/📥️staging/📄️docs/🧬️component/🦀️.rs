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
#[derive(Clone, Copy)]
pub struct DrawRosterDocumentScope { epoch:u64, generation:u64, revision:u64, instance:u32, component:[u8;32] }
impl DrawRosterDocumentScope {
    fn matches(self,epoch:u64,generation:u64,revision:u64,instance:u32,component:Option<[u8;32]>)->bool { self.epoch==epoch&&self.generation==generation&&self.revision==revision&&self.instance==instance&&Some(self.component)==component }
}

pub struct DocumentState {
    pub draw_roster_documents: [Option<DrawRosterDocumentScope>; UI_DOCUMENT_LEASE_SLOTS],
    pub session: Option<ActiveSession>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_window_registry: semio_renderer_wgpu_program_bridge::NativeWindowRegistry,
    pub workspace_clipboard: Option<semio_framework::kernel::ClipboardFragment>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_clipboard: NativeWorkspaceClipboard,
    #[cfg(not(target_arch = "wasm32"))]
    pub workspace_paste: Option<WorkspacePasteRequest>,
    pub window_ui: HashMap<String, UiDocumentLease>,
    pub panel_documents: HashMap<String, UiDocumentLease>,
    pub spawned_session: Option<ActiveSession>,
    pub tool_generations: HashMap<(String, String, u32), u64>,
    pub interaction_selections: HashMap<(String, String, u32), HashMap<String, semio_framework::DomainSelection>>,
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
    /// 🛑️ Revokes detached reads before a mounted session or window is replaced.
    pub fn revoke_native_window_scopes(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.native_window_registry.revoke();
    }

    /// 🛑️ Revokes the witnesses of one program whose mounted layout is changing.
    pub fn revoke_native_window_scopes_for(&self, session: &ActiveSession) {
        #[cfg(not(target_arch = "wasm32"))]
        self.native_window_registry.revoke_program(&session.plugin_id, session.instance_id, &session.app.id);
        #[cfg(target_arch = "wasm32")]
        let _ = session;
    }

    /// 🪟️ Revokes the primary app’s layout witnesses while keeping hosted witnesses live.
    pub fn revoke_primary_native_window_scopes(&self) {
        if let Some(session) = self.session.as_ref() {
            self.revoke_native_window_scopes_for(session);
        }
    }

    /// 🛑️ Revokes scopes issued to a retired logical window.
    pub fn revoke_native_window_scope(&self, window: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        self.native_window_registry.revoke_window(window);
        #[cfg(target_arch = "wasm32")]
        let _ = window;
    }

    /// 🔄️ Replaces the primary session and revokes a displaced owner.
    pub fn replace_session(&mut self, next: Option<ActiveSession>) -> Option<ActiveSession> {
        if let Some(old) = self.session.as_ref().filter(|old| next.as_ref().is_none_or(|new| old.plugin_id != new.plugin_id || old.instance_id != new.instance_id || old.app.id != new.app.id)) {
            let key = Self::session_owner_key(old);
            self.tool_generations.remove(&key);
            self.interaction_selections.remove(&key);
            self.revoke_native_window_scopes_for(old);
        }
        core::mem::replace(&mut self.session, next)
    }

    /// 🔄️ Replaces the spawned session and revokes a displaced owner.
    pub fn replace_spawned_session(&mut self, next: Option<ActiveSession>) -> Option<ActiveSession> {
        if let Some(old) = self.spawned_session.as_ref().filter(|old| next.as_ref().is_none_or(|new| old.plugin_id != new.plugin_id || old.instance_id != new.instance_id || old.app.id != new.app.id)) {
            let key = Self::session_owner_key(old);
            self.tool_generations.remove(&key);
            self.interaction_selections.remove(&key);
            self.revoke_native_window_scopes_for(old);
        }
        core::mem::replace(&mut self.spawned_session, next)
    }

    /// 🪟️ Takes the current window body before replacing or retiring it.
    pub fn replace_window_body(&mut self, window: String, document: Option<UiDocumentLease>) -> Option<UiDocumentLease> {
        match document { Some(document) => self.window_ui.insert(window, document), None => self.window_ui.remove(&window) }
    }

    /// 🎫️ Lends a window scope only for an exact mounted session and retained body.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_window(&self, plugin: &str, instance: u32, app: &str, view: &semio_framework::ViewModel, window: &str) -> Option<semio_renderer_wgpu_program_bridge::NativeWindowWitness> {
        if !view.window_instances.iter().any(|entry| entry.id == window) { return None; }
        let hosted = self.spawned_session.as_ref().filter(|session| session.view_state.window_instances.iter().any(|entry| entry.id == window));
        let primary = hosted.is_none() && self.session.as_ref().is_some_and(|session| session.plugin_id == plugin && session.instance_id == instance && session.app.id == app);
        let spawned = hosted.is_some_and(|session| session.plugin_id == plugin && session.instance_id == instance && session.app.id == app);
        if !self.window_ui.contains_key(window) || !(primary || spawned) { return None; }
        self.native_window_registry.issue(plugin, instance, app, window)
    }

    /// 🪪️ Records host-proven provenance on the exact retained document allocation.
    pub fn record_draw_roster_document(&mut self, document:&UiDocumentLease, surface:&str, instance:u32, component:Option<[u8;32]>) {
        let Some((slot,epoch))=document.slot_epoch() else{return};
        let scope=component.and_then(|component|{let header=document.header().ok()?;if instance==0||header.surface.0.as_str()!=surface{return None}Some(DrawRosterDocumentScope{epoch,generation:header.generation,revision:header.revision.0,instance,component})});
        if let Some(target)=self.draw_roster_documents.get_mut(slot){*target=scope;}
    }
    /// 🔎️ Rechecks the original lease, revision, app instance and currently pinned component.
    pub fn has_draw_roster_document(&self, document:&UiDocumentLease, instance:u32, component:Option<[u8;32]>)->bool {
        let Some((slot,epoch))=document.slot_epoch() else{return false};let Some(scope)=self.draw_roster_documents.get(slot).copied().flatten() else{return false};let Ok(header)=document.header() else{return false};
        scope.matches(epoch,header.generation,header.revision.0,instance,component)
    }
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

#[cfg(test)]
mod roster_document_scope_tests {
    use super::*;
    #[test]
    fn authority_is_bound_to_original_lease_revision_instance_and_component() {
        let scope=DrawRosterDocumentScope{epoch:3,generation:4,revision:5,instance:6,component:[7;32]};
        assert!(scope.matches(3,4,5,6,Some([7;32])));
        assert!(!scope.matches(4,4,5,6,Some([7;32])));assert!(!scope.matches(3,5,5,6,Some([7;32])));
        assert!(!scope.matches(3,4,6,6,Some([7;32])));assert!(!scope.matches(3,4,5,7,Some([7;32])));
        assert!(!scope.matches(3,4,5,6,None));assert!(!scope.matches(3,4,5,6,Some([8;32])));
    }
}
