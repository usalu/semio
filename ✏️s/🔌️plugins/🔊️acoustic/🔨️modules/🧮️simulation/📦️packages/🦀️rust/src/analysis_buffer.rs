//! 🧮️ Fixed-size scratch pages with visible allocation and retirement charges.

use std::mem::size_of;
use std::ops::{Index, IndexMut};

type Page<T, const N: usize> = Box<[T; N]>;

pub(crate) struct AnalysisBuffer<T, const N: usize> {
    maximum: usize,
    len: usize,
    active_pages: usize,
    directory: Box<[Option<Page<T, N>>]>,
}

impl<T: Copy + Default, const N: usize> AnalysisBuffer<T, N> {
    pub(crate) fn new(maximum: usize) -> Self {
        Self { maximum, len: 0, active_pages: 0, directory: Box::default() }
    }

    pub(crate) fn len(&self) -> usize { self.len }

    pub(crate) fn chunk_at(&self, index: usize) -> &[T] {
        assert!(index < self.len);
        let offset = index % N;
        let count = (N - offset).min(self.len - index);
        &self.directory[index / N].as_deref().expect("admitted analysis page")[offset..offset + count]
    }

    pub(crate) fn spare(&self) -> usize { self.maximum.min(self.active_pages * N) - self.len }

    pub(crate) fn clear(&mut self) { self.len = 0; }

    pub(crate) fn next_allocation_bytes(&self) -> usize {
        if self.len == self.maximum || self.spare() > 0 { return 0; }
        if self.directory.is_empty() {
            self.maximum.div_ceil(N) * size_of::<Option<Page<T, N>>>()
        } else {
            size_of::<[T; N]>()
        }
    }

    pub(crate) fn allocate_next(&mut self, capacity: usize) -> usize {
        let bytes = self.next_allocation_bytes();
        if bytes == 0 || bytes > capacity { return 0; }
        if self.directory.is_empty() {
            self.directory = std::iter::repeat_with(|| None).take(self.maximum.div_ceil(N)).collect();
        } else {
            self.directory[self.active_pages] = Some(Box::new([T::default(); N]));
            self.active_pages += 1;
        }
        bytes
    }

    pub(crate) fn push(&mut self, value: T) {
        assert!(self.spare() > 0, "analysis scratch must be admitted");
        let index = self.len;
        self.len += 1;
        self[index] = value;
    }

    pub(crate) fn swap(&mut self, first: usize, second: usize) {
        let value = self[first];
        self[first] = self[second];
        self[second] = value;
    }

    pub(crate) fn next_release_bytes(&self) -> usize {
        if self.active_pages > 0 {
            size_of::<[T; N]>()
        } else {
            self.directory.len() * size_of::<Option<Page<T, N>>>()
        }
    }

    pub(crate) fn release_next(&mut self, maximum: usize) -> usize {
        let bytes = self.next_release_bytes();
        if bytes == 0 || bytes > maximum { return 0; }
        if self.active_pages > 0 {
            self.active_pages -= 1;
            self.directory[self.active_pages] = None;
            self.len = self.len.min(self.active_pages * N);
        } else {
            self.directory = Box::default();
        }
        bytes
    }
}

impl<T, const N: usize> Index<usize> for AnalysisBuffer<T, N> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        assert!(index < self.len);
        &self.directory[index / N].as_deref().expect("admitted analysis page")[index % N]
    }
}

impl<T, const N: usize> IndexMut<usize> for AnalysisBuffer<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        assert!(index < self.len);
        &mut self.directory[index / N].as_deref_mut().expect("admitted analysis page")[index % N]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_and_retirement_are_independent_exact_steps() {
        let mut pages = AnalysisBuffer::<u64, 4>::new(6);
        let metadata = 2 * size_of::<Option<Box<[u64; 4]>>>();
        assert_eq!(pages.next_allocation_bytes(), metadata);
        assert_eq!(pages.allocate_next(metadata - 1), 0);
        assert_eq!(pages.allocate_next(metadata), metadata);
        assert_eq!(pages.spare(), 0);
        assert_eq!(pages.allocate_next(32), 32);
        for value in 0..4 { pages.push(value); }
        assert_eq!(pages.allocate_next(32), 32);
        pages.push(4);
        pages.push(5);
        pages.swap(0, 5);
        assert_eq!((pages[0], pages[5]), (5, 0));
        assert_eq!(pages.next_allocation_bytes(), 0);
        pages.clear();
        assert_eq!(pages.spare(), 6);
        pages.push(9);
        assert_eq!(pages[0], 9);
        assert_eq!(pages.release_next(31), 0);
        assert_eq!(pages.release_next(32), 32);
        assert_eq!(pages.release_next(32), 32);
        assert_eq!(pages.release_next(metadata), metadata);
        assert_eq!(pages.next_release_bytes(), 0);
        assert_eq!(pages.len(), 0);
    }
}
