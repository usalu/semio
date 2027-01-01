//! 📂 Owns one picked natural file until its fresh program and archive can be mounted.
use super::*;
use semio_renderer_wgpu_program_bridge::{NativeMediaDeclaration, ProgramFault, ProgramMediaPlaybackResource};
use std::{io::Read, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicU8, Ordering}}};

pub struct NativeOpenedFile {
    pub program: ProgramBridgeEntry,
    pub source_instance: u32,
    pub instance: u32,
    pub document_id: String,
    pub name: String,
    pub folder: PathBuf,
    published: bool,
    kept_output: bool,
}

/// 🎯️ The declared native editor that will receive exported natural media.
pub struct NativeMediaArtifactTarget {
    pub program: ProgramBridgeEntry,
    pub app: String,
    pub declaration: NativeMediaDeclaration,
}

impl NativeOpenedFile {
    /// 🗂️ A fresh instance holding a kept document read back from its `folder`, to be published or destroyed.
    pub fn kept(program: ProgramBridgeEntry, name: String, source_instance: u32, instance: u32, document_id: String, folder: PathBuf) -> Self {
        Self { program, source_instance, instance, document_id, name, folder, published: false, kept_output: false }
    }

    pub fn publish(mut self) { self.published = true; }

    /// 📌️ Signals that a committed output belongs in the catalog while the current editor stays mounted.
    pub fn is_kept_output(&self) -> bool { self.kept_output }
}

impl Drop for NativeOpenedFile {
    fn drop(&mut self) {
        if !self.published { self.program.destroy_app(self.instance); }
    }
}

impl OpeningState {
    pub fn start_native_file_open(
        &mut self, program: ProgramBridgeEntry, app: String, source_instance: u32,
        declaration: NativeMediaDeclaration, folder: PathBuf, label: String, source: Option<PathBuf>,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() {
            return false;
        }
        let plugin_id = program.plugin_id.clone();
        let app_id = app.clone();
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let pending = ShellDetached::spawn(async move {
            open_native_file(program, app, source_instance, declaration, folder, source, worker_cancel, worker_progress).await
                .map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

impl OpeningState {
    /// 🎧️ Captures mounted playback and imports it through the target editor's natural format.
    pub fn start_native_media_artifact(
        &mut self, source: ProgramBridgeEntry, declaration: NativeMediaDeclaration,
        selection: ProgramMediaPlaybackResource, target: NativeMediaArtifactTarget, folder: PathBuf,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() { return false; }
        let plugin_id = target.program.plugin_id.clone();
        let app_id = target.app.clone();
        let label = declaration.filename().to_owned();
        let name = label.clone();
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let pending = ShellDetached::spawn_io_waking(async move {
            let result = async {
                if worker_cancel.is_cancelled_now() { return Ok(None); }
                let instance = selection.instance;
                let owner = source.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
                let maximum = target.declaration.natural_file_payload_limit().await?;
                let captured = source.capture_selected_native_media(&owner, &declaration, &selection, maximum,
                    || worker_cancel.is_cancelled_now(), |bytes| {
                        let limit = maximum.max(1) as u128;
                        let completed = u128::from(bytes).min(limit);
                        worker_progress.store(1 + (completed * 79 / limit) as u8, Ordering::Release);
                    }).await?;
                let Some(bytes) = captured else { return Ok(None); };
                worker_progress.store(81, Ordering::Release);
                let Some(mut imported) = import_native_bytes(target.program, &target.app, instance, &target.declaration,
                    folder, name, bytes, &worker_cancel).await? else { return Ok(None); };
                imported.kept_output = true;
                worker_progress.store(96, Ordering::Release);
                keep_native_import(imported, &target.app, &worker_cancel).await
            }.await;
            result.map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }

    /// 📦️ Opens a portable or canonical archive under the existing native document owner.
    pub fn start_native_archive_import(
        &mut self, program: ProgramBridgeEntry, app: String, source_instance: u32,
        folder: PathBuf, label: String, source: Option<PathBuf>,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() { return false; }
        let (plugin_id, app_id) = (program.plugin_id.clone(), app.clone());
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let pending = ShellDetached::spawn_io_waking(async move {
            open_native_archive(program, app, source_instance, folder, source, worker_cancel, worker_progress).await
                .map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

async fn open_native_archive(
    program: ProgramBridgeEntry, app: String, source_instance: u32, folder: PathBuf, source: Option<PathBuf>,
    cancel: CancelToken, progress: Arc<AtomicU8>,
) -> Result<Option<NativeOpenedFile>, String> {
    use std::io::{Seek, SeekFrom};
    if cancel.is_cancelled_now() { return Ok(None); }
    let Some(path) = (match source {
        Some(path) => Some(path),
        None => ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(["semio-archive"], false)).await.into_iter().next(),
    }) else { return Ok(None); };
    if cancel.is_cancelled_now() { return Ok(None); }
    let (mut file, extent) = open_selected_file(&path, u64::MAX)?;
    let mut magic = [0; 8];
    let mut prefix = 0;
    while prefix < magic.len() {
        let count = file.read(&mut magic[prefix..]).map_err(|error| error.to_string())?;
        if count == 0 { break; }
        prefix += count;
    }
    file.seek(SeekFrom::Start(0)).map_err(|error| error.to_string())?;
    let portable = prefix == magic.len() && is_portable_archive_magic(&magic);
    let encoded = if portable {
        match protocol::os_spr::portable::read_portable_canonical(&mut file, &|| cancel.is_cancelled_now()) {
            Ok(bytes) => bytes, Err(_) if cancel.is_cancelled_now() => return Ok(None), Err(error) => return Err(error.to_string()),
        }
    } else {
        if extent > protocol::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64 { return Err("archive-file.inadmissible-extent".into()); }
        let mut bytes = Vec::with_capacity(extent as usize);
        let mut page = [0; 65536];
        loop {
            if cancel.is_cancelled_now() { return Ok(None); }
            let count = file.read(&mut page).map_err(|error| error.to_string())?;
            if count == 0 { break; }
            if bytes.len().saturating_add(count) > extent as usize { return Err("archive-file.source-changed".into()); }
            bytes.extend_from_slice(&page[..count]);
            progress.store((bytes.len() as u64 * 40 / extent) as u8, Ordering::Release);
            semio_framework_async::yield_once().await;
        }
        if bytes.len() as u64 != extent { return Err("archive-file.source-changed".into()); }
        bytes
    };
    if cancel.is_cancelled_now() { return Ok(None); }
    progress.store(40, Ordering::Release);
    let archive = protocol::os_spr::decode_document_archive_bytes(&encoded).await.map_err(|error| error.to_string())?;
    let instance = program.create_app(&app).await.map_err(|error| error.to_string())?;
    let mut opened = NativeOpenedFile { program, source_instance, instance, document_id: String::new(),
        name: path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned(), folder, published: false, kept_output: false };
    if cancel.is_cancelled_now() { return Ok(None); }
    opened.program.load_app_document_archive(instance, &archive).await.map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() { return Ok(None); }
    let owner = opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    let document = owner.parent_document_id.as_deref().ok_or("archive-file.no-document-identity")?;
    let roots = crate::native_archive_roots::read_archive_roots(&opened.program, &app, &owner, &archive, &cancel).await;
    if cancel.is_cancelled_now() { return Ok(None); }
    let roots = roots?;
    if cancel.is_cancelled_now() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner { return Ok(None); }
    let blobs = semio_framework_blob_folder::BlobFolder::in_folder(&opened.folder);
    if portable {
        let remaining = extent.saturating_sub(16 + encoded.len() as u64).max(1);
        progress.store(50, Ordering::Release);
        let restored = protocol::os_spr::portable::restore_portable_content(&mut file, &roots,
            &mut |hash, bytes| blobs.write_content(bytes).map_err(|error| std::io::Error::other(error.to_string())).and_then(|address| {
                if address == semio_framework_replication_mutation::address_text(&hash) { Ok(()) } else { Err(std::io::Error::other("archive-file.blob-address")) }
            }),
            &mut |hash| match blobs.read(&hash).map_err(|error| std::io::Error::other(error.to_string()))? {
                semio_framework_blob_folder::BlobRead::Present(bytes) => Ok(Some(bytes)),
                semio_framework_blob_folder::BlobRead::Pending => Ok(None),
            }, &|| cancel.is_cancelled_now(), &mut |count, bytes| {
                let consumed = (bytes + 4 * count).min(remaining);
                progress.store(50 + (45 * consumed / remaining) as u8, Ordering::Release);
            });
        if cancel.is_cancelled_now() { return Ok(None); }
        restored.map_err(|error| error.to_string())?;
        if file.metadata().map_err(|error| error.to_string())?.len() != extent { return Err("archive-file.source-changed".into()); }
    } else {
        let links = roots.iter().map(semio_framework_replication_mutation::byte_link).collect::<Result<Vec<_>, _>>().map_err(|error| format!("archive-file.invalid-root: {error:?}"))?;
        let links: Vec<_> = links.into_iter().map(|link| (link.hash, link.kind)).collect();
        let staging = semio_framework_blob_folder::guest_staging();
        let sources: Vec<_> = staging.iter().collect();
        blobs.secure(&sources, &links, &|hash, kind, bytes| {
            semio_framework_replication_mutation::byte_links(&semio_framework_replication_mutation::ByteTreeLink { hash, kind }, bytes).ok()
                .map(|children| children.into_iter().map(|child| (child.hash, child.kind)).collect())
        }, &|| cancel.is_cancelled_now(), &mut |_| {}, &mut std::collections::HashSet::new()).map_err(|error| error.to_string())?;
    }
    if cancel.is_cancelled_now() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner { return Ok(None); }
    let schema = opened.program.manifest.apps.iter().find(|candidate| candidate.id == app)
        .map(|candidate| candidate.io.artifact_schema.as_str()).ok_or("archive-file.lost-declared-editor")?;
    let storage = store_sync::sync::FolderEventLogStorage::new(opened.folder.clone());
    storage.create_archive_if_absent(document, schema, &encoded).await.map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() { return Ok(None); }
    if !storage.archive_matches(document, &encoded, || cancel.is_cancelled_now()).map_err(|error| error.to_string())? { return Err("archive-file.archive-unverified".into()); }
    opened.document_id = document.to_owned();
    Ok(Some(opened))
}

async fn open_native_file(
    program: ProgramBridgeEntry, app: String, source_instance: u32, declaration: NativeMediaDeclaration,
    folder: PathBuf, source: Option<PathBuf>, cancel: CancelToken, progress: Arc<AtomicU8>,
) -> Result<Option<NativeOpenedFile>, String> {
    if cancel.is_cancelled_now() { return Ok(None); }
    if declaration.open_extensions().is_empty() { return Err("open-file.no-declared-extension".into()); }
    let Some(path) = (match source {
        Some(path) => Some(path),
        None => ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(declaration.open_extensions().iter().map(String::as_str), false)).await.into_iter().next(),
    }) else { return Ok(None); };
    if cancel.is_cancelled_now() { return Ok(None); }
    if !declaration.accepts_open_path(&path) { return Err("open-file.no-native-codec".into()); }
    if !route_native_pick(&path, &cancel)? { return Ok(None); }
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
    if declaration.natural_pdf_source().is_none() {
        let maximum_bytes = declaration.natural_file_payload_limit().await?;
        let Some(bytes) = read_selected_file(&path, maximum_bytes, || cancel.is_cancelled_now()).await? else { return Ok(None); };
        let Some(opened) = import_native_bytes(program, &app, source_instance, &declaration, folder, name, bytes, &cancel).await? else { return Ok(None); };
        return keep_native_import(opened, &app, &cancel).await;
    }
    let (file, extent) = open_selected_file(&path, u32::MAX as u64)?;
    let mut retained = None;
    let imported = program.import_native_pdf_source(
        &app, &declaration, file, extent as u32, &cancel,
        |done, total| progress.store((done * 100 / total) as u8 + 1, Ordering::Release),
        |instance| retained = Some(NativeOpenedFile::kept(program.clone(), name.clone(), source_instance, instance, String::new(), folder.clone())),
    ).await?;
    if imported.is_none() { return Ok(None); }
    keep_native_import(retained.ok_or("open-file.lost-source-instance")?, &app, &cancel).await
}

/// 📥️ Imports natural bytes into a fresh, unpublished actor.
async fn import_native_bytes(
    program: ProgramBridgeEntry, app: &str, source_instance: u32, declaration: &NativeMediaDeclaration,
    folder: PathBuf, name: String, bytes: Vec<u8>, cancel: &CancelToken,
) -> Result<Option<NativeOpenedFile>, String> {
    if cancel.is_cancelled_now() { return Ok(None); }
    let instance = program.create_app(app).await.map_err(|error| error.to_string())?;
    let opened = NativeOpenedFile::kept(program, name, source_instance, instance, String::new(), folder);
    if cancel.is_cancelled_now() || !wait_native_file_import(cancel, opened.program.import_native_file(instance, declaration, bytes)).await? {
        return Ok(None);
    }
    Ok(Some(opened))
}

/// 🗂️ Keeps an imported actor's archive only after its document identity and bytes can be verified.
async fn keep_native_import(mut opened: NativeOpenedFile, app: &str, cancel: &CancelToken) -> Result<Option<NativeOpenedFile>, String> {
    let instance = opened.instance;
    if cancel.is_cancelled_now() { return Ok(None); }
    let owner = opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    let document = owner.parent_document_id.as_deref().ok_or("open-file.no-document-identity")?;
    let archive = opened.program.read_app_document_archive(instance).await.map_err(|error| error.to_string())?;
    let schema = opened.program.manifest.apps.iter().find(|candidate| candidate.id == app)
        .map(|candidate| candidate.io.artifact_schema.as_str()).ok_or("open-file.lost-declared-editor")?;
    let encoded = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
    if cancel.is_cancelled_now() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner {
        return Ok(None);
    }
    if cancel.is_cancelled_now() { return Ok(None); }
    let storage = store_sync::sync::FolderEventLogStorage::new(opened.folder.clone());
    let created = storage.create_archive_if_absent(document, schema, &encoded).await.map_err(|error| error.to_string())?;
    if opened.is_kept_output() && !created { return Err("media-artifact.destination-identity-exists".into()); }
    let before_publish_cancelled = || !opened.is_kept_output() && cancel.is_cancelled_now();
    let readback = storage.archive_matches(document, &encoded, before_publish_cancelled);
    if before_publish_cancelled() { return Ok(None); }
    if !readback.map_err(|error| error.to_string())? { return Err("open-file.archive-unverified".into()); }
    opened.document_id = document.to_owned();
    Ok(Some(opened))
}

/// 🗣️ The refusal notice of the shared picked-file vocabulary with `{file}` filled, every language joined like React's unknown-locale rendering because this task holds no locale.
fn native_refusal_text(reason: semio_os_io::PickedFileRefusal, file: &str) -> String {
    picked_file_refusal_text(reason.as_str(), file, None)
}

/// 📖️ The picked file as a bounded random-access package source; a failed read is `None` and a cancel is the task's own token.
struct NativePickSource<'a> {
    path: &'a Path,
    size: u64,
    cancel: &'a CancelToken,
}

impl semio_os_io::PackageSource for NativePickSource<'_> {
    fn size(&self) -> u64 { self.size }
    fn read(&self, start: u64, end: u64) -> Option<Vec<u8>> {
        use std::io::{Seek, SeekFrom};
        let mut file = std::fs::File::open(self.path).ok()?;
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        file.take(end.saturating_sub(start)).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }
    fn cancelled(&self) -> bool { self.cancel.is_cancelled_now() }
}

/// 🧭️ The registered global format catalog as the picked-file routing port: the editor is already chosen by the declaration, so the owner of a kind is the kind itself, and only the registered revision and package claims can refuse.
struct GlobalFormatCatalog;

impl semio_os_io::PickedFileCatalog for GlobalFormatCatalog {
    fn descriptors(&self) -> Vec<semio_os_io::FormatDescriptor> {
        semio_os_io::format_catalog().read().map(|catalog| catalog.values().cloned().collect()).unwrap_or_default()
    }
    fn artifact_ref_of(&self, kind_id: &str) -> Option<String> { Some(kind_id.to_string()) }
}

/// 📂️ Routes the picked file through the one resolution and content check React's Open file runs before any document is created. `Ok(false)` is a cancel; an ambiguous name or content that contradicts it is refused with the shared notice text. A name the catalog does not know proceeds, because here the declared editor, not the catalog, chose the extension the picker admitted.
fn route_native_pick(path: &Path, cancel: &CancelToken) -> Result<bool, String> {
    use semio_os_io::{PickedFileRefusal, PickedFileRoute};
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let size = std::fs::metadata(path).map_err(|error| error.to_string())?.len();
    let source = NativePickSource { path, size, cancel };
    let head = |bytes: usize| semio_os_io::PackageSource::read(&source, 0, (bytes as u64).min(size)).unwrap_or_default();
    match semio_os_io::route_picked_file(Some(&GlobalFormatCatalog), name, None, &head, Some(&source)) {
        Err(semio_os_io::PackageSniffCancelled) => Ok(false),
        Ok(PickedFileRoute::Refused(reason @ (PickedFileRefusal::FormatAmbiguous | PickedFileRefusal::ContentMismatch))) => Err(native_refusal_text(reason, name)),
        Ok(_) => Ok(true),
    }
}

/// 🛑 Drops a cancelled import request so the kernel can retire its abandoned command.
async fn wait_native_file_import(
    cancel: &CancelToken,
    request: impl std::future::Future<Output = Result<(), String>>,
) -> Result<bool, String> {
    match semio_framework_async::select2(cancel.cancelled(), request).await {
        semio_framework_async::Either::Left(()) => Ok(false),
        semio_framework_async::Either::Right(result) => result.map(|()| true),
    }
}

fn open_selected_file(path: &Path, maximum_bytes: u64) -> Result<(std::fs::File, u64), String> {
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > maximum_bytes {
        return Err("open-file.inadmissible-extent".into());
    }
    Ok((file, metadata.len()))
}

async fn read_selected_file(path: &Path, maximum_bytes: usize, cancelled: impl Fn() -> bool) -> Result<Option<Vec<u8>>, String> {
    let (file, extent) = open_selected_file(path, maximum_bytes as u64)?;
    let mut input = file.take(maximum_bytes as u64 + 1);
    let mut data = Vec::with_capacity(extent as usize);
    let mut page = [0; 4096];
    loop {
        if cancelled() { return Ok(None); }
        let count = input.read(&mut page).map_err(|error| error.to_string())?;
        if count == 0 { break; }
        if data.len() + count > maximum_bytes { return Err("open-file.input-cap-exceeded".into()); }
        data.extend_from_slice(&page[..count]);
        semio_framework_async::yield_once().await;
    }
    if data.len() as u64 != extent { return Err("open-file.size-changed".into()); }
    Ok(Some(data))
}

pub fn native_local_documents() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("S_DATA_DIR").map(PathBuf::from).filter(|path| path.is_absolute()) {
        return Some(path.join("documents"));
    }
    #[cfg(target_os = "windows")]
    let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    root.filter(|path| path.is_absolute()).map(|path| path.join("semio/documents"))
}

fn is_portable_archive_magic(magic: &[u8; 8]) -> bool { magic == b"SEMIOAP1" }

#[cfg(test)]
mod tests {
    #[test]
    fn native_archive_detects_magic() {
        assert!(super::is_portable_archive_magic(b"SEMIOAP1"));
        assert!(!super::is_portable_archive_magic(b"SEMIOAP0"));
        assert!(!super::is_portable_archive_magic(b"NOT-AP1!"));
    }
}
