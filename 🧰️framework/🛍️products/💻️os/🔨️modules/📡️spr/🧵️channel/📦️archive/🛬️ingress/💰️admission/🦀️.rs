//! 💰️ Non-enabled shared reservation accounting for bounded archive source custody.
//!
//! A caller supplies the persisted-wire maximum, a physical reservation including overhead, and a
//! current guest linear-memory observation and refusal ceiling. The pool bounds concurrent archive
//! reservations; it does not reserve unrelated guest allocations or decide a safe physical quote.
//! The caller must carry the ticket with the real page owner, post actual retained-capacity receipts,
//! and report terminal only after that owner's physical retirement has finished.

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_POOL: AtomicU64 = AtomicU64::new(1);

/// 🚫️ A reservation or transition that could not be admitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveAdmissionError { Invalid, WireLimit, PoolLimit, MemoryLimit, Full, Stale, Phase, Capacity, NotRetired, Exhausted }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase { Intake, Load, Retiring }

#[derive(Clone, Copy, Debug)]
struct Entry { generation: u64, budget: usize, retained: usize, phase: Phase }

/// 🎟️ The identity of one reservation; it must travel with the source owner.
#[derive(Debug)]
pub struct ArchiveAdmissionTicket { pool: u64, slot: usize, generation: u64 }

/// 🏦️ One actor-wide pool of physical archive reservations, with no heap allocation.
pub struct ArchiveAdmissionPool<const N: usize> {
    id: u64,
    next: u64,
    wire_maximum: usize,
    physical_maximum: usize,
    reserved: usize,
    entries: [Option<Entry>; N],
}

impl<const N: usize> ArchiveAdmissionPool<N> {
    /// 🌱️ Creates a distinct pool under caller-owned wire and physical authorities.
    pub fn new(wire_maximum: usize, physical_maximum: usize) -> Result<Self, ArchiveAdmissionError> {
        if wire_maximum == 0 || physical_maximum == 0 { return Err(ArchiveAdmissionError::Invalid); }
        let id = NEXT_POOL.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1)).map_err(|_| ArchiveAdmissionError::Exhausted)?;
        Ok(Self { id, next: 1, wire_maximum, physical_maximum, reserved: 0, entries: [None; N] })
    }

    /// 📏️ The physical reservation still held across all intake, load and retirement owners.
    pub fn reserved_bytes(&self) -> usize { self.reserved }

    /// 🎫️ Reserves a caller-quoted physical bound against both aggregate stock and current linear headroom.
    pub fn reserve(&mut self, archive: usize, physical: usize, linear: usize, ceiling: usize) -> Result<ArchiveAdmissionTicket, ArchiveAdmissionError> {
        if archive == 0 || physical < archive { return Err(ArchiveAdmissionError::Invalid); }
        if archive > self.wire_maximum { return Err(ArchiveAdmissionError::WireLimit); }
        let total = self.reserved.checked_add(physical).ok_or(ArchiveAdmissionError::PoolLimit)?;
        if total > self.physical_maximum { return Err(ArchiveAdmissionError::PoolLimit); }
        if linear.checked_add(total).is_none_or(|value| value > ceiling) { return Err(ArchiveAdmissionError::MemoryLimit); }
        let slot = self.entries.iter().position(Option::is_none).ok_or(ArchiveAdmissionError::Full)?;
        let generation = self.next;
        self.next = self.next.checked_add(1).ok_or(ArchiveAdmissionError::Exhausted)?;
        self.entries[slot] = Some(Entry { generation, budget: physical, retained: 0, phase: Phase::Intake });
        self.reserved = total;
        Ok(ArchiveAdmissionTicket { pool: self.id, slot, generation })
    }

    fn entry(&mut self, ticket: &ArchiveAdmissionTicket) -> Result<&mut Entry, ArchiveAdmissionError> {
        if ticket.pool != self.id { return Err(ArchiveAdmissionError::Stale); }
        self.entries.get_mut(ticket.slot).and_then(Option::as_mut).filter(|entry| entry.generation == ticket.generation).ok_or(ArchiveAdmissionError::Stale)
    }

    /// 🧾️ Posts actual retained-capacity and release receipts without exceeding the reserved peak.
    pub fn post(&mut self, ticket: &ArchiveAdmissionTicket, allocated: usize, released: usize) -> Result<(), ArchiveAdmissionError> {
        let entry = self.entry(ticket)?;
        let peak = entry.retained.checked_add(allocated).ok_or(ArchiveAdmissionError::Capacity)?;
        if peak > entry.budget || released > peak { return Err(ArchiveAdmissionError::Capacity); }
        entry.retained = peak - released;
        Ok(())
    }

    /// 🚚️ Transfers the same reservation from intake to the archive load owner.
    pub fn transfer(&mut self, ticket: &ArchiveAdmissionTicket) -> Result<(), ArchiveAdmissionError> {
        let entry = self.entry(ticket)?;
        if entry.phase != Phase::Intake { return Err(ArchiveAdmissionError::Phase); }
        entry.phase = Phase::Load;
        Ok(())
    }

    /// 🪦️ Marks the source owner's cancellation or completed load as entering retirement.
    pub fn retire(&mut self, ticket: &ArchiveAdmissionTicket) -> Result<(), ArchiveAdmissionError> {
        let entry = self.entry(ticket)?;
        if entry.phase == Phase::Retiring { return Err(ArchiveAdmissionError::Phase); }
        entry.phase = Phase::Retiring;
        Ok(())
    }

    /// ✅️ Releases the reservation only after the actual source owner is terminal and all posted capacity is retired.
    pub fn finish(&mut self, ticket: &ArchiveAdmissionTicket, owner_terminal: bool) -> Result<(), ArchiveAdmissionError> {
        let entry = self.entry(ticket)?;
        if entry.phase != Phase::Retiring { return Err(ArchiveAdmissionError::Phase); }
        if !owner_terminal || entry.retained != 0 { return Err(ArchiveAdmissionError::NotRetired); }
        let budget = entry.budget;
        self.entries[ticket.slot] = None;
        self.reserved -= budget;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../🧪️tests/💰️admission/🦀️.rs"]
mod tests;
