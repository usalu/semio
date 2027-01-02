//! 🏁️ Completions of a resolved, picked or dropped document open.

use super::*;
use semio_framework::kernel::UiDirtyScope;
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
use semio_renderer_wgpu_shell_doc_open::BrowserOpenRouting;
use semio_renderer_wgpu_shell_doc_open::BrowserOpenedFile;
use semio_renderer_wgpu_shell_doc_open::NativeOpenedFile;
use semio_renderer_wgpu_shell_doc_open::ShellDocumentOpenAnswer;
use semio_renderer_wgpu_shell_doc_open::ShellDocumentOpenPhase;
use semio_renderer_wgpu_shell_doc_open::ShellDocumentOpening;
use semio_renderer_wgpu_shell_doc_open::browser_natural_format;
use semio_renderer_wgpu_shell_doc_open::local_document_folder_uri;
use semio_renderer_wgpu_shell_doc_open::release_browser_picked_file;
use semio_renderer_wgpu_shell_surfaces::ShellDetached;
use semio_renderer_wgpu_shell_sync::ShellPreparedDocumentOpen;
use semio_os_kernel::sync::PersistenceBinding;

#[cfg(not(target_arch = "wasm32"))]
fn picked_native_target_current(ctx: &ActionsCtx<'_>, imported: &NativeOpenedFile, window: Option<&semio_renderer_wgpu_program_bridge::NativeWindowWitness>, cancel: Option<&semio_framework_async::CancelToken>, origin_live: Option<&(dyn Fn() -> bool + Send + Sync)>) -> bool {
    let Some(source_app) = imported.source_app.as_ref() else { return true; };
    let plugin_id = &imported.program.plugin_id;
    origin_live.is_none_or(|is_live| is_live()) && cancel.is_none_or(|cancel| !cancel.is_cancelled_now()) && window.is_none_or(|window| window.is_live())
        && ctx.docs.session.as_ref().is_some_and(|session| session.instance_id == imported.source_instance && &session.plugin_id == plugin_id && &session.app.id == source_app)
        && !ctx.plugins.suppressed_native_plugins.contains(plugin_id)
        && ctx.plugins.native_program_for_new_actor(plugin_id).is_ok_and(|program| program.same_native_identity(&imported.program) && program.native_generation_is_active())
}

/// 🏁️ Completions of a resolved, picked or dropped document open.
#[allow(async_fn_in_trait)]
pub trait ActionsOpenCompletion {
    #[cfg(not(target_arch = "wasm32"))]
    async fn finish_native_open(&mut self, imported: NativeOpenedFile, window: Option<&semio_renderer_wgpu_program_bridge::NativeWindowWitness>, cancel: Option<&semio_framework_async::CancelToken>, origin_live: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<(), String>;
    #[cfg(target_arch = "wasm32")]
    async fn continue_browser_routed(&mut self, opening: ShellDocumentOpening, routing: BrowserOpenRouting);
    #[cfg(target_arch = "wasm32")]
    async fn finish_browser_open(&mut self, imported: BrowserOpenedFile) -> Result<(), String>;
    #[cfg(not(target_arch = "wasm32"))]
    async fn continue_resolved_open(&mut self, opening: ShellDocumentOpening, resolved: Option<ProgramBridgeEntry>);
}

impl<'ctx> ActionsOpenCompletion for ActionsCtx<'ctx> {
    #[cfg(not(target_arch = "wasm32"))]
    async fn finish_native_open(&mut self, imported: NativeOpenedFile, window: Option<&semio_renderer_wgpu_program_bridge::NativeWindowWitness>, cancel: Option<&semio_framework_async::CancelToken>, origin_live: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<(), String> {
        let app_id = imported.app_id.as_str();
        if imported.is_kept_output() {
            use semio_os_config::opening_config::mutations::{LocalFolderBinding, LocalFolderRef};
            let app = imported.program.manifest.apps.iter().find(|app| app.id == app_id).ok_or("media-artifact.editor-unavailable")?;
            let folder = imported.folder.display().to_string();
            if !self.history.record_local_document(&imported.document_id, &app.io.artifact_schema, &imported.name, &folder,
                &imported.program.plugin_id, app_id, semio_renderer_wgpu_shell_async::chrome_now_ms() as u64)
                || !self.history.local_document_listed(&imported.document_id) {
                return Err("media-artifact.catalog-refused".into());
            }
            self.history.remember_local_folder(LocalFolderBinding {
                document_id: imported.document_id.clone(), plugin_id: imported.program.plugin_id.clone(),
                app_id: app_id.to_owned(), folder: LocalFolderRef::Path { path: folder },
            });
            let message = if self.prefs.locale_id == "de" {
                format!("{} wurde in den lokalen Dateien gespeichert.", imported.name)
            } else {
                format!("{} was saved in Local Files.", imported.name)
            };
            self.chrome.show_transient_notice(message, semio_framework::Severity::Info, Some("media-artifact.kept"));
            self.settle.owe_refresh(UiDirtyScope::Full);
            self.settle.owe_settle();
            return Ok(());
        }
        let previous = self.docs.session.clone().filter(|session| session.instance_id == imported.source_instance
            && imported.source_app.as_ref().is_none_or(|source_app| session.plugin_id == imported.program.plugin_id && &session.app.id == source_app))
            .ok_or("open-file.source-editor-closed")?;
        if !self.plugins.plugins.iter().any(|entry| entry.plugin_id == imported.program.plugin_id
            && entry.package_id == imported.program.package_id && entry.component_sha256 == imported.program.component_sha256)
            || !picked_native_target_current(self, &imported, window, cancel, origin_live)
        { return Err("open-file.editor-package-changed".into()); }
        let app = if previous.plugin_id == imported.program.plugin_id && previous.app.id == app_id { previous.app.clone() }
            else { imported.program.manifest.apps.iter().find(|app| app.id == app_id).cloned().ok_or("natural-file.kept-surface-unavailable")? };
        let previous_program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == previous.plugin_id).cloned().unwrap_or_else(|| imported.program.clone());
        let previous_authority = self.docs.capture_native_session(&previous.plugin_id, previous.instance_id, &previous.app.id)
            .ok_or("open-file.source-editor-closed")?;
        let previous_folder = self.sync.sync_channel.as_ref().filter(|owner| owner.owns_program(&previous.plugin_id, &previous.app.id, previous.instance_id))
            .and_then(|owner| self.sync.sync_backbone_uri.as_deref().and_then(|uri| uri.strip_prefix("folder://").map(|path| (owner.document_id.clone(), uri.to_owned(), std::path::PathBuf::from(path)))));
        self.checkpoint_before_detach().await;
        if !picked_native_target_current(self, &imported, window, cancel, origin_live) { return Err("open-file.editor-package-changed".into()); }
        self.detach_sync_backbone_internal().await?;
        let previous_window = self.windows.active_window_id.clone();
        let folder = imported.folder.clone();
        let mut candidate = None;
        let source_replaced = picked_native_target_current(self, &imported, window, cancel, origin_live);
        let mut completed = if source_replaced {
            self.windows.install_app_session(&imported.program.plugin_id, app.clone(), imported.instance, &self.prefs, &mut self.directory, &mut self.docs);
            let session = self.docs.session.clone().expect("installed native file session");
            candidate = self.docs.capture_native_session(&session.plugin_id, session.instance_id, &session.app.id);
            if candidate.is_some() {
                let prepared = ShellPreparedDocumentOpen {
                    document_id: imported.document_id.clone(), schema: session.app.io.artifact_schema.clone(),
                    bindings: vec![PersistenceBinding::Folder { path: folder.clone() }],
                    backbone_uri: Some(format!("folder://{}", folder.display())),
                    seed: None, plugin: imported.program.clone(), session,
                };
                self.finish_document_open(prepared, None).await
            } else {
                Err("open-file.candidate-session-unavailable".into())
            }
        } else {
            Err("open-file.editor-package-changed".into())
        };
        if let Some(candidate) = candidate.as_ref() {
            if !candidate.is_live() {
                if self.sync.sync_channel.as_ref().is_some_and(|owner|
                    owner.owns_program(&imported.program.plugin_id, app_id, imported.instance))
                {
                    imported.publish();
                }
                return Err("open-file.candidate-session-changed".into());
            }
            if completed.is_ok() && imported.source_app.is_some() {
                if cancel.is_some_and(|cancel| cancel.is_cancelled_now()) {
                    completed = Err("open-file.cancelled-during-attachment".into());
                } else if !imported.program.native_generation_is_active() {
                    completed = Err("open-file.editor-package-changed".into());
                }
            }
        }
        if let Err(error) = completed {
            if !source_replaced && !previous_authority.is_live() {
                return Err(error);
            }
            if candidate.is_some() && self.sync.sync_channel.as_ref().is_some_and(|owner|
                owner.owns_program(&imported.program.plugin_id, app_id, imported.instance))
            {
                if let Err(retire) = self.detach_sync_backbone_internal().await {
                    imported.publish();
                    previous_program.destroy_app(previous.instance_id);
                    return Err(format!("{error} ({retire})"));
                }
                if candidate.as_ref().is_some_and(|candidate| !candidate.is_live()) {
                    return Err("open-file.candidate-session-changed".into());
                }
            }
            let _ = self.docs.replace_session(Some(previous.clone()));
            self.windows.active_window_id = previous_window;
            self.settle.owe_refresh(UiDirtyScope::Full);
            if let Some((document_id, uri, path)) = previous_folder {
                let restored = ShellPreparedDocumentOpen {
                    document_id, schema: previous.app.io.artifact_schema.clone(),
                    bindings: vec![PersistenceBinding::Folder { path }], backbone_uri: Some(uri),
                    seed: None, plugin: previous_program.clone(), session: previous,
                };
                if let Err(restore) = self.finish_document_open(restored, None).await {
                    return Err(format!("{error} ({restore})"));
                }
            }
            return Err(error);
        }
        use semio_os_config::opening_config::mutations::{LocalFolderBinding, LocalFolderRef};
        self.history.ensure_local_folder_bindings();
        self.history.remember_local_folder(LocalFolderBinding {
            document_id: imported.document_id.clone(), plugin_id: imported.program.plugin_id.clone(),
            app_id: app.id.clone(), folder: LocalFolderRef::Path { path: folder.display().to_string() },
        });
        self.history.record_local_document(&imported.document_id, &app.io.artifact_schema, &imported.name, &folder.display().to_string(), &imported.program.plugin_id, &app.id, semio_renderer_wgpu_shell_async::chrome_now_ms() as u64);
        self.opening.rebind_native_drops((&previous.plugin_id, previous.instance_id), (&imported.program.plugin_id, imported.instance));
        previous_program.destroy_app(previous.instance_id);
        imported.publish();
        self.settle.owe_refresh(UiDirtyScope::Full);
        self.settle.owe_settle();
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    async fn continue_browser_routed(&mut self, mut opening: ShellDocumentOpening, routing: BrowserOpenRouting) {
        let (file, artifact_ref) = match routing {
            BrowserOpenRouting::Cancelled(_) => return,
            BrowserOpenRouting::Refused { name, reason, .. } => return self.refuse_browser_open(reason, &name),
            BrowserOpenRouting::Routed { file, artifact_ref } => (file, artifact_ref),
        };
        if opening.cancel_requested {
            release_browser_picked_file(file.token).await;
            opening.phase = ShellDocumentOpenPhase::Cancelled;
            self.opening.document_opening = Some(opening);
            return;
        }
        let Some(source_instance) = self.docs.session.as_ref().map(|session| session.instance_id) else {
            release_browser_picked_file(file.token).await;
            return self.fail_browser_open(opening, "open-file.source-editor-closed".into());
        };
        let resolved = match semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(&artifact_ref) {
            Ok(dialect) => self.plugins.resolve_activation_owner_app(&dialect, semio_framework::manifest::AppRole::Editor).await,
            Err(_) => None,
        };
        let owner = resolved.and_then(|(plugin_id, app)| self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id).cloned().map(|program| (program, app)));
        let Some((program, app)) = owner else {
            release_browser_picked_file(file.token).await;
            return self.refuse_browser_open("owner-unavailable", &file.name);
        };
        let Some((format_kind, ..)) = browser_natural_format(&app) else {
            release_browser_picked_file(file.token).await;
            return self.fail_browser_open(opening, "natural-file.importer-unavailable".into());
        };
        self.opening.start_browser_file_import(opening, program, app, format_kind, file, source_instance);
    }

    #[cfg(target_arch = "wasm32")]
    async fn finish_browser_open(&mut self, imported: BrowserOpenedFile) -> Result<(), String> {
        let previous = self.docs.session.clone().filter(|session| session.instance_id == imported.source_instance).ok_or("open-file.source-editor-closed")?;
        if !self.plugins.plugins.iter().any(|entry| entry.plugin_id == imported.program.plugin_id
            && entry.package_id == imported.program.package_id && entry.component_sha256 == imported.program.component_sha256)
        { return Err("open-file.editor-package-changed".into()); }
        let (folder, admit) = match imported.kept_folder.clone() {
            Some(folder) => (folder, false),
            None => (local_document_folder_uri(self.directory.identity_env.as_ref().and_then(|env| env.data_dir.as_deref()).and_then(std::path::Path::to_str), &imported.document_id).await?, true),
        };
        self.publish_browser_document(imported, folder, admit).await
    }

    /// 🧩️ Continues a resolved hub open: a hub-resolved program replaces the local one of its plugin (a local
    /// program no longer mounts a hub document it is not the lease's component for), then the app instance
    /// is created on it; a local program that already is the lease's component seeds the document into the
    /// mounted session when it runs the app already.
    #[cfg(not(target_arch = "wasm32"))]
    async fn continue_resolved_open(&mut self, mut opening: ShellDocumentOpening, resolved: Option<ProgramBridgeEntry>) {
        let fresh = resolved.is_some();
        if let Some(program) = resolved {
            self.plugins.plugins.retain(|entry| entry.plugin_id != program.plugin_id);
            self.plugins.plugins.push(program);
        }
        let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == opening.plugin_id).cloned() else {
            self.opening.document_opening = Some(opening);
            self.opening.fail_document_opening("the resolved plugin is not mounted".to_string(), &mut self.chrome, &self.prefs);
            return;
        };
        let Some(app) = program.manifest.apps.iter().find(|app| app.id == opening.app_id).cloned() else {
            let reason = format!("{} declares no app {}", program.plugin_id, opening.app_id);
            self.opening.document_opening = Some(opening);
            self.opening.fail_document_opening(reason, &mut self.chrome, &self.prefs);
            return;
        };
        opening.label = app.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
        if !fresh && self.docs.session.as_ref().is_some_and(|session| session.plugin_id == program.plugin_id && session.app.id == app.id) {
            let document = opening.document.take();
            self.opening.document_opening = Some(opening);
            if let Some(document) = document {
                self.begin_document_seed(document).await;
            }
            return;
        }
        let app_id = app.id.clone();
        let (terminology, locale) = (self.prefs.active_terminology(), self.prefs.active_locale());
        opening.pending = Some(ShellDetached::spawn(async move { program.create_app(&app_id).await.map(ShellDocumentOpenAnswer::Instantiated) }));
        opening.phase = ShellDocumentOpenPhase::Instantiating;
        self.opening.document_opening = Some(opening);
    }
}
