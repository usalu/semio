//! 🧾️ Identity of the committed child publication still owed to its mounted result recipient.

use crate::ChildPublicationParentAuthority;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountedChildPublishedReceipt {
    pub instance_id: u32,
    pub operation: u64,
    pub parent: ChildPublicationParentAuthority,
    pub generation: u64,
    pub revision: [u8; 32],
    pub incarnation: Option<u64>,
}
