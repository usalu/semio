//! 📜️ Allocation-free exact member-event comparison; it is not authorization or a durable decision.
use crate::CheckpointPublicationSnapshot;

#[path = "🗜️codec/🦀️.rs"]
mod codec;
pub use codec::{MemberEventHeader, MemberEventHeaderRef, MemberEventParentRef, MemberEventWireError, MemberEventWireRef, MemberEventWalIngress, MemberEventWalReader, MEMBER_EVENT_WAL_V1};

/// 📏️ The member lane's existing UTF-8 byte limit, also applied to its other identity fields.
pub const MEMBER_EVENT_IDENTITY_MAX_BYTES: usize = 256;

/// 🪪️ Borrowed parent scope, child edge, resolved dialect and operation identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberEventIdentityRef<'a> {
    pub space: &'a str,
    pub parent: &'a str,
    pub owner: &'a str,
    pub slot: &'a str,
    pub child_id: &'a str,
    pub artifact_id: &'a str,
    pub artifact_kind: &'a str,
    pub standard: &'a str,
    pub subset: &'a str,
    pub actor: &'a str,
    pub mutation: &'a str,
}
impl MemberEventIdentityRef<'_> {
    /// 📐️ Checks the bounded shape; this does not prove a child belongs to a parent.
    pub fn is_well_formed(&self) -> bool {
        self.owner.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES && [self.space, self.parent, self.slot, self.child_id, self.artifact_id, self.artifact_kind, self.standard, self.subset, self.actor, self.mutation].iter().all(|value| !value.is_empty() && value.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES)
    }
}

fn valid_parent(snapshot: &CheckpointPublicationSnapshot) -> bool {
    let frontier = &snapshot.frontier;
    if frontier.document.0.is_empty() || frontier.document.0.len() > MEMBER_EVENT_IDENTITY_MAX_BYTES { return false }
    match (frontier.head_seq, frontier.commit_seq, &snapshot.head_edit_id) {
        (0, 0, None) => frontier.chain_hash == [0; 32],
        (head, commit, Some(edit)) if head > 0 && commit > 0 => !edit.0.is_empty() && edit.0.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES,
        _ => false,
    }
}

/// 🧷️ The borrowed exact values a future durable parent-WAL decision must revalidate.
/// The trusted caller obtains both sides; equality alone grants no membership or commit authority.
pub struct MemberEventAdmissionRef<'a> {
    pub parent: &'a CheckpointPublicationSnapshot,
    pub identity: MemberEventIdentityRef<'a>,
}
impl MemberEventAdmissionRef<'_> {
    /// ⚖️ Compares every DB frontier field, optional head and member identity without allocating.
    pub fn matches(&self, parent: &CheckpointPublicationSnapshot, identity: MemberEventIdentityRef<'_>) -> bool {
        valid_parent(self.parent) && valid_parent(parent) && self.identity.is_well_formed() && identity.is_well_formed() && self.parent == parent && self.identity == identity
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
