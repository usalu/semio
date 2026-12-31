//! 📂️ `shell-doc-open` staging of `keyboard-and-palette`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellInput
impl OpeningState {
    /// 📤️ Opens every parked browser picker on the detached shell I/O lane and answers how many it opened. The picked files
    /// return as [`ShellIoCompletion::Import`], whose chunks the drain dispatches in order through the normal action path, so the
    /// shell keeps presenting while a person is still choosing. A cancelled picker dispatches nothing and is not an error; a
    /// refused file (too large, unreadable) is told to the person.
    #[cfg(target_arch = "wasm32")]
    pub fn submit_pending_file_opens(&mut self, settle: &mut SettleState) -> usize {
        let requests = std::mem::take(&mut self.pending_file_opens);
        let count = requests.len();
        for PendingFileOpen { owner, controller_id, accept, read_as, import_action, args, multiple, max_file_bytes, vector_picture_maximum_pixels, pick_guarded } in requests {
            if pick_guarded {
                if !settle.can_submit_shell_io() {
                    self.pending_pick_selections.push(semio_renderer_wgpu_shell_surfaces::HeldPickSelection { owner, accept: accept.clone(), controller_id, import_action, args, multiple, read_as, max_file_bytes, vector_picture_maximum_pixels, refusal: Some(FileOpenRefusal { notice: "import-failed", file: accept, maximum_bytes: max_file_bytes }), files: Vec::new() });
                    continue;
                }
                settle.submit_shell_io_future_immediate(async move {
                    let (files, refusal) = match select_held_files(&accept, multiple).await {
                        Ok(files) => (files, None),
                        Err(_) => (Vec::new(), Some(FileOpenRefusal { notice: "import-failed", file: accept.clone(), maximum_bytes: max_file_bytes })),
                    };
                    ShellIoCompletion::PickSelection(semio_renderer_wgpu_shell_surfaces::HeldPickSelection { owner, accept, controller_id, import_action, args, multiple, read_as, max_file_bytes, vector_picture_maximum_pixels, refusal, files })
                });
            } else {
                settle.submit_shell_io_future(async move {
                    let FileOpenAnswer { opened, refusal } = request_file_open_answer_with_vector(&accept, read_as.as_deref(), multiple, max_file_bytes, vector_picture_maximum_pixels).await;
                    debug_log(&format!("[TRACE] wgpu-shell file open accept={accept} action={import_action} files={} bytes={}", opened.len(), opened.iter().map(|file| file.contents.len()).sum::<usize>()));
                    ShellIoCompletion::Import(PickedImport { owner, controller_id, import_action, opened, args, multiple, refusal, #[cfg(not(target_arch = "wasm32"))] native_catalog: None })
                });
            }
        }
        count
    }

    pub fn push_uri(&mut self, uri: String) {
        self.uri_history.truncate(self.uri_index + 1);
        self.uri_history.push(uri);
        self.uri_index = self.uri_history.len().saturating_sub(1);
    }
}

//#endregion ShellInput

