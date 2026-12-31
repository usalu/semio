//! 🫧️ `shell-surfaces` staging of `session-and-topology`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellLifecycle
impl SettleState {
    const MAX_PENDING_SHELL_IO: usize = 64;
    const MAX_DEFERRED_WINDOW_CLOSES: usize = 64;

    /// 🪟️ Admits a close once per mounted owner and wakes the ordinary settle lane.
    pub fn reserve_window_close(&mut self, close: DeferredWindowClose) -> bool {
        if self.deferred_window_closes.iter().any(|entry| entry.window_id == close.window_id && entry.window_kind_id == close.window_kind_id && entry.owner == close.owner && entry.mount_id == close.mount_id) {
            return true;
        }
        if self.deferred_window_closes.len() >= Self::MAX_DEFERRED_WINDOW_CLOSES { return false; }
        self.deferred_window_closes.push_back(close);
        self.owe_settle();
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[cfg(any(test, feature = "testkit"))]
    pub fn submit_shell_io(&mut self, operation: impl FnOnce() -> ShellIoCompletion + Send + 'static) {
        if self.shell_io_pending.len() >= Self::MAX_PENDING_SHELL_IO {
            return;
        }
        let (pending, answer) = PendingShellIo::channel();
        semio_renderer_wgpu_host_base::renderer_worker_pool().submit(Lane::Io, Box::new(move || answer.send(operation())));
        self.shell_io_pending.push_back(pending);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn submit_shell_io_future(&mut self, operation: impl std::future::Future<Output = ShellIoCompletion> + Send + 'static) {
        if self.shell_io_pending.len() >= Self::MAX_PENDING_SHELL_IO {
            return;
        }
        let (mut pending, answer) = PendingShellIo::channel();
        pending.task = Some(ShellPoolFuture::spawn(semio_renderer_wgpu_host_base::renderer_worker_pool(), Lane::Io, async move { answer.send(operation.await) }));
        self.shell_io_pending.push_back(pending);
    }

    #[cfg(target_arch = "wasm32")]
    pub fn submit_shell_io_future(&mut self, operation: impl std::future::Future<Output = ShellIoCompletion> + 'static) {
        if self.shell_io_pending.len() >= Self::MAX_PENDING_SHELL_IO {
            return;
        }
        let (pending, answer) = PendingShellIo::channel();
        semio_renderer_wgpu_host_base::spawn_app_task(async move { answer.send(operation.await) });
        self.shell_io_pending.push_back(pending);
    }

    /// 📏️ Whether another shell operation can be retained.
    pub fn can_submit_shell_io(&self) -> bool { self.shell_io_pending.len() < Self::MAX_PENDING_SHELL_IO }

    /// 🖱️ Starts a gesture-owned browser operation in this turn, then parks its pending continuation.
    #[cfg(target_arch = "wasm32")]
    pub fn submit_shell_io_future_immediate(&mut self, operation: impl std::future::Future<Output = ShellIoCompletion> + 'static) {
        if self.shell_io_pending.len() >= Self::MAX_PENDING_SHELL_IO { return; }
        let (pending, answer) = PendingShellIo::channel();
        let mut operation = Box::pin(operation);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::future::Future::poll(operation.as_mut(), &mut context) {
            std::task::Poll::Ready(result) => answer.send(result),
            std::task::Poll::Pending => semio_renderer_wgpu_host_base::spawn_app_task(async move { answer.send(operation.await) }),
        }
        self.shell_io_pending.push_back(pending);
    }

    /// 📥️ Takes the oldest answered operation; one still waiting on a person never blocks a later one.
    pub fn take_shell_io_answer(&mut self) -> Option<ShellIoCompletion> {
        let index = self.shell_io_pending.iter().position(PendingShellIo::is_answered)?;
        let pending = self.shell_io_pending.remove(index)?;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(task) = &pending.task {
            task.cancel();
        }
        Some(pending.receiver.try_recv().unwrap_or(ShellIoCompletion::Finished))
    }

    pub fn shell_io_answered(&self) -> bool {
        self.shell_io_pending.iter().any(PendingShellIo::is_answered)
    }

    /// 🐢️ Declares dirt without taking a refresh pass — the ONE way a producer (a dispatched action's
    /// `InvocationResult::ui_scope`, a command's, an extension answer's, or a host-effect fold) says
    /// what it invalidated. The next refresh takes the union when it starts.
    pub fn owe_refresh(&mut self, scope: UiDirtyScope) {
        self.owed_refresh_scope = self.take_owed_refresh().merged_with(scope);
    }

    /// 📥️ Transfers only the scope owed when a refresh starts.
    pub fn take_owed_refresh(&mut self) -> UiDirtyScope {
        core::mem::replace(&mut self.owed_refresh_scope, UiDirtyScope::None)
    }
}

//#endregion ShellLifecycle

