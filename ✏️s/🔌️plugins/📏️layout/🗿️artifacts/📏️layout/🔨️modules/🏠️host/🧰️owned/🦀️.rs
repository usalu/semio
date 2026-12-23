//! 🏠️ Artifact document-store and publication authorities.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_layout_layout_mutations::LayoutMutation;
pub type LayoutStore = store::ArtifactStore<semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, LayoutMutation>;

/// 🔐️ Opens a layout store WITH its exact owner catalog installed. `ArtifactStore::new` installs no
/// catalog, and `reserve_edit_history_slot` refuses every `Apply` without one (`edit history
/// insertion requires its exact mutation retirement factory`) — so a bare `LayoutStore::new` can be
/// read but never mutated, undone or closed. The editor app installs the same catalog through
/// the framework's bounded default owners; every standalone store goes through here instead.
pub async fn new_layout_store(envelope: LayoutEnvelope, actor: protocol::ActorId) -> Result<OwnedLayoutStore, store::VcsError> {
    let mut store = LayoutStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, actor).await?;
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, LayoutMutation>().expect("layout document store owner catalog is fully funded");
    if let Err((error, _owners)) = store.install_document_store_owners_exact(owners) {
        panic!("layout document store refused its exact owner catalog: {error}");
    }
    Ok(OwnedLayoutStore(store))
}

/// 🔚 A standalone layout store that retires itself: `ArtifactStore::drop` panics `artifact store
/// reached Drop without its exact terminal-empty shallow-shell witness` unless the store walked its
/// bounded close loop first, so the guard runs that loop on drop (skipped while unwinding, where the
/// original panic is the report worth keeping). Derefs to the bare store for every read and dispatch.
pub struct OwnedLayoutStore(LayoutStore);

impl OwnedLayoutStore {
    /// 🔚 Walks the bounded owner close loop to the terminal-empty witness. Every turn is funded to a fixed floor above its quote, because returned snapshot reads need more than their frontier quotes; a loop that stops progressing panics instead of spinning.
    pub fn close(&mut self) {
        const BODY: usize = 4096;
        const BACKING: usize = 1 << 20;
        let mut stalled = 0usize;
        while !self.0.close_owned_terminal_is_empty() {
            let demand = self.0.close_owned_demands(BODY).expect("layout document store quotes its next close turn");
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(BODY), maximum_capacity_bytes: demand.capacity_bytes.max(BACKING), maximum_release_bytes: demand.release_bytes.max(BACKING), maximum_depth: demand.depth.max(64) };
            let step = self.0.close_owned_step_cold(grant).expect("layout document store closes through its exact bounded owners");
            stalled = if step.progress() == Default::default() { stalled + 1 } else { 0 };
            assert!(stalled < 4096, "layout document store close stalled at {}", self.0.close_owned_phase_witness());
        }
    }
}

impl std::ops::Deref for OwnedLayoutStore {
    type Target = LayoutStore;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for OwnedLayoutStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for OwnedLayoutStore {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.close();
        }
    }
}

pub type LayoutEnvelope = store::os_store::store_schema::ArtifactEnvelope<semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, LayoutMutation>;


pub use semio_framework_composition_admission::ChildRestoreProjection;
use semio_framework_composition_admission::ChildRestoreProjectionError;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

/// 🧭️ Borrows the exact Drawing references of a restored Layout snapshot.
pub fn restore_drawing_children(snapshot: &LayoutSnapshot) -> Result<ChildRestoreProjection<'_>, ChildRestoreProjectionError> {
    ChildRestoreProjection::from_snapshot(snapshot)
}

store::space_members! {
    native_producer:&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    history_limits:semio_os_kernel::os_store::HistoryReadLimits{file_bytes:67108864,frame_body_bytes:1048576,records:8192,maximum_fields:128,maximum_text_bytes:1048576,maximum_binary_bytes:1048576,maximum_json_bytes:1048576,maximum_json_allocation_bytes:8388608,maximum_json_items:65536,maximum_json_depth:64},
    maximum_history_allocation_bytes:8388608,
    pub enum LayoutDrawingMembers, LayoutDrawingMembersOpen {
        Drawing("s.draw.drawing", "1", "*", "drawing.document") => (semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation, semio_s_artifact_draw_drawing_editor_store_preparation::DrawingMemberStoreProducer, semio_s_artifact_draw_drawing_editor_store_preparation::DrawingMemberStoreProducer),
    }
}

#[path = "✉️envelope.rs"]
mod envelope;
pub use envelope::layout_envelope_decode_owner_bundle;
