//! 🗜️ Bounded encoding of the typed member WAL envelope header.
use super::{valid_parent, MemberEventIdentityRef, MEMBER_EVENT_IDENTITY_MAX_BYTES};
use crate::CheckpointPublicationSnapshot;

/// 🏷️ Reserved member envelope discriminator and version.
pub const MEMBER_EVENT_WAL_V1: &[u8; 20] = b"semio.member-wal.v1\0";
const HEADER_CAPACITY: usize = 3456;

/// 🚫️ Refusal to encode a malformed or oversized envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberEventWireError { InvalidParent, InvalidIdentity, InvalidPayload, InvalidFrame }

/// 🧱️ Inline header; the opaque payload stays with its existing owner.
pub struct MemberEventHeader { bytes: [u8; HEADER_CAPACITY], len: usize, payload_len: usize }
impl MemberEventHeader {
    /// 📦️ Encodes only bounded metadata, without allocating or copying the payload.
    pub fn new(parent: &CheckpointPublicationSnapshot, identity: MemberEventIdentityRef<'_>, payload_len: usize, payload_limit: usize) -> Result<Self, MemberEventWireError> {
        if !valid_parent(parent) { return Err(MemberEventWireError::InvalidParent) }
        if !identity.is_well_formed() { return Err(MemberEventWireError::InvalidIdentity) }
        if payload_len == 0 || payload_len > payload_limit || payload_len > u32::MAX as usize { return Err(MemberEventWireError::InvalidPayload) }
        let mut header = Self { bytes: [0; HEADER_CAPACITY], len: 0, payload_len };
        header.put(MEMBER_EVENT_WAL_V1);
        header.text(&parent.frontier.document.0);
        header.put(&parent.frontier.head_seq.to_be_bytes());
        header.put(&parent.frontier.commit_seq.to_be_bytes());
        header.put(&parent.frontier.chain_hash);
        header.put(&parent.frontier.epoch.to_be_bytes());
        match &parent.head_edit_id { Some(edit) => { header.put(&[1]); header.text(&edit.0); }, None => header.put(&[0]) }
        for field in [identity.space, identity.parent, identity.owner, identity.slot, identity.child_id, identity.artifact_id, identity.artifact_kind, identity.standard, identity.subset, identity.actor, identity.mutation] { header.text(field); }
        header.put(&(payload_len as u32).to_be_bytes());
        Ok(header)
    }
    fn put(&mut self, data: &[u8]) { let end = self.len + data.len(); self.bytes[self.len..end].copy_from_slice(data); self.len = end; }
    fn text(&mut self, value: &str) { self.put(&(value.len() as u16).to_be_bytes()); self.put(value.as_bytes()); }
    /// 🧾️ Header bytes precede exactly the admitted number of opaque payload bytes.
    pub fn as_bytes(&self) -> &[u8] { &self.bytes[..self.len] }
}

/// 📍️ Borrowed complete parent frontier encoded by a member event.
#[derive(Debug, PartialEq, Eq)]
pub struct MemberEventParentRef<'a> {
    pub document: &'a str,
    pub head_seq: u64,
    pub commit_seq: u64,
    pub chain_hash: &'a [u8; 32],
    pub epoch: u64,
    pub head_edit_id: Option<&'a str>,
}
impl MemberEventParentRef<'_> {
    /// ⚖️ Compares every encoded field with a trusted caller's current snapshot.
    pub fn matches(&self, parent: &CheckpointPublicationSnapshot) -> bool {
        valid_parent(parent) && self.document == parent.frontier.document.0.as_str() && self.head_seq == parent.frontier.head_seq && self.commit_seq == parent.frontier.commit_seq && self.chain_hash == &parent.frontier.chain_hash && self.epoch == parent.frontier.epoch && self.head_edit_id == parent.head_edit_id.as_ref().map(|edit| edit.0.as_str())
    }
}

/// 🔎️ Structural view only; this carries no authorization or durable commit proof.
#[derive(Debug, PartialEq, Eq)]
pub struct MemberEventWireRef<'a> {
    pub parent: MemberEventParentRef<'a>,
    pub identity: MemberEventIdentityRef<'a>,
    pub payload_offset: usize,
    pub payload: &'a [u8],
}
struct Reader<'a> { bytes: &'a [u8], offset: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], MemberEventWireError> {
        let end = self.offset.checked_add(n).ok_or(MemberEventWireError::InvalidFrame)?;
        let result = self.bytes.get(self.offset..end).ok_or(MemberEventWireError::InvalidFrame)?;
        self.offset = end;
        Ok(result)
    }
    fn text(&mut self) -> Result<&'a str, MemberEventWireError> {
        let n = u16::from_be_bytes(self.take(2)?.try_into().map_err(|_| MemberEventWireError::InvalidFrame)?) as usize;
        if n > MEMBER_EVENT_IDENTITY_MAX_BYTES { return Err(MemberEventWireError::InvalidFrame) }
        std::str::from_utf8(self.take(n)?).map_err(|_| MemberEventWireError::InvalidFrame)
    }
    fn u64(&mut self) -> Result<u64, MemberEventWireError> { Ok(u64::from_be_bytes(self.take(8)?.try_into().map_err(|_| MemberEventWireError::InvalidFrame)?)) }
}
/// 📑️ Canonical metadata and exact payload location within its retained byte owner.
#[derive(Debug, PartialEq, Eq)]
pub struct MemberEventHeaderRef<'a> {
    pub parent: MemberEventParentRef<'a>,
    pub identity: MemberEventIdentityRef<'a>,
    pub payload_offset: usize,
    pub payload_len: usize,
}
impl<'a> MemberEventHeaderRef<'a> {
    fn read_prefix(bytes: &'a [u8], total_len: usize, payload_limit: usize) -> Result<Self, MemberEventWireError> {
        let mut r = Reader { bytes, offset: 0 };
        if r.take(MEMBER_EVENT_WAL_V1.len())? != MEMBER_EVENT_WAL_V1 { return Err(MemberEventWireError::InvalidFrame) }
        let document = r.text()?;
        let head_seq = r.u64()?;
        let commit_seq = r.u64()?;
        let chain_hash: &[u8; 32] = r.take(32)?.try_into().map_err(|_| MemberEventWireError::InvalidFrame)?;
        let epoch = r.u64()?;
        let head_edit_id = match r.take(1)?[0] { 0 => None, 1 => Some(r.text()?), _ => return Err(MemberEventWireError::InvalidFrame) };
        if document.is_empty() || !match (head_seq, commit_seq, head_edit_id) {
            (0, 0, None) => *chain_hash == [0; 32],
            (head, commit, Some(edit)) if head > 0 && commit > 0 => !edit.is_empty(),
            _ => false,
        } { return Err(MemberEventWireError::InvalidParent) }
        let identity = MemberEventIdentityRef { space: r.text()?, parent: r.text()?, owner: r.text()?, slot: r.text()?, child_id: r.text()?, artifact_id: r.text()?, artifact_kind: r.text()?, standard: r.text()?, subset: r.text()?, actor: r.text()?, mutation: r.text()? };
        if !identity.is_well_formed() { return Err(MemberEventWireError::InvalidIdentity) }
        let payload_len = u32::from_be_bytes(r.take(4)?.try_into().map_err(|_| MemberEventWireError::InvalidFrame)?) as usize;
        if payload_len == 0 || payload_len > payload_limit { return Err(MemberEventWireError::InvalidPayload) }
        let payload_offset = r.offset;
        if payload_offset.checked_add(payload_len) != Some(total_len) { return Err(MemberEventWireError::InvalidFrame) }
        Ok(Self { parent: MemberEventParentRef { document, head_seq, commit_seq, chain_hash, epoch, head_edit_id }, identity, payload_offset, payload_len })
    }
}
impl<'a> MemberEventWireRef<'a> {
    /// 📖️ Lends fields and payload only after validating the complete canonical frame.
    pub fn read(bytes: &'a [u8], payload_limit: usize) -> Result<Self, MemberEventWireError> {
        let header = MemberEventHeaderRef::read_prefix(bytes, bytes.len(), payload_limit)?;
        let payload = &bytes[header.payload_offset..];
        Ok(Self { parent: header.parent, identity: header.identity, payload_offset: header.payload_offset, payload })
    }
}

/// 📚️ Retained page reader with a bounded inline prefix and no payload allocation.
pub struct MemberEventWalReader<'a> {
    fragments: db_io_core::DbIoPageReader<'a>,
    prefix: [u8; HEADER_CAPACITY],
    copied: usize,
    remaining: usize,
    total_len: usize,
}
impl<'a> MemberEventWalReader<'a> {
    /// 🧭️ Borrows the exact WAL owner without reading or allocating its pages.
    pub fn new(bytes: &'a db_wal_log::WalBytes) -> Self {
        Self { fragments: bytes.fragments(), prefix: [0; HEADER_CAPACITY], copied: 0, remaining: bytes.len().min(HEADER_CAPACITY), total_len: bytes.len() }
    }
    /// ⏭️ Copies at most one page fragment under the supplied cursor grant.
    pub fn advance(&mut self, control: &mut db_wal_log::WalCursorControl) -> Result<bool, db_ids::DbError> {
        if self.remaining == 0 { return Ok(true) }
        control.grant()?;
        let fragment = self.fragments.next().ok_or_else(|| db_ids::DbError::Corrupt("member WAL page prefix ended early".to_string()))?;
        let n = self.remaining.min(fragment.len());
        if n == 0 { return Err(db_ids::DbError::Corrupt("member WAL page prefix stalled".to_string())) }
        self.prefix[self.copied..self.copied + n].copy_from_slice(&fragment[..n]);
        self.copied += n;
        self.remaining -= n;
        Ok(self.remaining == 0)
    }
    /// 🔎️ Borrows validated metadata after prefix reading and exact owner-extent validation.
    pub fn view(&self, payload_limit: usize) -> Result<MemberEventHeaderRef<'_>, MemberEventWireError> {
        if self.remaining != 0 { return Err(MemberEventWireError::InvalidFrame) }
        MemberEventHeaderRef::read_prefix(&self.prefix[..self.copied], self.total_len, payload_limit)
    }
}

/// 🧺️ Retained page ingress for a validated typed header and its exact opaque payload.
pub struct MemberEventWalIngress<'a> { inner: db_wal_log::WalBytesPairIngress<'a> }
impl<'a> MemberEventWalIngress<'a> {
    /// 📥️ Reserves custody before copying; a length mismatch is refused before reservation.
    pub fn new(operation: u64, header: &'a MemberEventHeader, payload: &'a [u8], maximum: usize, control: &db_wal_log::WalCursorControl) -> Result<Self, db_wal_log::WalBytesRejected> {
        if payload.len() != header.payload_len { return Err(db_wal_log::WalBytesRejected { source: None, writer: None, error: db_ids::DbError::LimitExceeded("member event payload length mismatch") }) }
        Ok(Self { inner: db_wal_log::WalBytesPairIngress::new(operation, header.as_bytes(), payload, maximum, control)? })
    }
    /// ⏭️ Copies or seals one bounded step under an explicit grant.
    pub fn advance(&mut self, control: &mut db_wal_log::WalCursorControl) -> Result<Option<db_wal_log::WalBytes>, db_ids::DbError> { self.inner.advance(control) }
    /// 🧹️ Retires one retained page or shell under an explicit grant.
    pub fn close_step(&mut self, control: &mut db_wal_log::WalCursorControl) -> Result<bool, db_ids::DbError> { self.inner.close_step(control) }
}
