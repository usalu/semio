from pathlib import Path
import difflib

ticket = Path(__file__).resolve().parent
engine = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
bridge = engine / "🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu"
staging = engine / "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
dispatch = staging / "🔀️actions/🎬️shell-actions/🎯️dispatch-action"
opening = staging / "📂️doc-open/🎨️theme-file-import-and-accessibility"
patch = []

def put(path, original, changed):
    assert len(str(path.resolve()).encode("utf-16-le")) // 2 <= 256, path
    patch.extend(difflib.unified_diff(original.splitlines(keepends=True),
        changed.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))

def replace(path, changes):
    before = path.read_text()
    after = before
    for original, changed in changes:
        assert after.count(original) == (2 if original == "match exchange(request).await?" else 1), (path, original)
        after = after.replace(original, changed)
    put(path, before, after)

exchange = bridge / "🧳️wasm-program-exchange/🦀️.rs"
drive = "    pub(crate) async fn drive_observed_archive(client: &KernelClient, instance_id: u32, mut host: protocol::DocumentArchiveLoadHost, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus)) -> Result<u64, ProgramFault> {"
before = exchange.read_text()
start = before.index(drive)
end = before.index("    /// 🎠️ H3-wgpu-native", start)
code = drive.replace("mut host:", "host:") + """
        run_native_archive(client, instance_id, host, cancelled, progress, None).await
    }

    pub(crate) async fn run_native_archive(
        client: &KernelClient, instance: u32, host: protocol::DocumentArchiveLoadHost,
        cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus),
        continuation: Option<semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation<'_>>,
    ) -> Result<u64, ProgramFault> {
        client.drive_native_archive(instance, host, next_seq, cancelled, progress,
            async |frames| observe_ephemeral(instance, frames).await,
            |fault| app_frame_error_message(fault, &[]), continuation).await
    }

"""

archive_drive = before[:start] + code + before[end:]
initial = archive_drive.index("/// ⏹️ The refusal of a whole-document load")
last = archive_drive.index('#[cfg(not(target_arch = "wasm32"))]', archive_drive.index("const DOCUMENT_LOAD_CANCELLED:", initial))
archive_drive = archive_drive[:initial] + archive_drive[last:]
assert archive_drive.count("pub(super) fn next_seq()") == 1
put(exchange, before, archive_drive.replace("pub(super) fn next_seq()", "pub(crate) fn next_seq()"))

doors = bridge / "🌉️program-bridge-entry/🎛️handle-doors.rs"
hook = "    /// 🗃️ `loadAppDocumentArchive` with its cancellation and per-status progress."
replace(doors, [(hook, """    /// 📥️ Loads a chosen native archive through its original file and bounded page worker.
    pub async fn load_native_archive_file(
        &self, instance: u32, source: std::fs::File,
        folder: std::sync::Arc<store::sync::FolderEventLogStorage>, cancel: &semio_framework_async::CancelToken,
        canonical: impl FnMut(u64,u64) + Send + 'static,
        closure: std::sync::Arc<dyn Fn(store::sync::BlobClosureImportProgress) + Send + Sync>,
        mut progress: impl FnMut(&protocol::DocumentArchiveLoadStatus),
    ) -> Result<(), ProgramFault> {
        let sequence = wasm_program_exchange::next_seq();
        let client = self.client();
        let (owner, bytes) = client.prepare_native_archive_transfer(instance, sequence, source, folder, cancel, canonical).await?;
        let archive = protocol::decode_document_archive_bytes(&bytes).await.map_err(|error| error.to_string())?;
        drop(bytes);
        let transfer = semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation { owner, cancel, progress: closure };
        wasm_program_exchange::run_native_archive(client, instance, protocol::DocumentArchiveLoadHost::new(archive),
            &|| cancel.is_cancelled_now(), &mut progress, Some(transfer)).await.map(|_| ())
    }

""" + hook)])

def add(path, source):
    assert not path.exists(), path
    put(path, "", (ticket / source).read_text())

add(opening / "📥️document-archive.rs", "native-portable-shell-open.rs")
marker = "mod native_file_open;\n"
replace(opening / "🦀️.rs", [(marker, marker + """#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️document-archive.rs"]
mod native_document_archive;
""")])
replace(opening / "📂️open.rs", [
    ("fn open_selected_file(", "pub(super) fn open_selected_file("),
])
add(dispatch / "📥️document-archive.rs", "native-portable-shell-action.rs")
route = "            if action.action == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID {"
path = dispatch / "🦀️.rs"
base = path.read_text()
assert base.count(route) == 2, path
a = base.index(route)
above = base.rfind('            #[cfg(not(target_arch = "wasm32"))]', 0, a)
assert 0 <= a - above < 90, base[a-180:a]
staged = base[:above] + """            #[cfg(not(target_arch = "wasm32"))]
            if action.action == semio_framework::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID {
                return self.start_native_archive_import(&action);
            }
""" + base[above:]
marker = "mod native_file_open;"
assert staged.count(marker) == 1
staged = staged.replace(marker, marker + """
#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️document-archive.rs"]
mod native_document_archive;""")
put(path, base, staged)
folders = staging / "🪝️window-actions/📎️local-folders"
folder_driver = folders / "📥️restore.rs"
replace(folder_driver, [
    ("pub async fn restore(", "pub async fn restore<S: Send>("),
    ("mut exchange: impl for<'r> FnMut(Request<'r>) -> std::pin::Pin<Box<dyn Future<Output = Result<Reply, String>> + Send + 'r>>",
     "state: &mut S,\n    mut exchange: impl for<'r> FnMut(&'r mut S, Request<'r>) -> std::pin::Pin<Box<dyn Future<Output = Result<Reply, String>> + Send + 'r>>"),
    ("match exchange(request).await?", "match exchange(state, request).await?"),
    ("match exchange(Request { key, action: Action::Finish }).await?", "match exchange(state, Request { key, action: Action::Finish }).await?"),
    ("match exchange(Request { key, action: Action::Publish }).await?", "match exchange(state, Request { key, action: Action::Publish }).await?"),
    ("match exchange(Request { key, action: Action::Cancel }).await", "match exchange(state, Request { key, action: Action::Cancel }).await"),
])

entry = bridge / "🌉️program-bridge-entry/🦀️.rs"
before = entry.read_text()
a = before.index("    /// 📬 Sends one scoped folder record request")
b = before.index("    pub async fn load_app_document_archive(", a)
put(entry, before, before[:a] + """    /// 🪪️ Reserves the exact native Folder archive operation through its final acknowledgement.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn hold_native_folder_archive<'a>(
        &self, instance: u32, operation: Option<u64>, folder: std::sync::Arc<protocol::sync::FolderEventLogStorage>,
        cancel: &'a semio_framework_async::CancelToken,
    ) -> Result<semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation<'a>, ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        let sequence = operation.unwrap_or_else(wasm_program_exchange::next_seq);
        let owner = client.prepare_native_kept_archive_transfer(instance, sequence, folder)?;
        Ok(semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation { owner, cancel, progress: std::sync::Arc::new(|_| {}) })
    }

    /// 📬️ Returns a paged Folder response after all correlated original host effects settle.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn exchange_folder_archive(
        &self, request: protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadRequest<'_>,
        transfer: &mut semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation<'_>,
    ) -> Result<protocol::channel::archive_ingress::folder_archive_load::FolderArchiveLoadReply, String> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        client.exchange_native_kept_archive(request, transfer).await
    }

    /// 🧾️ Waits for the original Folder archive command or paged submission to publish and acknowledge.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn finish_native_folder_archive(
        &self, transfer: semio_renderer_wgpu_kernel_pool::NativeArchiveContinuation<'_>,
        bytes: Option<&[u8]>,
    ) -> Result<(), ProgramFault> {
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        let host = match bytes {
            Some(bytes) => protocol::DocumentArchiveLoadHost::new(protocol::decode_document_archive_bytes(bytes).await.map_err(|error| error.to_string())?),
            None => protocol::DocumentArchiveLoadHost::admitted(transfer.owner.operation()),
        };
        let cancel = transfer.cancel;
        wasm_program_exchange::run_native_archive(client, transfer.owner.instance(), host,
            &|| cancel.is_cancelled_now(), &mut |_| {}, Some(transfer)).await.map(|_| ())
    }

""" + before[b:])

folder_root = folders / "🦀️.rs"
before = folder_root.read_text()
a = before.index("    pub async fn restore_folder_archive(")
b = before.index("    /// 🗃️ Loads one encoded document archive", a)
part = before[a:b]
part = part.replace("let storage = store_sync::sync::FolderEventLogStorage::new(std::path::PathBuf::from(path));",
"""let storage = std::sync::Arc::new(store_sync::sync::FolderEventLogStorage::new(std::path::PathBuf::from(path)));
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned().ok_or("plugin missing")?;
        let cancel = semio_framework_async::CancelToken::root_now();""")
part = part.replace("let cancelled = || false;", "let cancelled = || cancel.is_cancelled_now();")
part = part.replace("            self.restore_document_archive_bytes(&bytes).await?;", """            let transfer = plugin.hold_native_folder_archive(session.instance_id, None, storage, &cancel).map_err(|error| error.to_string())?;
            plugin.finish_native_folder_archive(transfer, Some(&bytes)).await.map_err(|error| error.to_string())?;
            self.as_session().refresh_history_snapshot().await;
            self.refresh_ui(UiDirtyScope::Full).await?;""")
part = part.replace("""        }
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned().ok_or("plugin missing")?;
        let sequence""", """        }
        let sequence""")
part = part.replace("""        native_restore::restore(&storage, source, key, document_id, schema, cancelled,
            |request| { let plugin = plugin.clone(); Box::pin(async move { plugin.exchange_folder_archive(request).await }) }).await?;
        plugin.finish_paged_folder_archive(session.instance_id, operation).await.map_err(|error| error.to_string())?;""",
"""        let transfer = plugin.hold_native_folder_archive(session.instance_id, Some(operation), storage.clone(), &cancel).map_err(|error| error.to_string())?;
        let mut state = (plugin.clone(), transfer);
        native_restore::restore(&storage, source, key, document_id, schema, cancelled, &mut state,
            |(plugin, transfer), request| Box::pin(async move { plugin.exchange_folder_archive(request, transfer).await })).await?;
        plugin.finish_native_folder_archive(state.1, None).await.map_err(|error| error.to_string())?;""")
assert "finish_paged_folder_archive" not in part
put(folder_root, before, before[:a] + part + before[b:])
(ticket / "native-archive-import.DRAFT.patch").write_text("".join(patch))
print("staged native archive import")
