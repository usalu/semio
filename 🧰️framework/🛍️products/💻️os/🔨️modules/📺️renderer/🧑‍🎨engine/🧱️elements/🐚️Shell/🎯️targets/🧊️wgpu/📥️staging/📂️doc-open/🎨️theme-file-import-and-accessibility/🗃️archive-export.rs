//! 🗃️ Retains a shell-owned, cancellable archive export.
use super::*;
use semio_renderer_wgpu_program_bridge::ProgramFault;
use std::sync::{Arc, atomic::{AtomicU8, Ordering}};

impl OpeningState {
    /// 📤️ Starts one archive export under the shell transfer owner.
    pub fn start_archive_export(&mut self, program: ProgramBridgeEntry, app: AppDefinition, instance: u32, label: String) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) { return false; }
        #[cfg(not(target_arch = "wasm32"))]
        if self.native_media_save.is_some() { return false; }
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let (plugin_id, app_id) = (program.plugin_id.clone(), app.id.clone());
        let pending = ShellDetached::spawn(async move {
            export_archive(program, instance, worker_cancel, worker_progress).await.map(ShellDocumentOpenAnswer::ArchiveExport).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.source_instance = Some(instance);
        opening.archive_transfer = Some(ShellArchiveTransfer::Export);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

async fn export_archive(program: ProgramBridgeEntry, instance: u32, cancel: CancelToken, progress: Arc<AtomicU8>) -> Result<bool, String> {
    if cancel.is_cancelled_now() { return Ok(false); }
    let mut owner = program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    if owner.parent_document_id.is_none() { return Err("archive-file.no-document-identity".into()); }
    progress.store(10, Ordering::Release);
    for _ in 0..ARCHIVE_EXPORT_CAPTURE_ATTEMPTS {
        if cancel.is_cancelled_now() { return Ok(false); }
        let archive = program.read_app_document_archive(instance).await.map_err(|error| error.to_string())?;
        if cancel.is_cancelled_now() { return Ok(false); }
        let current = program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
        if current == owner {
            if cancel.is_cancelled_now() { return Ok(false); }
            progress.store(70, Ordering::Release);
            let bytes = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
            progress.store(90, Ordering::Release);
            return present_media_export_bytes_cancellable("document.semio-archive".into(), "application/vnd.semio.document-archive".into(), bytes, cancel).await;
        }
        let retry = archive_export_can_recapture(&owner, &current);
        debug_log(&format!("[TRACE] archive-file.capture-changed revision={} current={} retry={retry}", owner.base_revision, current.base_revision));
        if !retry { return Err("archive-file.owner-changed".into()); }
        owner = current;
    }
    Err("archive-file.revision-kept-changing".into())
}

const ARCHIVE_EXPORT_CAPTURE_ATTEMPTS: usize = 3;

fn archive_export_can_recapture(owner: &protocol::AppDocumentIdentity, current: &protocol::AppDocumentIdentity) -> bool {
    owner.app_instance_id == current.app_instance_id
        && owner.parent_document_id == current.parent_document_id
        && current.base_revision != owner.base_revision
}

#[cfg(test)]
#[test]
fn archive_export_recaptures_changed_revisions_of_the_original_document() {
    for row in include_str!("🔣️archive-export.csv").lines().skip(1) {
        let [before_instance, before_doc, before_revision, after_instance, after_doc, after_revision, expected]: [&str; 7] = row.split(',').collect::<Vec<_>>().try_into().unwrap();
        let identity = |instance: &str, doc: &str, revision: &str| protocol::AppDocumentIdentity {
            app_instance_id: instance.parse().unwrap(),
            parent_document_id: (!doc.is_empty()).then(|| doc.to_owned()),
            base_revision: revision.parse().unwrap(),
        };
        let before = identity(before_instance, before_doc, before_revision);
        let after = identity(after_instance, after_doc, after_revision);
        let result = if before == after { "publish" } else if archive_export_can_recapture(&before, &after) { "retry" } else { "refuse" };
        assert_eq!(result, expected, "{row}");
    }
}
