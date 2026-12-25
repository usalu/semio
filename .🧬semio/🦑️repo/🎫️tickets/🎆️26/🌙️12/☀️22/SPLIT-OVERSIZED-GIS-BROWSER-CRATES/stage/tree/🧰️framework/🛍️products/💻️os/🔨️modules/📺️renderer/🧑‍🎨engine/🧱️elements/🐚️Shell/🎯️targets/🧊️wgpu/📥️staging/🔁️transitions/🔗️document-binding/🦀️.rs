//! 🔗️ Document binding: retiring the mounted document backbone and binding a prepared document.

use super::*;
use semio_renderer_wgpu_shell_sync::ShellSeededDocument;

impl<'ctx> TransitionsCtx<'ctx> {
    /// ✂️ Retires the guest's exact generation before stopping the actor. A refusal still
    /// closes the local owner and is returned to the caller; it is never retried or hidden.
    pub async fn detach_sync_backbone_internal(&mut self) -> Result<(), String> {
        #[cfg(not(target_arch="wasm32"))]
        self.directory.cancel_inference_port();
        self.opening.document_execution_target_lease=None;
        let owner = self.sync.active_sync_owner();
        let retirement = if let Some(owner) = owner.as_ref() {
            match self.plugins.plugins.iter().find(|entry| entry.plugin_id == owner.plugin_id).cloned() {
                Some(plugin) => plugin.retire_document_backbone(owner.instance_id, owner.binding_generation, &owner.actor_uri).await,
                None => Err("document-backbone plugin owner is missing".into()),
            }
        } else {
            Ok(Vec::new())
        };
        let retirement = retirement.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome));
        if let (Some(owner), Ok(effects)) = (owner.as_ref(), retirement.as_ref()) {
            if self.sync.active_sync_owner().as_ref().is_some_and(|active| shell_sync_owner_matches(active, owner)) {
                if let Some(channel) = self.sync.sync_channel.as_ref() {
                    let remaining = route_document_backbone_effects(&channel.actor_uri, &channel.cmd_tx, effects.clone())?;
                    if let Some(controller_id) = self.docs.session.as_ref().map(|session| session.app.controller_id.clone()) {
                        self.as_window_actions().queue_host_effects(&controller_id, remaining);
                    }
                }
            }
        }
        #[cfg(not(target_arch="wasm32"))]
        self.directory.cancel_inference_port();
        self.opening.document_execution_target_lease=None;
        if let Some(channel) = self.sync.sync_channel.take() {
            self.sync.hub_documents.remove(&shell_hub_document_key(&channel.document_key));
            let _ = channel.cmd_tx.send(ArtifactActorMsg::Detach);
            self.sync.document_host.close_key(&channel.document_key);
        }
        self.sync.sync_status = None;
        self.sync.sync_bootstrap_progress = None;
        self.sync.sync_reseed = None;
        self.directory.presence_peers.clear();
        self.directory.presence_surface = None;
        self.directory.presence_self = None;
        retirement.map(|_| ())
    }

    /// 🔗️ Binds the prepared document once the guest holds it: the document actor opens, the guest's
    /// backbone binds to it and the history projection re-seeds. The caller owes the refresh.
    pub async fn finish_document_open(&mut self, prepared: ShellPreparedDocumentOpen, hub_owner: Option<ShellSeededDocument>) -> Result<(), String> {
        let ShellPreparedDocumentOpen { document_id, schema, bindings, backbone_uri, seed, plugin, session } = prepared;
        match (&seed, &hub_owner) {
            (None, None) => {}
            (Some(seed), Some(owner)) if owner.scope.space_id == seed.scope.space_id
                && owner.matches(&session.plugin_id, &session.app.id, session.instance_id, &document_id) => {}
            _ => return Err("the installed checkpoint does not match the document owner".into()),
        }
        let actor_uri = format!("actor://{document_id}");
        let binding_generation = self.sync.mint_sync_binding_generation()?;
        let actor = self.directory.current_shell_actor(session.instance_id);
        let channels = self.sync.document_host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: document_id.clone(), schema, bindings, watch_external: true, actor }).await;
        let events = self.sync.document_host.subscribe_key(&channels.document_key).await;
        let binding_effects = match plugin.bind_document_backbone(session.instance_id, binding_generation, &actor_uri).await {
            Ok(effects) => effects,
            Err(error) => {
                let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                if let Err(refusal) = plugin.retire_document_backbone(session.instance_id, binding_generation, &actor_uri).await { self.prefs.note_refused_open(refusal, &mut self.chrome); }
                let _ = channels.cmd_tx.send(ArtifactActorMsg::Detach);
                self.sync.document_host.close_key(&channels.document_key);
                return Err(detail);
            }
        };
        let cmd_tx = channels.cmd_tx.clone();
        let _ = cmd_tx.send(ArtifactActorMsg::LocalMutations { envelopes: Vec::new() });
        self.sync.sync_link = DocumentLinkStatus::Linked;
        self.sync.sync_backbone_uri = Some(backbone_uri.unwrap_or_else(|| actor_uri.clone()));
        self.sync.sync_channel =
            Some(ShellSyncChannel { document_id, document_key: channels.document_key, actor_uri, instance_id: session.instance_id, plugin_id: session.plugin_id.clone(), hub_owner, binding_generation, cmd_tx, events, connected_at_ms: chrome_now_ms() as i64 });
        let channel = self.sync.sync_channel.as_ref().expect("new sync channel is installed");
        let remaining = match route_document_backbone_effects(&channel.actor_uri, &channel.cmd_tx, binding_effects) {
            Ok(remaining) => remaining,
            Err(error) => {
                let _ = self.detach_sync_backbone_internal().await;
                return Err(error);
            }
        };
        self.as_window_actions().queue_host_effects(&session.app.controller_id, remaining);
        if let Some(error) = self.sync.sync_terminal_fault.take() {
            let _ = self.detach_sync_backbone_internal().await;
            return Err(error);
        }
        self.sync.sync_status = None;
        if let Some(document_key) = self.sync.sync_channel.as_ref().map(|channel| shell_hub_document_key(&channel.document_key)) {
            self.sync.publish_hub_document_status(document_key, ShellHubRemoteV1::Detached);
        }
        self.sync.sync_card_kind = None;
        self.as_session().refresh_history_snapshot().await;
        Ok(())
    }
}
