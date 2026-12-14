//! 👥️ Bounded parent and child genesis candidate preflight; this does not issue authority.

/// 🧷️ Source identity and exact candidate pair hashes supplied by a retained owner.
#[derive(Clone, Copy)]
pub struct MemberGenesisSourceRef<'a> {
    pub parent: &'a str, pub actor: &'a str, pub operation_id: &'a str, pub generation: u64,
    pub pack_sha256: &'a [u8; 32], pub spr_sha256: &'a [u8; 32],
}

/// 📦️ A claimed body identity; validation of the actual bytes belongs to its owner.
#[derive(Clone, Copy)]
pub struct MemberGenesisBodyRef<'a> { pub sha256: &'a [u8; 32], pub length: u64 }

/// 🪢️ One complete proposed parent outcome and child genesis with their registration.
pub struct MemberGenesisGroupRef<'a> {
    pub registration: &'a crate::MemberRegistrationEventRef<'a>, pub source: MemberGenesisSourceRef<'a>,
    pub parent_pack_sha256: &'a [u8; 32], pub parent_spr_sha256: &'a [u8; 32],
    pub parent_outcome: MemberGenesisBodyRef<'a>, pub child_genesis: MemberGenesisBodyRef<'a>,
}
impl MemberGenesisGroupRef<'_> {
    /// 📏️ Checks bounded structural joins; a caller must independently verify custody, bytes and durable commitment.
    pub fn is_well_formed(&self) -> bool {
        let event = self.registration;
        event.kind == crate::MemberRegistrationKind::Register && event.is_well_formed()
            && self.source.parent == event.edge.parent && self.source.actor == event.actor
            && self.source.operation_id == event.operation_id && self.source.generation == event.authority_generation
            && self.source.pack_sha256 == self.parent_pack_sha256 && self.source.spr_sha256 == self.parent_spr_sha256
            && [self.parent_outcome.length, self.child_genesis.length].iter().all(|length| *length > 0 && *length <= 9_007_199_254_740_991)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
