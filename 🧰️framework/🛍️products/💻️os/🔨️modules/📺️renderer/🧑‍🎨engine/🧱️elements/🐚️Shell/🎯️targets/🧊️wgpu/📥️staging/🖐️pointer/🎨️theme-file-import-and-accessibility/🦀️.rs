//! 🖐 `shell-pointer` staging of `theme-file-import-and-accessibility`: RENDERER-WP5, the part of the former chunk that plan Appendix B and C, the WP4 re-homing by the call graph and the WP5 size spill assign to this crate.

use super::*;

//#region 📤️FileOpenImport
impl<'ctx> PointerCtx<'ctx> {
    /// 📥️ Dispatches the oldest import's next chunks, in order and one awaited at a time (the guest's staging refuses a
    /// gap), within [`IMPORT_TRANSFER_TURN_MS`]; a finished import leaves, and a refused chunk ends its import with the
    /// `import-failed` notice. Answers the chunks it dispatched.
    pub async fn step_import_transfers(&mut self) -> usize {
        let started = chrome_now_ms();
        let mut sent = 0usize;
        while let Some((run, index, count, action, video)) = self.opening.import_transfers.front().and_then(|transfer| transfer.chunks.front().map(|next| {
            let video = transfer.lane == semio_renderer_wgpu_shell_doc_open::TransferLane::VideoFrames;
            let run = (!video).then(|| next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_RUN)).and_then(semio_framework::DslValue::as_str).map(str::to_string)).flatten();
            let index = next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_CHUNK)).and_then(semio_framework::DslValue::as_u64);
            let count = next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_CHUNK_COUNT)).and_then(semio_framework::DslValue::as_u64);
            let action = run.as_ref().map(|_| next.action.clone());
            (run, index, count, action, video)
        })) {
            let final_chunk = video || index.zip(count).is_none_or(|(index, count)| index.checked_add(1) == Some(count));
            if let Some(run) = run.as_ref() {
                let transfer = self.opening.import_transfers.front_mut().unwrap();
                if transfer.staging.is_none() {
                    transfer.staging = Some((run.clone(), action.unwrap()));
                    let (begin, owner) = transfer.staging_control(true).unwrap();
                    if let Err(error) = self.as_actions().dispatch_action_for_owner(begin, Some(owner)).await {
                        if let Some(failed) = self.opening.import_transfers.pop_front() {
                            let cleanup_failed = if let Some((cancel, owner)) = failed.staging_control(false) { self.as_actions().dispatch_action_for_owner(cancel, Some(owner)).await.is_err() } else { false };
                            debug_log(&format!("[TRACE] wgpu-shell import of {} could not reserve staging: {error}", failed.file));
                            let notice = if cleanup_failed { "import-unconfirmed" } else { "import-failed" };
                            let text = import_transfer_notice(notice, &failed.first_file, None, self.prefs.active_locale());
                            self.chrome.show_transient_notice(text, semio_framework::Severity::Error, Some(&format!("shell.documentTransfer.{notice}")));
                        }
                        break;
                    }
                    if chrome_now_ms() - started >= IMPORT_TRANSFER_TURN_MS { break; }
                }
            }
            let Some((chunk, owner)) = self.opening.import_transfers.front_mut().and_then(|transfer| transfer.chunks.pop_front().map(|chunk| (chunk, transfer.owner.clone()))) else { break };
            sent += 1;
            match self.as_actions().dispatch_action_for_owner(chunk, Some(owner)).await {
                Ok(()) => {
                    if let Some(transfer) = self.opening.import_transfers.front_mut() {
                        transfer.delivered += 1;
                        if final_chunk { transfer.guest_delivered += 1; transfer.staging = None; }
                    }
                }
                Err(error) => {
                    if let Some(failed) = self.opening.import_transfers.pop_front() {
                        if failed.lane == semio_renderer_wgpu_shell_doc_open::TransferLane::VideoFrames { self.as_session().abort_import_guest(&failed); }
                        let cleanup_failed = if let Some((cancel, owner)) = failed.staging_control(false) { self.as_actions().dispatch_action_for_owner(cancel, Some(owner)).await.is_err() } else { false };
                        debug_log(&format!("[TRACE] wgpu-shell import of {} failed: {error}", failed.file));
                        let notice = if final_chunk || cleanup_failed { "import-unconfirmed" } else { "import-failed" };
                        let text = import_transfer_notice(notice, &failed.first_file, None, self.prefs.active_locale());
                        self.chrome.show_transient_notice(text, semio_framework::Severity::Error, Some(&format!("shell.documentTransfer.{notice}")));
                    }
                }
            }
            if self.opening.import_transfers.front().is_some_and(|transfer| transfer.chunks.is_empty()) {
                self.opening.import_transfers.pop_front();
            }
            if chrome_now_ms() - started >= IMPORT_TRANSFER_TURN_MS {
                break;
            }
        }
        sent
    }
}
//#endregion 📤️FileOpenImport
