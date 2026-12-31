//! 🧾️ Shell commands a pointer or a host answer drives: workspace paste, role switch and the control history note.

use super::*;
use semio_renderer_wgpu_shell_docs::note_shell_command_action;
use semio_renderer_wgpu_shell_docs::shell_command_for_control;
use semio_renderer_wgpu_shell_prefs::ReplayRefusalReasonV1;
use serde_json::Value;

/// 🧾️ Shell commands a pointer or a host answer drives.
#[allow(async_fn_in_trait)]
pub trait ActionsShellCommands {
    #[cfg(not(target_arch = "wasm32"))]
    fn resume_workspace_paste<'a>(&'a mut self, request: &'a mut semio_renderer_wgpu_shell_docs::WorkspacePasteRequest) -> ShellTurn<'a, Result<(), String>>;
    async fn switch_to_session_role(&mut self, requested: semio_framework::manifest::AppRole) -> Result<(), String>;
    async fn note_control_command(&mut self, control_id: &str, detail: Option<Value>) -> Result<(), String>;
}

impl<'ctx> ActionsShellCommands for ActionsCtx<'ctx> {
    /// 📋 Re-enters the exact app command after its native Clipboard request settles.
    #[cfg(not(target_arch = "wasm32"))]
    fn resume_workspace_paste<'a>(
        &'a mut self,
        request: &'a mut semio_renderer_wgpu_shell_docs::WorkspacePasteRequest,
    ) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(async move {
            use semio_renderer_wgpu_ui_engine::retained_document_consumer::workspace_paste_surface_token;
            if !request.start() { return Err("clipboard.dispatch-state".into()); }
            let session = self.dock.command_window_session(&self.docs, &self.plugins, &request.invocation().address.owner, request.window_id())
                .filter(|session| request.accepts_target(session.instance_id, workspace_paste_surface_token(request.window_id())))
                .cloned()
                .ok_or("clipboard.window-owner")?;
            let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id)
                .cloned().ok_or("command program missing")?;
            let (wire, view) = request.prepare_wire(&self.docs)?;
            let result = program.handle_command(session.instance_id, wire, view).await
                .map_err(|refusal| self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome))?;
            self.apply_settled_session_command("paste", session, result).await
        })
    }

    /// 👁️✏️ Opens the sibling surface of the OPEN document's dialect — the wgpu twin of React's
    /// `switchToSessionRole` (`🧱️elements/🏛️ShellHost/🟦️.tsx`). A role the dialect does not declare,
    /// the role already mounted, and a missing session or program refuse with the localized
    /// `role-switch-unavailable` notice: nothing is created, retired or refreshed.
    async fn switch_to_session_role(&mut self, requested: semio_framework::manifest::AppRole) -> Result<(), String> {
        let Some(session) = self.docs.session.clone() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        let Some(target) = role_switch_target(&program.manifest.apps, &session.app.dialect, session.app.role, requested).cloned() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        self.run_session_app_switch(&program, target).await
    }

    /// 🕒️ `handle_shell_hit`'s generic seam into `shell_command_for_control`'s `(commandId, label)`
    /// mapping — every discrete chrome-control arm that should log a history row calls this instead
    /// of hand-rolling the same `host_controller_id`/`dispatch_action` boilerplate. A silent no-op for
    /// any control id `shell_command_for_control` doesn't recognize, and without an active session
    /// (nothing to log a shell command against). Not itself inside `dispatch_action`, so a plain
    /// `.await` (no `Box::pin`) suffices here.
    async fn note_control_command(&mut self, control_id: &str, detail: Option<Value>) -> Result<(), String> {
        let Some((command_id, label)) = shell_command_for_control(control_id, self.prefs.locale_id == "de") else {
            return Ok(());
        };
        let Some(controller_id) = self.docs.shell_command_controller_id(&self.plugins) else {
            return Ok(());
        };
        let note = note_shell_command_action(&controller_id, command_id, &label, detail);
        self.dispatch_action(note).await
    }
}
