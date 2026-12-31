//! 🪟️ Layout and window actions: layouts, display windows and conflict resolution. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_input::PendingRowControlFocus;

/// 🔊️ Notice code of a focused or opened window announcement.
pub const WINDOW_FOCUS_ANNOUNCED_CODE: &str = "shell.window-focus.announced";

/// 🔊️ Notice code of a refused window focus.
pub const WINDOW_FOCUS_REFUSED_CODE: &str = "shell.window-focus.refused";

/// 🔊️ Notice code of a refused `fitGraph` (the window presents no live node graph).
pub const NODE_GRAPH_FIT_REFUSED_CODE: &str = "shell.node-graph-fit.refused";

/// 🔊️ Notice code of a refused row control focus (the row holds no cell to type into, or no window presents it).
pub const ROW_CONTROL_FOCUS_REFUSED_CODE: &str = "shell.row-control-focus.refused";


impl<'ctx> ActionsCtx<'ctx> {
    /// 🎯️ Opens or raises a primary window, or raises an already mounted hosted pane, then announces the result and moves keyboard focus.
    pub(super) fn framework_focus_window(&mut self, action: &ActionDescriptor, owner: Option<(&str, u32)>) -> Result<(), String> {
        let is_de = self.prefs.locale_id == "de";
        let Some(window_kind_id) = action.args.as_ref().and_then(|args| args.get(semio_framework::FOCUS_WINDOW_ARG_KIND)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string) else {
            return Err(format!("{} needs the argument {}", semio_framework::FOCUS_WINDOW_ACTION_ID, semio_framework::FOCUS_WINDOW_ARG_KIND));
        };
        let fallback = action.args.as_ref().and_then(|args| args.get(semio_framework::FOCUS_WINDOW_ARG_FALLBACK)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let owned_session = match owner {
            Some(owner) => Some(self.docs.action_session_for_owner(action, self.plugins, Some(owner)).ok_or("window focus owner retired")?),
            None => None,
        };
        let hosted = owned_session.filter(|session| !self.docs.is_primary_session(session));
        let session = hosted.or(self.docs.session.as_ref());
        let kind_name = |kind_id: &str| session.and_then(|session| session.app.window_kinds.iter().find(|kind| kind.id == kind_id)).map_or_else(|| kind_id.to_string(), |kind| kind.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string());
        let device = self.focus_device();
        let target = match hosted {
            Some(session) if session.app.window_kinds.iter().any(|kind| kind.id == window_kind_id) => {
                let declared: Vec<String> = session.app.window_kinds.iter().map(|kind| kind.id.clone()).collect();
                semio_renderer_wgpu_shell_dock::resolve_device_window_kind(Some(&declared), &window_kind_id, fallback.as_deref())
            }
            Some(_) => None,
            None => self.dock.resolve_window_kind_for_device(self.docs, &window_kind_id, fallback.as_deref(), device),
        };
        let Some(target_kind_id) = target else {
            let message = shell_chrome_string("window.focus.unavailable", is_de).replace("{name}", &kind_name(&window_kind_id)).replace("{device}", shell_chrome_string(device.vocab_key(), is_de));
            self.chrome.show_transient_notice(message, semio_framework::Severity::Warning, Some(WINDOW_FOCUS_REFUSED_CODE));
            return Err(format!("window kind {window_kind_id} is not part of the {} layout", device.id()));
        };
        let name = kind_name(&target_kind_id);
        let outcome = if let Some(hosted) = hosted {
            let outcome = self.dock.stage_hosted_window(self.docs, hosted, &target_kind_id)?;
            if let WindowKindFocus::Raised { window_id } = &outcome { self.windows.active_window_id = Some(window_id.clone()); }
            self.settle.owe_refresh(UiDirtyScope::Full);
            self.settle.owe_settle();
            Ok(outcome)
        } else {
            self.dock.focus_window_of_kind(self.docs, &target_kind_id, self.windows, self.settle)
        };
        match outcome {
            Ok(outcome) => {
                self.input.accessibility_focused_control_id = None;
                let key = if matches!(outcome, WindowKindFocus::Opened { .. }) { "window.focus.opened" } else { "window.focus.raised" };
                self.chrome.show_transient_notice(shell_chrome_string(key, is_de).replace("{name}", &name), semio_framework::Severity::Info, Some(WINDOW_FOCUS_ANNOUNCED_CODE));
                Ok(())
            }
            Err(reason) => {
                self.chrome.show_transient_notice(shell_chrome_string("window.focus.refused", is_de).replace("{name}", &name), semio_framework::Severity::Warning, Some(WINDOW_FOCUS_REFUSED_CODE));
                Err(reason)
            }
        }
    }

    /// 📍️ Resolves a page request to its unique mounted pane and checks a captured app owner.
    fn page_window_body(&self, window: &str, owner: Option<&(String, u32)>) -> Option<String> {
        let (session, kind) = self.dock.mounted_window(&self.docs, self.plugins, window)?;
        if owner.is_some_and(|(plugin, instance)| plugin != &session.plugin_id || *instance != session.instance_id) {
            return None;
        }
        Some(kind.body_key.clone())
    }

    /// 📄️ Changes a semantic form page on its live window without invoking a guest action.
    pub(super) fn framework_set_form_page(&mut self, action: &ActionDescriptor, owner: Option<&(String, u32)>) -> Result<(), String> {
        let args = action.args.as_ref().ok_or("form-page.needs-address")?;
        let window_id = args.get("windowId").and_then(semio_framework_value::DslValue::as_str).ok_or("form-page.needs-window")?;
        let page = args.get("page").and_then(semio_framework_value::DslValue::as_f64)
            .filter(|page| page.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(page))
            .ok_or("form-page.out-of-range")?;
        let body = self.page_window_body(window_id, owner).ok_or("form-page.window-unmounted")?;
        self.dock.tree_windows.set_form_page(&body, window_id, page as u32);
        Ok(())
    }

    /// 📨️ Requests a page from the live window body for its exact resource owner and revision.
    pub(super) fn framework_set_window_resource_page(&mut self, action: &ActionDescriptor, action_owner: Option<&(String, u32)>) -> Result<(), String> {
        use ui_contract::window_resource::{WindowResource, WINDOW_RESOURCE_REQUEST_OWNER_ARG};
        let args = action.args.as_ref().ok_or("window-resource-page.needs-address")?;
        let text = |key| args.get(key).and_then(semio_framework_value::DslValue::as_str);
        let window_id = text("windowId").ok_or("window-resource-page.needs-window")?;
        let generation: u64 = text("windowGeneration").and_then(|value| value.parse().ok()).ok_or("window-resource-page.needs-generation")?;
        let owner = text(WINDOW_RESOURCE_REQUEST_OWNER_ARG).ok_or("window-resource-page.needs-owner")?;
        let key = text("resourceKey").ok_or("window-resource-page.needs-resource")?;
        let resource = WindowResource::parse_request_key(key).ok_or("window-resource-page.invalid-resource")?;
        let page = args.get("page").and_then(semio_framework_value::DslValue::as_f64)
            .filter(|page| page.fract() == 0.0 && (0.0..=f64::from(resource.pages())).contains(page))
            .ok_or("window-resource-page.out-of-range")? as u32;
        if !resource.matches_owner(window_id, owner)
            || !semio_renderer_wgpu_ui_engine::retained_document_consumer::ui_document_window_accepts_resource_generation(window_id, generation) {
            return Err("window-resource-page.owner-unmounted".into());
        }
        let body = self.page_window_body(window_id, action_owner).ok_or("window-resource-page.owner-unmounted")?;
        self.dock.tree_windows.set_window_resource_page(&body, window_id, key, page);
        Ok(())
    }

    /// ✏️ Runs [`semio_framework::FOCUS_ROW_CONTROL_ACTION_ID`]: plans the first editable cell of the named tree row with the shared rule ([`semio_framework::plan_row_control_focus`]) and queues it as the pending keyboard focus, which the pointer context applies with the input state in hand. A row nobody presents, or one without an editable cell, is announced politely as a refusal in the interface language and returned as the error. A successful focus is not announced: the focused field announces itself through the accessibility tree.
    pub(super) fn framework_focus_row_control(&mut self, action: &ActionDescriptor, owner: Option<&(String, u32)>) -> Result<(), String> {
        let is_de = self.prefs.locale_id == "de";
        let Some(row_id) = action.args.as_ref().and_then(|args| args.get(semio_framework::FOCUS_ROW_CONTROL_ARG_ROW)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string) else {
            return Err(format!("{} needs the argument {}", semio_framework::FOCUS_ROW_CONTROL_ACTION_ID, semio_framework::FOCUS_ROW_CONTROL_ARG_ROW));
        };
        let window_id = match action.args.as_ref().and_then(|args| args.get("windowId")) {
            Some(value) => Some(value.as_str().ok_or("row-control.window-owner")?),
            None => self.windows.active_window_id.as_deref(),
        };
        if let (Some((plugin, instance)), Some(window)) = (owner, window_id) {
            if self.dock.input_session(self.docs, Some(window), &self.plugins).is_none_or(|session| &session.plugin_id != plugin || session.instance_id != *instance) {
                return Err("row-control.window-owner".into());
            }
        }
        let surface_id = match action.args.as_ref().and_then(|args| args.get("surfaceId")) {
            Some(value) => Some(value.as_str().ok_or("row-control.window-owner")?),
            None => window_id,
        };
        if let Some(surface) = surface_id {
            if window_id != Some(window_pane_owner(surface).unwrap_or(surface)) { return Err("row-control.window-owner".into()); }
        }
        let row = surface_id.and_then(|surface| semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_row_controls(surface, &row_id));
        let chosen = row.as_ref().and_then(|row| {
            let controls: Vec<semio_framework::RowControl<'_>> = row.controls.iter().map(|control| semio_framework::RowControl { id: control.key.as_str(), kind: control.kind.as_str(), disabled: control.disabled }).collect();
            let key = semio_framework::plan_row_control_focus(&controls)?;
            row.controls.iter().find(|control| control.key == key).map(|control| PendingRowControlFocus { window_id: row.window_id.clone(), window_generation: row.window_generation, node_id: control.node_id, node_key: control.key.clone() })
        });
        match chosen {
            Some(target) => {
                self.input.pending_row_control_focus = Some(target);
                Ok(())
            }
            None => {
                self.chrome.show_transient_notice(shell_chrome_string("row.control.refused", is_de).to_string(), semio_framework::Severity::Warning, Some(ROW_CONTROL_FOCUS_REFUSED_CODE));
                Err(format!("row {row_id} holds no editable control"))
            }
        }
    }

    /// 🖱️ ⋯ Runs `openRowContextMenu`: a surface table row's menu trigger asks the shell for the row's context menu at `{x, y}` (window-body-local); the pointer context opens it with the press position in hand.
    pub(super) fn framework_open_row_context_menu(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let number = |key: &str| action.args.as_ref().and_then(|args| args.get(key)).and_then(semio_framework_value::DslValue::as_f64).map(|value| value as f32);
        let (Some(x), Some(y)) = (number("x"), number("y")) else { return Err("openRowContextMenu needs the arguments x and y".into()) };
        self.input.pending_row_menu = Some((x, y));
        Ok(())
    }

    /// 🔲️ Runs [`semio_framework::NODE_GRAPH_FIT_ACTION_ID`]: frames the whole graph of the node-graph surface the action's window (else the focused window) owns and persists the fitted camera as the same `nodeGraphViewport` action a wheel zoom publishes, so the next open honours it; a window with no live graph refuses with a polite localized notice.
    pub(super) async fn framework_fit_node_graph(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let window_id = action.args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str).map(str::to_string).or_else(|| self.windows.active_window_id.clone());
        let target = self.surfaces.node_graph_states.iter().find(|(_, surface)| Some(surface.window_id.as_str()) == window_id.as_deref()).map(|(host_id, surface)| (host_id.clone(), surface.controller_id.clone()));
        let Some((host_id, controller_id)) = target else {
            self.chrome.show_transient_notice(shell_chrome_string("nodeGraph.fitGraph.refused", self.prefs.locale_id == "de").to_string(), semio_framework::Severity::Warning, Some(NODE_GRAPH_FIT_REFUSED_CODE));
            return Err(format!("window {} presents no node graph", window_id.unwrap_or_default()));
        };
        let persist = semio_renderer_wgpu_engine_graph::node_graph::node_graph_fit_action(&host_id, &controller_id).map_err(|fault| format!("fitGraph refused by the action queue: {fault:?}"))?;
        self.settle.owe_settle();
        match persist {
            Some(descriptor) => {
                self.dispatch_action(descriptor).await
            }
            None => {
                Ok(())
            }
        }
    }

    /// 🌳️ Runs [`semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID`] on the node graph of the action's window; a graph with fewer than two selected nodes stays as it is.
    pub(super) async fn framework_tidy_node_graph(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let window_id = action.args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str);
        let target = self.surfaces.node_graph_states.iter().find(|(_, surface)| Some(surface.window_id.as_str()) == window_id).map(|(host_id, surface)| (host_id.clone(), surface.controller_id.clone()));
        let Some(edit) = target.and_then(|(host_id, controller_id)| semio_renderer_wgpu_engine_graph::node_graph::node_graph_tidy_action(&host_id, &controller_id)) else { return Ok(()) };
        self.settle.owe_settle();
        self.dispatch_action(edit).await
    }

    /// 📱️ The device class the shell presents right now: below the mobile breakpoint the one mobile layout, otherwise the user's layout preference (React `selectUiDevice`).
    fn focus_device(&self) -> FocusDevice {
        if self.chrome.mobile_panel_active() {
            FocusDevice::Mobile
        } else if self.chrome.chrome_build.preferences.ui_layout == "tablet" {
            FocusDevice::Tablet
        } else {
            FocusDevice::Desktop
        }
    }

    /// 🧱 Applies the chosen layout.
    pub(super) async fn framework_set_layout(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            self.chrome.chrome_build.preferences.ui_layout = if value == "tablet" { "tablet".to_string() } else { "desktop".to_string() };
            self.note_shell_setting_command("os.setLayout", Some(value)).await?;
            self.as_session().republish_shell_panel_document(FRAMEWORK_SETTINGS_GENERAL_TAB_ID)?;
        }
        Ok(())
    }

    /// 📛 Stores the label under which the current layout is saved.
    pub(super) async fn framework_set_layout_save_label(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            self.dock.layout_save_label = value.to_string();
        }
        Ok(())
    }

    /// 📋 Saves the current layout under the stored label.
    pub(super) async fn framework_save_current_layout(&mut self) -> Result<(), String> {
        let label = self.dock.layout_save_label.trim().to_string();
        if label.is_empty() {
            return Ok(());
        }
        if let Some(layout) = self.dock.current_named_layout(&label, &self.docs) {
            let id = layout.id.clone();
            self.dock.user_layouts.retain(|entry| entry.id != id);
            self.dock.user_layouts.push(layout);
            self.dock.layout_save_label.clear();
            self.dock.persist_named_layouts(&self.docs);
            self.note_shell_setting_command("os.saveNamedLayout", Some(&id)).await?;
        }
        Ok(())
    }

    /// 📐 Applies a saved layout by name.
    pub(super) async fn framework_apply_named_layout(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(layout_id) = action.args.as_ref().and_then(|args| args.get("layoutId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            if self.as_session().apply_named_layout(&layout_id) {
                self.note_shell_setting_command("os.applyNamedLayout", Some(&layout_id)).await?;
            }
        }
        Ok(())
    }

    /// ❌ Deletes a saved user layout.
    pub(super) async fn framework_delete_user_layout(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(layout_id) = action.args.as_ref().and_then(|args| args.get("layoutId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            self.dock.user_layouts.retain(|entry| entry.id != layout_id);
            self.dock.persist_named_layouts(&self.docs);
            self.note_shell_setting_command("os.deleteNamedLayout", Some(&layout_id)).await?;
        }
        Ok(())
    }

    /// 🖼 Opens a display window.
    pub(super) async fn framework_open_display_window(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let window_kind_id = action.args.as_ref().and_then(|args| args.get("windowKindId")).and_then(|v| v.as_str()).map(ToOwned::to_owned);
        let template_id = action.args.as_ref().and_then(|args| args.get("templateId")).and_then(|v| v.as_str()).map(ToOwned::to_owned);
        if let Some(window_kind_id) = window_kind_id {
            self.dock.open_display_window(&window_kind_id, template_id.as_deref(), &mut self.settle, &self.docs, &mut self.windows, self.prefs.locale_id == "de");
        }
        Ok(())
    }

    /// ⚖ Selects a conflict to resolve.
    pub(super) async fn framework_select_conflict(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(conflict_id) = action.args.as_ref().and_then(|args| args.get("conflictId")).and_then(|v| v.as_str()) {
            self.prefs.selected_conflict_id = (self.prefs.selected_conflict_id.as_deref() != Some(conflict_id)).then(|| conflict_id.to_string());
        }
        Ok(())
    }

    /// 🤝 Resolves the selected conflict.
    pub(super) async fn framework_resolve_conflict(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let conflict_id = action.args.as_ref().and_then(|args| args.get("conflictId")).and_then(|v| v.as_str()).map(ToOwned::to_owned);
        let accept = action.args.as_ref().and_then(|args| args.get("accept")).and_then(semio_framework_value::DslValue::as_bool).unwrap_or(true);
        if let Some(conflict_id) = conflict_id {
            self.docs.resolve_open_conflict(&conflict_id, accept, &mut self.chrome, &self.plugins, &mut self.prefs).await;
        }
        Ok(())
    }
}
