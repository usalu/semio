//! 🧾️ Borrowed PSD image-resource records.
use super::{PsdError, Reader};
use crate::PsdResource;

/// 📎️ One resource's original name and payload slices.
pub struct PsdResourceRef<'a> { pub signature: [u8; 4], pub id: u16, pub name: &'a [u8], pub data: &'a [u8] }

/// 🧭️ Walks one record per turn without copying or scanning its payload.
#[derive(Clone, Copy)]
pub struct PsdResourceCursor<'a> { section: Reader<'a>, count: usize, maximum: usize }
impl<'a> PsdResourceCursor<'a> {
    /// 🎟️ Borrows the exact image-resource section and its record limit.
    pub fn new(section: &'a [u8], maximum: usize) -> Self { Self { section: Reader::new(section, "the image resources"), count: 0, maximum } }
    pub(super) fn resume(section: &'a [u8], at: usize, count: usize, maximum: usize) -> Self { Self { section: Reader { bytes: section, at, context: "the image resources" }, count, maximum } }
    pub(super) fn position(&self) -> usize { self.section.at }
    /// ⏭️ Admits one header and at most 255 name bytes; errors leave the cursor unchanged.
    pub fn next_record(&mut self) -> Result<Option<PsdResourceRef<'a>>, PsdError> {
        if self.section.left() == 0 { return Ok(None) }
        if self.count >= self.maximum { return Err(PsdError::Limit { what: "image resources", requested: self.count as u64 + 1, limit: self.maximum as u64 }) }
        let mut section = self.section;
        let signature = section.array::<4>()?; let id = section.u16()?;
        let length = usize::from(section.u8()?); let name = section.take(length)?;
        section.take((length + 1) & 1)?;
        let size = section.length(false)?; let data = section.take(size)?;
        section.take((size & 1).min(section.left()))?;
        self.section = section; self.count += 1;
        Ok(Some(PsdResourceRef { signature, id, name, data }))
    }
}

/// 📋️ Validated source-bound resource framing and exact payload demand, with no owned copies.
pub struct PsdResourcePlan<'a> { source: &'a [u8], maximum: usize, count: usize, name_bytes: usize, data_bytes: usize }

/// 📊️ Work and terminal state of one resource-planning turn.
pub struct PsdResourcePlanTurn { pub work: usize, pub done: bool, pub result: Result<(), PsdError> }

/// 🧮️ Validates resource headers incrementally while borrowing the same section.
pub struct PsdResourcePlanner<'a> {
    source: &'a [u8], maximum: usize, cursor: PsdResourceCursor<'a>, count: usize,
    name_bytes: usize, data_bytes: usize, failure: Option<PsdError>, cancelled: bool,
}

impl<'a> PsdResourcePlanner<'a> {
    /// 🎟️ Starts without copying or scanning the source.
    pub fn new(source: &'a [u8], maximum: usize) -> Self {
        Self { source, maximum, cursor: PsdResourceCursor::new(source, maximum), count: 0, name_bytes: 0, data_bytes: 0, failure: None, cancelled: false }
    }

    /// ⏭️ Inspects at most one bounded record header per work unit.
    pub fn advance(&mut self, budget: usize) -> PsdResourcePlanTurn {
        if self.cancelled { return PsdResourcePlanTurn { work: 0, done: false, result: Err(PsdError::Cancelled) } }
        if let Some(error) = &self.failure { return PsdResourcePlanTurn { work: 0, done: false, result: Err(error.clone()) } }
        let mut work = 0;
        while work < budget && self.cursor.section.left() != 0 {
            work += 1;
            let result: Result<(), PsdError> = (|| {
                let record = self.cursor.next_record()?.ok_or(PsdError::Malformed("planned image resources"))?;
                self.count = self.count.checked_add(1).ok_or(PsdError::Malformed("image resource count"))?;
                self.name_bytes = self.name_bytes.checked_add(record.name.len()).ok_or(PsdError::Malformed("image resource names"))?;
                self.data_bytes = self.data_bytes.checked_add(record.data.len()).ok_or(PsdError::Malformed("image resource data"))?;
                Ok(())
            })();
            if let Err(error) = result { self.failure = Some(error.clone()); return PsdResourcePlanTurn { work, done: false, result: Err(error) } }
        }
        PsdResourcePlanTurn { work, done: self.cursor.section.left() == 0, result: Ok(()) }
    }

    /// 🛑️ Cancels planning without touching the borrowed source.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 📦️ Returns a plan only after all resource records validate.
    pub fn into_plan(self) -> Result<PsdResourcePlan<'a>, PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }
        if let Some(error) = self.failure { return Err(error) }
        if self.cursor.section.left() != 0 { return Err(PsdError::Malformed("an incomplete resource plan")) }
        Ok(PsdResourcePlan { source: self.source, maximum: self.maximum, count: self.count, name_bytes: self.name_bytes, data_bytes: self.data_bytes })
    }
}

impl<'a> PsdResourcePlan<'a> {
    /// 🔎️ Validates the original section and measures only the record bytes it actually contains.
    pub fn new(source: &'a [u8], maximum: usize) -> Result<Self, PsdError> {
        let mut planner = PsdResourcePlanner::new(source, maximum);
        let turn = planner.advance(usize::MAX);
        turn.result?;
        planner.into_plan()
    }
    pub(super) fn matches(&self, source: &[u8], maximum: usize) -> bool { std::ptr::eq(self.source, source) && self.maximum == maximum }
    /// 🔢️ Number of validated records.
    pub fn record_count(&self) -> usize { self.count }
    /// 🏷️ Total source name bytes.
    pub fn name_bytes(&self) -> usize { self.name_bytes }
    /// 📦️ Total source payload bytes.
    pub fn data_bytes(&self) -> usize { self.data_bytes }
    /// 🔁️ Reopens only the exact immutable source validated by this plan.
    pub fn records(&self) -> PsdResourceCursor<'a> { PsdResourceCursor::new(self.source, self.maximum) }
}

/// 📏️ Logical operations of one resource turn. Reservation sizes are requested bytes, not allocator receipts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PsdResourceTurnDemand { pub table_entries: usize, pub name_reserve: usize, pub data_reserve: usize, pub copy_bytes: usize, pub work: usize, pub publish: bool }

pub(super) struct ResourceRead<'a> {
    cursor: PsdResourceCursor<'a>,
    remaining: usize,
    pending: Option<(PsdResourceRef<'a>, PsdResource)>,
}

impl<'a> ResourceRead<'a> {
    pub(super) fn new(plan: &PsdResourcePlan<'a>) -> Self {
        Self { cursor: plan.records(), remaining: plan.record_count(), pending: None }
    }

    pub(super) fn done(&self) -> bool { self.remaining == 0 }

    pub(super) fn next_demand(&self, output: &[PsdResource], budget: usize) -> Result<Option<PsdResourceTurnDemand>, PsdError> {
        if self.done() { return Ok(None) }
        if budget == 0 { return Ok(Some(PsdResourceTurnDemand::default())) }
        let (table_entries, name_reserve, data_reserve, remaining, header) = if let Some((source, resource)) = &self.pending {
            (0, 0, 0, source.name.len() - resource.name.len() + source.data.len() - resource.data.len(), 0)
        } else {
            let mut cursor = self.cursor;
            let source = cursor.next_record()?.ok_or(PsdError::Malformed("planned image resources"))?;
            (if output.is_empty() { self.remaining } else { 0 }, source.name.len(), source.data.len(), source.name.len() + source.data.len(), 1)
        };
        let copy_bytes = remaining.min(budget - header);
        Ok(Some(PsdResourceTurnDemand { table_entries, name_reserve, data_reserve, copy_bytes, work: header + copy_bytes, publish: copy_bytes == remaining }))
    }

    pub(super) fn copy(&mut self, output: &mut Vec<PsdResource>, budget: usize) -> Result<usize, PsdError> {
        let Some(demand) = self.next_demand(output, budget)? else { return Ok(0) };
        if demand.work == 0 { return Ok(0) }
        let mut available = demand.work;
        if self.pending.is_none() {
            if output.is_empty() {
                let bytes = demand.table_entries.saturating_mul(size_of::<PsdResource>());
                output.try_reserve_exact(demand.table_entries).map_err(|_| allocation_error(bytes))?;
            }
            let mut next = self.cursor;
            let source = next.next_record()?.ok_or(PsdError::Malformed("planned image resources"))?;
            let mut resource = PsdResource { signature: source.signature, id: source.id, name: Vec::new(), data: Vec::new() };
            resource.name.try_reserve_exact(demand.name_reserve).map_err(|_| allocation_error(demand.name_reserve))?;
            resource.data.try_reserve_exact(demand.data_reserve).map_err(|_| allocation_error(demand.data_reserve))?;
            self.cursor = next;
            self.pending = Some((source, resource));
            available -= 1;
        }
        let (source, resource) = self.pending.as_mut().expect("started resource");
        copy_resource_bytes(source.name, &mut resource.name, &mut available);
        copy_resource_bytes(source.data, &mut resource.data, &mut available);
        if source.name.len() == resource.name.len() && source.data.len() == resource.data.len() {
            let (_, resource) = self.pending.take().expect("ready resource");
            output.push(resource);
            self.remaining -= 1;
        }
        Ok(demand.work - available)
    }
}

fn copy_resource_bytes(source: &[u8], output: &mut Vec<u8>, budget: &mut usize) {
    let count = (source.len() - output.len()).min(*budget);
    let at = output.len();
    output.extend_from_slice(&source[at..at + count]);
    *budget -= count;
}

fn allocation_error(requested: usize) -> PsdError {
    PsdError::Limit { what: "image resource memory", requested: requested as u64, limit: 0 }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
