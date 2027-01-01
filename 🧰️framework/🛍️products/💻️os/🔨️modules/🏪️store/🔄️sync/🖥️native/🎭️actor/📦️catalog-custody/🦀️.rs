//! 📦️ Correlates native catalog sources with document mutations and persistence.

use super::*;

impl ArtifactActor {
    pub(super) async fn handle_catalog(&mut self, message: semio_os_store_sync::CatalogMailboxMessage) {
        use semio_os_store_sync::CatalogMailboxMessage;
        match message {
            CatalogMailboxMessage::Backbone { scope, source, allowed, message } => {
                let Ok(envelopes) = decode_document_backbone_message_exact(&message) else {
                    if let (Some(custody), Some(source)) = (self.catalog_sources.as_mut(), source) { custody.quarantine(scope.clone(), source); }
                    return;
                };
                let known = CatalogSourceCustody::has_known_operations(&envelopes, &self.known_op_ids);
                if known {
                    if let (Some(custody), Some(source)) = (self.catalog_sources.as_mut(), source) { custody.quarantine(scope.clone(), source); }
                    self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Error, code: semio_framework_diagnostic::FaultCode::new("catalog.ambiguous-mutation"), message: "catalog mutation cannot replace an existing operation".into(), target: vec![self.document_id.clone()], op_index: None }));
                    return;
                }
                let Some(custody) = self.catalog_sources.as_mut() else { return };
                if let Some(source) = source {
                    if let Err(source) = custody.admit(scope.clone(), source, allowed.into_iter().map(Into::into).collect()) { custody.quarantine(scope.clone(), source); return; }
                }
                if custody.bind_envelopes(&scope, &envelopes).is_none() {
                    self.emit(ArtifactEvent::Conflict(MutationMessage { level: semio_framework_diagnostic::Severity::Error, code: semio_framework_diagnostic::FaultCode::new("catalog.ambiguous-mutation"), message: "catalog mutation cannot replace an existing operation".into(), target: vec![self.document_id.clone()], op_index: None }));
                    return;
                }
                self.handle_cmd(ArtifactActorMsg::DocumentBackbone { message }).await;
            }
            CatalogMailboxMessage::Outcome { scope, outcome } => {
                if let Some(custody) = &mut self.catalog_sources { custody.settle(&scope, outcome); }
                self.release_catalog_persisted().await;
            }
        }
    }

    pub(super) async fn release_catalog_persisted(&mut self) {
        if self.folder.is_none() || self.current_archive.as_ref().is_none_or(|archive| self.folder_held_hash.as_deref() != Some(document_archive_hash(archive).as_str())) { return; }
        let Some(spr) = self.current_spr.as_deref() else { return };
        let Ok(log) = spr_history(spr).await else { return };
        let Ok(events) = history_events_in_turn(&log, &self.document_id, &self.schema, self.actor_identity_grant) else { return };
        if let Some(custody) = &mut self.catalog_sources { custody.release_persisted(&events); }
    }

}
