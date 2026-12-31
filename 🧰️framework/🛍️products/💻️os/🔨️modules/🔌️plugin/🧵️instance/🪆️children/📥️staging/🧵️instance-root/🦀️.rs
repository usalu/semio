//! 🗄️ Staged slice of the `instance-root` band of the mounted artifact instance: its `instance-children` members (WP6 step S0 of the instance family).
//!
//! 🧵️ The mounted artifact instance `VcsArtifactApp`: its state, its turns and its `PluginApp` implementation.
use semio_plugin_decl_app::{ArtifactApp, DOCUMENT_LOAD_CHANGED_CODE, DOCUMENT_LOAD_FAILED_CODE, document_load_fault};
use semio_plugin_instance_stores::stores_components::InstanceStores;
use semio_framework::kernel::Effect;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use crate::children_components::ChildComposition;
use semio_plugin_decl_emission::Emit;
use semio_plugin_command::CATALOGUE_EXAMPLE_ACTION_ID;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use std::future::Future;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;

#[path = "📸️archive-frontier.rs"]
mod archive_frontier;
use archive_frontier::{archive_parent_minimum_fits, ArchiveCapture, ArchiveFrontier};

impl<M: ReferenceSpaceMember + MemberFactory + 'static> ChildComposition<M> {
    fn archive_frontier<A: ArtifactApp>(&self, stores: &InstanceStores<A>) -> ArchiveFrontier {
        ArchiveFrontier {
            revision: stores.store.content_revision_now(),
            generation: stores.store.generation_now(),
            children: self.child_content_generation,
            incarnation: self.document_incarnation,
        }
    }

    /// 🗃️ Prints the parent pack and the child members of one generation-fenced document archive export.
    pub async fn document_archive<A: ArtifactApp>(&self, stores: &InstanceStores<A>) -> Result<protocol::DocumentArchivePack, Fault> {
        let frontier = self.archive_frontier(stores);
        let (parent_pack, parent_spr) = stores.store.saved_pair().await.map_err(|error| error.into_fault())?;
        let members = self.archive_member_entries().await?;
        if self.archive_frontier(stores) != frontier {
            return Err(document_load_fault(DOCUMENT_LOAD_CHANGED_CODE, "document archive authority changed during generation-fenced export"));
        }
        Ok(protocol::DocumentArchivePack { parent_pack, parent_spr, members })
    }

    /// 📏️ Captures the full event history within the archive budget, without an optional snapshot head.
    pub async fn document_archive_bounded<A: ArtifactApp>(&self, stores: &InstanceStores<A>, maximum: usize) -> Result<protocol::DocumentArchivePack, Fault> {
        let mut capture = ArchiveCapture::new(self.archive_frontier(stores));
        let members = self.archive_member_entries().await?;
        if !capture.preflight(self.archive_frontier(stores)) {
            return Err(document_load_fault(DOCUMENT_LOAD_CHANGED_CODE, "document archive authority changed during generation-fenced export"));
        }
        let pack = semio_framework_value::ByteReadSource::byte_len(stores.store.envelope().vcs.genesis.pack());
        if !archive_parent_minimum_fits(pack, &members, maximum) {
            return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_TOO_LARGE_CODE, "document archive exceeds its reopen budget"));
        }
        let pair = store::os_store::text_format::print_document_pair_bounded(stores.store.envelope(), None, |pack, spr| protocol::channel::document_archive_encoded_len_for_parent(pack, spr, &members).is_ok_and(|bytes| bytes <= maximum)).await.map_err(|error| error.into_fault())?;
        let (pair, members) = capture.accept((pair, members), self.archive_frontier(stores)).map_err(|_| document_load_fault(DOCUMENT_LOAD_CHANGED_CODE, "document archive authority changed during generation-fenced export"))?;
        let (parent_pack, parent_spr) = pair.ok_or_else(|| document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_TOO_LARGE_CODE, "document archive exceeds its reopen budget"))?;
        Ok(protocol::DocumentArchivePack { parent_pack, parent_spr, members })
    }

    /// 🌱️ [`Self::document_archive`] of the shown state with an empty parent history; members keep their own.
    pub async fn fresh_document_archive<A: ArtifactApp>(&self, stores: &InstanceStores<A>) -> Result<protocol::DocumentArchivePack, Fault> {
        let (parent_pack, parent_spr) = stores.store.fresh_pair().await.map_err(|error| error.into_fault())?;
        Ok(protocol::DocumentArchivePack { parent_pack, parent_spr, members: self.archive_member_entries().await? })
    }

    /// 🧑️ Whether the document holds anybody's work: any edit in its own ledger (applied, undone or on another alternative),
    /// an applied or undone edit of a member, a document a load already keeps for it, or content that arrived by any load
    /// but an example open. A fresh boot and an untouched example hold none.
    async fn holds_work<A: ArtifactApp>(&self, stores: &InstanceStores<A>) -> bool {
        let store = &stores.store;
        if self.document_incarnation != self.example_incarnation.load(std::sync::atomic::Ordering::Relaxed) || store.envelope().vcs.edits.iter().next().is_some() || store::os_store::text_format::kept_load_header(store.envelope().transitions.iter(), false).is_some() {
            return true;
        }
        let (applied_tails, redoable) = self.child_history_tails().await;
        redoable || !applied_tails.is_empty()
    }

    /// 📥️ A `verb`'s whole-document load as it leaves this instance: stamped with the store identity and holding the
    /// document it replaces as the undo target. Opening or switching an example ([`CATALOGUE_EXAMPLE_ACTION_ID`]) over a
    /// document that holds nobody's work ([`Self::holds_work`]) keeps nothing: the opened document starts a history of its
    /// own and undo stops at what was opened. A restored archive (an edit-free `spr`) already is both and passes as it is, as
    /// does every effect that is no document load.
    pub async fn keep_load_effect<A: ArtifactApp>(&self, stores: &InstanceStores<A>, effect: Effect, verb: &str) -> Result<Effect, Fault> {
        match &effect {
            Effect::LoadDocument { spr, .. } if spr.is_empty() => {
                self.example_incarnation.store(u64::MAX, std::sync::atomic::Ordering::Relaxed);
                return Ok(effect);
            }
            Effect::LoadDocument { .. } => {}
            _ => return stores.stamp_load_document_identity(effect),
        }
        let untouched = verb == CATALOGUE_EXAMPLE_ACTION_ID && !self.holds_work(stores).await;
        let opened = if verb == CATALOGUE_EXAMPLE_ACTION_ID { self.next_document_incarnation().unwrap_or(u64::MAX) } else { u64::MAX };
        self.example_incarnation.store(opened, std::sync::atomic::Ordering::Relaxed);
        if untouched {
            return stores.stamp_load_document_identity(effect);
        }
        let Effect::LoadDocument { pack, spr } = stores.stamp_load_document_identity(effect)? else {
            return Err(plugin_sdk_fault("the identity stamp answered something other than a document load"));
        };
        let current = self.document_archive(stores).await?;
        let loaded = protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() };
        match store::os_store::text_format::keep_replaced_document(loaded, &current, stores.store.local_actor_id(), stores.store.clock_now()).await {
            Ok(kept) => Ok(Effect::LoadDocument { pack: kept.parent_pack, spr: kept.parent_spr }),
            Err(store::os_store::text_format::KeptDocumentError::TooLarge) => {
                Err(Fault::new(FaultOrigin::Framework, FaultCode::new(store::os_store::text_format::KEPT_DOCUMENT_TOO_LARGE_CODE), store::os_store::text_format::KEPT_DOCUMENT_TOO_LARGE_MESSAGE.to_string()))
            }
            Err(store::os_store::text_format::KeptDocumentError::History(error)) => Err(error.into_fault()),
        }
    }

    /// 🫧️ [`Self::keep_load_effect`] for the publication step, which cannot wait: the export is polled once, and one that
    /// suspends refuses the load with a typed fault.
    pub fn keep_load_effect_now<A: ArtifactApp>(&self, stores: &InstanceStores<A>, effect: Effect, verb: &str) -> Result<Effect, Fault> {
        let mut kept = std::pin::pin!(self.keep_load_effect(stores, effect, verb));
        match kept.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
            std::task::Poll::Ready(kept) => kept,
            std::task::Poll::Pending => {
                let member = self.suspended_member();
                let message = store::os_store::text_format::kept_document_suspended_message(member.as_ref().map(|(artifact_id, artifact_kind)| (artifact_id.as_str(), artifact_kind.as_str())));
                Err(Fault::new(FaultOrigin::Framework, FaultCode::new(store::os_store::text_format::KEPT_DOCUMENT_SUSPENDED_CODE), message))
            }
        }
    }

    /// 🔎️ The first child member whose export does not finish on its first poll, as identity and artifact kind.
    fn suspended_member(&self) -> Option<(String, String)> {
        self.children.entries().find_map(|entry| {
            let mut export = std::pin::pin!(entry.member.envelope_pack_bytes());
            export.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())).is_pending().then(|| (entry.reference.artifact_id.to_string(), entry.reference.dialect.artifact_kind.to_string()))
        })
    }

    /// 🚪️ EVERY document load leaving this instance passes [`Self::keep_load_effect`]: the archive loader refuses a log
    /// without this store's identity, and a load that kept nothing could not be undone.
    pub async fn keep_load_effects<A: ArtifactApp>(&self, stores: &InstanceStores<A>, effects: Vec<Effect>, verb: &str) -> Result<Vec<Effect>, Fault> {
        if !effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })) {
            return Ok(effects);
        }
        let mut kept = Vec::with_capacity(effects.len());
        for effect in effects {
            kept.push(self.keep_load_effect(stores, effect, verb).await?);
        }
        Ok(kept)
    }

    /// 🪪️ The refresh poll's twin — that lane has no error channel, so a refused load is told to the user instead.
    pub async fn keep_polled_load_effects<A: ArtifactApp>(&self, stores: &InstanceStores<A>, effects: Vec<Effect>) -> Vec<Effect> {
        if !effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })) {
            return effects;
        }
        let mut kept = Vec::with_capacity(effects.len());
        for effect in effects {
            if matches!(effect, Effect::LoadOperationDocument { .. }) {
                continue;
            }
            kept.push(match self.keep_load_effect(stores, effect, "").await {
                Ok(effect) => effect,
                Err(fault) => Effect::Notify { message: fault.message },
            });
        }
        kept
    }

    /// 🪆️ Every live owned child as its archive member (persisted envelope, identity, owner), sorted by owner and identity
    /// with dense ordinals — the member roster of the document archive, which is also the one `artifact:out` carrier.
    pub async fn archive_member_entries(&self) -> Result<Vec<protocol::OwnedDocumentMemberPackEntry>, Fault> {
        let mut members = Vec::new();
        members.try_reserve_exact(self.children.len()).map_err(|_| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member roster could not reserve its exact live extent"))?;
        for entry in self.children.entries() {
            let envelope_pack = entry.member.envelope_pack_bytes().await.map_err(|error| error.into_fault())?;
            members.push(protocol::OwnedDocumentMemberPackEntry {
                ordinal: 0,
                reference: protocol::DocumentArchiveArtifactRef {
                    artifact_id: entry.reference.artifact_id.clone(),
                    artifact_kind: entry.reference.dialect.artifact_kind.clone(),
                    standard: entry.reference.dialect.standard.clone(),
                    subset: entry.reference.dialect.subset.clone(),
                },
                owner: protocol::DocumentArchiveOwnerRef {
                    parent: protocol::DocumentArchiveArtifactRef {
                        artifact_id: entry.owner.parent.artifact_id.clone(),
                        artifact_kind: entry.owner.parent.dialect.artifact_kind.clone(),
                        standard: entry.owner.parent.dialect.standard.clone(),
                        subset: entry.owner.parent.dialect.subset.clone(),
                    },
                    slot: entry.owner.slot.clone(),
                    child_id: entry.owner.child_id.clone(),
                },
                envelope_pack,
            });
        }
        members.sort_by(|left, right| {
            (&left.owner.parent.artifact_id, &left.owner.slot, &left.owner.child_id, &left.reference.artifact_kind, &left.reference.standard, &left.reference.subset).cmp(&(
                &right.owner.parent.artifact_id,
                &right.owner.slot,
                &right.owner.child_id,
                &right.reference.artifact_kind,
                &right.reference.standard,
                &right.reference.subset,
            ))
        });
        for (ordinal, entry) in members.iter_mut().enumerate() {
            entry.ordinal = u32::try_from(ordinal).map_err(|_| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member ordinal exceeds u32"))?;
        }
        Ok(members)
    }
}

/// 🪪️ The persisted schema a derivable child of `dialect` is minted under — read from the member
/// roster's own open declarations, so an app deriving a child of a dialect its `M` never declares
/// is a fault rather than a member nothing could ever open.
#[doc(hidden)]
pub fn genesis_member_schema<M: MemberFactory>(dialect: &ArtifactDialect) -> Result<&'static str, Fault> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    M::OPEN_DECLARATIONS
        .iter()
        .find(|declaration| declaration.kind == dialect.artifact_kind && declaration.standard == dialect.standard && declaration.subset == dialect.subset)
        .map(|declaration| declaration.schema)
        .ok_or_else(|| plugin_sdk_fault(format!("derived child dialect '{}' is not declared by this app's member roster", dialect.to_coordinate())))
}
