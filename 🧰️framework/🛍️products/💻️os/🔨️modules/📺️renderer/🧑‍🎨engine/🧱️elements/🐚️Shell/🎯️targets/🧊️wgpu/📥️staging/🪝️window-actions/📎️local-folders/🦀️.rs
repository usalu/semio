//! 🪝️ `shell-window-actions` staging of `local-folders`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️restore.rs"]
mod native_restore;
use semio_os_config::opening_config::mutations::{apply_local_folders_config_mutation, attach_local_folder, detach_local_folder, LocalFolderBinding, LocalFolderBindings, LocalFolderRef, LocalFoldersConfigMutation, LOCAL_FOLDERS_CONFIG_SCHEMA};

//#region 🔖️HostRouteFolder
/// 📬️ A read's answer: the stored archive's bytes, `None` when nothing was written yet (`204`), else the refusal — the
/// HTTP status as `backbone-folder.status-<n>`, or the page's own transport error.
#[cfg(any(target_arch = "wasm32", any(test, feature = "testkit")))]
pub fn backbone_folder_read_answer(answer: &str) -> Result<Option<Vec<u8>>, String> {
    let answer: Value = serde_json::from_str(answer).map_err(|error| error.to_string())?;
    if let Some(error) = answer.get("error").and_then(Value::as_str) {
        return Err(error.to_string());
    }
    match answer.get("status").and_then(Value::as_u64) {
        Some(200) => semio_framework_io_base64::base64_standard_decode(answer.get("bodyBase64").and_then(Value::as_str).ok_or("backbone-folder: a stored archive without bytes")?).map(Some).map_err(|error| error.to_string()),
        Some(204) => Ok(None),
        Some(status) => Err(format!("backbone-folder.status-{status}")),
        None => Err("backbone-folder: an answer without a status".into()),
    }
}

//#endregion 🔖️HostRouteFolder
impl<'ctx> WindowActionsCtx<'ctx> {
    /// 📌️ Remembers only the folder whose detached restore was accepted by its owning session.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn remember_restored_folder(&mut self, document_id: String, plugin_id: String, app_id: String, path: String) {
        self.history.ensure_local_folder_bindings();
        self.history.remember_local_folder(LocalFolderBinding { document_id, plugin_id, app_id, folder: LocalFolderRef::Path { path } });
    }

    /// 🗃️ Starts a cancellable native folder restore without retaining the Shell across its work.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn restore_folder_archive(&mut self, path: &str, document_id: &str) -> Result<bool, String> {
        use protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadKey;
        use std::sync::{Arc, atomic::{AtomicU8, AtomicU64, Ordering}};
        use semio_renderer_wgpu_shell_doc_open::{ShellDocumentOpening, ShellDocumentOpenAnswer, ShellDocumentOpenPhase};
        use semio_renderer_wgpu_shell_surfaces::ShellDetached;
        static OPERATION: AtomicU64 = AtomicU64::new(1);
        if self.opening.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) { return Err("document.open-busy".into()); }
        let session = self.docs.session.clone().ok_or("session missing")?;
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned().ok_or("plugin missing")?;
        let cancel = semio_framework_async::CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(1));
        let worker_progress = progress.clone();
        let path = path.to_owned();
        let document_id = document_id.to_owned();
        let schema = session.app.io.artifact_schema.clone();
        let instance = session.instance_id;
        let pending = ShellDetached::spawn(async move {
            let mut custody_unresolved = false;
            let result: Result<bool, String> = async {
                let cancelled = || worker_cancel.is_cancelled_now();
                let storage = store_sync::sync::FolderEventLogStorage::new(std::path::PathBuf::from(&path));
                let limit = native_restore::NATIVE_FOLDER_ARCHIVE_REOPEN_MAXIMUM_BYTES;
                let Some(source) = storage.open_archive_source(&document_id, &schema, limit, &cancelled).map_err(|error| error.to_string())? else { return Ok(false) };
                let update = |done: usize, total: usize| { worker_progress.fetch_max(native_restore::transfer_progress(done as u64, total as u64), Ordering::AcqRel); };
                let mut status = |status: &protocol::DocumentArchiveLoadStatus| { worker_progress.fetch_max(native_restore::load_progress(status.completed, status.total), Ordering::AcqRel); };
                let key = FolderArchiveLoadKey { instance, activation: 0, lifetime: 0, sequence: OPERATION.fetch_add(1, Ordering::Relaxed) };
                let operation = key.operation().ok_or("folder archive operation authority exhausted")?;
                if let Err(failure) = native_restore::restore(&storage, source, key, &document_id, &schema, &cancelled, update,
                    |request| { let plugin = plugin.clone(); Box::pin(async move { plugin.exchange_folder_archive(request).await }) }).await {
                    if !failure.publish_started { custody_unresolved = failure.custody_unresolved; return Err(failure.message); }
                    match plugin.paged_folder_archive_present(instance, operation).await {
                        Ok(true) => match plugin.finish_paged_folder_archive(instance, operation, &|| true, &mut status).await {
                            Ok(protocol::DocumentArchiveLoadOutcome::Ready) => return Ok(true),
                            Ok(protocol::DocumentArchiveLoadOutcome::Cancelled) => return Err(failure.message),
                            Ok(protocol::DocumentArchiveLoadOutcome::Fault(_)) => return Err(format!("{}; document operation failed", failure.message)),
                            Err(error) => { custody_unresolved = true; return Err(format!("{}; document operation recovery unavailable: {error}", failure.message)); }
                        },
                        Ok(false) => {
                            use protocol::channel::archive_ingress::folder_archive_load::{FolderArchiveLoadAction, FolderArchiveLoadReply, FolderArchiveLoadRequest};
                            loop {
                                let request = FolderArchiveLoadRequest { key: failure.key, action: FolderArchiveLoadAction::Cancel };
                                match plugin.exchange_folder_archive(request).await {
                                    Ok(FolderArchiveLoadReply::Pending) => {}
                                    Ok(FolderArchiveLoadReply::Closed) => return Err(failure.message),
                                    Ok(other) => { custody_unresolved = true; return Err(format!("{}; folder lease cleanup refused: {other:?}", failure.message)); }
                                    Err(error) => { custody_unresolved = true; return Err(format!("{}; folder lease cleanup unavailable: {error}", failure.message)); }
                                }
                            }
                        }
                        Err(error) => { custody_unresolved = true; return Err(format!("{}; document custody unavailable: {error}", failure.message)); }
                    }
                }
                match plugin.finish_paged_folder_archive(instance, operation, &cancelled, &mut status).await {
                    Ok(protocol::DocumentArchiveLoadOutcome::Ready) => {}
                    Ok(protocol::DocumentArchiveLoadOutcome::Cancelled) => return Err("folder archive reopen cancelled".into()),
                    Ok(protocol::DocumentArchiveLoadOutcome::Fault(_)) => return Err("folder archive document load failed".into()),
                    Err(error) => { custody_unresolved = true; return Err(format!("folder document custody unavailable: {error}")); }
                }
                Ok(true)
            }.await;
            Ok::<_, semio_renderer_wgpu_program_bridge::ProgramFault>(ShellDocumentOpenAnswer::FolderRestored { path, document_id, instance, result, custody_unresolved })
        });
        let mut opening = ShellDocumentOpening::new(session.app.id.clone(), ShellDocumentOpenPhase::Instantiating, session.plugin_id, session.app.id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.opening.document_opening = Some(opening);
        Ok(true)
    }

    /// 🗃️ Loads one encoded document archive into the session's program like a fresh load, then re-reads its history
    /// (rows, edits, head) and refreshes every surface — React's `restoreDocumentArchiveV1`, on both builds.
    pub async fn restore_document_archive_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let archive = protocol::decode_document_archive_bytes(bytes).await.map_err(|error| error.to_string())?;
        let session = self.docs.session.clone().ok_or("session missing")?;
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned().ok_or("plugin missing")?;
        plugin.load_app_document_archive(session.instance_id, &archive).await.map_err(|error| error.to_string())?;
        self.as_session().refresh_history_snapshot().await;
        self.refresh_ui(UiDirtyScope::Full).await
    }

    /// 🌐️ The browser build's folder or file attach — React's worker folder transport over the dev host's backbone route:
    /// the stored archive is read and restored like a fresh load, or, when nothing was written yet, the document's own
    /// archive is written there first; the document then stays bound until detached and every history change writes its
    /// archive again ([`Self::flush_host_route_folder`]). A folder attach is remembered for this device.
    #[cfg(any(target_arch = "wasm32", any(test, feature = "testkit")))]
    pub async fn attach_host_route_backbone(&mut self, uri: String, identity: LocalFolderIdentity) -> Result<(), String> {
        let schema = self.docs.session.as_ref().map(|session| session.app.io.artifact_schema.clone()).ok_or("session missing")?;
        let stored = backbone_folder_read_answer(&backbone_folder_call(&backbone_folder_request(BackboneFolderVerb::Read, &uri, &identity.document_id, None), None).await?)?;
        let written = match stored {
            Some(bytes) => {
                self.restore_document_archive_bytes(&bytes).await?;
                archive_digest(&bytes)
            }
            None => self.docs.write_host_route_archive(&uri, &identity.document_id, &schema, &self.plugins).await?,
        };
        self.history.host_route_folder = Some(HostRouteFolder { uri: uri.clone(), document_id: identity.document_id.clone(), schema, written, written_cursor: self.history.history_cursor });
        self.sync.sync_backbone_uri = Some(uri.clone());
        if let Some(path) = uri.strip_prefix("folder://") {
            self.history.ensure_local_folder_bindings();
            self.history.remember_local_folder(LocalFolderBinding { document_id: identity.document_id, plugin_id: identity.plugin_id, app_id: identity.app_id, folder: LocalFolderRef::Path { path: path.to_string() } });
        }
        Ok(())
    }
}

