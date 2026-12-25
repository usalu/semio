//! 🛖️ The instance components of `instance-children`: ChildComposition (WP6, plan section 7.3).
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_ownership::bounded_ownership::ArtifactFixedRegistry;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_child::{ChildContentRetirement, ChildMemberRegistry, ChildMemberRetirement, SnapshotReadReturnPump};
use semio_plugin_decl_views::child_view::ChildContentView;
use store::os_store::composition_coordinator::CompositionCoordinator;
use semio_plugin_decl_emission::Emit;
use semio_framework::FaultFrom;
use std::future::Future;
use std::mem::ManuallyDrop;
use store::{MemberFactory, Mutation, ReferenceSpaceMember, SpaceMember};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_plugin_publication_mounted::owner::MountedPrivateChildGroup;
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_ui_contract::*;

/// 🔢️ Computes the next same-instance document incarnation without wrapping.
pub fn next_document_incarnation(current:u64)->Option<u64>{current.checked_add(1)}

#[cfg(test)]
mod document_incarnation_tests {
    #[test]
    fn checked_replacement_matches_neutral_vectors(){
        let rows:serde_json::Value=serde_json::from_str(include_str!("document-incarnation.json")).unwrap();
        for row in rows.as_array().unwrap(){
            let current=row["current"].as_str().unwrap().parse::<u64>().unwrap();
            let actual=super::next_document_incarnation(current).map(|value|value.to_string());
            assert_eq!(actual.as_deref(),row["next"].as_str());
        }
    }
}

/// 🏕️ Child composition: the live owned children, their private groups, content roots and retirement registries.
pub struct ChildComposition<M: SpaceMember + MemberFactory> {
    /// 🧩️ UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM (C1): every owned child's LIVE store, keyed by
    /// `(slot, child_id)` — mirrors how `store`/`config_store`/`draft_store` above each hold one
    /// lane's live `ArtifactStore`, generalized to N children instead of one fixed lane. Each
    /// entry also carries the dialect captured at open/genesis time (`SpaceMember` itself has no
    /// object-safe dialect getter — see `dispatch_emit_group`'s own doc comment), so a
    /// `store::os_store::composition_coordinator::ChildDispatch`/`store::ArtifactRef` can be rebuilt for it without re-deriving one.
    pub children: ChildMemberRegistry<M>,
    pub private_child_groups: ArtifactFixedRegistry<Box<MountedPrivateChildGroup<M>>>,
    pub child_content_root: ManuallyDrop<ChildContentView>,
    pub child_content_generation: u64,
    pub document_incarnation: u64,
    pub child_content_retirements: ArtifactFixedRegistry<ChildContentRetirement>,
    pub child_member_retirements: ArtifactFixedRegistry<ChildMemberRetirement<M>>,
    pub child_member_retirement_generation: u64,
    pub child_member_retirement_cursor: usize,
    /// 🪣️ The one disposer that takes reads returned to the live children's stores.
    pub child_snapshot_read_returns: SnapshotReadReturnPump,
    pub followed_parent_generation: u64,
    /// 📚️ The document incarnation that is nobody's work: the one an instance boots with, or the one the last example
    /// open produced.
    pub example_incarnation: std::sync::atomic::AtomicU64,
    /// 🪆️ The member transitions of the document's log every one of whose events a live member holds.
    pub applied_member_events: std::collections::BTreeSet<String>,
    /// 🧾️ The length of the document's transition log at the last complete follow pass.
    pub followed_member_log: usize,
    /// ⏳️ The last follow pass waited on child retirements — its own publications were not yet admissible, or the child
    /// the parent names was still retiring — so the instance stays runnable until a later pass followed the parent.
    pub child_follow_awaits_retirement: bool,
    /// 📌️ Checkout pins for children that were NOT open when a checkpoint cascade ran. Draining
    /// this on `open_child` is what keeps a lazily-adopted child from silently sitting at head
    /// while the rest of the composition sits at a pinned checkpoint — the alternative (dropping
    /// the pin) would make a checked-out composition quietly inconsistent, which is exactly the
    /// class of bug the cascade exists to prevent.
    pub pending_child_pins: Vec<vcs::CompositionPin>,
    /// 🧩️ STATEFUL by design (owns the incrementally-maintained `store::os_store::composition_coordinator::CompositionGraph`) — see
    /// `store::os_store::composition_coordinator::CompositionCoordinator`'s own doc comment. One coordinator per `VcsArtifactApp`
    /// instance (i.e. per document), exactly like `store`/`config_store`/`draft_store` are
    /// per-instance rather than global.
    pub composition: CompositionCoordinator,
}

impl<M: SpaceMember + MemberFactory + 'static> ChildComposition<M> {
    /// 🔢️ Quotes the next document identity before its publication.
    pub fn next_document_incarnation(&self)->Option<u64>{next_document_incarnation(self.document_incarnation)}
    /// 📏️ Quotes this component frame and its fixed original backing; input roots remain separately admitted.
    pub fn birth_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_plugin_ownership::bounded_ownership::original_component_birth::<Self>(&[semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.private_child_groups,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.child_content_retirements,64)?,semio_plugin_ownership::bounded_ownership::original_registry_backing::<Self,_>(|owner|&owner.child_member_retirements,64)?,semio_plugin_child::ChildMemberRegistry::<M>::birth_demands()?.capacity_bytes,CompositionCoordinator::birth_demands().capacity_bytes])}

    /// 🛶️ Builds the component from the parts the composer constructs first; every other field starts at its construction value.
    /// 🖋️ Initializes child indexes and registries once at the caller-funded final component address.
    /// # Safety
    /// The target must be exclusive uninitialized storage with the quoted fixed registry backing admitted.
    pub unsafe fn initialize_original_at(target:*mut Self,composition:CompositionCoordinator,backing:bool){unsafe{
        ChildMemberRegistry::initialize_empty_at(std::ptr::addr_of_mut!((*target).children),backing);
        std::ptr::addr_of_mut!((*target).private_child_groups).write(if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)});
        std::ptr::addr_of_mut!((*target).child_content_root).write(ManuallyDrop::new(ChildContentView::EMPTY));
        std::ptr::addr_of_mut!((*target).child_content_generation).write(0);
        std::ptr::addr_of_mut!((*target).document_incarnation).write(0);
        std::ptr::addr_of_mut!((*target).child_content_retirements).write(if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)});
        std::ptr::addr_of_mut!((*target).child_member_retirements).write(if backing{ArtifactFixedRegistry::new()}else{ArtifactFixedRegistry::unallocated(64)});
        std::ptr::addr_of_mut!((*target).child_member_retirement_generation).write(0);
        std::ptr::addr_of_mut!((*target).child_member_retirement_cursor).write(0);
        std::ptr::addr_of_mut!((*target).child_snapshot_read_returns).write(SnapshotReadReturnPump::new());
        std::ptr::addr_of_mut!((*target).followed_parent_generation).write(0);
        std::ptr::addr_of_mut!((*target).applied_member_events).write(std::collections::BTreeSet::new());
        std::ptr::addr_of_mut!((*target).followed_member_log).write(0);
        std::ptr::addr_of_mut!((*target).example_incarnation).write(std::sync::atomic::AtomicU64::new(0));
        std::ptr::addr_of_mut!((*target).child_follow_awaits_retirement).write(false);
        std::ptr::addr_of_mut!((*target).pending_child_pins).write(Vec::new());
        std::ptr::addr_of_mut!((*target).composition).write(composition);
    }}
    /// 📏️ Every child scalar index is initialized once; retained member payloads remain uninitialized.
    pub fn initial_copy_bytes()->usize{std::mem::size_of::<Self>()}

    pub fn new(composition: CompositionCoordinator) -> Self {
        Self {
            children: ChildMemberRegistry::new(),
            private_child_groups: ArtifactFixedRegistry::new(),
            child_content_root: ManuallyDrop::new(ChildContentView::EMPTY),
            child_content_generation: 0,
            document_incarnation: 0,
            child_content_retirements: ArtifactFixedRegistry::new(),
            child_member_retirements: ArtifactFixedRegistry::new(),
            child_member_retirement_generation: 0,
            child_member_retirement_cursor: 0,
            child_snapshot_read_returns: SnapshotReadReturnPump::new(),
            followed_parent_generation: 0,
            applied_member_events: std::collections::BTreeSet::new(),
            followed_member_log: 0,
            example_incarnation: std::sync::atomic::AtomicU64::new(0),
            child_follow_awaits_retirement: false,
            pending_child_pins: Vec::new(),
            composition,
        }
    }

    /// 🔢️ Sorted by `(slot, child_id)`: the map's iteration order is not stable, and a
    /// persisted child list that reshuffles between reads would make every save look like a
    /// change to anything diffing it.
    pub async fn child_packs(&self) -> Result<Vec<protocol::ChildPackEntry>, semio_framework::Fault> where M: ReferenceSpaceMember {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        let mut entries: Vec<protocol::ChildPackEntry> = Vec::with_capacity(self.children.len());
        for (key, entry) in self.children.keyed_entries() {
            let envelope_pack = entry.member.envelope_pack_bytes().await.map_err(|error| error.into_fault())?;
            let owner = self.children.path_of(key).map(|path| path.owner_text()).unwrap_or_default();
            entries.push(protocol::ChildPackEntry { slot: entry.owner.slot.clone(), child_id: entry.owner.child_id.clone(), dialect: entry.reference.dialect.to_coordinate(), envelope_pack, owner });
        }
        entries.sort_by(|left, right| (&left.owner, &left.slot, &left.child_id).cmp(&(&right.owner, &right.slot, &right.child_id)));
        Ok(entries)
    }

    /// 🔎️ Every live owned child's decoded content as `(slot, child id, JSON)`, sorted.
    pub async fn child_documents(&self) -> Result<Vec<(String, String, String)>, semio_framework::Fault> where M: ReferenceSpaceMember {
        let mut rows = Vec::with_capacity(self.children.len());
        for (_, entry) in self.children.keyed_entries() {
            rows.push((entry.owner.slot.clone(), entry.owner.child_id.clone(), entry.member.document_json().await.map_err(|error| error.into_fault())?));
        }
        rows.sort();
        Ok(rows)
    }

    pub async fn child_head_packs(&self) -> Result<Vec<protocol::ChildHeadPackEntry>, semio_framework::Fault> where M: ReferenceSpaceMember {
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;

        let mut entries: Vec<protocol::ChildHeadPackEntry> = Vec::with_capacity(self.children.len());
        for (key, entry) in self.children.keyed_entries() {
            let head_pack = entry.member.document_pack_bytes().await.map_err(|error| error.into_fault())?;
            let owner = self.children.path_of(key).map(|path| path.owner_text()).unwrap_or_default();
            entries.push(protocol::ChildHeadPackEntry { slot: entry.owner.slot.clone(), child_id: entry.owner.child_id.clone(), dialect: entry.reference.dialect.to_coordinate(), head_pack, owner });
        }
        entries.sort_by(|left, right| (&left.owner, &left.slot, &left.child_id).cmp(&(&right.owner, &right.slot, &right.child_id)));
        Ok(entries)
    }
}
