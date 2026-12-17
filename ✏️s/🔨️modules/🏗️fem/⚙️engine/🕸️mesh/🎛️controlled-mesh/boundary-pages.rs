//! 📦️ Funded fixed-page custody for exact authored boundary records.
use super::MeshBoundaryEdge;

pub const MESH_BOUNDARY_PAGE_RECORDS: usize = 128;
const DIRECTORY_PAGES: usize = 64;
const ROOT_DIRECTORIES: usize = 512;
pub const MESH_BOUNDARY_MAX_RECORDS: usize = MESH_BOUNDARY_PAGE_RECORDS * DIRECTORY_PAGES * ROOT_DIRECTORIES;
type Page = [Option<MeshBoundaryEdge>; MESH_BOUNDARY_PAGE_RECORDS];
type Directory = [Option<Box<Page>>; DIRECTORY_PAGES];

/// 🎟️ Physical resources available for one boundary ownership step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBoundaryGrant {
    pub items: usize,
    pub copy_bytes: usize,
    pub capacity_bytes: usize,
    pub release_bytes: usize,
    pub depth: usize,
}
/// 🧾️ Exact effects of one boundary ownership step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBoundaryProgress {
    pub items: usize,
    pub copied_bytes: usize,
    pub capacity_bytes: usize,
    pub released_bytes: usize,
}
/// 🚫️ Refusals preserve the original input and owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshBoundaryPageFault {
    Capacity,
    Allocation,
    Order,
    Closing,
}

/// 🔢️ Counts a replayable source one record at a time without allocating.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBoundaryCount {
    count: usize,
    complete: bool,
}
impl MeshBoundaryCount {
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn complete(&self) -> bool {
        self.complete
    }
    pub fn advance(&mut self, present: bool, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if self.complete {
            return Err(MeshBoundaryPageFault::Order);
        }
        let copy = if present { size_of::<usize>() } else { size_of::<bool>() };
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy {
            return Ok(Default::default());
        }
        if present {
            self.count = self.count.checked_add(1).filter(|count| *count <= MESH_BOUNDARY_MAX_RECORDS).ok_or(MeshBoundaryPageFault::Capacity)?;
        } else {
            self.complete = true;
        }
        Ok(MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() })
    }
}

/// 📦️ Owns a counted sequence as independently admitted and retired pages.
pub struct MeshBoundaryPages {
    directories: [Option<Box<Directory>>; ROOT_DIRECTORIES],
    expected: usize,
    written: usize,
    allocated: usize,
    directories_allocated: usize,
    sealed: bool,
    closing: bool,
}
impl MeshBoundaryPages {
    /// 📥️ Admits the inline directory owner before any allocation.
    pub fn admit(expected: usize, grant: MeshBoundaryGrant) -> Result<Option<(Self, MeshBoundaryProgress)>, MeshBoundaryPageFault> {
        if expected > MESH_BOUNDARY_MAX_RECORDS {
            return Err(MeshBoundaryPageFault::Capacity);
        }
        let bytes = size_of::<Self>();
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < bytes {
            return Ok(None);
        }
        Ok(Some((Self { directories: std::array::from_fn(|_| None), expected, written: 0, allocated: 0, directories_allocated: 0, sealed: false, closing: false }, MeshBoundaryProgress { items: 1, copied_bytes: bytes, ..Default::default() })))
    }
    pub fn len(&self) -> usize {
        self.written
    }
    pub fn is_sealed(&self) -> bool {
        self.sealed && !self.closing
    }
    pub fn required_pages(&self) -> usize {
        self.expected.div_ceil(MESH_BOUNDARY_PAGE_RECORDS)
    }
    /// 🎟️ Quotes the next directory or data-page allocation.
    pub fn reserve_demand(&self) -> Result<(usize, usize), MeshBoundaryPageFault> {
        if self.closing {
            return Err(MeshBoundaryPageFault::Closing);
        }
        if self.sealed {
            return Err(MeshBoundaryPageFault::Order);
        }
        if self.allocated == self.required_pages() {
            return Ok((0, 0));
        }
        let index = self.allocated / DIRECTORY_PAGES;
        Ok(if self.directories[index].is_none() { (size_of::<Option<Box<Directory>>>() + size_of::<usize>(), size_of::<Directory>()) } else { (size_of::<Option<Box<Page>>>() + size_of::<usize>(), size_of::<Page>()) })
    }
    /// 🧱️ Allocates at most one fixed-size directory or data page.
    pub fn reserve_step(&mut self, grant: MeshBoundaryGrant) -> Result<(bool, MeshBoundaryProgress), MeshBoundaryPageFault> {
        let (copy, capacity) = self.reserve_demand()?;
        if capacity == 0 {
            return Ok((true, Default::default()));
        }
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy || grant.capacity_bytes < capacity {
            return Ok((false, Default::default()));
        }
        let directory = self.allocated / DIRECTORY_PAGES;
        if self.directories[directory].is_none() {
            self.directories[directory] = Some(Box::try_new(std::array::from_fn(|_| None)).map_err(|_| MeshBoundaryPageFault::Allocation)?);
            self.directories_allocated += 1;
        } else {
            self.directories[directory].as_mut().unwrap()[self.allocated % DIRECTORY_PAGES] = Some(Box::try_new([None; MESH_BOUNDARY_PAGE_RECORDS]).map_err(|_| MeshBoundaryPageFault::Allocation)?);
            self.allocated += 1;
        }
        Ok((self.allocated == self.required_pages(), MeshBoundaryProgress { items: 1, copied_bytes: copy, capacity_bytes: capacity, ..Default::default() }))
    }
    /// ✍️ Places one already-authenticated record into its exact next slot.
    pub fn write_step(&mut self, edge: MeshBoundaryEdge, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if self.closing {
            return Err(MeshBoundaryPageFault::Closing);
        }
        if self.sealed || self.allocated != self.required_pages() || self.written >= self.expected {
            return Err(MeshBoundaryPageFault::Order);
        }
        let copy = size_of::<Option<MeshBoundaryEdge>>() + size_of::<usize>();
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy {
            return Ok(Default::default());
        }
        let page = self.written / MESH_BOUNDARY_PAGE_RECORDS;
        self.directories[page / DIRECTORY_PAGES].as_mut().unwrap()[page % DIRECTORY_PAGES].as_mut().unwrap()[self.written % MESH_BOUNDARY_PAGE_RECORDS] = Some(edge);
        self.written += 1;
        Ok(MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() })
    }
    /// 🔒️ Seals only the complete exact sequence.
    pub fn seal(&mut self, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if self.closing {
            return Err(MeshBoundaryPageFault::Closing);
        }
        if self.sealed || self.written != self.expected || self.allocated != self.required_pages() {
            return Err(MeshBoundaryPageFault::Order);
        }
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < size_of::<bool>() {
            return Ok(Default::default());
        }
        self.sealed = true;
        Ok(MeshBoundaryProgress { items: 1, copied_bytes: size_of::<bool>(), ..Default::default() })
    }
    pub fn get(&self, index: usize) -> Option<MeshBoundaryEdge> {
        if !self.is_sealed() || index >= self.written {
            return None;
        }
        let page = index / MESH_BOUNDARY_PAGE_RECORDS;
        self.directories[page / DIRECTORY_PAGES].as_ref()?[page % DIRECTORY_PAGES].as_ref()?[index % MESH_BOUNDARY_PAGE_RECORDS]
    }
    /// 🎟️ Quotes one data-page or directory release.
    pub fn close_demand(&self) -> (usize, usize) {
        let flag = if self.closing { 0 } else { size_of::<bool>() };
        if self.allocated != 0 {
            return (size_of::<Option<Box<Page>>>() + size_of::<usize>() + flag, size_of::<Page>());
        }
        if self.directories_allocated != 0 {
            return (size_of::<Option<Box<Directory>>>() + size_of::<usize>() + flag, size_of::<Directory>());
        }
        (flag, 0)
    }
    /// 🧹️ Retires one page or directory and never drops a whole boundary allocation.
    pub fn close_step(&mut self, grant: MeshBoundaryGrant) -> (bool, MeshBoundaryProgress) {
        let (copy, release) = self.close_demand();
        if release == 0 && self.closing {
            return (true, Default::default());
        }
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy || grant.release_bytes < release {
            return (false, Default::default());
        }
        self.closing = true;
        if release == 0 {
            return (true, MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() });
        }
        if self.allocated != 0 {
            self.allocated -= 1;
            self.directories[self.allocated / DIRECTORY_PAGES].as_mut().unwrap()[self.allocated % DIRECTORY_PAGES].take();
        } else {
            self.directories_allocated -= 1;
            self.directories[self.directories_allocated].take();
        }
        (false, MeshBoundaryProgress { items: 1, copied_bytes: copy, released_bytes: release, ..Default::default() })
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.allocated == 0 && self.directories_allocated == 0
    }
}
impl Drop for MeshBoundaryPages {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "boundary pages dropped before funded close");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRANT: MeshBoundaryGrant = MeshBoundaryGrant { items: 1, copy_bytes: 1 << 20, capacity_bytes: 1 << 20, release_bytes: 1 << 20, depth: 8 };

    #[test]
    fn counted_boundary_pages_preserve_fixture_and_retire_one_page() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧬️boundary-pages/🧪️.json")).unwrap();
        assert_eq!(fixture["pageSize"].as_u64().unwrap() as usize, MESH_BOUNDARY_PAGE_RECORDS);
        let schema: serde_json::Value = serde_json::from_str(include_str!("../🧬️boundary-pages/🔣️.json")).unwrap();
        assert_eq!(schema["properties"]["edges"]["maxItems"].as_u64().unwrap() as usize, MESH_BOUNDARY_MAX_RECORDS);
        let edges: Vec<MeshBoundaryEdge> = fixture["edges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|edge| MeshBoundaryEdge { vertices: [edge["vertices"][0].as_u64().unwrap() as u32, edge["vertices"][1].as_u64().unwrap() as u32], ordinal: edge["ordinal"].as_u64().unwrap() as u32, interior_vertex: edge["interiorVertex"].as_u64().unwrap() as u32 })
            .collect();
        let mut count = MeshBoundaryCount::default();
        assert_eq!(count.advance(true, MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).unwrap(), MeshBoundaryProgress::default());
        for _ in &edges {
            assert_eq!(count.advance(true, GRANT).unwrap().items, 1);
        }
        count.advance(false, GRANT).unwrap();
        assert!(count.complete());
        assert_eq!(count.count(), edges.len());
        assert!(MeshBoundaryPages::admit(count.count(), MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).unwrap().is_none());
        let (mut owner, _) = MeshBoundaryPages::admit(count.count(), GRANT).unwrap().unwrap();
        let mut allocated = 0;
        loop {
            let demand = owner.reserve_demand().unwrap();
            if demand.1 != 0 {
                assert_eq!(owner.reserve_step(MeshBoundaryGrant { capacity_bytes: 0, ..GRANT }).unwrap().1, MeshBoundaryProgress::default());
                assert_eq!(owner.reserve_demand().unwrap(), demand);
            }
            let (done, progress) = owner.reserve_step(GRANT).unwrap();
            allocated += progress.capacity_bytes;
            if done {
                break;
            }
        }
        for edge in &edges {
            assert_eq!(owner.write_step(*edge, MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).unwrap(), MeshBoundaryProgress::default());
            owner.write_step(*edge, GRANT).unwrap();
        }
        owner.seal(GRANT).unwrap();
        assert_eq!((0..edges.len()).map(|index| owner.get(index).unwrap()).collect::<Vec<_>>(), edges);
        let mut released = 0;
        loop {
            let demand = owner.close_demand();
            if demand.1 != 0 {
                assert_eq!(owner.close_step(MeshBoundaryGrant { release_bytes: 0, ..GRANT }).1, MeshBoundaryProgress::default());
                assert_eq!(owner.close_demand(), demand);
            }
            let (done, progress) = owner.close_step(GRANT);
            released += progress.released_bytes;
            if done {
                break;
            }
        }
        assert_eq!(released, allocated);
        assert!(owner.terminal_is_empty());
    }

    #[test]
    fn boundary_pages_cancel_partial_multi_page_allocation() {
        let (mut owner, _) = MeshBoundaryPages::admit(MESH_BOUNDARY_PAGE_RECORDS + 1, GRANT).unwrap().unwrap();
        let mut allocated = 0;
        for _ in 0..2 {
            allocated += owner.reserve_step(GRANT).unwrap().1.capacity_bytes;
        }
        assert_eq!(owner.required_pages(), 2);
        let mut released = 0;
        loop {
            let (done, progress) = owner.close_step(GRANT);
            released += progress.released_bytes;
            if done {
                break;
            }
        }
        assert_eq!(released, allocated);
        assert!(owner.terminal_is_empty());
    }
}

/// 🧭️ Counts and replays one caller-pinned boundary stream into funded pages.
pub struct MeshBoundaryFinishCursor {
    source: u64,
    count: MeshBoundaryCount,
    pages: Option<MeshBoundaryPages>,
    closing: bool,
}
impl MeshBoundaryFinishCursor {
    /// 📥️ Admits the inline cursor before retaining a source binding.
    pub fn admit(source: u64, grant: MeshBoundaryGrant) -> Result<Option<(Self, MeshBoundaryProgress)>, MeshBoundaryPageFault> {
        if source == 0 {
            return Err(MeshBoundaryPageFault::Order);
        }
        let copy = size_of::<Self>();
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy {
            return Ok(None);
        }
        Ok(Some((Self { source, count: MeshBoundaryCount::default(), pages: None, closing: false }, MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() })))
    }
    pub fn count_step(&mut self, source: u64, present: bool, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if self.closing {
            return Err(MeshBoundaryPageFault::Closing);
        }
        if source != self.source || self.pages.is_some() {
            return Err(MeshBoundaryPageFault::Order);
        }
        self.count.advance(present, grant)
    }
    pub fn count(&self) -> Option<usize> {
        self.count.complete().then_some(self.count.count())
    }
    /// 📥️ Admits the page directory only after the count is complete.
    pub fn admit_pages(&mut self, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if self.closing {
            return Err(MeshBoundaryPageFault::Closing);
        }
        if !self.count.complete() || self.pages.is_some() {
            return Err(MeshBoundaryPageFault::Order);
        }
        let extra = size_of::<Option<MeshBoundaryPages>>().saturating_sub(size_of::<MeshBoundaryPages>());
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < size_of::<Option<MeshBoundaryPages>>() {
            return Ok(Default::default());
        }
        let mut nested_grant = grant;
        nested_grant.copy_bytes -= extra;
        let Some((pages, mut progress)) = MeshBoundaryPages::admit(self.count.count(), nested_grant)? else { return Ok(Default::default()) };
        self.pages = Some(pages);
        progress.copied_bytes += extra;
        Ok(progress)
    }
    pub fn reserve_demand(&self) -> Result<(usize, usize), MeshBoundaryPageFault> {
        self.pages.as_ref().ok_or(MeshBoundaryPageFault::Order)?.reserve_demand()
    }
    pub fn reserve_step(&mut self, grant: MeshBoundaryGrant) -> Result<(bool, MeshBoundaryProgress), MeshBoundaryPageFault> {
        self.pages.as_mut().ok_or(MeshBoundaryPageFault::Order)?.reserve_step(grant)
    }
    pub fn write_step(&mut self, source: u64, index: usize, edge: MeshBoundaryEdge, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        if source != self.source {
            return Err(MeshBoundaryPageFault::Order);
        }
        let pages = self.pages.as_mut().ok_or(MeshBoundaryPageFault::Order)?;
        if pages.len() != index {
            return Err(MeshBoundaryPageFault::Order);
        }
        pages.write_step(edge, grant)
    }
    pub fn seal(&mut self, grant: MeshBoundaryGrant) -> Result<MeshBoundaryProgress, MeshBoundaryPageFault> {
        self.pages.as_mut().ok_or(MeshBoundaryPageFault::Order)?.seal(grant)
    }
    pub fn take_ready(&mut self, grant: MeshBoundaryGrant) -> Option<(MeshBoundaryPages, MeshBoundaryProgress)> {
        let pages = self.pages.as_ref()?;
        let copy = size_of::<Option<MeshBoundaryPages>>() + size_of::<bool>();
        if self.closing || !pages.is_sealed() || grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy {
            return None;
        }
        self.closing = true;
        self.pages.take().map(|pages| (pages, MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() }))
    }
    pub fn close_demand(&self) -> (usize, usize) {
        let flag = if self.closing { 0 } else { size_of::<bool>() };
        match self.pages.as_ref() {
            None => (flag, 0),
            Some(pages) if pages.terminal_is_empty() => (size_of::<Option<MeshBoundaryPages>>() + flag, 0),
            Some(pages) => {
                let (copy, release) = pages.close_demand();
                (copy + flag, release)
            }
        }
    }
    pub fn close_step(&mut self, grant: MeshBoundaryGrant) -> (bool, MeshBoundaryProgress) {
        if self.pages.is_none() && self.closing {
            return (true, Default::default());
        }
        let (copy, release) = self.close_demand();
        if grant.items == 0 || grant.depth == 0 || grant.copy_bytes < copy || grant.release_bytes < release {
            return (false, Default::default());
        }
        let flag = if self.closing { 0 } else { size_of::<bool>() };
        if self.pages.as_ref().is_none_or(MeshBoundaryPages::terminal_is_empty) {
            self.closing = true;
            self.pages.take();
            return (true, MeshBoundaryProgress { items: 1, copied_bytes: copy, ..Default::default() });
        }
        let mut nested_grant = grant;
        nested_grant.copy_bytes -= flag;
        let (_, mut progress) = self.pages.as_mut().unwrap().close_step(nested_grant);
        if progress != MeshBoundaryProgress::default() {
            self.closing = true;
            progress.copied_bytes += flag;
        }
        (false, progress)
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.pages.is_none()
    }
}
impl Drop for MeshBoundaryFinishCursor {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "boundary finish cursor dropped before funded close or donation");
    }
}

#[cfg(test)]
mod finish_tests {
    use super::*;
    const GRANT: MeshBoundaryGrant = MeshBoundaryGrant { items: 1, copy_bytes: 1 << 20, capacity_bytes: 1 << 20, release_bytes: 1 << 20, depth: 8 };

    #[test]
    fn pinned_boundary_finish_counts_replays_and_cancels() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧬️boundary-pages/🧪️.json")).unwrap();
        let edges: Vec<MeshBoundaryEdge> = fixture["edges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|edge| MeshBoundaryEdge { vertices: [edge["vertices"][0].as_u64().unwrap() as u32, edge["vertices"][1].as_u64().unwrap() as u32], ordinal: edge["ordinal"].as_u64().unwrap() as u32, interior_vertex: edge["interiorVertex"].as_u64().unwrap() as u32 })
            .collect();
        assert!(MeshBoundaryFinishCursor::admit(7, MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).unwrap().is_none());
        let mut cursor = MeshBoundaryFinishCursor::admit(7, GRANT).unwrap().unwrap().0;
        assert_eq!(cursor.count_step(8, true, GRANT), Err(MeshBoundaryPageFault::Order));
        assert_eq!(cursor.count(), None);
        for _ in &edges {
            cursor.count_step(7, true, GRANT).unwrap();
        }
        cursor.count_step(7, false, GRANT).unwrap();
        assert_eq!(cursor.count(), Some(edges.len()));
        cursor.admit_pages(GRANT).unwrap();
        while !cursor.reserve_step(GRANT).unwrap().0 {}
        assert_eq!(cursor.write_step(7, 1, edges[0], GRANT), Err(MeshBoundaryPageFault::Order));
        assert_eq!(cursor.write_step(8, 0, edges[0], GRANT), Err(MeshBoundaryPageFault::Order));
        assert_eq!(cursor.seal(GRANT), Err(MeshBoundaryPageFault::Order));
        for (index, edge) in edges.iter().enumerate() {
            assert_eq!(cursor.write_step(7, index, *edge, MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).unwrap(), MeshBoundaryProgress::default());
            cursor.write_step(7, index, *edge, GRANT).unwrap();
        }
        cursor.seal(GRANT).unwrap();
        assert!(cursor.take_ready(MeshBoundaryGrant { copy_bytes: 0, ..GRANT }).is_none());
        let (mut owner, _) = cursor.take_ready(GRANT).unwrap();
        assert!(cursor.terminal_is_empty());
        assert_eq!((0..edges.len()).map(|index| owner.get(index).unwrap()).collect::<Vec<_>>(), edges);
        while !owner.close_step(GRANT).0 {}
        let mut cancelled = MeshBoundaryFinishCursor::admit(9, GRANT).unwrap().unwrap().0;
        cancelled.count_step(9, true, GRANT).unwrap();
        cancelled.count_step(9, false, GRANT).unwrap();
        cancelled.admit_pages(GRANT).unwrap();
        cancelled.reserve_step(GRANT).unwrap();
        let demand = cancelled.close_demand();
        assert_eq!(cancelled.close_step(MeshBoundaryGrant { release_bytes: 0, ..GRANT }).1, MeshBoundaryProgress::default());
        assert_eq!(cancelled.close_demand(), demand);
        while !cancelled.close_step(GRANT).0 {}
        assert!(cancelled.terminal_is_empty());
    }
}
