//! 📄️ Image-sized arrays held in pages of at most one mebibyte, so that no single allocation or release grows with the image. Pages are born one at a
//! time (by [`Pages::grow`] or [`Pages::push`]) and leave one at a time (by [`Pages::pop_front`]); twin of `🟦️.ts`.
//! These are private mutable working arrays; shared, funded and immutable data stays in the value module's paged lists.

pub const PAGE_BYTES: usize = 1 << 20;

/// 📚️ A paged array of plain samples whose size is a power of two.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pages<T> {
    pages: Vec<Vec<T>>,
    len: usize,
    gone: usize,
}

impl<T: Copy + Default> Pages<T> {
    /// 📏️ Samples of one full page.
    pub const ITEMS: usize = PAGE_BYTES / std::mem::size_of::<T>();
    const SHIFT: u32 = Self::ITEMS.trailing_zeros();
    const MASK: usize = Self::ITEMS - 1;

    /// 🌱️ `len` samples of the default value, without any page yet: [`Pages::grow`] births them.
    pub fn zeroed(len: usize) -> Self {
        Self { pages: Vec::with_capacity(len.div_ceil(Self::ITEMS)), len, gone: 0 }
    }

    /// 🌿️ An empty array that grows by [`Pages::push`].
    pub fn new() -> Self {
        Self::zeroed(0)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn backed(&self) -> usize {
        (self.gone + self.pages.len()) * Self::ITEMS
    }

    /// 🎟️ Bytes the next [`Pages::grow`] allocates; zero once every sample has its page.
    pub fn demand(&self) -> usize {
        self.len.saturating_sub(self.backed()).min(Self::ITEMS) * std::mem::size_of::<T>()
    }

    /// ➕️ Births the next page of a [`Pages::zeroed`] array and reports whether every sample has one.
    pub fn grow(&mut self) -> bool {
        let missing = self.len.saturating_sub(self.backed()).min(Self::ITEMS);
        if missing != 0 {
            self.pages.push(vec![T::default(); missing]);
        }
        self.backed() >= self.len
    }

    /// ➕️ Appends one sample, allocating a whole page when the last one is full.
    pub fn push(&mut self, value: T) {
        if self.len == self.backed() {
            self.pages.push(Vec::with_capacity(Self::ITEMS));
        }
        if let Some(page) = self.pages.last_mut() {
            page.push(value);
            self.len += 1;
        }
    }

    #[inline]
    pub fn get(&self, at: usize) -> T {
        self.pages[(at >> Self::SHIFT) - self.gone][at & Self::MASK]
    }

    #[inline]
    pub fn set(&mut self, at: usize, value: T) {
        self.pages[(at >> Self::SHIFT) - self.gone][at & Self::MASK] = value;
    }

    /// 🧵️ The samples from `at` to the end of its page.
    #[inline]
    pub fn run(&self, at: usize) -> &[T] {
        &self.pages[(at >> Self::SHIFT) - self.gone][at & Self::MASK..]
    }

    /// 📖️ Copies the samples from `from` into `into`; positions before the array read as the default value.
    pub fn read(&self, from: isize, into: &mut [T]) {
        let skipped = usize::try_from(-from).unwrap_or(0).min(into.len());
        into[..skipped].fill(T::default());
        let mut at = usize::try_from(from).unwrap_or(0);
        let mut done = skipped;
        while done < into.len() && at < self.len {
            let run = self.run(at);
            let count = run.len().min(into.len() - done);
            into[done..done + count].copy_from_slice(&run[..count]);
            done += count;
            at += count;
        }
        into[done..].fill(T::default());
    }

    /// 🔢️ Pages still held.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// ⚖️ Bytes allocated for the pages still held.
    pub fn held_bytes(&self) -> usize {
        self.pages.iter().map(|page| page.capacity() * std::mem::size_of::<T>()).sum()
    }

    /// 📤️ Takes the first page still held; its samples can no longer be addressed.
    pub fn pop_front(&mut self) -> Option<Vec<T>> {
        (!self.pages.is_empty()).then(|| {
            self.gone += 1;
            self.pages.remove(0)
        })
    }

    /// 🧺️ Moves every held page into `trash` without releasing any of them.
    pub fn discard(&mut self, trash: &mut Vec<Vec<T>>) {
        trash.append(&mut self.pages);
        self.len = 0;
        self.gone = 0;
    }

    /// 🧷️ All held samples in one vector, for callers outside a bounded turn.
    pub fn to_vec(&self) -> Vec<T> {
        self.pages.concat()
    }
}

impl<T: Copy + Default> From<&[T]> for Pages<T> {
    fn from(values: &[T]) -> Self {
        let mut pages = Self::new();
        for &value in values {
            pages.push(value);
        }
        pages
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
