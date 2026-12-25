//! 📮️ Owner-checked turns: the gateway transaction publication and the space route document loads.

use super::*;

impl<'ctx> TransitionsCtx<'ctx> {
    /// 🖼️ Publishes effect-free transaction surfaces while retaining the original turn.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn publish_gateway_transaction_turn(&mut self, owner: &ActiveSession, turn: &semio_renderer_wgpu_program_bridge::TransactionTurn) -> Result<(), String> {
        if self.docs.session.as_ref().is_none_or(|session| !same_session(session, owner)) { return Err("transaction render owner changed".into()); }
        if turn.terminal.is_err() || !turn.outcome.effects.is_empty() || !turn.outcome.typed_results.is_empty() { return Err("transaction turn requires unsupported effect or result settlement".into()); }
        if turn.outcome.frames.iter().any(|frame| !matches!(frame, store_sync::AppFrame::TransactionPrepared { .. } | store_sync::AppFrame::TransactionCommitted { .. } | store_sync::AppFrame::TransactionRolledBack { .. } | store_sync::AppFrame::Error { .. } | store_sync::AppFrame::Ephemeral { .. })) {
            return Err("transaction turn contains an unsupported frame".into());
        }
        let windows: std::collections::BTreeSet<String> = self.dock.dock.window_instances().into_iter().filter(|(_, kind)| owner.app.window_kinds.iter().any(|candidate| candidate.id == *kind)).map(|(id, _)| id).collect();
        if windows.is_empty() { return Err("transaction has no live render window".into()); }
        let mut rendered = semio_renderer_wgpu_shell_surfaces::ShellRenderedRefresh::empty(owner.instance_id);
        let mut expected = Vec::new();
        for surface in turn.outcome.surfaces.iter() {
            let id: &str = surface.surface.as_ref();
            if !windows.contains(id) || rendered.surfaces.contains_key(id) { return Err("transaction surface is not an exact live window".into()); }
            let document = surface.document.try_alias().map_err(|error| format!("transaction surface alias refused: {error:?}"))?;
            expected.push((id.to_string(), surface.document.slot_epoch(), surface.document.generation()));
            rendered.surfaces.insert(id.to_string(), (Ok(document), Vec::new(), None));
        }
        self.as_window_actions().refresh_ui_rendered(UiDirtyScope::Full, Some(rendered)).await?;
        if self.docs.session.as_ref().is_none_or(|session| !same_session(session, owner)) || self.plugins.surface_faults.iter().any(|fault| windows.contains(&fault.surface_id)) {
            return Err("transaction render did not settle on its owner".into());
        }
        if windows.iter().any(|id| !self.docs.window_ui.contains_key(id)) || expected.iter().any(|(id, epoch, generation)| self.docs.window_ui.get(id).is_none_or(|document| document.slot_epoch() != *epoch || document.generation() != *generation)) {
            return Err("transaction surface publication was not retained".into());
        }
        Ok(())
    }

    /// 📥️ Routes a space action's document loads through its exact current session owner.
    pub fn queue_space_route_loads(&mut self, owner: &ActiveSession, effects: Vec<semio_framework::kernel::Effect>) -> Result<(), String> {
        use semio_framework::kernel::Effect;
        let loads: Vec<_> = effects.into_iter().filter(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })).collect();
        if loads.is_empty() { return Ok(()); }
        if self.docs.session.as_ref().is_none_or(|session| session.plugin_id != owner.plugin_id || session.instance_id != owner.instance_id) || loads.iter().any(|effect| matches!(effect, Effect::LoadOperationDocument { origin, .. } if origin.receiver != owner.instance_id)) {
            return Err("wgpu-document-load.owner".into());
        }
        self.as_window_actions().queue_host_effects(&owner.app.controller_id, loads);
        Ok(())
    }
}
