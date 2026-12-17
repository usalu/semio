//! 🗂️ Paid routing of typed paste entries into mutation-planning lanes.
use semio_framework_value::{PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🏷️ Cell categories relevant to the existing XLSX aggregate mutations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum CellTag { Empty, Number, Shared, Other }
/// 👁️ A paid comparison of the current cell with the intended exact value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Current { Vacant, Present { tag: CellTag, equal: bool } }
/// 🧩️ A source-bound entry and its already-funded worksheet observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct Entry { pub ordinal: usize, pub row: u32, pub column: u32, pub next: CellTag, pub current: Current, pub array: bool }
/// 🛤️ Array and individual entries require their own existing planners.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Route { Skip, Clear, Numeric, Replace, Insert, Individual, Array }
/// 🎯️ The next stage can build an aggregate candidate or use the individual path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Publication { Aggregate, AwaitClearance, Individual, Array }

impl Route {
 fn lane(self) -> Option<usize> { match self { Self::Skip => None, Self::Clear => Some(0), Self::Numeric => Some(1), Self::Replace => Some(2), Self::Insert => Some(3), Self::Individual => Some(4), Self::Array => Some(5) } }
}

/// 🧭️ Preserves array coverage, equality, native shared values and aggregate eligibility.
pub fn classify(entry: Entry) -> Route {
 if entry.array { return Route::Array; }
 match entry.current {
  Current::Vacant => if entry.next == CellTag::Empty { Route::Skip } else { Route::Insert },
  Current::Present { equal: true, .. } => Route::Skip,
  Current::Present { tag: CellTag::Number, equal: false } if entry.next == CellTag::Number => Route::Numeric,
  Current::Present { equal: false, .. } if entry.next == CellTag::Empty => Route::Clear,
  Current::Present { equal: false, .. } if entry.next == CellTag::Shared => Route::Individual,
  Current::Present { equal: false, .. } => Route::Replace,
 }
}

/// 📦️ Owns only source ordinals; typed values and their current observations stay with their original owners.
#[derive(semio_framework_value::RetireOwned)]
pub struct RouteIndex { source: u64, next: usize, last: Option<(u32, u32)>, pending: Option<(Route, usize)>, lanes: [PagedList<usize, 16384>; 6], ready: bool }

impl RouteIndex {
 /// 🌱️ The caller funds this header and its fixed page-list owners before placing it.
 pub fn new(source: u64) -> Self { Self { source, next: 0, last: None, pending: None, lanes: std::array::from_fn(|_| PagedList::with_page_items(32)), ready: false } }
 /// 📏️ Quotes the fixed entry frontier update.
 pub fn offer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<(Route, usize)>>() + size_of::<usize>() + size_of::<Option<(u32, u32)>>(), depth: 1, ..Default::default() } }
 fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { let g = effect.grant(); Ok(g.maximum_items > 0 && g.maximum_copy_bytes >= demand.copy_bytes && g.maximum_capacity_bytes >= demand.capacity_bytes && g.maximum_release_bytes >= demand.release_bytes && g.maximum_depth >= demand.depth && effect.remaining_work_units()? >= work) }
 fn pay(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> { if effect.performed(work)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard routing exceeded its work grant")) } }
 fn verify(&self, source: u64) -> Result<(), ValueError> { if source != self.source || self.ready { Err(ValueError::invariant("clipboard routing source or phase changed")) } else { Ok(()) } }
 /// 📥️ Classifies exactly one ordered source entry and retains its lane until publication.
 pub fn offer(&mut self, source: u64, entry: Entry, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.verify(source)?;
   if self.pending.is_some() || entry.ordinal != self.next || self.next >= 16384 || self.last.is_some_and(|last| last >= (entry.row, entry.column)) { return Err(ValueError::invariant("clipboard routing entry order or frontier changed")); }
   let demand = Self::offer_demand(); if !Self::admits(effect, demand, 1)? { return Ok(Default::default()); }
   Self::pay(effect, 1)?; self.next += 1; self.last = Some((entry.row, entry.column));
   let route = classify(entry); if route != Route::Skip { self.pending = Some((route, entry.ordinal)); }
   Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard route offer receipt") }
 }
 /// ⏳️ The producer must settle this ordinal before offering another entry.
 pub fn has_pending(&self) -> bool { self.pending.is_some() }
 /// 📏️ Quotes the next page reservation or single-ordinal placement.
 pub fn pending_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
  let (route, _) = self.pending.ok_or_else(|| ValueError::invariant("clipboard route has no pending entry"))?; let list = &self.lanes[route.lane().unwrap()];
  let (mut demand, work) = if list.has_reserved_slot() { (list.push_reserved_source_demand()?, list.push_reserved_source_work_demand()?) } else { (RetirementDemand { copy_bytes: list.next_reserve_copy_byte_demand()?, capacity_bytes: list.next_allocation_bytes()?, depth: list.next_reserve_depth_demand()?, ..Default::default() }, list.reserve_one_work_demand()?) };
  demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<(Route, usize)>>()).ok_or_else(|| ValueError::invariant("clipboard route quote overflow"))?;
  Ok((demand, work.checked_add(1).ok_or_else(|| ValueError::invariant("clipboard route work overflow"))?))
 }
 /// 🪙️ Advances one original reservation or places the pending ordinal into its lane.
 pub fn advance(&mut self, source: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.verify(source)?; let (demand, work) = self.pending_demand()?;
   if !Self::admits(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
   let (route, ordinal) = self.pending.unwrap(); let list = &mut self.lanes[route.lane().unwrap()];
   if !list.has_reserved_slot() {
    return match list.reserve_one(effect).result {
     Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
     Ok(PagedListReservationOutcome::Ready(p)) => Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(p.progressed), copied_bytes: p.placed_bytes, retained_capacity_bytes: p.allocated_bytes, released_bytes: p.released_allocation_bytes })),
     Err(PagedListReservationFailure::Work(error)) => Err(error),
     Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
    };
   }
   let mut input = Some(ordinal); let step = list.push_reserved_effect(&mut input, effect).result?;
   if input.is_none() { Self::pay(effect, 1)?; self.pending = None; let mut progress = step.progress(); progress.copied_bytes += size_of::<Option<(Route, usize)>>(); return Ok(RetainedCloneStep::Progress(progress)); }
   Ok(step)
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard route advance receipt") }
 }
 /// 🔒️ Seals a complete source once the final pending ordinal is placed.
 pub fn seal(&mut self, source: u64, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| { self.verify(source)?; if count == 0 || count != self.next || self.pending.is_some() { return Err(ValueError::invariant("clipboard route source is incomplete")); } let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }; if !Self::admits(effect, demand, 1)? { return Ok(None); } Self::pay(effect, 1)?; self.ready = true; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard route seal receipt") }
 }
 /// 📚️ Borrows lane ordinals only after the whole typed source is routed.
 pub fn lane(&self, route: Route) -> Option<&PagedList<usize, 16384>> { if !self.ready { return None; } route.lane().map(|lane| &self.lanes[lane]) }
 /// 🔐️ Lends an original sealed lane only to its authentic source.
 pub fn batch_lane(&self, source: u64, route: Route) -> Result<&PagedList<usize, 16384>, ValueError> { if self.source != source { return Err(ValueError::invariant("clipboard routing source changed")); } self.lane(route).ok_or_else(|| ValueError::invariant("clipboard routing lane is unavailable")) }
 /// 📤️ Applies the existing clear barrier and aggregate thresholds without discarding failed candidates.
 pub fn publication(&self, route: Route, occupied_empty_remains: Option<bool>) -> Option<Publication> {
  let count = self.lane(route)?.len(); if count == 0 { return None; }
  Some(match route {
   Route::Array => Publication::Array, Route::Individual => Publication::Individual, Route::Numeric => Publication::Aggregate,
   Route::Clear if count >= 2 => Publication::Aggregate,
   Route::Replace | Route::Insert if count >= 2 => match occupied_empty_remains { Some(false) => Publication::Aggregate, Some(true) => Publication::Individual, None => Publication::AwaitClearance },
   _ => Publication::Individual,
  })
 }
}
