//! 🖐 `shell-pointer` staging of `theme-file-import-and-accessibility`: RENDERER-WP5, the part of the former chunk that plan Appendix B and C, the WP4 re-homing by the call graph and the WP5 size spill assign to this crate.

use super::*;

//#region 📤️FileOpenImport
impl<'ctx> PointerCtx<'ctx> {
    /// 🛑️ Cleans up a failed guarded pick and tracks its exact abort terminal.
    pub async fn abort_guarded_pick(&mut self, transfer: semio_renderer_wgpu_shell_doc_open::ImportTransfer) {
        if let Some((cancel, owner)) = transfer.staging_control(false) { let _ = self.as_actions().dispatch_action_for_owner(cancel, Some(owner)).await; }
        let Some(sequence) = transfer.pick_sequence.as_deref() else { self.as_session().abort_import_guest(&transfer); return };
        if !self.opening.pick_schedule.current(&transfer.owner, sequence) { return; }
        let action = ActionDescriptor { controller_id: transfer.controller_id.clone(), action: "importAbort".into(), args: Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)) };
        let receipt = self.as_actions().dispatch_action_for_owner_receipt(action, Some(transfer.owner.clone())).await;
        match receipt {
            Ok(Some((operation, generation))) if self.opening.pick_schedule.track(&transfer.owner, operation, generation, sequence, semio_renderer_wgpu_shell_doc_open::PickOperationStage::Abort) => {}
            _ => self.opening.pick_schedule.quarantine(&transfer.owner),
        }
    }

    /// 📥️ Dispatches staged chunks and waits for each guarded whole-file terminal.
    pub async fn step_import_transfers(&mut self) -> usize {
        let started = chrome_now_ms();
        let mut sent = 0usize;
        loop {
            let Some(front) = self.opening.import_transfers.front() else { break };
            let owner = front.owner.clone();
            let sequence = front.pick_sequence.clone();
            if sequence.is_some() && self.opening.pick_schedule.busy(&owner) { break; }
            let current_pick = sequence.as_deref().is_none_or(|sequence| self.opening.pick_schedule.current(&owner, sequence));
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(catalog) = front.native_catalog.as_ref().filter(|catalog| current_pick || catalog.requires_settlement()) {
                let current = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_catalog_document());
                if sequence.is_none() || current.as_ref().is_none_or(|document| !catalog.owns_document(document)) {
                    let refused = self.opening.import_transfers.pop_front().unwrap();
                    let text = import_transfer_notice("import-unconfirmed", &refused.first_file, None, self.prefs.active_locale());
                    self.abort_guarded_pick(refused).await;
                    self.chrome.show_transient_notice(text, semio_framework::Severity::Error, Some("shell.documentTransfer.import-unconfirmed"));
                    continue;
                }
                if catalog.requires_settlement() {
                    let Some((operation, generation, _)) = catalog.ready_outcome() else { break };
                    let prior = &catalog.picked.destination;
                    if catalog.forwarded {
                        let channel = self.sync.sync_channel.as_ref().expect("checked native catalog channel");
                        let Some(scope) = channel.native_catalog_scope(prior, &owner, sequence.as_deref().unwrap(), operation, generation) else { break };
                        if !channel.send_native_catalog_outcome(scope) { break; }
                    }
                    if let Some(catalog) = self.opening.import_transfers.front_mut().and_then(|transfer| transfer.native_catalog.as_mut()) {
                        catalog.settled = true;
                    }
                    continue;
                }
            }
            if !current_pick {
                if let Some(stale) = self.opening.import_transfers.pop_front() {
                    if let Some((cancel, owner)) = stale.staging_control(false) { let _ = self.as_actions().dispatch_action_for_owner(cancel, Some(owner)).await; }
                }
                continue;
            }
            if front.chunks.is_empty() {
                let Some(finished) = self.opening.import_transfers.pop_front() else { break };
                if let Some(sequence) = sequence.as_deref() {
                    if finished.cancel_requested { self.abort_guarded_pick(finished).await; }
                    else {
                        let action = ActionDescriptor { controller_id: finished.controller_id, action: semio_framework::kernel::FINISH_IMPORT_PICK_ACTION_ID.into(), args: Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)) };
                        let receipt = self.as_actions().dispatch_action_for_owner_receipt(action, Some(owner.clone())).await;
                        match receipt {
                            Ok(Some((operation, generation))) if self.opening.pick_schedule.track(&owner, operation, generation, sequence, semio_renderer_wgpu_shell_doc_open::PickOperationStage::Finish) => {}
                            _ => self.opening.pick_schedule.quarantine(&owner),
                        }
                    }
                }
                break;
            }
            if sequence.as_deref().is_some_and(|sequence| !self.opening.pick_schedule.accepts(&owner, sequence)) { break; }
            let next = front.chunks.front().unwrap();
            let video = front.lane == semio_renderer_wgpu_shell_doc_open::TransferLane::VideoFrames;
            let run = (!video).then(|| next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_RUN)).and_then(semio_framework::DslValue::as_str).map(str::to_string)).flatten();
            let index = next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_CHUNK)).and_then(semio_framework::DslValue::as_u64);
            let count = next.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_CHUNK_COUNT)).and_then(semio_framework::DslValue::as_u64);
            let final_chunk = video || index.zip(count).is_none_or(|(index, count)| index.checked_add(1) == Some(count));
            let action = run.as_ref().map(|_| next.action.clone());
            if let Some(run) = run.as_ref() {
                let transfer = self.opening.import_transfers.front_mut().unwrap();
                if transfer.staging.is_none() {
                    transfer.staging = Some((run.clone(), action.unwrap()));
                    let (begin, owner) = transfer.staging_control(true).unwrap();
                    if let Err(error) = self.as_actions().dispatch_action_for_owner(begin, Some(owner)).await {
                        if let Some(failed) = self.opening.import_transfers.pop_front() {
                            let text = import_transfer_notice("import-failed", &failed.first_file, None, self.prefs.active_locale());
                            self.abort_guarded_pick(failed).await;
                            debug_log(&format!("[TRACE] wgpu-shell import staging failed: {error}"));
                            self.chrome.show_transient_notice(text, semio_framework::Severity::Error, Some("shell.documentTransfer.import-failed"));
                        }
                        break;
                    }
                    if chrome_now_ms() - started >= IMPORT_TRANSFER_TURN_MS { break; }
                }
            }
            let Some((chunk, owner)) = self.opening.import_transfers.front_mut().and_then(|transfer| transfer.chunks.pop_front().map(|chunk| (chunk, transfer.owner.clone()))) else { break };
            sent += 1;
            let result = if sequence.is_some() { self.as_actions().dispatch_action_for_owner_receipt(chunk, Some(owner.clone())).await } else { self.as_actions().dispatch_action_for_owner(chunk, Some(owner.clone())).await.map(|()| None) };
            match result {
                Ok(receipt) => {
                    if let Some(sequence) = sequence.as_deref() {
                        if final_chunk {
                            match receipt {
                                Some((operation, generation)) if self.opening.pick_schedule.track(&owner, operation, generation, sequence, semio_renderer_wgpu_shell_doc_open::PickOperationStage::File) => {
                                    #[cfg(not(target_arch = "wasm32"))]
                                    if let Some(catalog) = self.opening.import_transfers.front_mut().and_then(|transfer| transfer.native_catalog.as_mut()) {
                                        if !catalog.bind_operation(operation, generation) { self.opening.pick_schedule.quarantine(&owner); }
                                    }
                                }
                                _ => self.opening.pick_schedule.quarantine(&owner),
                            }
                        } else if receipt.is_some() { self.opening.pick_schedule.quarantine(&owner); }
                    }
                    if let Some(transfer) = self.opening.import_transfers.front_mut() {
                        transfer.delivered += 1;
                        if final_chunk && sequence.is_none() { transfer.guest_delivered += 1; transfer.staging = None; }
                    }
                    if sequence.is_some() && (final_chunk || self.opening.pick_schedule.busy(&owner)) { break; }
                }
                Err(error) => {
                    if let Some(failed) = self.opening.import_transfers.pop_front() {
                        let text = import_transfer_notice("import-unconfirmed", &failed.first_file, None, self.prefs.active_locale());
                        if sequence.is_some() {
                            self.opening.pick_schedule.quarantine(&owner);
                            if let Some((cancel, owner)) = failed.staging_control(false) { let _ = self.as_actions().dispatch_action_for_owner(cancel, Some(owner)).await; }
                        } else { self.abort_guarded_pick(failed).await; }
                        debug_log(&format!("[TRACE] wgpu-shell import failed: {error}"));
                        self.chrome.show_transient_notice(text, semio_framework::Severity::Error, Some("shell.documentTransfer.import-unconfirmed"));
                    }
                    break;
                }
            }
            if chrome_now_ms() - started >= IMPORT_TRANSFER_TURN_MS { break; }
        }
        sent
    }
}

//#endregion 📤️FileOpenImport
