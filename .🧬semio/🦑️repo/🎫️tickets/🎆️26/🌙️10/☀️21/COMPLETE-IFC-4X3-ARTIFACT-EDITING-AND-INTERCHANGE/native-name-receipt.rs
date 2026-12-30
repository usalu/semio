//! 🪪 Ticket-only ownership/privacy reference, not a framework implementation.
#[derive(Default)]
struct ReceiptData {
    owner: u64, revision: [u8; 32], instance: u32, document: u64, mount: u64,
    generation: u64, entity: u64,
}

pub struct CommittedSelectedReceipt { inner: ReceiptData }
pub struct AdmittedSelection { entity: u64 }
impl AdmittedSelection { pub fn entity(&self) -> u64 { self.entity } }

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal { Foreign, Stale, Retired }

pub struct Host {
    owner: u64, revision: [u8; 32], instance: u32, document: u64, mount: u64,
    generation: u64, entity: u64, live: bool, outstanding: bool, issued: bool,
}

pub fn transfer(host: &mut Host, receipt: CommittedSelectedReceipt) -> Result<AdmittedSelection, Refusal> {
    let r = receipt.inner;
    if r.owner != host.owner || r.document != host.document || r.mount != host.mount { return Err(Refusal::Foreign); }
    if !host.live { return Err(Refusal::Retired); }
    if !host.outstanding || r.revision != host.revision || r.instance != host.instance || r.generation != host.generation || r.entity != host.entity {
        return Err(Refusal::Stale);
    }
    host.outstanding = false;
    Ok(AdmittedSelection { entity: r.entity })
}

#[cfg(test)]
impl Host {
    fn test_owner(revision: [u8; 32], instance: u32, document: u64, mount: u64, generation: u64, entity: u64) -> Self {
        Self { owner: 1, revision, instance, document, mount, generation, entity, live: true, outstanding: false, issued: false }
    }
    fn committed(&mut self) -> Option<CommittedSelectedReceipt> {
        if !self.live || self.issued { return None; }
        self.outstanding = true;
        self.issued = true;
        Some(CommittedSelectedReceipt { inner: ReceiptData { owner: self.owner, revision: self.revision, instance: self.instance, document: self.document, mount: self.mount, generation: self.generation, entity: self.entity } })
    }
    fn selection_changed(&mut self, entity: u64) {
        self.generation = self.generation.checked_add(1).unwrap();
        self.entity = entity;
        self.outstanding = false;
        self.issued = false;
    }
    fn retire(&mut self) { self.live = false; self.outstanding = false; }
}

#[cfg(test)]
#[path = "native-name-receipt-tests.rs"]
mod tests;
