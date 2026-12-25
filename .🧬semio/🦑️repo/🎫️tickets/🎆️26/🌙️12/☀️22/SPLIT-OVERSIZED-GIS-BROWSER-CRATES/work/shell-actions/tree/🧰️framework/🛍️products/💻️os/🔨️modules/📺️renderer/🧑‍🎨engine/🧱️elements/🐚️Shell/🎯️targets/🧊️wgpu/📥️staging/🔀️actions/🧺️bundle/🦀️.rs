//! 👜️ `shell-actions` bundle: `ActionsCtx`, the borrowed split of the `ShellState` composer that every use-case method of this crate runs on (PLAN-RENDERER-WGPU-CRATES.md 7.2.3).
//!
//! Each field borrows one component of the composer, so a method touches only the components it names and borrow splitting stays field-precise. Methods of lower use-case crates are reached through the explicit `as_<crate>` bridges, which reborrow the same components.

use super::*;

//#region 👜️ActionsCtx
/// 👜️ The borrowed component split of one `ShellState` for the `shell-actions` use cases; `ActionsCtx::of` is the only constructor from the composer.
pub struct ActionsCtx<'a> {
    pub chrome: &'a mut ChromeState,
    pub surfaces: &'a mut SurfaceState,
    pub tutorial: &'a mut TutorialState,
    pub settle: &'a mut SettleState,
    pub plugins: &'a mut PluginState,
    pub history: &'a mut HistoryState,
    pub prefs: &'a mut PrefsState,
    pub directory: &'a mut DirectoryState,
    pub sync: &'a mut SyncState,
    pub docs: &'a mut DocumentState,
    pub opening: &'a mut OpeningState,
    pub windows: &'a mut WindowState,
    pub dock: &'a mut ShellDockState,
    pub input: &'a mut ShellInputState,
    pub commands: &'a mut CommandState,
}

impl<'a> ActionsCtx<'a> {
    /// 👜️ Splits the composer into its components.
    pub fn of(shell: &'a mut ShellState) -> Self {
        Self {
            chrome: &mut shell.chrome,
            surfaces: &mut shell.surfaces,
            tutorial: &mut shell.tutorial,
            settle: &mut shell.settle,
            plugins: &mut shell.plugins,
            history: &mut shell.history,
            prefs: &mut shell.prefs,
            directory: &mut shell.directory,
            sync: &mut shell.sync,
            docs: &mut shell.docs,
            opening: &mut shell.opening,
            windows: &mut shell.windows,
            dock: &mut shell.dock,
            input: &mut shell.input,
            commands: &mut shell.commands,
        }
    }

    /// 👜️ The same components as a `SessionCtx`, for calling a use case of the lower crate `shell-session`.
    pub fn as_session(&mut self) -> SessionCtx<'_> {
        SessionCtx {
            chrome: &mut *self.chrome,
            surfaces: &mut *self.surfaces,
            tutorial: &mut *self.tutorial,
            settle: &mut *self.settle,
            plugins: &mut *self.plugins,
            history: &mut *self.history,
            prefs: &mut *self.prefs,
            directory: &mut *self.directory,
            sync: &mut *self.sync,
            docs: &mut *self.docs,
            opening: &mut *self.opening,
            windows: &mut *self.windows,
            dock: &mut *self.dock,
            input: &mut *self.input,
            commands: &mut *self.commands,
        }
    }

    /// 👜️ The same components as a `WindowActionsCtx`, for calling a use case of the lower crate `shell-window-actions`.
    pub fn as_window_actions(&mut self) -> WindowActionsCtx<'_> {
        WindowActionsCtx {
            chrome: &mut *self.chrome,
            surfaces: &mut *self.surfaces,
            tutorial: &mut *self.tutorial,
            settle: &mut *self.settle,
            plugins: &mut *self.plugins,
            history: &mut *self.history,
            prefs: &mut *self.prefs,
            directory: &mut *self.directory,
            sync: &mut *self.sync,
            docs: &mut *self.docs,
            opening: &mut *self.opening,
            windows: &mut *self.windows,
            dock: &mut *self.dock,
            input: &mut *self.input,
            commands: &mut *self.commands,
        }
    }

    /// 👜️ The same components as a `TransitionsCtx`, for calling a transition of the lower crate `shell-transitions`.
    pub fn as_transitions(&mut self) -> TransitionsCtx<'_> {
        TransitionsCtx {
            chrome: &mut *self.chrome,
            surfaces: &mut *self.surfaces,
            tutorial: &mut *self.tutorial,
            settle: &mut *self.settle,
            plugins: &mut *self.plugins,
            history: &mut *self.history,
            prefs: &mut *self.prefs,
            directory: &mut *self.directory,
            sync: &mut *self.sync,
            docs: &mut *self.docs,
            opening: &mut *self.opening,
            windows: &mut *self.windows,
            dock: &mut *self.dock,
            input: &mut *self.input,
            commands: &mut *self.commands,
        }
    }

    /// 🔁️ [`TransitionsCtx::switch_to_managed_app`].
    pub async fn switch_to_managed_app(&mut self, app_id: &str, view_state: Option<ViewModel>) -> Result<(), String> {
        self.as_transitions().switch_to_managed_app(app_id, view_state).await
    }

    /// 🔁️ [`TransitionsCtx::switch_to_session_role`].
    pub async fn switch_to_session_role(&mut self, requested: semio_framework::manifest::AppRole) -> Result<(), String> {
        self.as_transitions().switch_to_session_role(requested).await
    }

    /// 🔁️ [`TransitionsCtx::run_session_app_switch`].
    pub async fn run_session_app_switch(&mut self, program: &ProgramBridgeEntry, app: AppDefinition) -> Result<(), String> {
        self.as_transitions().run_session_app_switch(program, app).await
    }

    /// 🔁️ [`TransitionsCtx::install_extension_from_store`].
    pub async fn install_extension_from_store(&mut self, request: serde_json::Value) -> Result<bool, String> {
        self.as_transitions().install_extension_from_store(request).await
    }

    /// 🔁️ [`TransitionsCtx::set_extension_enabled`].
    pub fn set_extension_enabled<'a>(&'a mut self, extension_id: &'a str, enabled: bool) -> ShellTurn<'a, Result<bool, String>> {
        shell_turn(async move { self.as_transitions().set_extension_enabled(extension_id, enabled).await })
    }

    /// 🔁️ [`TransitionsCtx::uninstall_extension`].
    pub async fn uninstall_extension(&mut self, extension_id: &str) -> Result<bool, String> {
        self.as_transitions().uninstall_extension(extension_id).await
    }

    /// 🔁️ [`TransitionsCtx::publish_gateway_transaction_turn`].
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn publish_gateway_transaction_turn(&mut self, owner: &ActiveSession, turn: &semio_renderer_wgpu_program_bridge::TransactionTurn) -> Result<(), String> {
        self.as_transitions().publish_gateway_transaction_turn(owner, turn).await
    }

    /// 🔁️ [`TransitionsCtx::queue_space_route_loads`].
    pub fn queue_space_route_loads(&mut self, owner: &ActiveSession, effects: Vec<semio_framework::kernel::Effect>) -> Result<(), String> {
        self.as_transitions().queue_space_route_loads(owner, effects).await
    }

    /// 🔁️ [`TransitionsCtx::detach_sync_backbone_internal`].
    pub async fn detach_sync_backbone_internal(&mut self) -> Result<(), String> {
        self.as_transitions().detach_sync_backbone_internal().await
    }

    /// 🔁️ [`TransitionsCtx::finish_document_open`].
    pub async fn finish_document_open(&mut self, prepared: ShellPreparedDocumentOpen, hub_owner: Option<ShellSeededDocument>) -> Result<(), String> {
        self.as_transitions().finish_document_open(prepared, hub_owner).await
    }

    /// 🔁️ [`TransitionsCtx::observe_invocation_history`].
    pub fn observe_invocation_history<'a>(&'a mut self, history_patch: Option<&'a semio_framework::kernel::HistoryPatch>) -> ShellTurn<'a, ()> {
        shell_turn(async move { self.as_transitions().observe_invocation_history(history_patch).await })
    }

    /// 🔁️ [`TransitionsCtx::touch_space_index_artifact`].
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn touch_space_index_artifact(&mut self, space_id: &str, artifact_id: &str) {
        self.as_transitions().touch_space_index_artifact(space_id, artifact_id).await
    }
}
//#endregion 👜️ActionsCtx
