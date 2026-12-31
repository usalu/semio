//! 📖️ Mounted instance access to its Original-funded root read.
use super::*;
use semio_framework_job::{OriginalTurnFailure};
use semio_plugin_decl_surface::InlineChildRowSlot;
pub use semio_plugin_instance_children::children_root_read::OwnedRootRead;
pub use semio_plugin_instance_children::children_member_read::{MountedMemberReadSlot, OwnedMemberReadBirth, OwnedMemberRead};

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 🏗️ Creates caller-resident Original construction for a member-read control.
    pub fn member_read_birth(&self) -> OwnedMemberReadBirth<A::Snapshot> { OwnedMemberReadBirth::empty() }
    /// 🌱️ Creates a caller-resident member-read control for this mounted app.
    pub fn member_read_owner(&self) -> OwnedMemberRead<A::Snapshot> { OwnedMemberRead::empty() }
    /// 🧵️ Advances the exact mounted Store's caller-owned member read.
    pub fn advance_member_read(&self, parent_id: &str, index: usize, owner: &mut OwnedMemberRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, OriginalTurnFailure> {
        semio_plugin_instance_children::children_member_read::advance_member_read::<A>(&self.stores.store, parent_id, index, owner, cx)
    }
    /// 👁️ Rechecks the mounted Store before lending the caller's selected row.
    pub fn member_read_row<'a>(&self, parent_id: &str, index: usize, owner: &'a mut OwnedMemberRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<Option<&'a semio_plugin_decl_surface::InlineChildRow>, OriginalTurnFailure> {
        semio_plugin_instance_children::children_member_read::member_read_row::<A>(&self.stores.store, parent_id, index, owner, cx)
    }
    /// 🌱️ Creates an empty caller-resident root-read control owner.
    pub fn root_read_owner(&self) -> OwnedRootRead<A::Snapshot> { OwnedRootRead::empty() }
    /// 🧵️ Queries only this caller's sealed root read through its independently paid paged frame.
    pub fn child_row_with_owned_root_read_paid(&self, root: &OwnedRootRead<A::Snapshot>, parent_id: &str, index: usize, query: &mut OwnedPagedChildQuery, output: &mut InlineChildRowSlot, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, OriginalTurnFailure> {
        let read = root.read_for_original(cx)?;
        self.child_row_with_paged_query_paid(read, parent_id, index, query, output, cx)
    }
    /// 🎟️ Issues and seals the current named Store read.
    pub fn admit_owned_root_read(&self, parent_id: &str, owner: &mut OwnedRootRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        semio_plugin_instance_children::children_root_read::admit_owned_root_read::<A>(&self.stores.store, parent_id, owner, cx)
    }
}
