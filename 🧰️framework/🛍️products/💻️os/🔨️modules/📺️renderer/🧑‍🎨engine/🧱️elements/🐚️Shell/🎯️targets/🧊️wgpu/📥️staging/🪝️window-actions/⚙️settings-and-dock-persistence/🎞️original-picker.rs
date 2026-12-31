//! 🧲 Resolves the chooser effect to its exact mounted application before any native I/O.
use super::*;
use semio_renderer_wgpu_program_bridge::NativeOriginalMediaRequest;

impl WindowActionsCtx<'_> {
    /// 🧾 Folds native transport progress, persistence effects and completed image history into the frame pump.
    pub async fn poll_original_media(&mut self) -> bool {
        let receipts = self.opening.poll_original_media(&self.docs, &self.plugins);
        let natural = self.opening.poll_natural_actions(&self.docs, &self.plugins);
        let changed = !receipts.is_empty() || !natural.is_empty();
        for receipt in natural {
            let notice = receipt.notice.as_deref().and_then(|bytes| semio_os_kernel::pack_rt::decode_pack_value(bytes).ok())
                .and_then(|value| value.get("message").or_else(|| value.get("code")).and_then(DslValue::as_str).map(str::to_owned));
            match receipt.result {
                Some(Ok(true)) => {
                    if self.docs.session.as_ref().is_some_and(|session| session.plugin_id == receipt.owner.0 && session.instance_id == receipt.owner.1) { self.as_session().reread_history_projection().await; }
                    self.settle.owe_refresh(UiDirtyScope::Full);
                }
                Some(Err(error)) => self.chrome.show_transient_notice(notice.unwrap_or(error), semio_framework::Severity::Error, Some("import-failed")),
                _ => {}
            }
        }
        for receipt in receipts {
            let primary = self.docs.session.as_ref().is_some_and(|session| session.plugin_id == receipt.owner.0 && session.instance_id == receipt.owner.1);
            let scope = self.docs.host_effect_earned_scope(&receipt.effects);
            self.queue_owned_host_effects(&receipt.controller, receipt.effects, Some(receipt.owner));
            self.settle.owe_refresh(scope);
            match receipt.result {
                Some(Ok(true)) => {
                    if primary { self.as_session().reread_history_projection().await; }
                    self.settle.owe_refresh(UiDirtyScope::Full);
                }
                Some(Err(error)) => { self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("import-failed")); }
                _ => {}
            }
        }
        changed
    }
    pub(super) fn queue_natural_file(&mut self, controller: &str, action: &str, args: Option<&DslValue>, multiple: bool, max_file_bytes: Option<u32>, owner: &(String, u32)) -> bool {
        let spec = self.docs.session.iter().chain(self.docs.spawned_session.iter())
            .filter(|session| session.app.controller_id == controller && session.plugin_id == owner.0 && session.instance_id == owner.1)
            .find_map(|session| semio_renderer_wgpu_shell_doc_open::natural_file_plan::natural_file_action(&session.app, action));
        let Some(mut spec) = spec else { return false; };
        if let Some(maximum) = max_file_bytes { spec.maximum_bytes = spec.maximum_bytes.min(u64::from(maximum)); }
        let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == owner.0).cloned() else {
            self.chrome.show_transient_notice("natural-source.owner-unavailable", semio_framework::Severity::Error, Some("import-failed"));
            return true;
        };
        let request = semio_renderer_wgpu_shell_doc_open::natural_action::NaturalActionRequest { id: 0, owner: owner.clone(), controller: controller.to_owned(), program, action: action.to_owned(), spec, args: args.cloned(), multiple };
        if !self.opening.queue_natural_action(request) {
            self.chrome.show_transient_notice("natural-source.owner-unavailable", semio_framework::Severity::Error, Some("import-failed"));
        }
        true
    }

    pub(super) fn queue_original_media(&mut self, controller: &str, args: Option<&DslValue>, accept: &str, owner: &(String, u32), operation: Option<u64>, _command_receipt: Option<(u64, u64)>) -> bool {
        let Some(args) = args.filter(|args| args.get("originalMedia").is_some()) else { return false; };
        let found = self.docs.session.iter().chain(self.docs.spawned_session.iter())
            .filter(|session| session.app.controller_id == controller && session.plugin_id == owner.0 && session.instance_id == owner.1)
            .find_map(|session| NativeOriginalMediaRequest::parse(args, session.instance_id).ok().flatten().and_then(|request| {
                let program = self.plugins.plugins.iter().find(|program| program.plugin_id == session.plugin_id)?.clone();
                Some((program, request))
            }));
        let Some((program, request)) = found else {
            self.chrome.show_transient_notice("original-media.invalid-issued-request",
                semio_framework::Severity::Error, Some("import-failed"));
            return true;
        };
        let source = match self.opening.take_native_drop(owner, &request, operation) { Ok(source) => source, Err(()) => return true };
        self.opening.queue_original_media(program, controller.to_owned(), request, accept.to_owned(), source);
        true
    }
}
