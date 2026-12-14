//! 🪆️ Bounded membership lifecycle values; these values alone grant no authority.
use crate::{CheckpointPublicationSnapshot, MEMBER_EVENT_IDENTITY_MAX_BYTES};

/// 🏷️ One durable membership transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberRegistrationKind { Register, Retire }

/// 🪪️ An exact tenant-scoped member edge and immutable registration generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberRegistrationEdgeRef<'a> {
    pub tenant: &'a str, pub space: &'a str, pub parent: &'a str, pub owner: &'a str, pub slot: &'a str,
    pub entry_id: &'a str, pub child_id: &'a str, pub artifact_id: &'a str, pub artifact_kind: &'a str, pub standard: &'a str, pub subset: &'a str,
    pub membership_generation: u64,
}
impl MemberRegistrationEdgeRef<'_> {
    /// 📏️ Checks the byte bounds and required identity fields, without authorizing the edge.
    pub fn is_well_formed(&self) -> bool {
        self.membership_generation != 0 && self.membership_generation <= 9_007_199_254_740_991 && self.owner.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES && [self.tenant, self.space, self.parent, self.slot, self.entry_id, self.child_id, self.artifact_id, self.artifact_kind, self.standard, self.subset].iter().all(|s| !s.is_empty() && s.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES)
    }
    /// ⚖️ Compares exact bounded edges including the registration generation.
    pub fn matches(&self, other: &Self) -> bool { self.is_well_formed() && other.is_well_formed() && self == other }
}

/// 📜️ One candidate lifecycle event, prior to trusted issuer and durable ordering checks.
pub struct MemberRegistrationEventRef<'a> {
    pub kind: MemberRegistrationKind, pub edge: MemberRegistrationEdgeRef<'a>, pub catalog_generation: &'a [u8; 32],
    pub parent_checkpoint: &'a CheckpointPublicationSnapshot, pub authority_generation: u64, pub actor: &'a str, pub operation_id: &'a str,
}
impl MemberRegistrationEventRef<'_> {
    /// 📐️ Checks the candidate bounds and checkpoint shape; the caller must establish authority.
    pub fn is_well_formed(&self) -> bool {
        let parent = self.parent_checkpoint;
        let frontier = &parent.frontier;
        let valid_checkpoint = frontier.head_seq <= 9_007_199_254_740_991 && frontier.commit_seq <= 9_007_199_254_740_991 && frontier.epoch <= 9_007_199_254_740_991 && !frontier.document.0.is_empty() && frontier.document.0.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES && match (frontier.head_seq, frontier.commit_seq, &parent.head_edit_id) {
            (0, 0, None) => frontier.chain_hash == [0; 32],
            (head, commit, Some(edit)) if head > 0 && commit > 0 && commit <= head => !edit.0.is_empty() && edit.0.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES && frontier.chain_hash != [0; 32],
            _ => false,
        };
        self.edge.is_well_formed() && self.authority_generation <= 9_007_199_254_740_991 && valid_checkpoint && [self.actor, self.operation_id].iter().all(|s| !s.is_empty() && s.len() <= MEMBER_EVENT_IDENTITY_MAX_BYTES)
    }
}

/// 🏷️ Distinct durable registration transition discriminator.
pub const MEMBER_REGISTRATION_WAL_V1: &[u8] = b"semio.member-registration.v1\0";

/// 🚫️ Refuses malformed or noncanonical registration frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberRegistrationWireError;

/// 🧱️ Bounded complete registration record.
pub struct MemberRegistrationFrame { bytes: [u8; 4096], len: usize }
impl MemberRegistrationFrame {
    /// 📦️ Encodes a structurally valid candidate; it does not authorize or persist it.
    pub fn new(event: &MemberRegistrationEventRef<'_>) -> Result<Self, MemberRegistrationWireError> {
        if !event.is_well_formed() { return Err(MemberRegistrationWireError) }
        let mut frame = Self { bytes: [0; 4096], len: 0 };
        frame.put(MEMBER_REGISTRATION_WAL_V1);
        frame.put(&[match event.kind { MemberRegistrationKind::Register => 0, MemberRegistrationKind::Retire => 1 }]);
        let e = &event.edge;
        for value in [e.tenant, e.space, e.parent, e.owner, e.slot, e.entry_id, e.child_id, e.artifact_id, e.artifact_kind, e.standard, e.subset] { frame.text(value); }
        frame.put(event.catalog_generation);
        frame.put(&e.membership_generation.to_be_bytes());
        let p = event.parent_checkpoint;
        frame.text(&p.frontier.document.0);
        frame.put(&event.authority_generation.to_be_bytes());
        frame.put(&p.frontier.head_seq.to_be_bytes());
        frame.put(&p.frontier.commit_seq.to_be_bytes());
        frame.put(&p.frontier.chain_hash);
        frame.put(&p.frontier.epoch.to_be_bytes());
        match &p.head_edit_id { None => frame.put(&[0]), Some(edit) => { frame.put(&[1]); frame.text(&edit.0); } }
        frame.text(event.actor);
        frame.text(event.operation_id);
        Ok(frame)
    }
    fn put(&mut self, data: &[u8]) { let end = self.len + data.len(); self.bytes[self.len..end].copy_from_slice(data); self.len = end; }
    fn text(&mut self, text: &str) { self.put(&(text.len() as u16).to_be_bytes()); self.put(text.as_bytes()); }
    /// 🧾️ Borrows the exact canonical frame.
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len] }
}

struct RegistrationReader<'a> { bytes: &'a [u8], offset: usize }
impl<'a> RegistrationReader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], MemberRegistrationWireError> {
        let end = self.offset.checked_add(n).ok_or(MemberRegistrationWireError)?;
        let bytes = self.bytes.get(self.offset..end).ok_or(MemberRegistrationWireError)?;
        self.offset = end; Ok(bytes)
    }
    fn text(&mut self) -> Result<&'a str, MemberRegistrationWireError> {
        let size = u16::from_be_bytes(self.take(2)?.try_into().map_err(|_| MemberRegistrationWireError)?) as usize;
        if size > MEMBER_EVENT_IDENTITY_MAX_BYTES { return Err(MemberRegistrationWireError) }
        std::str::from_utf8(self.take(size)?).map_err(|_| MemberRegistrationWireError)
    }
    fn u64(&mut self) -> Result<u64, MemberRegistrationWireError> { Ok(u64::from_be_bytes(self.take(8)?.try_into().map_err(|_| MemberRegistrationWireError)?)) }
}

/// 📖️ Borrowed complete registration frame; no issuance is implied.
pub struct MemberRegistrationWireRef<'a> {
    pub kind: MemberRegistrationKind, pub edge: MemberRegistrationEdgeRef<'a>, pub catalog_generation: &'a [u8; 32],
    pub parent: crate::MemberEventParentRef<'a>, pub authority_generation: u64, pub actor: &'a str, pub operation_id: &'a str,
}
impl<'a> MemberRegistrationWireRef<'a> {
    /// 📑️ Decodes one complete canonical bounded record.
    pub fn read(bytes: &'a [u8]) -> Result<Self, MemberRegistrationWireError> {
        let mut r = RegistrationReader { bytes, offset: 0 };
        if r.take(MEMBER_REGISTRATION_WAL_V1.len())? != MEMBER_REGISTRATION_WAL_V1 { return Err(MemberRegistrationWireError) }
        let kind = match r.take(1)?[0] { 0 => MemberRegistrationKind::Register, 1 => MemberRegistrationKind::Retire, _ => return Err(MemberRegistrationWireError) };
        let tenant = r.text()?; let space = r.text()?; let parent_id = r.text()?; let owner = r.text()?; let slot = r.text()?;
        let entry_id = r.text()?; let child_id = r.text()?; let artifact_id = r.text()?; let artifact_kind = r.text()?; let standard = r.text()?; let subset = r.text()?;
        let catalog_generation: &[u8; 32] = r.take(32)?.try_into().map_err(|_| MemberRegistrationWireError)?;
        let edge = MemberRegistrationEdgeRef { tenant, space, parent: parent_id, owner, slot, entry_id, child_id, artifact_id, artifact_kind, standard, subset, membership_generation: r.u64()? };
        let document = r.text()?; let authority_generation = r.u64()?; let head_seq = r.u64()?; let commit_seq = r.u64()?;
        let chain_hash: &[u8; 32] = r.take(32)?.try_into().map_err(|_| MemberRegistrationWireError)?;
        let epoch = r.u64()?;
        let head_edit_id = match r.take(1)?[0] { 0 => None, 1 => Some(r.text()?), _ => return Err(MemberRegistrationWireError) };
        let actor = r.text()?; let operation_id = r.text()?;
        let valid_checkpoint = authority_generation <= 9_007_199_254_740_991 && !document.is_empty() && head_seq <= 9_007_199_254_740_991 && commit_seq <= 9_007_199_254_740_991 && epoch <= 9_007_199_254_740_991 && match (head_seq, commit_seq, head_edit_id) {
            (0, 0, None) => *chain_hash == [0; 32],
            (head, commit, Some(edit)) if head > 0 && commit > 0 && commit <= head => !edit.is_empty() && *chain_hash != [0; 32],
            _ => false,
        };
        if !edge.is_well_formed() || !valid_checkpoint || actor.is_empty() || operation_id.is_empty() || r.offset != bytes.len() { return Err(MemberRegistrationWireError) }
        Ok(Self { kind, edge, catalog_generation, parent: crate::MemberEventParentRef { document, head_seq, commit_seq, chain_hash, epoch, head_edit_id }, authority_generation, actor, operation_id })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
