//! 🧱 One ticket-local, separately admitted AVL path chunk.
//! The chunk contains only integers and booleans, for which the all-zero representation is valid.
//! The raw allocation uses the chunk layout and the global allocator that later frees its Box.
use std::alloc::{alloc_zeroed, Layout};
use std::mem::size_of;

const PATH_CHUNK_ITEMS: usize = 16;

/// 🧭 One node and chosen branch from an AVL path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct PathStep { pub node: usize, pub right: bool }

#[repr(C)]
struct PathChunk { entries: [PathStep; PATH_CHUNK_ITEMS], len: usize }

/// 🎟️ Local currencies for a single physical chunk turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkGrant { pub work: usize, pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize }

/// 🧾 Reports the local work, fixed header copy quote and requested allocator bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkReceipt { pub work: usize, pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub attempted_capacity_bytes: usize }

/// 🚦 Distinguishes lack of admission, allocation refusal and lifecycle results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkStep { Denied, AllocatorRefused(ChunkReceipt), Progress(ChunkReceipt), Full, Empty, Closed, Invalid }

/// 🧳 Owns at most one independently allocated AVL path chunk.
#[derive(Default)]
pub struct PathChunkOwner { page: Option<Box<PathChunk>>, closing: bool }

impl PathChunkOwner {
    /// 📏 Quotes the exact requested allocation and fixed owner-header transfer.
    pub fn birth_quote() -> ChunkReceipt {
        ChunkReceipt { work: 1, copy_bytes: size_of::<Option<Box<PathChunk>>>(), capacity_bytes: Layout::new::<PathChunk>().size(), release_bytes: 0, attempted_capacity_bytes: Layout::new::<PathChunk>().size() }
    }

    /// 🌱 Allocates and initializes one zero-valid path chunk after its whole quote is admitted.
    pub fn birth(&mut self, grant: ChunkGrant) -> ChunkStep {
        if self.closing { return ChunkStep::Closed; }
        if self.page.is_some() { return ChunkStep::Invalid; }
        let quote = Self::birth_quote();
        if grant.work < quote.work || grant.copy_bytes < quote.copy_bytes || grant.capacity_bytes < quote.capacity_bytes { return ChunkStep::Denied; }
        let pointer = unsafe { alloc_zeroed(Layout::new::<PathChunk>()).cast::<PathChunk>() };
        if pointer.is_null() {
            return ChunkStep::AllocatorRefused(ChunkReceipt { work: 1, attempted_capacity_bytes: quote.capacity_bytes, ..Default::default() });
        }
        self.page = Some(unsafe { Box::from_raw(pointer) });
        ChunkStep::Progress(quote)
    }

    /// 📏 Quotes a single initialized path-entry insertion or extraction.
    pub fn entry_quote() -> ChunkReceipt {
        ChunkReceipt { work: 1, copy_bytes: 2 * size_of::<PathStep>() + size_of::<usize>(), ..Default::default() }
    }

    /// ➕ Copies one node index and direction into the current chunk.
    pub fn push(&mut self, step: PathStep, grant: ChunkGrant) -> ChunkStep {
        if self.closing { return ChunkStep::Closed; }
        let Some(page) = self.page.as_mut() else { return ChunkStep::Empty };
        if page.len == PATH_CHUNK_ITEMS { return ChunkStep::Full; }
        let quote = Self::entry_quote();
        if grant.work < quote.work || grant.copy_bytes < quote.copy_bytes { return ChunkStep::Denied; }
        page.entries[page.len] = step;
        page.len += 1;
        ChunkStep::Progress(quote)
    }

    /// ➖ Transfers one node index and direction from the current chunk.
    pub fn pop(&mut self, grant: ChunkGrant) -> (ChunkStep, Option<PathStep>) {
        if self.closing { return (ChunkStep::Closed, None); }
        let Some(page) = self.page.as_mut() else { return (ChunkStep::Empty, None) };
        if page.len == 0 { return (ChunkStep::Empty, None); }
        let quote = Self::entry_quote();
        if grant.work < quote.work || grant.copy_bytes < quote.copy_bytes { return (ChunkStep::Denied, None); }
        page.len -= 1;
        (ChunkStep::Progress(quote), Some(page.entries[page.len]))
    }

    /// 🛑 Forbids further path changes after a funded cancellation transition.
    pub fn begin_close(&mut self, grant: ChunkGrant) -> ChunkStep {
        if self.closing { return ChunkStep::Closed; }
        let quote = ChunkReceipt { work: 1, copy_bytes: size_of::<bool>(), ..Default::default() };
        if grant.work < quote.work || grant.copy_bytes < quote.copy_bytes { return ChunkStep::Denied; }
        self.closing = true;
        ChunkStep::Progress(quote)
    }

    /// 📏 Quotes release of the actual retained page allocation.
    pub fn close_quote(&self) -> Option<ChunkReceipt> {
        (self.closing && self.page.is_some()).then_some(ChunkReceipt { work: 1, copy_bytes: size_of::<Option<Box<PathChunk>>>(), release_bytes: Layout::new::<PathChunk>().size(), ..Default::default() })
    }

    /// ♻ Releases the one page only when the original full quote is admitted.
    pub fn close_step(&mut self, grant: ChunkGrant) -> ChunkStep {
        if !self.closing { return ChunkStep::Invalid; }
        let Some(quote) = self.close_quote() else { return ChunkStep::Empty };
        if grant.work < quote.work || grant.copy_bytes < quote.copy_bytes || grant.release_bytes < quote.release_bytes { return ChunkStep::Denied; }
        self.page = None;
        ChunkStep::Progress(quote)
    }

    /// ✅ Reports logical completion of explicit chunk retirement.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.page.is_none() }

    /// 🔎 Reports the currently retained entry count without moving the owner.
    pub fn len(&self) -> usize { self.page.as_ref().map_or(0, |page| page.len) }
}
