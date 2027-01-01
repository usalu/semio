//! 🚪 Publishes the fresh imported program through the retained document actor.
use super::*;
use semio_renderer_wgpu_shell_doc_open::NativeOpenedFile;

impl<'ctx> ActionsCtx<'ctx> {
    pub(super) fn start_native_playback_artifact(
        &mut self, action: &ActionDescriptor, source_app: &str, instance: u32,
        source: semio_renderer_wgpu_program_bridge::ProgramBridgeEntry,
    ) -> Result<(), String> {
        use semio_renderer_wgpu_program_bridge::NativeMediaDeclaration;
        use semio_renderer_wgpu_shell_doc_open::{NativeMediaArtifactTarget, native_local_documents};
        if !source.owns_native_app_instance(instance) {
            return Err("media-artifact.source-owner-unavailable".into());
        }
        let declaration = source.declared_native_media_save(source_app, &action.action)
            .ok_or("media-artifact.source-declaration-unavailable")?;
        let selection = action.args.as_ref().and_then(|args| declaration.playback_selection(instance, args))
            .ok_or("media-artifact.selection-mismatch")?;
        let (kind, mime) = (declaration.format_kind(), declaration.mime());
        let mut candidates = self.plugins.plugins.iter().filter(|program| !self.plugins.suppressed_native_plugins.contains(&program.plugin_id))
            .flat_map(|program| program.manifest.apps.iter().filter(|app| app.role == semio_framework::manifest::AppRole::Editor)
                .filter_map(move |app| NativeMediaDeclaration::for_generated_import(app, kind, mime)
                    .map(|target| (&program.plugin_id, &app.id, target))));
        let (plugin, app, import) = candidates.next().ok_or("media-artifact.editor-unavailable")?;
        if candidates.next().is_some() { return Err("media-artifact.editor-ambiguous".into()); }
        let target = NativeMediaArtifactTarget { program: self.plugins.native_program_for_new_actor(plugin)?, app: app.clone(), declaration: import };
        let folder = native_local_documents().ok_or("open-file.no-local-data-directory")?;
        if !self.opening.start_native_media_artifact(source, declaration, selection, target, folder) {
            return Err("media-export.transfer-busy".into());
        }
        Ok(())
    }


    pub fn start_native_open(&mut self, action: &ActionDescriptor, owner: Option<(&str, u32)>, source: Option<std::path::PathBuf>) -> Result<(), String> {
        let choosing_archive = action.action == semio_framework::manifest::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID;
        let current = self.docs.action_session_for_owner(action, &self.plugins, owner).ok_or("open-file.no-owning-application")?;
        if self.docs.session.as_ref().is_none_or(|session| session.instance_id != current.instance_id || session.plugin_id != current.plugin_id) {
            return Err("open-file.requires-current-editor".into());
        }
        if let Some(window) = action.args.as_ref().and_then(|args| args.get("windowId")) {
            let id = window.as_str().ok_or("open-file.window-unmounted")?;
            if !self.dock.mounted_window(self.docs, self.plugins, id).is_some_and(|(owner, _)| same_session(owner, current)) {
                return Err("open-file.window-unmounted".into());
            }
        }
        let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == current.plugin_id)
            .cloned().ok_or("open-file.editor-unavailable")?;
        let folder = semio_renderer_wgpu_shell_doc_open::native_local_documents().ok_or("open-file.no-local-data-directory")?;
        let label = shell_chrome_string("document.open.fileLabel", self.prefs.locale_id == "de").to_owned();
        let source = if choosing_archive { None } else { source };
        if choosing_archive || source.as_ref().and_then(|path| path.extension()).and_then(|value| value.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("semio-archive")) {
            if !self.opening.start_native_archive_import(program, current.app.id.clone(), current.instance_id, folder, label, source) {
                return Err("document.open-busy".into());
            }
            return Ok(());
        }
        let declaration = program.declared_native_media_save(&current.app.id, semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID)
            .ok_or("open-file.no-native-codec")?;
        if source.as_deref().is_some_and(|path| !declaration.accepts_open_path(path)) {
            return Err("open-file.no-native-codec".into());
        }
        if !self.opening.start_native_file_open(program, current.app.id.clone(), current.instance_id, declaration, folder, label, source) {
            return Err("document.open-busy".into());
        }
        Ok(())
    }

}
