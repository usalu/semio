//! 💾 Owns one detached native Save, its progress and local cancellation.
use super::*;
use semio_renderer_wgpu_program_bridge::{NativeDownloadSink, NativeMediaDeclaration, NativeSaveOutcome, NativeWindowWitness, ProgramFault, ProgramMediaPlaybackResource};
use semio_renderer_wgpu_shell_prefs::ActiveSession;
use std::{future::Future, path::PathBuf, sync::{Arc, atomic::{AtomicU64, Ordering}}};

pub struct NativeMediaSaveTask {
    pub id: u64,
    pub file: String,
    pub plugin_id: String,
    app: String,
    instance: u32,
    package: Option<String>,
    component: Option<String>,
    natural_save: bool,
    playback_window: Option<Option<String>>,
    natural_window: Option<(String, String, NativeWindowWitness)>,
    pub cancel: CancelToken,
    progress: Arc<AtomicU64>,
    observed: u64,
    answer: ShellDetached<Result<NativeSaveOutcome, ProgramFault>>,
}

impl Drop for NativeMediaSaveTask {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

impl NativeMediaSaveTask {
    pub fn completed(&self) -> u64 { self.progress.load(Ordering::Acquire) }
}

async fn ensure_save_history_inactive(program: &ProgramBridgeEntry, instance: u32, natural_save: bool) -> Result<(), String> {
    if natural_save && program.read_history(instance).await.map_err(|error| error.to_string())?.time_travel.is_some() {
        return Err("timeTravel.frozen".into());
    }
    Ok(())
}

impl OpeningState {
    pub fn start_media_save(
        &mut self, program: ProgramBridgeEntry, app: String, instance: u32, declaration: NativeMediaDeclaration, natural_save: bool,
        selection: Option<ProgramMediaPlaybackResource>, natural_window: Option<(String, String, NativeWindowWitness)>,
    ) -> bool {
        let filename = declaration.filename().to_owned();
        let extension = declaration.extension().unwrap_or("dat").to_owned();
        let mut extensions = vec![extension];
        if natural_save {
            let aliases: Vec<_> = semio_os_io::native_single_file_zip_extensions(&extensions).map(str::to_owned).collect();
            extensions.extend(aliases);
        }
        let playback_window = selection.as_ref().map(|selection| selection.window_id.clone());
        self.start_native_save(program, app, instance, (filename, extensions), natural_save, playback_window, natural_window, move |program, owner, path, cancel, progress, window| async move {
            let cancelled = || native_save_cancelled(&cancel, window.as_ref());
            let progress = |done| progress.store(done, Ordering::Release);
            if let Some(selection) = selection {
                program.save_selected_native_media(&owner, &declaration, &selection, &path, cancelled, progress).await
            } else if natural_save {
                match natural_zip_member(&path, &declaration).map_err(ProgramFault::from)? {
                    Some(member) => program.save_native_media_zip(&owner, &declaration, &path, &member, cancelled, progress).await,
                    None => program.save_native_media(&owner, &declaration, &path, cancelled, progress).await,
                }
            } else {
                program.save_native_media(&owner, &declaration, &path, cancelled, progress).await
            }
        })
    }

    /// 📤️ Saves a bounded app-produced effect through the mounted actor's existing save lifecycle.
    pub fn start_effect_media_save(&mut self, program: ProgramBridgeEntry, app: String, instance: u32, file: String, data: String, encoding: Option<String>) -> bool {
        let Some(name) = std::path::Path::new(&file).file_name().and_then(|name| name.to_str()).filter(|name| *name == file && !name.is_empty()) else { return false };
        let extension = std::path::Path::new(name).extension().and_then(|value| value.to_str()).unwrap_or("dat").to_owned();
        self.start_native_save(program, app, instance, (file, vec![extension]), false, None, None, move |program, owner, path, cancel, progress, _window| async move {
            if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            let bytes = semio_framework::kernel::media_export_bytes(&data, encoding.as_deref()).map_err(|error| error.to_string())?;
            let Some(prepared) = stage_effect_bytes(&path, &bytes, &cancel, &progress)? else { return Ok(NativeSaveOutcome::Cancelled) };
            let current = program.read_app_document_identity(owner.app_instance_id).await;
            if cancel.is_cancelled_now() { prepared.abort().map_err(|error| error.to_string())?; return Ok(NativeSaveOutcome::Cancelled); }
            match current {
                Ok(current) if current == owner => {},
                Ok(_) => { prepared.abort().map_err(|error| error.to_string())?; return Err("media-export.owner-changed".into()); },
                Err(error) => { prepared.abort().map_err(|cleanup| format!("{error}; staging cleanup failed: {cleanup}"))?; return Err(error); },
            }
            prepared.commit_checked().map_err(|error| error.to_string())?;
            Ok(NativeSaveOutcome::Delivered)
        })
    }

    /// 📦️ Saves the exact document and its retained byte files under the same cancellable shell transfer.
    pub fn start_archive_save(&mut self, program: ProgramBridgeEntry, app: String, instance: u32) -> bool {
        let owner_app = app.clone();
        self.start_native_save(program, app, instance, ("document.semio-archive".into(), vec!["semio-archive".into()]), false, None, None,
            move |program, owner, path, cancel, progress, _window| async move {
                save_portable_document(program, owner_app, owner, path, cancel, progress).await.map_err(ProgramFault::from)
            })
    }

    fn start_native_save<F, Work>(
        &mut self, program: ProgramBridgeEntry, app: String, instance: u32, (file, extensions): (String, Vec<String>), natural_save: bool, playback_window: Option<Option<String>>, natural_window: Option<(String, String, NativeWindowWitness)>, save: F,
    ) -> bool
    where
        F: FnOnce(ProgramBridgeEntry, protocol::AppDocumentIdentity, PathBuf, CancelToken, Arc<AtomicU64>, Option<NativeWindowWitness>) -> Work + Send + 'static,
        Work: Future<Output = Result<NativeSaveOutcome, ProgramFault>> + Send + 'static,
    {
        if self.native_media_save.is_some() { return false; }
        let id = self.import_transfer_next;
        self.import_transfer_next = id.wrapping_add(1).max(1);
        let (plugin_id, package, component) = (program.plugin_id.clone(), program.package_id.clone(), program.component_sha256.clone());
        let cancel = CancelToken::root_now();
        let progress = Arc::new(AtomicU64::new(0));
        let worker_cancel = cancel.clone();
        let worker_progress = Arc::clone(&progress);
        let worker_window = natural_window.as_ref().map(|(_, _, witness)| witness.clone());
        let filename = file.clone();
        let answer = ShellDetached::spawn_io_waking(async move {
            if native_save_cancelled(&worker_cancel, worker_window.as_ref()) { return Ok(NativeSaveOutcome::Cancelled); }
            ensure_save_history_inactive(&program, instance, natural_save).await?;
            let owner = program.read_app_document_identity(instance).await.map_err(|error| error.to_string())?;
            if owner.parent_document_id.is_none() { return Err("save.requires-attached-document".into()); }
            if native_save_cancelled(&worker_cancel, worker_window.as_ref()) { return Ok(NativeSaveOutcome::Cancelled); }
            let request = ui_host::NativeFileDialogRequest::save(&filename, extensions);
            let Some(path) = ui_host::select_native_paths(request).await.into_iter().next() else {
                return Ok(NativeSaveOutcome::Cancelled);
            };
            if native_save_cancelled(&worker_cancel, worker_window.as_ref()) { return Ok(NativeSaveOutcome::Cancelled); }
            ensure_save_history_inactive(&program, instance, natural_save).await?;
            save(program, owner, path, worker_cancel, worker_progress, worker_window).await
        });
        self.native_media_save = Some(NativeMediaSaveTask { id, file, plugin_id, app, instance, package, component, natural_save, playback_window, natural_window,
            cancel, progress, observed: 0, answer });
        true
    }

    /// ⏱️ Keeps progress and cancellation with the original mounted session until settlement.
    pub fn poll_media_save(
        &mut self, docs: &DocumentState, plugins: &PluginState, prefs: &PrefsState, primary_history_active: bool,
        mounted_window: impl Fn(&str, Option<&str>, &ActiveSession) -> bool,
    ) -> (bool, Option<(String, Result<NativeSaveOutcome, String>)>) {
        let Some(task) = self.native_media_save.as_mut() else { return (false, None); };
        let owns = |session: &ActiveSession| session.plugin_id == task.plugin_id && session.app.id == task.app && session.instance_id == task.instance;
        let mounted = docs.session.iter().chain(docs.spawned_session.iter()).find(|session| owns(session)
            && task.playback_window.as_ref().and_then(Option::as_deref).is_none_or(|id| mounted_window(id, None, session))
            && natural_save_scope_live(task.natural_window.as_ref().map(|(id, mount, _)| (id.as_str(), mount.as_str())), |id, mount| mounted_window(id, Some(mount), session))
            && task.natural_window.as_ref().is_none_or(|(_, _, witness)| witness.is_live()));
        let unchanged = !plugins.suppressed_native_plugins.contains(&task.plugin_id) && plugins.plugins.iter().any(|plugin| plugin.plugin_id == task.plugin_id &&
            plugin.package_id == task.package && plugin.component_sha256 == task.component);
        let history_active = task.natural_save && primary_history_active && docs.session.as_ref().is_some_and(owns);
        if mounted.is_none() || !unchanged || history_active { task.cancel.cancel_now(); }
        if let Some(answer) = task.answer.take() {
            let task = self.native_media_save.take().expect("settled native Save");
            let answer = match answer {
                Err(_) if (task.playback_window.is_some() || task.natural_window.is_some()) && task.cancel.is_cancelled_now() => Ok(NativeSaveOutcome::Cancelled),
                Err(error) if task.playback_window.is_some() => Err(mounted
                    .and_then(|session| prefs.native_media_fault_notice(&error, &session.app, &task.plugin_id, task.instance))
                    .unwrap_or_else(|| if prefs.locale_id == "de" { "Wiedergabe konnte nicht gespeichert werden." } else { "Could not save playback." }.to_owned())),
                Err(error) if error.to_string() == "timeTravel.frozen" => Err("timeTravel.frozen".into()),
                Err(_) => Err(if prefs.locale_id == "de" { "Die Datei konnte nicht gespeichert werden." } else { "The file could not be saved." }.into()),
                Ok(outcome) => Ok(outcome),
            };
            return (true, Some((task.file.clone(), answer)));
        }
        let now = task.completed();
        let changed = task.observed != now;
        task.observed = now;
        (changed, None)
    }

    /// 🪟️ Cancels only a natural Save bound to this exact retiring pane mount.
    pub fn cancel_media_save_for_mount(&self, window: &str, mount: &str) -> bool {
        let Some(task) = self.native_media_save.as_ref() else { return false; };
        cancel_save_for_mount(task.natural_window.as_ref().map(|(id, original, _)| (id.as_str(), original.as_str())), window, mount, &task.cancel)
    }

    pub fn cancel_media_save(&self, id: u64) -> bool {
        let Some(task) = self.native_media_save.as_ref().filter(|owner| owner.id == id) else { return false; };
        task.cancel.cancel_now();
        true
    }
}


fn natural_zip_member(path: &std::path::Path, declaration: &NativeMediaDeclaration) -> Result<Option<String>, String> {
    let name = path.file_name().and_then(|name| name.to_str()).ok_or("save.invalid-file-name")?;
    let suffix = path.extension().and_then(|suffix| suffix.to_str()).ok_or("save.invalid-file-extension")?;
    if declaration.extension().is_some_and(|original| original.eq_ignore_ascii_case(suffix)) { return Ok(None); }
    let transport = semio_os_io::registered_native_picked_file_probe(name).and_then(|probe| probe.zip_transport()).ok_or("save.unsupported-file-extension")?;
    if !declaration.open_extensions().iter().any(|extension| extension.eq_ignore_ascii_case(transport.member_suffix.trim_start_matches('.'))) {
        return Err("save.unsupported-file-extension".into());
    }
    let stem = path.file_stem().and_then(|stem| stem.to_str()).filter(|stem| !stem.is_empty()).ok_or("save.invalid-file-name")?;
    let member = if stem.to_ascii_lowercase().ends_with(&transport.member_suffix.to_ascii_lowercase()) { stem.to_owned() } else { format!("{stem}{}", transport.member_suffix) };
    if !native_zip_root_name_valid(&member) { return Err("save.invalid-file-name".into()); }
    Ok(Some(member))
}

fn native_zip_root_name_valid(name: &str) -> bool {
    !name.is_empty() && name.len() <= 256 && name.encode_utf16().take(256).count() <= 255
        && !name.starts_with(char::from_u32(0xfeff).expect("valid BOM scalar"))
        && !name.chars().any(|ch| ch.is_control() || "/\\:*?\"<>|".contains(ch))
}

fn native_save_cancelled(cancel: &CancelToken, window: Option<&NativeWindowWitness>) -> bool {
    cancel.is_cancelled_now() || window.is_some_and(|witness| !witness.is_live())
}

fn natural_save_scope_live(scope: Option<(&str, &str)>, mounted: impl FnOnce(&str, &str) -> bool) -> bool {
    scope.is_none_or(|(window, mount)| mounted(window, mount))
}

fn cancel_save_for_mount(scope: Option<(&str, &str)>, window: &str, mount: &str, cancel: &CancelToken) -> bool {
    if !scope.is_some_and(|(id, original)| id == window && original == mount) { return false; }
    cancel.cancel_now(); true
}

fn stage_effect_bytes(path: &std::path::Path, bytes: &[u8], cancel: &CancelToken, progress: &AtomicU64) -> Result<Option<semio_renderer_wgpu_program_bridge::PreparedNativeDownload>, String> {
    if cancel.is_cancelled_now() { return Ok(None); }
    let mut sink = NativeDownloadSink::create(path, bytes.len() as u64).map_err(|error| error.to_string())?;
    for page in bytes.chunks(65_536) {
        if cancel.is_cancelled_now() { sink.abort().map_err(|error| error.to_string())?; return Ok(None); }
        if let Err(error) = sink.write_page(page) {
            return match sink.abort() { Ok(()) => Err(error.to_string()), Err(cleanup) => Err(format!("{error}; staging cleanup failed: {cleanup}")) };
        }
        progress.fetch_add(page.len() as u64, Ordering::Release);
    }
    if cancel.is_cancelled_now() { sink.abort().map_err(|error| error.to_string())?; return Ok(None); }
    sink.prepare_checked().map(Some).map_err(|error| error.to_string())
}

async fn save_portable_document(
    program: ProgramBridgeEntry, app: String, owner: protocol::AppDocumentIdentity, destination: PathBuf,
    cancel: CancelToken, progress: Arc<AtomicU64>,
) -> Result<NativeSaveOutcome, String> {
    let instance = owner.app_instance_id;
    let archive = program.read_app_document_archive(instance).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    let archive = archive.map_err(|error| error.to_string())?;
    let references = crate::native_archive_roots::read_archive_roots(&program, &app, &owner, &archive, &cancel).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    let references = references?;
    let canonical = protocol::encode_document_archive_bytes(&archive).map_err(|error| error.to_string())?;
    let size = canonical.len() as u64;
    let mut sink = if references.is_empty() {
        NativeDownloadSink::create(&destination, size)
    } else {
        let maximum = size + 16 + 4 * references.len() as u64 + 2 * crate::native_archive_roots::MAX_ARCHIVE_CONTENT_BYTES;
        NativeDownloadSink::create_bounded(&destination, maximum)
    }.map_err(|error| error.to_string())?;
    if references.is_empty() {
        for page in canonical.chunks(65_536) {
            if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
            sink.write_page(page).map_err(|error| error.to_string())?;
            progress.fetch_add(page.len() as u64, Ordering::Release);
        }
    } else {
        let result = protocol::os_spr::portable::write_portable_archive(
            &mut sink, &canonical, &references,
            &mut |hash| semio_framework_blob_folder::guest_read_bounded(&hash).map(Some).map_err(|error| std::io::Error::other(error.to_string())),
            &|| cancel.is_cancelled_now(), &mut |_, bytes| progress.store(size + bytes, Ordering::Release),
        );
        if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
        result.map_err(|error| error.to_string())?;
    }
    let prepared = sink.prepare().map_err(|error| error.to_string())?;
    let current = program.read_app_document_identity(instance).await;
    if cancel.is_cancelled_now() { return Ok(NativeSaveOutcome::Cancelled); }
    if current.map_err(|error| error.to_string())? != owner { return Err("archive-file.owner-changed".into()); }
    prepared.commit().map_err(|error| error.to_string())?;
    Ok(NativeSaveOutcome::Delivered)
}

#[cfg(test)]
mod effect_save_tests {
    use super::*;

    #[test]
    fn zip_root_name_matches_import_portable_restrictions() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-ifczip-root.json")).unwrap();
        for row in fixture.as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            assert_eq!(native_zip_root_name_valid(name), row["accepted"].as_bool().unwrap(), "{name}");
        }
    }


    #[test]
    fn natural_save_follows_exact_pane_mount_and_retirement() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-save-pane-scope.json")).unwrap();
        let pair = |value: &serde_json::Value| value.as_object().map(|_| (value["window"].as_str().unwrap().to_owned(), value["mount"].as_str().unwrap().to_owned()));
        for row in fixture["cases"].as_array().unwrap() {
            let scope = pair(&row["scope"]); let live = pair(&row["live"]); let retired = pair(&row["retire"]).unwrap();
            assert_eq!(natural_save_scope_live(scope.as_ref().map(|(id, generation)| (id.as_str(), generation.as_str())), |window, mount| live.as_ref().is_some_and(|(id, generation)| id == window && generation == mount)), row["liveAccepted"].as_bool().unwrap(), "{}", row["id"]);
            let cancel = CancelToken::root_now();
            assert_eq!(cancel_save_for_mount(scope.as_ref().map(|(id, generation)| (id.as_str(), generation.as_str())), &retired.0, &retired.1, &cancel), row["cancelled"].as_bool().unwrap(), "{}", row["id"]);
            assert_eq!(cancel.is_cancelled_now(), row["cancelled"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn natural_save_observes_original_session_revocation() {
        let registry = semio_renderer_wgpu_program_bridge::NativeWindowRegistry::default();
        let window = registry.issue("plugin", 7, "editor", "pane").expect("valid mounted scope");
        let cancel = CancelToken::root_now();
        assert!(!native_save_cancelled(&cancel, Some(&window)));
        registry.revoke_program("other", 7, "editor");
        assert!(!native_save_cancelled(&cancel, Some(&window)));
        registry.revoke_program("plugin", 7, "editor");
        assert!(native_save_cancelled(&cancel, Some(&window)));
        assert!(!native_save_cancelled(&cancel, None));
    }

    #[test]
    fn effect_file_stages_checked_bytes_and_preserves_a_cancelled_destination() -> Result<(), String> {
        let folder = std::env::temp_dir().join(format!("semio-effect-save-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir(&folder).map_err(|error| error.to_string())?;
        let result = (|| {
            let path = folder.join("analysis.csv");
            std::fs::write(&path, b"original").map_err(|error| error.to_string())?;
            let cancel = CancelToken::root_now();
            let progress = AtomicU64::new(0);
            let prepared = stage_effect_bytes(&path, b"x,y\n1,2\n", &cancel, &progress)?.ok_or("unexpected cancellation")?;
            assert_eq!(progress.load(Ordering::Acquire), 8);
            assert_eq!(std::fs::read(&path).map_err(|error| error.to_string())?, b"original");
            prepared.commit_checked().map_err(|error| error.to_string())?;
            assert_eq!(std::fs::read(&path).map_err(|error| error.to_string())?, b"x,y\n1,2\n");
            cancel.cancel_now();
            assert!(stage_effect_bytes(&path, b"replacement", &cancel, &progress)?.is_none());
            assert_eq!(std::fs::read(&path).map_err(|error| error.to_string())?, b"x,y\n1,2\n");
            assert_eq!(std::fs::read_dir(&folder).map_err(|error| error.to_string())?.count(), 1);
            let fresh = CancelToken::root_now();
            assert!(stage_effect_bytes(&folder.join("missing").join("file.csv"), b"data", &fresh, &progress).is_err());
            Ok(())
        })();
        std::fs::remove_dir_all(&folder).map_err(|error| error.to_string())?;
        result
    }
}
