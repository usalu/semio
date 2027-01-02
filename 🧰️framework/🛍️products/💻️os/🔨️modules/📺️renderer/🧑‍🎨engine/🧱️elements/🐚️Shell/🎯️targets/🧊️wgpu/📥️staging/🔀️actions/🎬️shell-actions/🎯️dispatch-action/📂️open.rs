//! 🚪 Publishes the fresh imported program through the retained document actor.
use super::*;
use semio_renderer_wgpu_shell_doc_open::NativeOpenedFile;

impl<'ctx> ActionsCtx<'ctx> {
    /// 📣️ Shows a preview refusal only for its still-mounted playback source.
    pub fn note_native_media_preview_failure(&mut self, failure: &semio_renderer_wgpu_program_bridge::NativeMediaPreviewFailure) {
        use semio_framework::Severity;
        let instance = failure.resource.instance;
        if !failure.is_current() || self.plugins.suppressed_native_plugins.contains(&failure.plugin_id)
            || !self.plugins.plugins.iter().any(|program| program.plugin_id == failure.plugin_id && program.owns_native_app_instance(instance))
        {
            return;
        }
        let Some((source, _)) = self.dock.mounted_window(self.docs, self.plugins, &failure.window_id) else { return; };
        if source.plugin_id != failure.plugin_id || source.instance_id != failure.resource.instance
            || source.app.controller_id != failure.controller_id
            || self.docs.media_owner_for_session(source).is_none_or(|owner| owner.parent_document_id != failure.resource.parent_document_id)
        {
            return;
        }
        let notice = self.prefs.native_media_fault_notice(&failure.fault, &source.app, &source.plugin_id, source.instance_id);
        if let Some(notice) = notice.filter(|_| failure.is_current()) {
            self.chrome.show_transient_notice(notice, Severity::Warning, Some("shell.media.preview-failed"));
        }
    }

    pub(super) fn start_native_media_artifact(
        &mut self, action: &ActionDescriptor, source_app: &str, instance: u32,
        source: semio_renderer_wgpu_program_bridge::ProgramBridgeEntry, selected: bool,
    ) -> Result<(), String> {
        use semio_renderer_wgpu_program_bridge::NativeMediaDeclaration;
        use semio_renderer_wgpu_shell_doc_open::{NativeMediaArtifactTarget, native_local_documents};
        if !source.owns_native_app_instance(instance) {
            return Err("media-artifact.source-owner-unavailable".into());
        }
        let declaration = source.declared_native_media_save(source_app, &action.action)
            .ok_or("media-artifact.source-declaration-unavailable")?;
        let selection = if selected {
            Some(action.args.as_ref().and_then(|args| declaration.playback_selection(instance, args))
                .ok_or("media-artifact.selection-mismatch")?)
        } else { None };
        let (kind, mime) = (declaration.format_kind(), declaration.mime());
        let mut candidates = self.plugins.plugins.iter().filter(|program| !self.plugins.suppressed_native_plugins.contains(&program.plugin_id))
            .flat_map(|program| program.manifest.apps.iter().filter(|app| app.role == semio_framework::manifest::AppRole::Editor)
                .filter_map(move |app| NativeMediaDeclaration::for_generated_import(app, kind, mime)
                    .map(|target| (&program.plugin_id, &app.id, target))));
        let (plugin, app, import) = candidates.next().ok_or("media-artifact.editor-unavailable")?;
        if candidates.next().is_some() { return Err("media-artifact.editor-ambiguous".into()); }
        let target = NativeMediaArtifactTarget { program: self.plugins.native_program_for_new_actor(plugin)?, app: app.clone(), declaration: import };
        let folder = native_local_documents().ok_or("open-file.no-local-data-directory")?;
        if !self.opening.start_native_media_artifact(source, source_app, instance, declaration, selection, target, folder) {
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
        let window_id = if let Some(window) = action.args.as_ref().and_then(|args| args.get("windowId")) {
            let id = window.as_str().ok_or("open-file.window-unmounted")?;
            if !self.dock.mounted_window(self.docs, self.plugins, id).is_some_and(|(owner, _)| same_session(owner, current)) {
                return Err("open-file.window-unmounted".into());
            }
            Some(id)
        } else { None };
        let program = self.plugins.native_program_for_new_actor(&current.plugin_id)?;
        let folder = semio_renderer_wgpu_shell_doc_open::native_local_documents().ok_or("open-file.no-local-data-directory")?;
        let label = shell_chrome_string("document.open.fileLabel", self.prefs.locale_id == "de").to_owned();
        let window = if let Some(id) = window_id {
            let mount = self.windows.window_control_mounts.get(id).ok_or("open-file.window-unmounted")?;
            let witness = self.docs.capture_native_window(&current.plugin_id, current.instance_id, &current.app.id, &current.view_state, id).ok_or("open-file.window-unmounted")?;
            Some((id.to_owned(), mount.to_owned(), witness))
        } else { None };
        let origin = self.docs.capture_native_session(&current.plugin_id, current.instance_id, &current.app.id)
            .ok_or("open-file.requires-current-editor")?;
        let revoked = origin.revoked();
        let origin_live = std::sync::Arc::new(move || origin.is_live());
        let source = if choosing_archive { None } else { source };
        if choosing_archive || source.as_ref().and_then(|path| path.extension()).and_then(|value| value.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("semio-archive")) {
            if !self.opening.start_native_archive_import(program, current.app.id.clone(), current.instance_id, folder, label, source, window, origin_live, revoked) {
                return Err("document.open-busy".into());
            }
            return Ok(());
        }
        let declaration = program.declared_native_media_save(&current.app.id, semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID)
            .ok_or("open-file.no-native-codec")?;
        if source.as_deref().is_some_and(|path| !semio_renderer_wgpu_shell_doc_open::native_natural_open_extension_accepted(&declaration, path)) {
            return Err("open-file.no-native-codec".into());
        }
        if !self.opening.start_native_file_open(program, current.app.id.clone(), current.instance_id, declaration, folder, label, source, window, origin_live, revoked, self.prefs.locale_id.clone()) {
            return Err("document.open-busy".into());
        }
        Ok(())
    }

}
