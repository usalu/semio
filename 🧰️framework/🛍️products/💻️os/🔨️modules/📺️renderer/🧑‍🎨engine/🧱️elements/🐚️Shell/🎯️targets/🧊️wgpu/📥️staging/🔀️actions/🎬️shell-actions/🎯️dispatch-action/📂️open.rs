//! 🚪 Publishes the fresh imported program through the retained document actor.
use super::*;
use semio_renderer_wgpu_shell_doc_open::NativeOpenedFile;

impl<'ctx> ActionsCtx<'ctx> {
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
        if source.as_deref().is_some_and(|path| !path.extension().and_then(|value| value.to_str()).zip(declaration.extension()).is_some_and(|(dropped, declared)| dropped.eq_ignore_ascii_case(declared))) {
            return Err("open-file.no-native-codec".into());
        }
        if !self.opening.start_native_file_open(program, current.app.id.clone(), current.instance_id, declaration, folder, label, source) {
            return Err("document.open-busy".into());
        }
        Ok(())
    }

}
