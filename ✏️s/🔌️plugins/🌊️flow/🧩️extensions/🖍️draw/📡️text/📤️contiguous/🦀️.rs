//! 📤️ Funded page-by-page conversion into the extension transport's contiguous payload.
use super::*;
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkPoll};
type Wire = semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>;
fn birth<T: semio_framework_value::retirement::RetireOwned>() -> RetirementDemand { RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() } }
/// 🪢️ Owns the paged source and partially copied destination until paid handback or close.
pub struct WireMaterialize { source: Option<Wire>, bytes: Option<Vec<u8>>, retirement: Option<Box<dyn ErasedSnapshotRetirement>>, phase: u8, closing: bool }
impl WireMaterialize {
    pub fn admit_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<Wire>>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    pub fn admit(source: &mut Option<Wire>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary(); let result = (|| {
            if source.is_none() || output.is_some() { return Err(invalid()); } let demand = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = Some(Self { source: source.take(), bytes: None, retirement: None, phase: 0, closing: false });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("wire materializer admission receipt") }
    }
    pub fn copied_bytes(&self) -> usize { self.bytes.as_ref().map_or(0, Vec::len) }
    pub fn ready(&self) -> bool { !self.closing && self.phase == 3 && self.bytes.is_some() }
    pub fn demand(&self, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return self.close_demand(body); }
        match self.phase {
            0 => { let len = self.source.as_ref().ok_or_else(invalid)?.len(); Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Option<Vec<u8>>>(), capacity_bytes: len, depth: 1, ..Default::default() }, 1)) },
            1 => { let source = self.source.as_ref().ok_or_else(invalid)?; let bytes = self.bytes.as_ref().ok_or_else(invalid)?; let depth = source.retained_bytes().next_pop_depth_demand().map_err(|_| invalid())?.max(1); let overhead = u64::from(usize::BITS) + 1; let amount = source.len().saturating_sub(bytes.len()).min(body).min(usize::try_from(maximum.saturating_sub(overhead)).unwrap_or(usize::MAX)); Ok((RetirementDemand { copy_bytes: amount, depth, ..Default::default() }, if amount == 0 { 0 } else { overhead + amount as u64 })) },
            2 => { if let Some(owner) = &self.retirement { return Ok((semio_framework_value::factory_ticket_demands(owner, body)?, owner.next_computational_work(body)?.max(1))); } if self.source.is_some() { return Ok((birth::<Wire>(), 1)); } Ok((RetirementDemand { depth: 1, ..Default::default() }, 1)) },
            3 => Ok((Self::take_demand(), 1)), _ => Err(invalid()),
        }
    }
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_boundary(); let result = (|| {
            if self.closing { return Err(invalid()); }
            let (demand, work) = self.demand(body, effect.remaining_work_units()?)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(Default::default()); }
            match self.phase {
                0 => {
                    if effect.actual().is_some() { return Err(invalid()); }
                    if !effect.performed(1)? { return Err(invalid()); }
                    let len = self.source.as_ref().unwrap().len(); self.bytes = Some(Vec::new());
                    let bytes = self.bytes.as_mut().unwrap(); if len != 0 { *effect.actual() = Some(0); }
                    if bytes.try_reserve_exact(len).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "wire allocation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
                    if len != 0 { *effect.actual() = Some(bytes.capacity()); }
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: bytes.capacity(), ..Default::default() };
                    if bytes.capacity() > effect.grant().maximum_capacity_bytes { return Err(invalid().with_retained_progress(progress)); }
                    self.phase = if len == 0 { 2 } else { 1 }; Ok(progress)
                },
                1 => {
                    if work == 0 { return Ok(Default::default()); }
                    if !effect.performed(work)? { return Err(invalid()); }
                    let bytes = self.bytes.as_mut().unwrap(); let source = self.source.as_ref().unwrap();
                    let page = source.retained_bytes().contiguous_at(bytes.len()).ok_or_else(invalid)?;
                    let count = page.len().min(demand.copy_bytes); bytes.extend_from_slice(&page[..count]);
                    if bytes.len() == source.len() { self.phase = 2; }
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })
                },
                2 => {
                    if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => { let progress = turn.result.map_err(|error| error.into_value_error())?.progress(); if self.retirement.is_none() && self.source.is_none() { self.phase = 3; } Ok(progress) } }; }
                    if self.source.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.source, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); }
                    if !effect.performed(1)? { return Err(invalid()); } self.phase = 3; Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() })
                },
                3 => Ok(Default::default()), _ => Err(invalid()),
            }
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("wire materializer step receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() } }
    pub const fn take_work_demand() -> u64 { 2 }
    pub fn take(&mut self, output: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary(); let result = (|| { if !self.ready() || output.is_some() { return Err(invalid()); } let demand = Self::take_demand(); if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::take_work_demand() { return Ok(None); } if !effect.performed(Self::take_work_demand())? { return Err(invalid()); } *output = self.bytes.take(); self.phase = 4; self.closing = true; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("wire payload handback receipt") }
    }
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.source.is_none() && self.bytes.is_none() && self.retirement.is_none() }
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(owner) = &self.retirement { return Ok((semio_framework_value::factory_ticket_demands(owner, body)?, owner.next_computational_work(body)?.max(1))); }
        if self.source.is_some() { return Ok((birth::<Wire>(), 1)); } if self.bytes.is_some() { return Ok((birth::<Vec<u8>>(), 1)); } Ok((Default::default(), 0))
    }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_boundary(); let result = (|| {
            if !self.closing { return Err(invalid()); }
            if self.retirement.is_some() { return match semio_framework_value::close_factory_ticket(&mut self.retirement, body, effect) { RetainedWorkPoll::Pending { .. } => Ok(Default::default()), RetainedWorkPoll::Complete(turn) => turn.result.map(|step| step.progress()).map_err(|error| error.into_value_error()) }; }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { return Ok(semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress })); } }; }
            retire!(source); retire!(bytes); Ok(Default::default())
        })(); RetainedWorkOutcome { result, work: effect.performed_since(before).expect("wire materializer close receipt") }
    }
}
