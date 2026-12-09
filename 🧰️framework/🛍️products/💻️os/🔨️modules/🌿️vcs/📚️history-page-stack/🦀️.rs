//! 📚️ History page stack: the paged, bounded-allocation stack that stores one history catalog and its serialization.
//!
//! Holds items of the module; the root re-exports them.

use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};
#[cfg(test)]
use semio_framework_trace_memory_testing as test_allocation;
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

#[path = "♻️retirement/🦀️.rs"]
mod retirement;

#[cfg(test)]
#[path = "../🧪️tests/⏱️effect/🦀️.rs"]
mod effect_harness;

/// 📄 Slots in one history page. One page is the largest contiguous slot allocation.
pub const ARTIFACT_HISTORY_PAGE_SLOTS: usize = 64;
/// 📏️ The largest physical release one history catalog close step performs: a directory chunk or one value page.
pub const ARTIFACT_HISTORY_RELEASE_PAGE_BYTES: usize = 4096;
/// 📄 Directory pages addressed by one chunk. Its header and backing share one quarter of the native release page,
/// and the chunk is never reallocated.
pub const ARTIFACT_HISTORY_DIRECTORY_PAGES: usize = (ARTIFACT_HISTORY_RELEASE_PAGE_BYTES / 4 - 2 * size_of::<usize>()) / size_of::<usize>();
/// 📄 Page size of every artifact history ledger. The name is the page, not a session ceiling.
pub const ARTIFACT_HISTORY_LEDGER_CAPACITY: usize = ARTIFACT_HISTORY_PAGE_SLOTS;
pub const ARTIFACT_HISTORY_CONTIGUOUS_CEILING: usize = 64 * 1024;

/// 📄 Dense append/pop catalog paged so a full page opens another fixed page instead of growing one buffer.
pub struct HistoryPageStack<T> {
    pub(crate) head: Option<Box<HistoryPageChunk<T>>>,
    detached: Option<Box<HistoryValuePage<T>>>,
    pub(crate) pages: u32,
    pub(crate) len: usize,
}

pub(crate) struct HistoryPageChunk<T> {
    pub(crate) pages: [Option<Box<HistoryValuePage<T>>>; ARTIFACT_HISTORY_DIRECTORY_PAGES],
    pub(crate) count: u16,
    pub(crate) next: Option<Box<HistoryPageChunk<T>>>,
}

const _: () = assert!(size_of::<HistoryPageChunk<()>>() <= ARTIFACT_HISTORY_RELEASE_PAGE_BYTES);

pub(crate) struct HistoryValuePage<T> {
    pub(crate) slots: Box<[Option<T>]>,
}

impl<T> HistoryPageChunk<T> {
    pub(crate) fn blank() -> Self {
        Self { pages: std::array::from_fn(|_| None), count: 0, next: None }
    }
}

fn history_value_page<T>() -> Box<[Option<T>]> {
    let bytes = size_of::<Option<T>>().saturating_mul(ARTIFACT_HISTORY_PAGE_SLOTS);
    assert!(bytes <= ARTIFACT_HISTORY_CONTIGUOUS_CEILING, "one history catalog page must stay under the 64 KiB contiguous ceiling");
    let mut slots = Vec::new();
    slots.try_reserve_exact(ARTIFACT_HISTORY_PAGE_SLOTS).expect("history catalog page allocation");
    slots.resize_with(ARTIFACT_HISTORY_PAGE_SLOTS, || None);
    slots.into_boxed_slice()
}

fn history_place_page<T>(head: &mut Option<Box<HistoryPageChunk<T>>>, page_index: usize, page: Box<HistoryValuePage<T>>) {
    if head.is_none() {
        *head = Some(Box::new(HistoryPageChunk::blank()));
    }
    let chunk = history_descend_chunk(head.as_mut().expect("history catalog chunk"), page_index / ARTIFACT_HISTORY_DIRECTORY_PAGES);
    let offset = page_index % ARTIFACT_HISTORY_DIRECTORY_PAGES;
    chunk.pages[offset] = Some(page);
    chunk.count = chunk.count.saturating_add(1);
}

fn history_descend_chunk<T>(chunk: &mut HistoryPageChunk<T>, remaining: usize) -> &mut HistoryPageChunk<T> {
    if remaining == 0 {
        return chunk;
    }
    if chunk.next.is_none() {
        chunk.next = Some(Box::new(HistoryPageChunk::blank()));
    }
    history_descend_chunk(chunk.next.as_mut().expect("history catalog chunk link"), remaining - 1)
}

fn history_page<'a, T>(head: &'a HistoryPageChunk<T>, page_index: usize) -> &'a HistoryValuePage<T> {
    let chunk = history_chunk_ref(head, page_index / ARTIFACT_HISTORY_DIRECTORY_PAGES);
    chunk.pages[page_index % ARTIFACT_HISTORY_DIRECTORY_PAGES].as_ref().expect("history catalog page")
}

fn history_page_mut<'a, T>(head: &'a mut HistoryPageChunk<T>, page_index: usize) -> &'a mut HistoryValuePage<T> {
    let chunk = history_descend_chunk(head, page_index / ARTIFACT_HISTORY_DIRECTORY_PAGES);
    chunk.pages[page_index % ARTIFACT_HISTORY_DIRECTORY_PAGES].as_mut().expect("history catalog page")
}

fn history_chunk_ref<T>(chunk: &HistoryPageChunk<T>, remaining: usize) -> &HistoryPageChunk<T> {
    if remaining == 0 { chunk } else { history_chunk_ref(chunk.next.as_ref().expect("history catalog chunk link"), remaining - 1) }
}

impl<T> HistoryPageStack<T> {
    /// 🪶️ Creates an empty retained catalog without allocating resident pages.
    pub fn empty() -> Self { Self { head: None, detached: None, pages: 0, len: 0 } }
    /// 🧮 Quotes the exact original first stack page and its directory.
    pub fn initial_page_birth_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.pages != 0 { return Ok(Default::default()); }
        let capacity_bytes = size_of::<Option<T>>().checked_mul(ARTIFACT_HISTORY_PAGE_SLOTS)
            .and_then(|bytes| bytes.checked_add(size_of::<HistoryValuePage<T>>()))
            .and_then(|bytes| bytes.checked_add(size_of::<HistoryPageChunk<T>>()))
            .ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "history stack original page extent overflowed"))?;
        Ok(semio_framework_value::RetirementDemand { capacity_bytes, depth: 1, ..Default::default() })
    }
    /// 🎟️ Admits the first original stack page before installing any physical backing.
    pub fn admit_initial_page(&mut self, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_framework_value::retained_clone::RetainedCloneProgress, ValueError> {
        if self.pages != 0 { return Ok(Default::default()); }
        let demand = self.initial_page_birth_demand()?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "history stack birth requires original depth")); }
        if grant.maximum_items == 0 || grant.maximum_capacity_bytes < demand.capacity_bytes { return Ok(Default::default()); }
        *self = Self::try_new().map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "history stack original page allocation refused"))?;
        let progress = semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() };
        semio_framework_value::retained_clone::admit_retained_clone_progress(grant, progress, "original history stack first page")?;
        Ok(progress)
    }


    /// 🎟️ Reports all backing allocations required by exactly the next pushed entry.
    pub fn next_push_allocation_bytes(&self) -> usize {
        if self.len < self.capacity() { return 0; }
        size_of::<Option<T>>().saturating_mul(ARTIFACT_HISTORY_PAGE_SLOTS)
            .saturating_add(size_of::<HistoryValuePage<T>>())
            .saturating_add(if self.pages as usize % ARTIFACT_HISTORY_DIRECTORY_PAGES == 0 { size_of::<HistoryPageChunk<T>>() } else { 0 })
    }

    pub fn new() -> Self {
        Self::try_new().expect("history catalog first page")
    }

    pub fn try_new() -> Result<Self, &'static str> {
        let mut stack = Self::empty();
        stack.open_page().map_err(|_| "history catalog page allocation failed")?;
        Ok(stack)
    }

    pub(crate) fn open_page(&mut self) -> Result<(), ()> {
        if self.pages == u32::MAX {
            return Err(());
        }
        let page = Box::new(HistoryValuePage { slots: history_value_page() });
        history_place_page(&mut self.head, self.pages as usize, page);
        self.pages += 1;
        Ok(())
    }

    fn value_page(&self, page: usize) -> &HistoryValuePage<T> {
        history_page(self.head.as_ref().expect("history catalog owns its first page"), page)
    }

    fn value_page_mut(&mut self, page: usize) -> &mut HistoryValuePage<T> {
        history_page_mut(self.head.as_mut().expect("history catalog owns its first page"), page)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.pages as usize * ARTIFACT_HISTORY_PAGE_SLOTS
    }

    /// ➕ True while another entry can open a fresh page or fill an allocated slot.
    pub fn admits_one(&self) -> bool {
        self.len < self.capacity() || self.pages < u32::MAX
    }

    /// \u{1f39f}\uFE0F Prices the exact next slot, page, directory and bounded initialization path before donor transfer.
    pub fn retained_push_demand(&self)->Result<(semio_framework_value::RetirementDemand,u64),ValueError>{
        let error=||ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"history push extent overflowed or its native page is too large");
        if self.detached.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"history push cannot reopen a retiring detached page"))}
        let fresh=self.len==self.capacity();if fresh&&self.pages==u32::MAX{return Err(error())}
        let hops=self.len/ARTIFACT_HISTORY_PAGE_SLOTS/ARTIFACT_HISTORY_DIRECTORY_PAGES;
        let directory=fresh&&self.pages as usize%ARTIFACT_HISTORY_DIRECTORY_PAGES==0;
        let slots=size_of::<Option<T>>().checked_mul(ARTIFACT_HISTORY_PAGE_SLOTS).ok_or_else(error)?;
        if slots>ARTIFACT_HISTORY_CONTIGUOUS_CEILING{return Err(error())}
        let mut copy=size_of::<Self>().checked_add(2usize.checked_mul(size_of::<Option<T>>()).ok_or_else(error)?).ok_or_else(error)?;
        let mut capacity=0usize;let mut work=1usize.checked_add(hops).ok_or_else(error)?;
        if fresh{capacity=slots.checked_add(size_of::<HistoryValuePage<T>>()).ok_or_else(error)?;copy=copy.checked_add(capacity).and_then(|n|n.checked_add(size_of::<Option<Box<HistoryValuePage<T>>>>()+size_of::<u16>())).ok_or_else(error)?;work=work.checked_add(ARTIFACT_HISTORY_PAGE_SLOTS+2).and_then(|n|n.checked_add(hops)).ok_or_else(error)?;}
        if directory{capacity=capacity.checked_add(size_of::<HistoryPageChunk<T>>()).ok_or_else(error)?;copy=copy.checked_add(size_of::<HistoryPageChunk<T>>()).ok_or_else(error)?;work=work.checked_add(ARTIFACT_HISTORY_DIRECTORY_PAGES+1).ok_or_else(error)?;}
        Ok((semio_framework_value::RetirementDemand{copy_bytes:copy,capacity_bytes:capacity,depth:hops.checked_add(2).ok_or_else(error)?,..Default::default()},u64::try_from(work).map_err(|_|error())?))
    }
    /// \u{1f4e5}\uFE0F Keeps the original donor until the actual next-push currencies and work admit its complete physical path.
    pub fn push_retained(&mut self,input:&mut Option<T>,grant:semio_framework_value::RetainedCloneGrant,maximum_work:u64)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress>{
        use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome};
        if input.is_none(){return RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"history push lost its original donor")),work:0}}
        let(demand,work)=match self.retained_push_demand(){Ok(q)=>q,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};
        if maximum_work<work||grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_depth<demand.depth{return RetainedWorkOutcome{result:Ok(Default::default()),work:0}}
        match self.try_push(input.take().unwrap()){
            Ok(())=>RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..Default::default()}),work:u128::from(work)},
            Err(value)=>{*input=Some(value);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:2*size_of::<Option<T>>(),..Default::default()};RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"history push refused its admitted original slot").with_retained_progress(progress)),work:1}}
        }
    }

    pub fn push(&mut self, value: T) {
        if self.try_push(value).is_err() { panic!("history catalog admits the entry"); }
    }

    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        if let Some(page) = self.detached.take() {
            history_place_page(&mut self.head, self.pages as usize - 1, page);
        }
        if self.len == self.capacity() && self.open_page().is_err() {
            return Err(value);
        }
        let index = self.len;
        self.value_page_mut(index / ARTIFACT_HISTORY_PAGE_SLOTS).slots[index % ARTIFACT_HISTORY_PAGE_SLOTS] = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let index = self.len;
        self.value_page_mut(index / ARTIFACT_HISTORY_PAGE_SLOTS).slots[index % ARTIFACT_HISTORY_PAGE_SLOTS].take()
    }

    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "history catalog index outside the live order");
        let removed = self.value_page_mut(index / ARTIFACT_HISTORY_PAGE_SLOTS).slots[index % ARTIFACT_HISTORY_PAGE_SLOTS].take().expect("occupied history catalog slot");
        for cursor in index + 1..self.len {
            let next = self.value_page_mut(cursor / ARTIFACT_HISTORY_PAGE_SLOTS).slots[cursor % ARTIFACT_HISTORY_PAGE_SLOTS].take().expect("occupied history catalog slot");
            let previous = cursor - 1;
            self.value_page_mut(previous / ARTIFACT_HISTORY_PAGE_SLOTS).slots[previous % ARTIFACT_HISTORY_PAGE_SLOTS] = Some(next);
        }
        self.len -= 1;
        removed
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        (index < self.len).then(|| self.value_page(index / ARTIFACT_HISTORY_PAGE_SLOTS).slots[index % ARTIFACT_HISTORY_PAGE_SLOTS].as_ref().expect("occupied history catalog slot"))
    }

    /// 📏️ Counts the linked directory chunks needed for this actual occupied index.
    pub fn retained_lookup_work(&self,index:usize)->Option<u64>{(index<self.len).then(||1u64+(index/ARTIFACT_HISTORY_PAGE_SLOTS/ARTIFACT_HISTORY_DIRECTORY_PAGES)as u64)}

    pub fn last(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|index| self.get(index))
    }

    /// 📏️ Borrows the exact extent the next empty-catalog release step frees: the last value page, or the directory
    /// chunk that page alone still occupies. Either fits one [`ARTIFACT_HISTORY_RELEASE_PAGE_BYTES`] release page.
    pub fn next_empty_page_release_byte_demand(&self) -> Option<usize> {
        if self.len != 0 { return None; }
        if self.pages == 0 { return Some(0); }
        if self.detached.is_none() && (self.pages as usize - 1) % ARTIFACT_HISTORY_DIRECTORY_PAGES == 0 { return Some(size_of::<HistoryPageChunk<T>>()); }
        size_of::<Option<T>>().checked_mul(ARTIFACT_HISTORY_PAGE_SLOTS)?.checked_add(size_of::<HistoryValuePage<T>>())
    }

    /// ♻️ Releases one physical extent of an empty catalog: a chunk whose only remaining page is first detached, so the
    /// chunk and that page leave in separate steps; callers retire entries before releasing resident storage.
    pub fn release_empty_page(&mut self) -> bool {
        if self.len != 0 || self.pages == 0 { return false; }
        if let Some(page) = self.detached.take() {
            drop(page);
            self.pages -= 1;
            return true;
        }
        let page = self.pages as usize - 1;
        let chunk_index = page / ARTIFACT_HISTORY_DIRECTORY_PAGES;
        let chunk = history_descend_chunk(self.head.as_mut().expect("resident empty catalog"), chunk_index);
        let taken = chunk.pages[page % ARTIFACT_HISTORY_DIRECTORY_PAGES].take();
        if page % ARTIFACT_HISTORY_DIRECTORY_PAGES != 0 {
            chunk.count -= 1;
            drop(taken);
            self.pages -= 1;
            return true;
        }
        self.detached = taken;
        if chunk_index == 0 { drop(self.head.take()); }
        else { drop(history_descend_chunk(self.head.as_mut().expect("resident catalog prefix"), chunk_index - 1).next.take()); }
        true
    }

    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.iter().any(|item| item == value)
    }

    pub fn iter(&self) -> HistoryPageIter<'_, T> {
        HistoryPageIter { stack: self, index: 0, end: self.len }
    }

    pub fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            self.push(value);
        }
    }

    pub fn starts_with(&self, prefix: &[T]) -> bool
    where
        T: PartialEq,
    {
        prefix.len() <= self.len && self.iter().zip(prefix.iter()).all(|(item, expected)| item == expected)
    }

    pub fn is_prefix_of_slice(&self, full: &[T]) -> bool
    where
        T: PartialEq,
    {
        self.len <= full.len() && self.iter().zip(full.iter()).all(|(item, expected)| item == expected)
    }

    pub fn eq_slice(&self, other: &[T]) -> bool
    where
        T: PartialEq,
    {
        self.len == other.len() && self.iter().zip(other.iter()).all(|(item, expected)| item == expected)
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.iter().cloned().collect()
    }

    pub fn cloned_from(&self, from: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.iter_from(from).cloned().collect()
    }

    /// ⏩️ The entries from `from` on, seeking there in O(1).
    pub fn iter_from(&self, from: usize) -> HistoryPageIter<'_, T> {
        HistoryPageIter { stack: self, index: from.min(self.len), end: self.len }
    }
}

impl<T> Default for HistoryPageStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Clone for HistoryPageStack<T> {
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        while cloned.pages < self.pages {
            cloned.open_page().expect("cloned history catalog page");
        }
        for item in self.iter() {
            cloned.push(item.clone());
        }
        cloned
    }
}

impl<T: PartialEq> PartialEq for HistoryPageStack<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().zip(other.iter()).all(|(left, right)| left == right)
    }
}

impl<T: Eq> Eq for HistoryPageStack<T> {}

impl<T: PartialEq> PartialEq<[T]> for HistoryPageStack<T> {
    fn eq(&self, other: &[T]) -> bool {
        self.eq_slice(other)
    }
}

impl<T: PartialEq, const N: usize> PartialEq<[T; N]> for HistoryPageStack<T> {
    fn eq(&self, other: &[T; N]) -> bool {
        self.eq_slice(other)
    }
}

impl<T: PartialEq> PartialEq<Vec<T>> for HistoryPageStack<T> {
    fn eq(&self, other: &Vec<T>) -> bool {
        self.eq_slice(other)
    }
}

impl<T: PartialEq> PartialEq<HistoryPageStack<T>> for Vec<T> {
    fn eq(&self, other: &HistoryPageStack<T>) -> bool {
        other.eq_slice(self)
    }
}

impl<T: std::hash::Hash> std::hash::Hash for HistoryPageStack<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.len.hash(state);
        for item in self.iter() {
            item.hash(state);
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for HistoryPageStack<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

impl<T> FromIterator<T> for HistoryPageStack<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut stack = Self::new();
        stack.extend(values);
        stack
    }
}

impl<T> From<Vec<T>> for HistoryPageStack<T> {
    fn from(values: Vec<T>) -> Self {
        let mut stack = Self::new();
        stack.extend(values);
        stack
    }
}

impl<T> std::ops::Index<usize> for HistoryPageStack<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("history catalog index outside the live order")
    }
}

impl<'a, T> IntoIterator for &'a HistoryPageStack<T> {
    type Item = &'a T;
    type IntoIter = HistoryPageIter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct HistoryPageIter<'a, T> {
    stack: &'a HistoryPageStack<T>,
    pub(crate) index: usize,
    pub(crate) end: usize,
}

impl<'a, T> Iterator for HistoryPageIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.end {
            return None;
        }
        let item = self.stack.get(self.index)?;
        self.index += 1;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.end.saturating_sub(self.index);
        (remaining, Some(remaining))
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.index = self.index.saturating_add(n).min(self.end);
        self.next()
    }
}

impl<T> DoubleEndedIterator for HistoryPageIter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.index >= self.end {
            return None;
        }
        self.end -= 1;
        self.stack.get(self.end)
    }
}

impl<T> std::iter::FusedIterator for HistoryPageIter<'_ , T> {}

impl<T> ExactSizeIterator for HistoryPageIter<'_, T> {}

impl<T: ToValue> ToValue for HistoryPageStack<T> {
    fn to_value(&self) -> DslValue {
        DslValue::Array(self.iter().map(ToValue::to_value).collect())
    }
}

impl<T: FromValue> FromValue for HistoryPageStack<T> {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let values = Vec::<T>::from_value(value)?;
        let mut stack = Self::try_new().map_err(|reason|ValueError::new(semio_framework_value::ValueRefusalKind::AllocationFailed,reason))?;
        for value in values {
            stack.try_push(value).map_err(|_| ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit,"history catalog address space exhausted"))?;
        }
        Ok(stack)
    }
}

/// 📭 Empty when the live order is empty. Resident pages are not part of the wire.
pub fn history_id_stack_is_empty(stack: &HistoryPageStack<String>) -> bool {
    stack.is_empty()
}

#[cfg(any(test, feature = "testkit"))]
impl<T: serde::Serialize> serde::Serialize for HistoryPageStack<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}

#[cfg(any(test, feature = "testkit"))]
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for HistoryPageStack<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let values = Vec::<T>::deserialize(deserializer)?;
        Ok(values.into())
    }
}

#[cfg(test)]
mod retained_push_laws{
 use super::*;
 #[test]
 fn real_stack_push_matches_portable_quotes_and_denial_preserves_the_original_donor(){
  let law:serde_json::Value=serde_json::from_str(include_str!("push.json")).unwrap();
  let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
  for row in law["cases"].as_array().unwrap().iter().filter(|row|row["word"].as_u64()==Some(size_of::<usize>()as u64)){
   let mut stack=HistoryPageStack::empty();for _ in 0..row["len"].as_u64().unwrap(){stack.push(String::new())}
   let(demand,work)=stack.retained_push_demand().unwrap();assert_eq!(demand.copy_bytes,row["copy"].as_u64().unwrap()as usize);assert_eq!(demand.capacity_bytes,row["capacity"].as_u64().unwrap()as usize);assert_eq!(demand.depth,row["depth"].as_u64().unwrap()as usize);assert_eq!(work,row["work"].as_u64().unwrap());
   let mut input=Some("original".to_owned());let pointer=input.as_ref().unwrap().as_ptr();let length=stack.len();
   for denied in [semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..grant},semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes.saturating_sub(1),..grant}]{
    if demand.capacity_bytes==0&&denied.maximum_copy_bytes!=0{continue}
    let(turn,allocated,released)=crate::test_allocation::observe_backing(||stack.push_retained(&mut input,denied,work));assert_eq!((allocated,released),(0,0));assert_eq!(turn.result.unwrap(),Default::default());assert_eq!(turn.work,0);assert_eq!(stack.len(),length);assert_eq!(input.as_ref().unwrap().as_ptr(),pointer);
   }
   let(turn,allocated,released)=crate::test_allocation::observe_backing(||stack.push_retained(&mut input,grant,0));assert_eq!((allocated,released),(0,0));assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap(),Default::default());assert!(input.is_some());
   let(turn,allocated,released)=crate::test_allocation::observe_backing(||stack.push_retained(&mut input,grant,work));let progress=turn.result.unwrap();assert_eq!(allocated,demand.capacity_bytes);assert_eq!(released,0);assert_eq!(progress.retained_capacity_bytes,allocated);assert_eq!(turn.work,u128::from(work));assert!(input.is_none());assert_eq!(stack.get(length).unwrap().as_ptr(),pointer);
   let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::new(stack).ok().unwrap();let mut source=crate::effect_harness::bank();for _ in 0..100000{if close.terminal_is_empty(){break}crate::effect_harness::paid(&mut source,grant,|e,r,recover|if recover{close.recover_step_into(4096,e,r)}else{close.step_into(4096,e,r)});}assert!(close.terminal_is_empty());
  }
 }
}
