//! 📚️ Face-aligned preview value ownership.

/// 📚️ Immutable face-aligned preview values in logical order.
#[derive(Clone, Debug)]
pub struct PreviewValues<T> { chunks: Vec<Vec<T>>, len: usize }

impl<T: PartialEq> PartialEq for PreviewValues<T> {
    fn eq(&self, other: &Self) -> bool { self.len == other.len && self.iter().eq(other.iter()) }
}

impl<T> Default for PreviewValues<T> {
    fn default() -> Self { Self { chunks: Vec::new(), len: 0 } }
}

impl<T> PreviewValues<T> {
    /// 📏️ Number of values across all faces.
    pub fn len(&self) -> usize { self.len }
    /// 🪶️ Whether the preview has no values.
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// 🔎️ Borrows one value by logical index.
    pub fn get(&self, mut index: usize) -> Option<&T> {
        for chunk in &self.chunks {
            if index < chunk.len() { return chunk.get(index); }
            index -= chunk.len();
        }
        None
    }
    /// 🔁️ Visits all values in face and element order.
    pub fn iter(&self) -> impl Iterator<Item = &T> { self.chunks.iter().flat_map(|chunk| chunk.iter()) }
    pub(super) fn push_chunk(&mut self, chunk: Vec<T>) { self.len += chunk.len(); self.chunks.push(chunk); }
}

impl<T> std::ops::Index<usize> for PreviewValues<T> {
    type Output = T;
    fn index(&self, index: usize) -> &T { self.get(index).expect("preview index out of bounds") }
}

