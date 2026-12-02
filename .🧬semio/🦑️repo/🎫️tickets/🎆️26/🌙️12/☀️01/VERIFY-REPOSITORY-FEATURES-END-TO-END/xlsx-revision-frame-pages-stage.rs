//! 📚️ Fixed-size worksheet revision frame pages with a separately funded owner chain.
use super::stable::{RevisionFrameStorage, StableRevisionFrame};
use std::mem::{ManuallyDrop, size_of};

const PAGE_FRAMES: usize = 16;

struct FramePage<N: Copy> {
    slots: [Option<StableRevisionFrame<N>>; PAGE_FRAMES],
    used: usize,
    initialized: bool,
    previous: Option<Box<FramePage<N>>>,
}

/// 📦 Owns a stack whose growth and retirement never copy its existing frames.
pub struct SegmentedRevisionFrames<N: Copy> {
    head: ManuallyDrop<Option<Box<FramePage<N>>>>,
    depth: usize,
    closing: bool,
}

impl<N: Copy> Default for SegmentedRevisionFrames<N> {
    fn default() -> Self { Self { head: ManuallyDrop::new(None), depth: 0, closing: false } }
}

impl<N: Copy> Drop for SegmentedRevisionFrames<N> {
    fn drop(&mut self) {
        assert!(self.is_retired() || std::thread::panicking(), "revision frame pages require controlled retirement");
    }
}

impl<N: Copy> SegmentedRevisionFrames<N> {
    /// 📏 Reports capacity requested for one additional fixed-size page.
    pub fn next_capacity_bytes(&self) -> usize {
        if !self.closing && self.head.as_ref().is_none_or(|page| page.used == PAGE_FRAMES) { size_of::<FramePage<N>>() } else { 0 }
    }

    /// ⛔ Stops growth and allows retirement of reserved empty storage.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📋 Reports the initialization and owner-link copy extent of a new page.
    pub fn reserve_copy_bytes(&self) -> usize {
        self.next_capacity_bytes() + size_of::<Option<Box<FramePage<N>>>>()
    }

    /// 💾 Installs a funded page and reports the actual allocator outcome.
    pub fn reserve_page(&mut self, copy: usize, capacity: usize, allocated: &mut Option<usize>) -> Result<(usize, usize), &'static str> {
        let needed = self.next_capacity_bytes();
        let copied = self.reserve_copy_bytes();
        if needed == 0 || capacity < needed || copy < copied { return Ok((0, 0)); }
        if allocated.is_some() { return Err("revision page allocation receipt occupied"); }
        let layout = std::alloc::Layout::new::<FramePage<N>>();
        *allocated = Some(0);
        let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<FramePage<N>>())
            .ok_or("revision frame page allocation refused")?;
        let page = FramePage { slots: [None; PAGE_FRAMES], used: 0, initialized: false, previous: self.head.take() };
        *self.head = Some(unsafe { pointer.as_ptr().write(page); Box::from_raw(pointer.as_ptr()) });
        *allocated = Some(layout.size());
        Ok((copied, layout.size()))
    }

    /// 📉 Reports storage released by retiring a drained or cancelled empty page.
    pub fn next_release_bytes(&self) -> usize {
        if self.head.as_ref().is_some_and(|page| page.used == 0 && (page.initialized || self.closing)) {
            size_of::<FramePage<N>>()
        } else { 0 }
    }

    /// 🪢 Quotes the two owner link transfers required to detach a page.
    pub fn release_copy_bytes(&self) -> usize { 2 * size_of::<Option<Box<FramePage<N>>>>() }

    /// ♻ Detaches one empty page before dropping its allocation.
    pub fn release_page(&mut self, copy: usize, release: usize) -> (usize, usize) {
        let needed = self.next_release_bytes();
        let copied = self.release_copy_bytes();
        if needed == 0 || release < needed || copy < copied { return (0, 0); }
        let mut page = self.head.take().expect("quoted page");
        *self.head = page.previous.take();
        (copied, needed)
    }

    /// ✅ Reports when no initialized frames or backing pages remain.
    pub fn is_retired(&self) -> bool { self.head.is_none() }
}

impl<N: Copy> RevisionFrameStorage<N> for SegmentedRevisionFrames<N> {
    fn frame_index_write_bytes(&self, push: bool) -> usize { 2 * size_of::<usize>() + usize::from(push) * size_of::<bool>() }

    fn slot_available(&self, depth: usize) -> bool {
        !self.closing && depth == self.depth && self.head.as_ref().is_some_and(|page| page.used < PAGE_FRAMES)
    }

    fn frame(&self, depth: usize) -> Option<&StableRevisionFrame<N>> {
        if depth.checked_add(1)? != self.depth { return None; }
        let head = self.head.as_ref()?;
        let page = if head.used == 0 { head.previous.as_ref()? } else { head };
        page.slots.get(page.used.checked_sub(1)?)?.as_ref()
    }

    fn frame_mut(&mut self, depth: usize) -> Option<&mut StableRevisionFrame<N>> {
        if depth.checked_add(1)? != self.depth { return None; }
        let head = self.head.as_mut()?;
        let page = if head.used == 0 { head.previous.as_mut()? } else { head };
        page.slots.get_mut(page.used.checked_sub(1)?)?.as_mut()
    }

    fn put_frame(&mut self, depth: usize, frame: StableRevisionFrame<N>) -> Result<(), &'static str> {
        if !self.slot_available(depth) { return Err("unavailable revision frame slot"); }
        let page = self.head.as_mut().expect("admitted frame page");
        page.slots[page.used] = Some(frame);
        page.used += 1;
        page.initialized = true;
        self.depth += 1;
        Ok(())
    }

    fn clear_frame(&mut self, depth: usize) -> Result<(), &'static str> {
        if depth.checked_add(1) != Some(self.depth) { return Err("revision frame missing"); }
        let page = self.head.as_mut().ok_or("revision frame page missing")?;
        if page.used == 0 { return Err("empty frame page must retire first"); }
        page.used -= 1;
        page.slots[page.used] = None;
        self.depth -= 1;
        Ok(())
    }
}
