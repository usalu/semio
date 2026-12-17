//! 📥️ Selects the original editor for a native document archive import.
use super::*;

impl<'ctx> ActionsCtx<'ctx> {
    pub(super) fn start_native_archive_import(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let session = self.docs.action_session(action, &self.plugins).ok_or("archive-file.no-owning-application")?;
        if self.docs.session.as_ref().is_none_or(|current| current.instance_id != session.instance_id || current.plugin_id != session.plugin_id) {
            return Err("archive-file.requires-current-editor".into());
        }
        if action.args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str)
            .is_some_and(|window| !session.view_state.window_instances.iter().any(|candidate| candidate.id == window)) {
            return Err("archive-file.window-unmounted".into());
        }
        let program = self.plugins.plugins.iter().find(|candidate| candidate.plugin_id == session.plugin_id)
            .cloned().ok_or("archive-file.editor-unavailable")?;
        let folder = semio_renderer_wgpu_shell_doc_open::native_local_documents().ok_or("archive-file.no-local-data-directory")?;
        let label = shell_chrome_string("document.open.fileLabel", self.prefs.locale_id == "de").to_owned();
        if !self.opening.start_native_archive_import(program, session.app.id.clone(), session.instance_id, folder, label) {
            return Err("document.open-busy".into());
        }
        Ok(())
    }
}
