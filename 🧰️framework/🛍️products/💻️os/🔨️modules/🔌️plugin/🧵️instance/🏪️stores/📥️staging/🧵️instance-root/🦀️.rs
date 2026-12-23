//! 📫️ Staged slice of the `instance-root` band of the mounted artifact instance: its `instance-stores` members (WP6 step S0 of the instance family).
//!
//! 🧵️ The mounted artifact instance `VcsArtifactApp`: its state, its turns and its `PluginApp` implementation.
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_artifact_reference::ArtifactRef;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_framework::kernel::Effect;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use std::future::Future;
use crate::stores_components::InstanceStores;
use store::{MemberFactory, Mutation, SpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;

impl<A: ArtifactApp> InstanceStores<A> {
    /// 🪪️ A command's whole-document replacement names this store's identity, not whatever the app
    /// minted: see [`store::os_store::text_format::stamp_document_spr_identity`].
    pub fn stamp_load_document_identity(&self, effect: Effect) -> Result<Effect, Fault> {
        if matches!(effect, Effect::LoadOperationDocument { .. }) { return Err(plugin_sdk_fault("typed document origin may only be issued by the publication owner")); }
        let Effect::LoadDocument { pack, spr } = effect else { return Ok(effect) };
        let envelope = self.store.envelope();
        let identity = ArtifactRef { artifact_id: envelope.id.clone(), dialect: A::DIALECT.into() };
        let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::stamp_document_spr_identity(&spr, &identity.artifact_id, A::DOCUMENT_SCHEMA, &identity.dialect, envelope.owner.as_ref()))
            .map_err(|error| plugin_sdk_fault(format!("load-document identity stamp failed: {error}")))?;
        Ok(Effect::LoadDocument { pack, spr })
    }

    /// ⏱️ Whether an undo (`redo` false) or a redo of this document restores the document on the other side of a load.
    pub fn kept_document_due(&self, redo: bool) -> bool {
        let envelope = self.store.envelope();
        store::os_store::text_format::kept_load_header(envelope.transitions.iter(), redo)
            .is_some_and(|header| header.is_due(self.store.applied_edit_ids().last().map(String::as_str), envelope.vcs.edits.len() as u64))
    }
}
