//! 📄️ `shell-docs` component structs: `DocumentState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

#[path = "native-session-witness.rs"]
mod native_session_witness;
pub use native_session_witness::{NativeSessionRegistry,NativeSessionWitness};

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

#[cfg(not(target_arch = "wasm32"))]
fn staged_pane_scope_matches(expected: [&str; 5], actual: [&str; 5], expected_instance: u32, actual_instance: u32, witness: bool, receipt: bool, lease: bool) -> bool {
    expected == actual && expected_instance == actual_instance && witness && receipt && lease
}

#[cfg(not(target_arch = "wasm32"))]
fn staged_pane_surface_matches(qualified: &str, instance: u32, surface: &str) -> bool {
    let Some((prefix, suffix)) = qualified.split_once(':') else { return false; };
    suffix == surface && (prefix == "0" || !prefix.starts_with('0'))
        && prefix.bytes().all(|byte| byte.is_ascii_digit())
        && prefix.parse::<u32>() == Ok(instance)
}

/// 📝️ A staged pane owns its original inspected lease and revocable mounted actor witness.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeStagedPane {
    plugin: String,
    instance: u32,
    app: String,
    window: String,
    mount: String,
    surface: String,
    witness: semio_renderer_wgpu_program_bridge::NativeWindowWitness,
    receipt: semio_renderer_wgpu_program_bridge::NativeStagedPublicationReceipt,
    document: UiDocumentLease,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeStagedPane {
    /// 🎫️ Binds an inspected publication to its original logical mount and actor.
    pub fn new(plugin: String, instance: u32, app: String, window: String, mount: String, surface: String, witness: semio_renderer_wgpu_program_bridge::NativeWindowWitness, receipt: semio_renderer_wgpu_program_bridge::NativeStagedPublicationReceipt, document: UiDocumentLease) -> Result<Self, (semio_renderer_wgpu_program_bridge::NativeStagedPublicationReceipt, UiDocumentLease)> {
        let body = receipt.body();
        let valid = !mount.is_empty()
            && !surface.is_empty()
            && witness.matches(&plugin, instance, &app, &window)
            && receipt.matches_window(&witness)
            && document.root_identity() == Some(body.owner)
            && document.header().is_ok_and(|header| staged_pane_surface_matches(header.surface.0.as_str(), instance, &surface) && header.generation == body.generation && header.revision == body.revision && header.root == body.root);
        if !valid { return Err((receipt, document)); }
        Ok(Self { plugin, instance, app, window, mount, surface, witness, receipt, document })
    }

    /// 🔎️ Rechecks the mounted owner and exact lease before lending it to a pane walk.
    pub fn matches(&self, plugin: &str, instance: u32, app: &str, window: &str, mount: &str, surface: &str) -> bool {
        let body = self.receipt.body();
        staged_pane_scope_matches(
            [&self.plugin, &self.app, &self.window, &self.mount, &self.surface],
            [plugin, app, window, mount, surface], self.instance, instance,
            self.witness.matches(plugin, instance, app, window),
            self.receipt.matches_window(&self.witness),
            self.document.root_identity() == Some(body.owner)
                && self.document.header().is_ok_and(|header| staged_pane_surface_matches(header.surface.0.as_str(), instance, &surface) && header.generation == body.generation && header.revision == body.revision && header.root == body.root),
        )
    }

    /// 🪟️ Names the distinct instance-qualified retained engine surface.
    pub fn engine_surface(&self) -> String { format!("{}:{}", self.instance, self.surface) }

    /// 📍️ Names the logical surface captured by the original publication.
    pub fn surface(&self) -> &str { &self.surface }

    /// 🛂️ Rechecks this publication against its original live window and lease.
    pub fn scope_live(&self) -> bool { self.matches(&self.plugin, self.instance, &self.app, &self.window, &self.mount, &self.surface) }

    /// 📍️ Names the mounted window incarnation captured by the publication.
    pub fn mount(&self) -> &str { &self.mount }

    /// 🧾️ Returns the inspected display receipt without lending authority to commit.
    pub fn body(&self) -> semio_renderer_wgpu_program_bridge::NativeStagedBody { self.receipt.body() }

    /// 📄️ Borrows the inspected document without creating another lease alias.
    pub fn document(&self) -> &UiDocumentLease { &self.document }

    /// ♻️ Returns the original proof and owner for their paid retirement.
    pub fn into_parts(self) -> (semio_renderer_wgpu_program_bridge::NativeStagedPublicationReceipt, UiDocumentLease) { (self.receipt, self.document) }
}

pub struct DocumentState {
    pub draw_roster_documents: [Option<DrawRosterDocumentScope>; UI_DOCUMENT_LEASE_SLOTS],
    pub session: Option<ActiveSession>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_window_registry: semio_renderer_wgpu_program_bridge::NativeWindowRegistry,
    pub native_session_registry: NativeSessionRegistry,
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
    #[cfg(not(target_arch = "wasm32"))]
    pub native_staged_panes: HashMap<String, NativeStagedPane>,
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
    /// 📥️ Installs a staged publication only after the previous owner was retired.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn try_install_native_staged_pane(&mut self, pane: NativeStagedPane) -> Result<(), NativeStagedPane> {
        use std::collections::hash_map::Entry;
        match self.native_staged_panes.entry(pane.window.clone()) {
            Entry::Vacant(slot) => { slot.insert(pane); Ok(()) }
            Entry::Occupied(_) => Err(pane),
        }
    }

    /// 🎫️ Lends only the exact current mount's original staged publication.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn take_native_staged_pane(&mut self, plugin: &str, instance: u32, app: &str, window: &str, mount: &str, surface: &str) -> Option<NativeStagedPane> {
        if !self.native_staged_panes.get(window)?.matches(plugin, instance, app, window, mount, surface) { return None; }
        self.native_staged_panes.remove(window)
    }

    /// 📤️ Restores a lent owner only if no newer publication occupies its slot.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn restore_native_staged_pane(&mut self, pane: NativeStagedPane) -> Result<(), NativeStagedPane> {
        use std::collections::hash_map::Entry;
        match self.native_staged_panes.entry(pane.window.clone()) {
            Entry::Vacant(slot) => { slot.insert(pane); Ok(()) }
            Entry::Occupied(_) => Err(pane),
        }
    }

    /// ♻️ Returns a staged publication's exact owner to its caller for retirement.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn remove_native_staged_pane(&mut self, window: &str) -> Option<NativeStagedPane> {
        self.native_staged_panes.remove(window)
    }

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
        self.native_session_registry.replace_primary(next.is_some());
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
        self.native_session_registry.replace_hosted(next.is_some());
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

    /// 🎫️ Captures the unique current session incarnation without requiring a window.
    pub fn capture_native_session(&self, plugin: &str, instance: u32, app: &str) -> Option<NativeSessionWitness> {
        let matches = |session: &ActiveSession| session.plugin_id == plugin && session.instance_id == instance && session.app.id == app;
        let primary = self.session.as_ref().is_some_and(matches);
        let hosted = self.spawned_session.as_ref().is_some_and(matches);
        match (primary, hosted) {
            (true, false) => self.native_session_registry.capture_primary(),
            (false, true) => self.native_session_registry.capture_hosted(),
            _ => None,
        }
    }

    /// 🔎️ Borrows the retained body and checks the exact mounted native window owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn owns_native_window(&self, plugin: &str, instance: u32, app: &str, view: &semio_framework::ViewModel, window: &str) -> bool {
        if !semio_renderer_wgpu_program_bridge::NativeWindowRegistry::accepts_identity(plugin, instance, app, window)
            || !self.window_ui.contains_key(window)
            || !view.window_instances.iter().any(|entry| entry.id == window)
        {
            return false;
        }
        let hosted = self.spawned_session.as_ref().filter(|session| session.view_state.window_instances.iter().any(|entry| entry.id == window));
        hosted.or(self.session.as_ref()).is_some_and(|session| {
            session.plugin_id == plugin && session.instance_id == instance && session.app.id == app
        })
    }

    /// 🎫️ Lends a window scope only for an exact mounted session and retained body.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_window(&self, plugin: &str, instance: u32, app: &str, view: &semio_framework::ViewModel, window: &str) -> Option<semio_renderer_wgpu_program_bridge::NativeWindowWitness> {
        if !self.owns_native_window(plugin, instance, app, view, window) { return None; }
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod staged_pane_tests {
    use super::*;

    #[test]
    fn native_staged_surface_uses_the_canonical_instance_and_full_logical_id() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("staged-pane-surface.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let instance = row[0].as_u64().unwrap() as u32;
            let surface = row[1].as_str().unwrap();
            let qualified = row[2].as_str().unwrap();
            assert_eq!(staged_pane_surface_matches(qualified, instance, surface), row[3].as_bool().unwrap(), "{qualified}");
        }
    }

    #[test]
    fn neutral_scope_vectors_reject_foreign_or_retired_owners() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("staged-pane-scope.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let text = |key| row[key].as_str().unwrap();
            let matches = staged_pane_scope_matches(
                ["plugin-a", "app-a", "window-a", "mount-a", "pane-a"],
                [text("plugin"), text("app"), text("window"), text("mount"), text("surface")],
                17, row["instance"].as_u64().unwrap() as u32,
                row["witness"].as_bool().unwrap(), row["receipt"].as_bool().unwrap(), row["lease"].as_bool().unwrap(),
            );
            assert_eq!(matches, row["admitted"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
