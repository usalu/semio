//! 🧱️ Growable per-node storage in fixed pages, which allocates only what a caller grants and reports every byte.

/// 📄️ Entries of one page.
pub const PAGE: usize = 256;
const FIRST_DIRECTORY: usize = 8;

/// 📚️ A table of `T` in pages of [`PAGE`] entries. Only [`Self::grow`] allocates and only [`Self::release`] frees.
#[derive(Debug, Default)]
pub struct PagedNodes<T: Copy + Default> {
    pages: Vec<Box<[T]>>,
    len: usize,
}

impl<T: Copy + Default> PagedNodes<T> {
    pub fn new() -> Self {
        Self { pages: Vec::new(), len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.pages.len() * PAGE
    }

    /// 🧮️ Heap bytes currently held: the pages and the page directory.
    pub fn allocated_bytes(&self) -> usize {
        self.pages.len() * PAGE * size_of::<T>() + self.pages.capacity() * size_of::<Box<[T]>>()
    }

    fn directory_growth(&self) -> usize {
        if self.pages.len() < self.pages.capacity() { 0 } else { (self.pages.capacity() * 2).max(FIRST_DIRECTORY) }
    }

    /// 📏️ The exact bytes the next [`Self::grow`] allocates.
    pub fn next_growth_bytes(&self) -> usize {
        PAGE * size_of::<T>() + self.directory_growth() * size_of::<Box<[T]>>()
    }

    /// ➕️ Adds one page if `granted` bytes cover it and returns the bytes allocated, else the bytes it needs.
    pub fn grow(&mut self, granted: usize) -> Result<usize, usize> {
        let needed = self.next_growth_bytes();
        if granted < needed {
            return Err(needed);
        }
        let directory = self.directory_growth();
        if directory > 0 {
            self.pages.reserve_exact(directory - self.pages.len());
        }
        self.pages.push(vec![T::default(); PAGE].into_boxed_slice());
        Ok(needed)
    }

    /// 📥️ Appends without allocating; the value comes back when every page is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == self.capacity() {
            return Err(value);
        }
        self.pages[self.len / PAGE][self.len % PAGE] = value;
        self.len += 1;
        Ok(())
    }

    pub fn get(&self, at: usize) -> Option<&T> {
        (at < self.len).then(|| &self.pages[at / PAGE][at % PAGE])
    }

    pub fn get_mut(&mut self, at: usize) -> Option<&mut T> {
        (at < self.len).then(|| &mut self.pages[at / PAGE][at % PAGE])
    }

    /// 🧹️ Frees the last page, then the directory, if `granted` covers it; returns the bytes freed, else the bytes it
    /// needs. Zero means nothing is left.
    pub fn release(&mut self, granted: usize) -> Result<usize, usize> {
        let needed = if self.pages.is_empty() { self.pages.capacity() * size_of::<Box<[T]>>() } else { PAGE * size_of::<T>() };
        if granted < needed {
            return Err(needed);
        }
        if self.pages.pop().is_some() {
            self.len = self.len.min(self.capacity());
        } else {
            self.pages = Vec::new();
        }
        Ok(needed)
    }
}

/// 🔲️ A growable bit set on [`PagedNodes`] words; bits outside the capacity read as unset.
#[derive(Debug, Default)]
pub struct PagedBits {
    words: PagedNodes<u64>,
}

impl PagedBits {
    pub fn new() -> Self {
        Self { words: PagedNodes::new() }
    }

    pub fn capacity(&self) -> usize {
        self.words.capacity() * 64
    }

    pub fn allocated_bytes(&self) -> usize {
        self.words.allocated_bytes()
    }

    /// ➕️ Adds one page of unset bits under the same contract as [`PagedNodes::grow`].
    pub fn grow(&mut self, granted: usize) -> Result<usize, usize> {
        let allocated = self.words.grow(granted)?;
        while self.words.push(0).is_ok() {}
        Ok(allocated)
    }

    pub fn release(&mut self, granted: usize) -> Result<usize, usize> {
        self.words.release(granted)
    }

    pub fn contains(&self, at: usize) -> bool {
        self.words.get(at / 64).is_some_and(|word| word >> (at % 64) & 1 == 1)
    }

    /// ✅️ Sets bit `at`; `false` when it lies beyond the capacity.
    pub fn insert(&mut self, at: usize) -> bool {
        self.words.get_mut(at / 64).map(|word| *word |= 1 << (at % 64)).is_some()
    }

    pub fn remove(&mut self, at: usize) {
        if let Some(word) = self.words.get_mut(at / 64) {
            *word &= !(1 << (at % 64));
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
