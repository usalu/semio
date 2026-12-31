//! 🫧️ The images of one hub document: an edit that names images waits in the outbox until the hub holds their blobs, and
//! the images of other replicas' edits are fetched to this device. See [`super`].

use super::*;
use semio_os_store_sync::envelope_upload_links;
use semio_framework_blob_folder::BlobFolder;
use semio_os_spr::{BlobReply, BLOB_MISSING_REFUSAL_CODE};

/// 🔂️ How often in a row a hub may miss blobs it was just sent before the upload stops and waits.
const BLOB_MISSING_RETRIES: u32 = 3;

impl ArtifactActor {
    //#region 🔖️Blobs
    /// ⏸️ Whether `envelopes` must wait: an earlier batch waits, one that names images is unanswered, or the hub is not
    /// known to hold what they name. Nothing that depends on a waiting edit overtakes it.
    pub(super) fn holds_back(&self, envelopes: &[MutationEnvelope]) -> bool {
        self.held_back
            || self.pending_batches.values().flatten().any(|envelope| envelope.references.is_some())
            || envelope_upload_links(envelopes).map_or(true, |links| links.iter().any(|link| !self.held_roots.contains(link)))
    }

    /// 📊️ The upload the waiting edits need, `None` while none waits for blobs.
    pub(super) fn blob_upload_status(&self) -> Option<BlobUploadStatus> {
        if !self.held_back || self.upload.complete() {
            return None;
        }
        Some(BlobUploadStatus { fault: self.upload_fault.clone(), ..self.upload.status(self.upload_paused) })
    }

    /// ⏯️ A person pauses or resumes the upload; resuming also forgets a fault.
    pub async fn set_blob_upload_paused(&mut self, paused: bool) {
        self.upload_paused = paused;
        if paused {
            self.cancel_payload_jobs();
        } else {
            self.resume_blob_transfers();
            self.resume_payload_jobs().await;
        }
        self.emit_status_if_changed().await;
    }

    /// 🔌️ A new or lost socket: what was not answered is asked again.
    pub(super) fn resume_blob_transfers(&mut self) {
        self.upload_fault = None;
        self.missing_retries = 0;
        self.upload.reconnect();
        self.fetch.reconnect();
    }

    async fn fail_blob_upload(&mut self, fault: &str) {
        if self.upload_fault.is_none() {
            self.upload_fault = Some(fault.to_string());
            self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Warning, code: semio_framework_diagnostic::FaultCode::new(fault), message: "the images of an edit could not be uploaded; the edit is kept".into(), target: vec![self.document_id.clone()], op_index: None }));
        }
        self.emit_status_if_changed().await;
    }

    /// 👣️ One bounded turn of both transfers on a live socket; `true` while another turn has work without a reply.
    pub async fn advance_blobs(&mut self) -> bool {
        self.advance_payloads().await;
        if self.semio_hub.is_none() || !self.socket_actor_confirmed || self.artifact_bootstrap.is_some() || self.required_tail_frontier.is_some() {
            return false;
        }
        self.advance_fetch().await;
        self.advance_upload().await;
        self.fetch.busy() || (self.held_back && !self.upload_paused && self.upload_fault.is_none() && self.upload.busy())
    }

    async fn advance_fetch(&mut self) {
        self.fetch.want(semio_framework_blob_folder::take_wanted());
        let folders: Vec<&BlobFolder> = self.blobs.iter().chain(&self.blob_staging).collect();
        let sources = self.catalog_sources.as_ref();
        let advanced = self.fetch.advance(&mut |hash| BlobFolder::read_content(&folders, hash).ok().or_else(|| sources.and_then(|custody| custody.read(hash))));
        match advanced {
            Ok(Some(request)) => self.send_client_frame(ClientFrame::Blob(request), Lane::Command).await,
            Ok(None) => {}
            Err(fault) => self.report_blob_fetch(fault),
        }
    }

    async fn advance_upload(&mut self) {
        if !self.held_back {
            return;
        }
        let waiting: Vec<_> = match envelope_upload_links(&self.outbox) {
            Ok(links) => links.into_iter().filter(|link| !self.held_roots.contains(link)).collect(),
            Err(fault) => return self.fail_blob_upload(fault.code()).await,
        };
        if !waiting.is_empty() {
            if self.upload_paused || self.upload_fault.is_some() {
                return;
            }
            self.upload.add_stored(waiting.iter().copied());
            let folders: Vec<&BlobFolder> = self.blobs.iter().chain(&self.blob_staging).collect();
            let sources = self.catalog_sources.as_ref();
            let advanced = self.upload.advance(&mut |hash| BlobFolder::read_content(&folders, hash).ok().or_else(|| sources.and_then(|custody| custody.read(hash))));
            let frames = match advanced {
                Ok(frames) => frames,
                Err(fault) => return self.fail_blob_upload(fault.code()).await,
            };
            let sent = !frames.is_empty();
            for request in frames {
                self.send_client_frame(ClientFrame::Blob(request), Lane::Command).await;
            }
            if !self.upload.complete() {
                if sent {
                    self.emit_status_if_changed().await;
                }
                return;
            }
            self.held_roots.extend(waiting.iter().copied());
        }
        if self.pending_batches.values().flatten().any(|envelope| envelope.references.is_some()) {
            return;
        }
        self.held_back = false;
        self.flush_outbox().await;
        self.emit_status_if_changed().await;
    }

    /// 📥️ Fetches what another replica's edits name; a line that cannot be read is reported.
    pub(super) fn fetch_images(&mut self, envelopes: &[MutationEnvelope]) {
        match envelope_upload_links(envelopes) {
            Ok(links) => self.fetch.add_stored(links),
            Err(fault) => self.report_blob_fetch(fault),
        }
    }

    fn report_blob_fetch(&mut self, fault: BlobTransferFault) {
        self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Warning, code: semio_framework_diagnostic::FaultCode::new(fault.code()), message: "an image could not be fetched".into(), target: vec![self.document_id.clone()], op_index: None }));
    }

    /// 📬️ One blob reply of the hub. Fetched blobs go to the folder binding, else to the guests' staging folder.
    pub(super) async fn on_blob_reply(&mut self, reply: BlobReply) {
        match reply {
            BlobReply::Data { .. } | BlobReply::Absent { .. } => self.receive_fetched(&reply),
            BlobReply::Refused { hash, .. } if self.fetch.awaits(&hash) => self.receive_fetched(&reply),
            BlobReply::Missing { .. } | BlobReply::Ack { .. } | BlobReply::Refused { .. } => {
                if let Err(fault) = self.upload.receive(&reply) {
                    self.fail_blob_upload(fault.code()).await;
                }
                self.emit_status_if_changed().await;
            }
        }
    }

    fn receive_fetched(&mut self, reply: &BlobReply) {
        let folder = self.blobs.as_ref().or(self.blob_staging.as_ref());
        let mut refused = None;
        let received = self.fetch.receive(reply, &mut |_, bytes| {
            if let Some(Err(error)) = folder.map(|folder| folder.write_content(bytes)) {
                refused = Some(error.to_string());
            }
        });
        if let Err(fault) = received {
            self.report_blob_fetch(fault);
        }
        if let Some(message) = refused {
            self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Error, code: semio_framework_diagnostic::FaultCode::new("folderBlobRefused"), message, target: vec![self.document_id.clone()], op_index: None }));
        }
    }

    /// 📭️ A batch the hub refused because it lacks blobs is never withdrawn: it goes back to the front of the outbox, its
    /// blobs are asked about again and it is sent once the hub holds them.
    pub(super) async fn resend_after_missing_blobs(&mut self, sent: Vec<MutationEnvelope>) {
        for link in envelope_upload_links(&sent).unwrap_or_default() {
            self.held_roots.remove(&link);
        }
        self.forget_stored_payloads();
        let later = std::mem::take(&mut self.outbox);
        self.queue_outbox(sent.into_iter().chain(later));
        self.upload.reset();
        self.held_back = true;
        self.missing_retries += 1;
        if self.missing_retries >= BLOB_MISSING_RETRIES {
            self.fail_blob_upload(BLOB_MISSING_REFUSAL_CODE).await;
        }
    }

    /// ✅️ A batch was answered: the run of misses ends.
    pub(super) fn note_batch_answered(&mut self) {
        self.missing_retries = 0;
    }
    //#endregion 🔖️Blobs
}

/// 🔎️ Whether the hub refused a batch only for blobs it does not hold.
pub(super) fn refused_for_missing_blobs(outcome: &ApplyOutcome) -> bool {
    let ApplyOutcome::Rejected { reason, messages } = outcome else { return false };
    matches!(CommandAckOutcome::hub_rejected(reason.clone(), messages), CommandAckOutcome::Rejected { messages, .. } if messages.iter().any(|message| message.code.as_str() == BLOB_MISSING_REFUSAL_CODE))
}
