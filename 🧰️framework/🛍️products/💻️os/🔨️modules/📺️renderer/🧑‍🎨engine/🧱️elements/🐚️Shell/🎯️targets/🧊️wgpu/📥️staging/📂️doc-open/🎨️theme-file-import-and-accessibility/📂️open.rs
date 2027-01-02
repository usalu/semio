//! 📂 Owns one picked natural file until its fresh program and archive can be mounted.
use super::*;
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_renderer_wgpu_program_bridge::{NativeMediaDeclaration, NativeWindowWitness, ProgramFault, ProgramMediaPlaybackResource};
use std::{io::Read, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicU8, Ordering}}};

pub struct NativeOpenedFile {
    pub program: ProgramBridgeEntry,
    pub source_instance: u32,
    pub source_app: Option<String>,
    pub app_id: String,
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
    pub fn kept(program: ProgramBridgeEntry, app_id: String, name: String, source_instance: u32, instance: u32, document_id: String, folder: PathBuf) -> Self {
        Self { program, source_instance, source_app: None, app_id, instance, document_id, name, folder, published: false, kept_output: false }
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
    /// 🪟️ Cancels an Open bound to this exact retiring pane mount.
    pub fn cancel_native_open_for_mount(&mut self, window: &str, mount: &str) -> bool {
        let Some(opening) = self.document_opening.as_mut() else { return false; };
        if !opening.running() || !opening.native_file_window.as_ref().is_some_and(|(id, original, _)| id == window && original == mount) { return false; }
        if let Some(cancel) = &opening.cancel { cancel.cancel_now(); }
        opening.cancel_requested = true; true
    }

    pub fn start_native_file_open(
        &mut self, program: ProgramBridgeEntry, app: String, source_instance: u32,
        declaration: NativeMediaDeclaration, folder: PathBuf, label: String, source: Option<PathBuf>, window: Option<(String, String, NativeWindowWitness)>, origin_live: Arc<dyn Fn() -> bool + Send + Sync>, origin_revoked: impl std::future::Future<Output = ()> + Send + 'static, locale: String,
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
        let worker_window = window.as_ref().map(|(_, _, witness)| witness.clone());
        let worker_origin = origin_live.clone();
        let pending = ShellDetached::spawn_io_waking(async move {
            open_native_file(program, app, source_instance, declaration, folder, source, worker_cancel, worker_progress, worker_window, &*worker_origin, origin_revoked, locale).await
                .map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_file_window = window;
        opening.native_file_origin = Some(origin_live);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

impl OpeningState {
    /// 🎧️ Captures mounted playback and imports it through the target editor's natural format.
    pub fn start_native_media_artifact(
        &mut self, source: ProgramBridgeEntry, source_app: &str, declaration: NativeMediaDeclaration,
        selection: ProgramMediaPlaybackResource, target: NativeMediaArtifactTarget, folder: PathBuf,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() { return false; }
        let plugin_id = target.program.plugin_id.clone();
        let app_id = target.app.clone();
        let media_source = NativeMediaNoticeOwner {
            plugin_id: source.plugin_id.clone(), app_id: source_app.to_owned(), instance: selection.instance,
            window_id: selection.window_id.clone(), package: source.package_id.clone(), component: source.component_sha256.clone(),
        };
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
                    folder, name, bytes, &worker_cancel, std::future::pending()).await? else { return Ok(None); };
                imported.kept_output = true;
                worker_progress.store(96, Ordering::Release);
                keep_native_import(imported, || worker_cancel.is_cancelled_now()).await.map_err(ProgramFault::from)
            }.await;
            result.map(ShellDocumentOpenAnswer::NativeFile)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.native_media_source = Some(media_source);
        opening.cancel = Some(cancel);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }

    /// 📦️ Opens a portable or canonical archive under the existing native document owner.
    pub fn start_native_archive_import(
        &mut self, program: ProgramBridgeEntry, app: String, source_instance: u32,
        folder: PathBuf, label: String, source: Option<PathBuf>, window: Option<(String, String, NativeWindowWitness)>, origin_live: Arc<dyn Fn() -> bool + Send + Sync>, origin_revoked: impl std::future::Future<Output = ()> + Send + 'static,
    ) -> bool {
        if self.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.native_media_save.is_some() { return false; }
        let (plugin_id, app_id) = (program.plugin_id.clone(), app.clone());
        let cancel = CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let progress = Arc::new(AtomicU8::new(0));
        let worker_progress = progress.clone();
        let worker_window = window.as_ref().map(|(_, _, witness)| witness.clone());
        let worker_origin = origin_live.clone();
        let pending = ShellDetached::spawn_io_waking(async move {
            open_native_archive(program, app, source_instance, folder, source, worker_cancel, worker_progress, worker_window, &*worker_origin, origin_revoked).await
                .map(ShellDocumentOpenAnswer::NativeFile).map_err(ProgramFault::from)
        });
        let mut opening = ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, None, Some(pending));
        opening.cancel = Some(cancel);
        opening.native_file_window = window;
        opening.native_file_origin = Some(origin_live);
        opening.native_transfer_progress = progress;
        self.document_opening = Some(opening);
        true
    }
}

async fn open_native_archive(
    program: ProgramBridgeEntry, app: String, source_instance: u32, folder: PathBuf, source: Option<PathBuf>,
    cancel: CancelToken, progress: Arc<AtomicU8>, window: Option<NativeWindowWitness>, origin_live: &(dyn Fn() -> bool + Sync), origin_revoked: impl std::future::Future<Output = ()> + Send,
) -> Result<Option<NativeOpenedFile>, String> {
    use std::io::{Seek, SeekFrom};
    let generation = program.clone();
    let cancelled = || native_open_cancelled(&cancel, window.as_ref()) || !origin_live() || !generation.native_generation_is_active();
    if cancelled() { return Ok(None); }
    let Some(path) = (match source {
        Some(path) => Some(path),
        None => ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(["semio-archive"], false)).await.into_iter().next(),
    }) else { return Ok(None); };
    if cancelled() { return Ok(None); }
    let (mut file, metadata) = open_selected_file(&path, u64::MAX)?;
    let extent = metadata.len();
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
        match protocol::os_spr::portable::read_portable_canonical(&mut file, &|| cancelled()) {
            Ok(bytes) => bytes, Err(_) if cancelled() => return Ok(None), Err(error) => return Err(error.to_string()),
        }
    } else {
        if extent > protocol::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64 { return Err("archive-file.inadmissible-extent".into()); }
        let length = usize::try_from(extent).map_err(|_| "archive-file.inadmissible-extent")?;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length).map_err(|_| "archive-file.inadmissible-extent")?;
        let mut page = [0; 65536];
        loop {
            if cancelled() { return Ok(None); }
            let count = file.read(&mut page).map_err(|error| error.to_string())?;
            if count == 0 { break; }
            if bytes.len().saturating_add(count) > length { return Err("archive-file.source-changed".into()); }
            bytes.extend_from_slice(&page[..count]);
            progress.store((bytes.len() as u64 * 40 / extent) as u8, Ordering::Release);
            semio_framework_async::yield_once().await;
        }
        if bytes.len() as u64 != extent { return Err("archive-file.source-changed".into()); }
        bytes
    };
    if cancelled() { return Ok(None); }
    verify_picked_file_metadata(&file, &metadata).map_err(|_| "archive-file.source-changed")?;
    progress.store(40, Ordering::Release);
    let archive = protocol::os_spr::decode_document_archive_bytes(&encoded).await.map_err(|error| error.to_string())?;
    if cancelled() { return Ok(None); }
    let instance = program.create_app(&app).await.map_err(|error| error.to_string())?;
    let mut opened = NativeOpenedFile { program, source_instance, source_app: Some(app.clone()), app_id: app.clone(), instance, document_id: String::new(),
        name: path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned(), folder, published: false, kept_output: false };
    if cancelled() { return Ok(None); }
    let load = async { opened.program.load_app_document_archive(instance, &archive).await.map(|_| ()).map_err(|error| error.to_string()) };
    if !wait_native_file_import(&cancel, origin_revoked, load).await? { return Ok(None); }
    if cancelled() { return Ok(None); }
    let owner = opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    let document = owner.parent_document_id.as_deref().ok_or("archive-file.no-document-identity")?;
    let roots = crate::native_archive_roots::read_archive_roots(&opened.program, &app, &owner, &archive, &cancel).await;
    if cancelled() { return Ok(None); }
    let roots = roots?;
    if cancelled() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner { return Ok(None); }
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
            }, &|| cancelled(), &mut |count, bytes| {
                let consumed = (bytes + 4 * count).min(remaining);
                progress.store(50 + (45 * consumed / remaining) as u8, Ordering::Release);
            });
        if cancelled() { return Ok(None); }
        restored.map_err(|error| error.to_string())?;
        verify_picked_file_metadata(&file, &metadata).map_err(|_| "archive-file.source-changed")?;
    } else {
        let links = roots.iter().map(semio_framework_replication_mutation::byte_link).collect::<Result<Vec<_>, _>>().map_err(|error| format!("archive-file.invalid-root: {error:?}"))?;
        let links: Vec<_> = links.into_iter().map(|link| (link.hash, link.kind)).collect();
        let staging = semio_framework_blob_folder::guest_staging();
        let sources: Vec<_> = staging.iter().collect();
        blobs.secure(&sources, &links, &|hash, kind, bytes| {
            semio_framework_replication_mutation::byte_links(&semio_framework_replication_mutation::ByteTreeLink { hash, kind }, bytes).ok()
                .map(|children| children.into_iter().map(|child| (child.hash, child.kind)).collect())
        }, &|| cancelled(), &mut |_| {}, &mut std::collections::HashSet::new()).map_err(|error| error.to_string())?;
    }
    if cancelled() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner { return Ok(None); }
    let schema = opened.program.manifest.apps.iter().find(|candidate| candidate.id == app)
        .map(|candidate| candidate.io.artifact_schema.as_str()).ok_or("archive-file.lost-declared-editor")?;
    let storage = store_sync::sync::FolderEventLogStorage::new(opened.folder.clone());
    let Some(_) = storage.create_archive_if_absent_when(document, schema, &encoded, || !cancelled()).await.map_err(|error| error.to_string())? else { return Ok(None); };
    if cancelled() { return Ok(None); }
    let readback = storage.archive_matches(document, &encoded, &cancelled);
    if cancelled() { return Ok(None); }
    if !readback.map_err(|error| error.to_string())? { return Err("archive-file.archive-unverified".into()); }
    opened.document_id = document.to_owned();
    Ok(Some(opened))
}

/// 📂️ Checks direct native media and product-declared wrappers of its admitted natural suffixes.
pub fn native_natural_open_extension_accepted(declaration: &NativeMediaDeclaration, path: &Path) -> bool {
    declaration.accepts_open_path(path) || path.extension().and_then(|suffix| suffix.to_str()).is_some_and(|suffix|
        semio_os_io::native_single_file_zip_extensions(declaration.open_extensions()).any(|alias| alias.eq_ignore_ascii_case(suffix)))
}

async fn open_native_file(
    program: ProgramBridgeEntry, app: String, source_instance: u32, declaration: NativeMediaDeclaration,
    folder: PathBuf, source: Option<PathBuf>, cancel: CancelToken, progress: Arc<AtomicU8>, window: Option<NativeWindowWitness>, origin_live: &(dyn Fn() -> bool + Sync), origin_revoked: impl std::future::Future<Output = ()> + Send, locale: String,
) -> Result<Option<NativeOpenedFile>, String> {
    let generation = program.clone();
    let cancelled = || native_open_cancelled(&cancel, window.as_ref()) || !origin_live() || !generation.native_generation_is_active();
    if cancelled() { return Ok(None); }
    if declaration.open_extensions().is_empty() { return Err("open-file.no-declared-extension".into()); }
    let Some(path) = (match source {
        Some(path) => Some(path),
        None => {
            let extensions = declaration.open_extensions();
            let aliases = semio_os_io::native_single_file_zip_extensions(extensions);
            ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(extensions.iter().map(String::as_str).chain(aliases), false)).await.into_iter().next()
        }
    }) else { return Ok(None); };
    if cancelled() { return Ok(None); }
    if !native_natural_open_extension_accepted(&declaration, &path) { return Err("open-file.no-native-codec".into()); }
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
    let probe = semio_os_io::registered_native_picked_file_probe(&name);
    if let Some((probe, transport)) = probe.and_then(|probe| probe.zip_transport().map(|transport| (probe, transport))) {
        let maximum = transport.maximum_bytes.min(semio_framework::kernel::COMMAND_MAXIMUM_BYTES);
        let extent_limit = (maximum as u64).saturating_mul(2).saturating_add(5 * u64::from(u16::MAX) + 128);
        let (file, metadata) = open_selected_file(&path, extent_limit)?;
        let source = NativePickSource { file: &file, size: metadata.len(), cancelled: &cancelled };
        let unpacked = semio_os_io::read_single_file_zip(&source, transport.member_suffix, maximum, |done, total| {
            let percent = (done as u128 * 100 / total as u128) as u8;
            progress.store(NATIVE_PICK_READ_BASE + percent, Ordering::Release);
        });
        if cancelled() { return Ok(None); }
        let unpacked = unpacked.map_err(|error| {
            let reason = if error == semio_os_io::SingleFileZipRefusal::Limit { "file-too-large" } else { "content-mismatch" };
            picked_file_refusal_text(reason, &name, Some(&locale))
        })?;
        verify_picked_file_metadata(&file, &metadata)?;
        let head = &unpacked.bytes[..unpacked.bytes.len().min(probe.head_bytes())];
        let coordinate = probe.identify(head).ok_or_else(|| picked_file_refusal_text("content-mismatch", &name, Some(&locale)))?;
        let source_app = app.clone();
        let (app, declaration) = native_file_target(&program, app, declaration, Path::new(&unpacked.name), coordinate)?;
        if unpacked.bytes.len() > declaration.natural_file_payload_limit().await? { return Err("open-file.input-cap-exceeded".into()); }
        return finish_native_picked_file(program, app, source_instance, source_app, &declaration, folder, unpacked.name, unpacked.bytes, &cancel, &progress, cancelled, origin_revoked).await;
    }
    let initial_limit = if probe.is_some() {
        u64::MAX
    } else if declaration.natural_pdf_source().is_some() {
        u64::from(u32::MAX)
    } else {
        declaration.natural_file_payload_limit().await? as u64
    };
    if cancelled() { return Ok(None); }
    let (mut file, metadata) = open_selected_file(&path, initial_limit)?;
    let extent = metadata.len();
    if !route_native_pick(&path, &file, extent, &cancelled, &locale)? { return Ok(None); }
    std::io::Seek::rewind(&mut file).map_err(|error| error.to_string())?;
    if cancelled() { return Ok(None); }
    let source_app = app.clone();
    let (app, declaration, head) = if let Some(probe) = probe {
        let Some(head) = read_native_file_probe(&mut file, extent, probe.head_bytes(), &cancelled).await? else { return Ok(None); };
        verify_picked_file_metadata(&file, &metadata)?;
        let coordinate = probe.identify(&head).ok_or("open-file.content-probe-mismatch")?;
        if cancelled() { return Ok(None); }
        let (app, declaration) = native_file_target(&program, app, declaration, &path, coordinate)?;
        (app, declaration, head)
    } else {
        (app, declaration, Vec::new())
    };
    if declaration.natural_pdf_source().is_none() {
        let maximum_bytes = if probe.is_some() { declaration.natural_file_payload_limit().await? as u64 } else { initial_limit };
        let Some(bytes) = read_open_selected_file(file, metadata, maximum_bytes, head, cancelled, |done, total| {
            let percent = if done == total { 100 } else { ((done as u128 * 100 / total as u128) as u8).min(99) };
            progress.store(NATIVE_PICK_READ_BASE + percent, Ordering::Release);
        }).await? else { return Ok(None); };
        return finish_native_picked_file(program, app, source_instance, source_app, &declaration, folder, name, bytes, &cancel, &progress, cancelled, origin_revoked).await;
    }
    if extent > u64::from(u32::MAX) { return Err("open-file.inadmissible-extent".into()); }
    std::io::Seek::rewind(&mut file).map_err(|error| error.to_string())?;
    let mut retained = None;
    let source = VerifiedPickedFile { file, metadata };
    let request = program.import_native_pdf_source(
        &app, &declaration, source, extent as u32, &cancel,
        |done, total| {
            let percent = ((done * 100 / total) as u8).min(99);
            progress.store(NATIVE_PICK_READ_BASE + percent, Ordering::Release);
        },
        |instance| retained = Some(NativeOpenedFile::kept(program.clone(), app.clone(), name.clone(), source_instance, instance, String::new(), folder.clone())),
    );
    let imported = wait_native_paged_import(origin_revoked, request, || cancel.cancel_now()).await?;
    if imported.is_none() || cancelled() { return Ok(None); }
    let mut opened = retained.ok_or("open-file.lost-source-instance")?;
    opened.source_app = Some(source_app);
    progress.store(NATIVE_PICK_KEEPING, Ordering::Release);
    let opened = keep_native_import(opened, cancelled).await?;
    if cancelled() { return Ok(None); }
    if opened.is_some() {
        progress.store(NATIVE_PICK_COMPLETE, Ordering::Release);
        semio_framework_async::yield_once().await;
        if cancelled() { return Ok(None); }
    }
    Ok(opened)
}

/// 🌱️ Imports the verified natural bytes through their declared editor and original shell ownership.
async fn finish_native_picked_file(
    program: ProgramBridgeEntry, app: String, source_instance: u32, source_app: String, declaration: &NativeMediaDeclaration,
    folder: PathBuf, name: String, bytes: Vec<u8>, cancel: &CancelToken, progress: &AtomicU8,
    cancelled: impl Fn() -> bool, origin_revoked: impl std::future::Future<Output = ()>,
) -> Result<Option<NativeOpenedFile>, String> {
    if cancelled() { return Ok(None); }
    progress.store(NATIVE_PICK_IMPORTING, Ordering::Release);
    let Some(mut opened) = import_native_bytes(program, &app, source_instance, declaration, folder, name, bytes, cancel, origin_revoked).await? else { return Ok(None); };
    opened.source_app = Some(source_app);
    if cancelled() { return Ok(None); }
    progress.store(NATIVE_PICK_KEEPING, Ordering::Release);
    let opened = keep_native_import(opened, cancelled).await?;
    if cancelled() { return Ok(None); }
    if opened.is_some() {
        progress.store(NATIVE_PICK_COMPLETE, Ordering::Release);
        semio_framework_async::yield_once().await;
        if cancelled() { return Ok(None); }
    }
    Ok(opened)
}

/// 🧭️ Selects the exact registered edition within the active editor's own native program.
fn native_file_target(program: &ProgramBridgeEntry, active_id: String, declaration: NativeMediaDeclaration, path: &Path, coordinate: &str) -> Result<(String, NativeMediaDeclaration), String> {
    let active = program.manifest.apps.iter().find(|app| app.id == active_id).ok_or("open-file.editor-unavailable")?;
    let active_coordinate = active.dialect.to_coordinate();
    let (target_family, _) = coordinate.split_once('/').ok_or("open-file.declared-revision-unavailable")?;
    if active_coordinate.split_once('/').is_some_and(|(family, _)| family == target_family) {
        return Ok((active_id, declaration));
    }
    let mut matching = program.manifest.apps.iter().filter(|app| app.role == semio_framework::manifest::AppRole::Editor && app.dialect.to_coordinate() == coordinate);
    let app = matching.next().ok_or("open-file.declared-revision-unavailable")?;
    if matching.next().is_some() { return Err("open-file.declared-revision-unavailable".into()); }
    let target = NativeMediaDeclaration::for_app(app, semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID)
        .filter(|target| target.accepts_open_path(path)).ok_or("open-file.declared-revision-unavailable")?;
    Ok((app.id.clone(), target))
}

/// 🔬️ Reads the bounded format prefix from the descriptor retained for the actual import.
async fn read_native_file_probe(file: &mut std::fs::File, extent: u64, head_bytes: usize, cancelled: impl Fn() -> bool) -> Result<Option<Vec<u8>>, String> {
    let length = extent.min(head_bytes as u64) as usize;
    let mut head = Vec::with_capacity(length);
    let mut page = [0; 4096];
    while head.len() < length {
        if cancelled() { return Ok(None); }
        let remaining = (length - head.len()).min(page.len());
        let count = file.read(&mut page[..remaining]).map_err(|error| error.to_string())?;
        if count == 0 { return Err("open-file.size-changed".into()); }
        head.extend_from_slice(&page[..count]);
        semio_framework_async::yield_once().await;
    }
    if cancelled() { return Ok(None); }
    Ok(Some(head))
}

/// 📥️ Imports natural bytes into a fresh, unpublished actor.
async fn import_native_bytes(
    program: ProgramBridgeEntry, app: &str, source_instance: u32, declaration: &NativeMediaDeclaration,
    folder: PathBuf, name: String, bytes: Vec<u8>, cancel: &CancelToken, origin_revoked: impl std::future::Future<Output = ()>,
) -> Result<Option<NativeOpenedFile>, String> {
    if cancel.is_cancelled_now() { return Ok(None); }
    let instance = program.create_app(app).await.map_err(|error| error.to_string())?;
    let opened = NativeOpenedFile::kept(program, app.to_owned(), name, source_instance, instance, String::new(), folder);
    if cancel.is_cancelled_now() || !wait_native_file_import(cancel, origin_revoked, opened.program.import_native_file(instance, declaration, bytes)).await? {
        return Ok(None);
    }
    Ok(Some(opened))
}

/// 🗂️ Keeps an imported actor's archive only after its document identity and bytes can be verified.
async fn keep_native_import(mut opened: NativeOpenedFile, cancelled: impl Fn() -> bool) -> Result<Option<NativeOpenedFile>, String> {
    let instance = opened.instance;
    let cancelled = || cancelled() || opened.source_app.is_some() && !opened.program.native_generation_is_active();
    if cancelled() { return Ok(None); }
    let owner = opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
    let document = owner.parent_document_id.as_deref().ok_or("open-file.no-document-identity")?;
    let archive = opened.program.read_app_document_archive(instance).await.map_err(|error| error.to_string())?;
    let schema = opened.program.manifest.apps.iter().find(|candidate| candidate.id == opened.app_id)
        .map(|candidate| candidate.io.artifact_schema.as_str()).ok_or("open-file.lost-declared-editor")?;
    let encoded = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
    if cancelled() || opened.program.read_app_document_identity(instance).await.map_err(|error| error.to_string())? != owner {
        return Ok(None);
    }
    if cancelled() { return Ok(None); }
    let storage = store_sync::sync::FolderEventLogStorage::new(opened.folder.clone());
    let Some(created) = storage.create_archive_if_absent_when(document, schema, &encoded, || !cancelled()).await.map_err(|error| error.to_string())? else { return Ok(None); };
    if opened.is_kept_output() && !created { return Err("media-artifact.destination-identity-exists".into()); }
    let before_publish_cancelled = || !opened.is_kept_output() && cancelled();
    let readback = storage.archive_matches(document, &encoded, before_publish_cancelled);
    if before_publish_cancelled() { return Ok(None); }
    if !readback.map_err(|error| error.to_string())? { return Err("open-file.archive-unverified".into()); }
    opened.document_id = document.to_owned();
    Ok(Some(opened))
}

/// 📖️ The picked file as a bounded random-access package source; a failed read is `None` and a cancel is the task's own token.
struct NativePickSource<'a> {
    file: &'a std::fs::File,
    size: u64,
    cancelled: &'a dyn Fn() -> bool,
}

impl semio_os_io::PackageSource for NativePickSource<'_> {
    fn size(&self) -> u64 { self.size }
    fn read(&self, start: u64, end: u64) -> Option<Vec<u8>> {
        use std::io::{Seek, SeekFrom};
        if (self.cancelled)() || start > end || end > self.size { return None; }
        let mut file = self.file;
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        file.take(end - start).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }
    fn cancelled(&self) -> bool { (self.cancelled)() }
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
fn route_native_pick(path: &Path, file: &std::fs::File, size: u64, cancelled: &dyn Fn() -> bool, locale: &str) -> Result<bool, String> {
    use semio_os_io::{PickedFileRefusal, PickedFileRoute};
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let source = NativePickSource { file, size, cancelled };
    let head = |bytes: usize| semio_os_io::PackageSource::read(&source, 0, (bytes as u64).min(size)).unwrap_or_default();
    match semio_os_io::route_picked_file(Some(&GlobalFormatCatalog), name, None, &head, Some(&source)) {
        Err(semio_os_io::PackageSniffCancelled) => Ok(false),
        Ok(PickedFileRoute::Refused(reason @ (PickedFileRefusal::FormatAmbiguous | PickedFileRefusal::ContentMismatch))) => Err(picked_file_refusal_text(reason.as_str(), name, Some(locale))),
        Ok(_) => Ok(true),
    }
}

/// 🛑 Drops a cancelled import request so the kernel can retire its abandoned command.
async fn wait_native_file_import(
    cancel: &CancelToken,
    origin_revoked: impl std::future::Future<Output = ()>,
    request: impl std::future::Future<Output = Result<(), String>>,
) -> Result<bool, String> {
    let stopped = semio_framework_async::select2(cancel.cancelled(), origin_revoked);
    match semio_framework_async::select2(stopped, request).await {
        semio_framework_async::Either::Left(_) => Ok(false),
        semio_framework_async::Either::Right(result) => result.map(|()| true),
    }
}

/// 🧶️ Drains the original paged request after the source window revokes it so actor custody can settle.
async fn wait_native_paged_import<T>(
    origin_revoked: impl std::future::Future<Output = ()>,
    request: impl std::future::Future<Output = Result<Option<T>, String>>,
    cancel_request: impl FnOnce(),
) -> Result<Option<T>, String> {
    let mut request = std::pin::pin!(request);
    match semio_framework_async::select2(origin_revoked, request.as_mut()).await {
        semio_framework_async::Either::Left(()) => {
            cancel_request();
            request.await.map(|_| None)
        }
        semio_framework_async::Either::Right(result) => result,
    }
}

fn native_open_cancelled(cancel: &CancelToken, window: Option<&NativeWindowWitness>) -> bool {
    cancel.is_cancelled_now() || window.is_some_and(|witness| !witness.is_live())
}

fn open_selected_file(path: &Path, maximum_bytes: u64) -> Result<(std::fs::File, std::fs::Metadata), String> {
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > maximum_bytes {
        return Err("open-file.inadmissible-extent".into());
    }
    Ok((file, metadata))
}

pub(super) async fn read_selected_file(path: &Path, maximum_bytes: usize, cancelled: impl Fn() -> bool) -> Result<Option<Vec<u8>>, String> {
    read_selected_file_progress(path, maximum_bytes, cancelled, |_, _| {}).await
}

async fn read_selected_file_progress(path: &Path, maximum_bytes: usize, cancelled: impl Fn() -> bool, progress: impl FnMut(u64, u64)) -> Result<Option<Vec<u8>>, String> {
    if cancelled() { return Ok(None); }
    let (file, metadata) = open_selected_file(path, maximum_bytes as u64)?;
    read_open_selected_file(file, metadata, maximum_bytes as u64, Vec::new(), cancelled, progress).await
}

/// 📖️ Reads the same original file used during format routing and verifies its observed extent before publication.
async fn read_open_selected_file(file: std::fs::File, metadata: std::fs::Metadata, maximum_bytes: u64, mut data: Vec<u8>, cancelled: impl Fn() -> bool, mut progress: impl FnMut(u64, u64)) -> Result<Option<Vec<u8>>, String> {
    if cancelled() { return Ok(None); }
    let extent = metadata.len();
    if extent > maximum_bytes || data.len() as u64 > extent { return Err("open-file.inadmissible-extent".into()); }
    let length = usize::try_from(extent).map_err(|_| "open-file.inadmissible-extent")?;
    let mut input = file.take(maximum_bytes.saturating_sub(data.len() as u64).saturating_add(1));
    data.try_reserve_exact(length - data.len()).map_err(|_| "open-file.inadmissible-extent")?;
    let mut page = [0; 65_536];
    progress((data.len() as u64).min(extent - 1), extent);
    loop {
        if cancelled() { return Ok(None); }
        let count = input.read(&mut page).map_err(|error| error.to_string())?;
        if count == 0 { break; }
        let after = data.len() as u64 + count as u64;
        if after > maximum_bytes { return Err("open-file.input-cap-exceeded".into()); }
        if after > extent { return Err("open-file.size-changed".into()); }
        data.extend_from_slice(&page[..count]);
        if data.len() as u64 != extent { progress(data.len() as u64, extent); }
        semio_framework_async::yield_once().await;
    }
    if cancelled() { return Ok(None); }
    if data.len() as u64 != extent { return Err("open-file.size-changed".into()); }
    verify_picked_file_metadata(input.get_ref(), &metadata)?;
    progress(extent, extent);
    if cancelled() { return Ok(None); }
    Ok(Some(data))
}

/// 📑️ Checks the original picked descriptor at the end of the exact paged stream.
struct VerifiedPickedFile {
    file: std::fs::File,
    metadata: std::fs::Metadata,
}

impl Read for VerifiedPickedFile {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = self.file.read(buffer)?;
        if count == 0 && !buffer.is_empty() {
            verify_picked_file_metadata(&self.file, &self.metadata).map_err(std::io::Error::other)?;
        }
        Ok(count)
    }
}

/// 🧾️ Compares observable identity metadata on the retained opened descriptor.
fn verify_picked_file_metadata(file: &std::fs::File, original: &std::fs::Metadata) -> Result<(), String> {
    let observed = file.metadata().map_err(|error| error.to_string())?;
    if observed.len() != original.len() { return Err("open-file.size-changed".into()); }
    if original.modified().ok().zip(observed.modified().ok()).is_some_and(|(before, after)| before != after) {
        return Err("open-file.modified-during-read".into());
    }
    Ok(())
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
    fn run<F: std::future::Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future); let waker = std::task::Waker::noop(); let mut context = std::task::Context::from_waker(waker);
        for _ in 0..10_000 { if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) { return value; } }
        panic!("native read did not settle")
    }

    #[test]
    fn native_paged_source_verifies_the_retained_descriptor_at_eof() {
        use std::io::Read;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-paged-pick.json")).unwrap();
        let folder = std::env::temp_dir().join(format!("semio-paged-pick-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).unwrap();
        for row in fixture["source"].as_array().unwrap() {
            let mutation = row["mutation"].as_str().unwrap();
            let path = folder.join(mutation);
            std::fs::write(&path, [42]).unwrap();
            let file = std::fs::File::open(&path).unwrap();
            let metadata = file.metadata().unwrap();
            let mut reader = super::VerifiedPickedFile { file, metadata };
            let mut byte = [0];
            reader.read_exact(&mut byte).unwrap();
            assert_eq!(byte, [42]);
            let writer = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
            match mutation {
                "none" => {},
                "truncate" => writer.set_len(0).unwrap(),
                "mtime" => writer.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(60)).unwrap(),
                _ => panic!("unknown source mutation"),
            }
            assert_eq!(reader.read(&mut []).unwrap(), 0);
            let result = reader.read(&mut byte);
            let observed = match result {
                Ok(0) => "eof".to_owned(),
                Err(error) => error.to_string(),
                Ok(_) => panic!("unexpected source data"),
            };
            assert_eq!(observed, row["outcome"].as_str().unwrap(), "{mutation}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn native_paged_source_settles_original_crossing_after_origin_revocation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-paged-pick.json")).unwrap();
        for row in fixture["crossing"].as_array().unwrap() {
            let trace = std::cell::RefCell::new(Vec::new());
            let cancel = run(super::CancelToken::root());
            let origin = row["origin"].as_str().unwrap();
            let retirement = row["retirement"].as_str().unwrap();
            let revoked = async {
                match origin {
                    "live" => std::future::pending::<()>().await,
                    "before" => {},
                    "pending" => semio_framework_async::yield_once().await,
                    _ => panic!("unknown origin"),
                }
            };
            let request = async {
                if origin == "before" { assert!(cancel.is_cancelled_now()); }
                trace.borrow_mut().push("prepare");
                semio_framework_async::yield_once().await;
                assert_eq!(cancel.is_cancelled_now(), origin != "live");
                trace.borrow_mut().push("settle");
                if retirement == "unknown" { Err("natural-source.unconfirmed-retirement".to_owned()) }
                else { Ok(Some(())) }
            };
            let outcome = run(super::wait_native_paged_import(revoked, request, || {
                trace.borrow_mut().push("cancel");
                cancel.cancel_now();
            }));
            let observed = match outcome {
                Ok(Some(())) => "opened".to_owned(),
                Ok(None) => "cancelled".to_owned(),
                Err(error) => error,
            };
            assert_eq!(observed, row["outcome"].as_str().unwrap(), "{origin}");
            let expected: Vec<_> = row["trace"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
            assert_eq!(*trace.borrow(), expected, "{origin}");
        }
    }

    #[test]
    fn native_pick_reports_real_pages_and_honors_cancel() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-pick-read.json")).unwrap();
        let folder = std::env::temp_dir().join(format!("semio-pick-read-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let path = folder.join(row["id"].as_str().unwrap()); let size = row["size"].as_u64().unwrap() as usize;
            std::fs::write(&path, vec![42; size]).unwrap();
            let stop = std::cell::Cell::new(false); let ticks = std::cell::RefCell::new(Vec::new());
            let result = run(super::read_selected_file_progress(&path, size + 4096, || stop.get(), |done, total| {
                assert_eq!(total, size as u64); ticks.borrow_mut().push(done);
                if row["cancelAfter"].as_u64() == Some(done) { stop.set(true); }
            })).unwrap();
            let expected: Vec<u64> = row["ticks"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
            assert_eq!(*ticks.borrow(), expected, "{}", row["id"]);
            assert_eq!(result.is_none(), row["cancelled"].as_bool().unwrap(), "{}", row["id"]);
            if let Some(bytes) = result { assert_eq!(bytes, vec![42; size]); }
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn native_pick_rejects_growth_without_reporting_completion() {
        use std::io::Write;
        let folder = std::env::temp_dir().join(format!("semio-pick-growth-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).unwrap(); let path = folder.join("model.ifc"); std::fs::write(&path, vec![42; 9000]).unwrap();
        let ticks = std::cell::RefCell::new(Vec::new());
        let result = run(super::read_selected_file_progress(&path, 12_000, || false, |done, _| {
            ticks.borrow_mut().push(done);
            if done == 4096 { std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(&[1]).unwrap(); }
        }));
        assert_eq!(result.unwrap_err(), "open-file.size-changed"); assert_eq!(*ticks.borrow(), vec![0, 4096, 8192]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn native_pick_verifies_same_length_rewrites_before_completion() {
        use std::{io::Write, time::{Duration, UNIX_EPOCH}};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-pick-read.json")).unwrap();
        let folder = std::env::temp_dir().join(format!("semio-pick-modified-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).unwrap();
        for row in fixture["identityCases"].as_array().unwrap() {
            let path = folder.join(row["id"].as_str().unwrap());
            let size = row["size"].as_u64().unwrap() as usize;
            std::fs::write(&path, vec![42; size]).unwrap();
            let original = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
            std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(original).unwrap();
            let mut ticks = Vec::new();
            let result = run(super::read_selected_file_progress(&path, size + 4096, || false, |done, total| {
                assert_eq!(total, size as u64);
                ticks.push(done);
                if row["modifyAfter"].as_u64() == Some(done) {
                    let mut file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
                    file.write_all(&[1]).unwrap();
                    file.set_modified(original + Duration::from_secs(60)).unwrap();
                }
            }));
            assert_eq!(serde_json::json!(ticks), row["ticks"], "{}", row["id"]);
            if let Some(fault) = row["fault"].as_str() {
                assert_eq!(result.unwrap_err(), fault, "{}", row["id"]);
            } else {
                assert_eq!(result.unwrap().unwrap(), vec![42; size], "{}", row["id"]);
            }
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn native_pick_routes_and_reads_the_same_open_descriptor() {
        use semio_os_io::PackageSource;
        use std::io::Seek;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-pick-read.json")).unwrap();
        let row = &fixture["descriptorCase"];
        let folder = std::env::temp_dir().join(format!("semio-pick-descriptor-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("model.ifc");
        let bytes = row["contents"].as_str().unwrap().as_bytes();
        let start = row["start"].as_u64().unwrap();
        let end = row["end"].as_u64().unwrap();
        std::fs::write(&path, bytes).unwrap();
        let (mut file, metadata) = super::open_selected_file(&path, bytes.len() as u64).unwrap();
        let source = super::NativePickSource { file: &file, size: metadata.len(), cancelled: &|| false };
        assert_eq!(source.read(start, end).unwrap(), row["head"].as_str().unwrap().as_bytes());
        assert_eq!(file.stream_position().unwrap(), end);
        file.rewind().unwrap();
        let head = run(super::read_native_file_probe(&mut file, metadata.len(), end as usize, || false)).unwrap().unwrap();
        assert_eq!(head, &bytes[..end as usize]);
        assert_eq!(file.stream_position().unwrap(), end);
        let mut ticks = Vec::new();
        assert_eq!(run(super::read_open_selected_file(file, metadata, bytes.len() as u64, head, || false, |done, _| ticks.push(done))).unwrap().unwrap(), bytes);
        assert_eq!(ticks.first().copied(), Some(end));
        assert_eq!(ticks.last().copied(), Some(bytes.len() as u64));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn native_pick_progress_distinguishes_reading_from_import_wait() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-pick-read.json")).unwrap();
        let mut opening = super::ShellDocumentOpening::new(String::new(), super::ShellDocumentOpenPhase::Instantiating, String::new(), String::new(), None, None);
        for row in fixture["phaseCases"].as_array().unwrap() {
            opening.observed_native_transfer_progress = row["raw"].as_u64().unwrap() as u8;
            assert_eq!(opening.native_pick_phase(), Some((row["phase"].as_str().unwrap(), row["percent"].as_u64().map(|value| value as u8))));
        }
    }

    #[test]
    fn native_open_observes_session_witness_revocation() {
        let registry = semio_renderer_wgpu_program_bridge::NativeWindowRegistry::default();
        let witness = registry.issue("plugin", 7, "editor", "pane").expect("valid window");
        let cancel = super::CancelToken::root_now();
        assert!(!super::native_open_cancelled(&cancel, Some(&witness)));
        registry.revoke_program("plugin", 7, "editor");
        assert!(super::native_open_cancelled(&cancel, Some(&witness)));
        assert!(!super::native_open_cancelled(&cancel, None));
    }

    #[test]
    fn native_import_stops_its_pending_request_when_origin_retires() {
        let user = super::CancelToken::root_now();
        let origin = super::CancelToken::root_now();
        let mut polls = 0;
        let pending = std::future::poll_fn(|_| {
            polls += 1;
            origin.cancel_now();
            std::task::Poll::<Result<(), String>>::Pending
        });
        assert!(!run(super::wait_native_file_import(&user, origin.cancelled(), pending)).unwrap());
        assert_eq!(polls, 1);
        assert!(!user.is_cancelled_now());
    }

    #[test]
    fn native_archive_detects_magic() {
        assert!(super::is_portable_archive_magic(b"SEMIOAP1"));
        assert!(!super::is_portable_archive_magic(b"SEMIOAP0"));
        assert!(!super::is_portable_archive_magic(b"NOT-AP1!"));
    }
}
