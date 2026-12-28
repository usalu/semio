//! 🪟️ A borrowed range of the original verified Document source.
use super::{OriginalWireSourceIdentity, RetainedWireByteSource};

pub(super) struct SourceWindow<'a, S: RetainedWireByteSource + ?Sized> {
    source: &'a S,
    start: usize,
    end: usize,
}

impl<'a, S: RetainedWireByteSource + ?Sized> SourceWindow<'a, S> {
    pub(super) fn new(source: &'a S, (start, end): (usize, usize)) -> Self {
        Self { source, start, end: end.min(source.original_source_identity().extent) }
    }
}

impl<S: RetainedWireByteSource + ?Sized> RetainedWireByteSource for SourceWindow<'_, S> {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity {
        self.source.original_source_identity()
    }

    fn byte_at(&self, index: usize) -> Option<u8> {
        (self.start <= index && index < self.end).then(|| self.source.byte_at(index)).flatten()
    }

    fn contiguous(&self, start: usize, length: usize) -> Option<&[u8]> {
        if start < self.start || start.checked_add(length)? > self.end { return None; }
        self.source.contiguous(start, length).filter(|bytes| bytes.len() == length)
    }

    fn contiguous_prefix(&self, start: usize, maximum: usize) -> Option<&[u8]> {
        let length = self.end.checked_sub(start)?.min(maximum);
        if start < self.start || length == 0 { return None; }
        self.source.contiguous_prefix(start, length).and_then(|bytes| bytes.get(..bytes.len().min(length))).filter(|bytes| !bytes.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_window_observes_only_the_original_range() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../📖️source/🧪️tests/🔣️.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
            let expected: Vec<u8> = serde_json::from_value(row["expected"].clone()).unwrap();
            let (start, end) = serde_json::from_value(row["range"].clone()).unwrap();
            let window = SourceWindow::new(&bytes, (start, end));
            assert_eq!(window.original_source_identity(), bytes.original_source_identity());
            assert_eq!(window.contiguous(start, end - start), Some(expected.as_slice()));
            assert_eq!(window.contiguous_prefix(start, usize::MAX), (!expected.is_empty()).then_some(expected.as_slice()));
            assert_eq!(window.contiguous(start, usize::MAX), None);
            assert_eq!((0..=bytes.len()).filter_map(|at| window.byte_at(at)).collect::<Vec<_>>(), expected);
        }
    }
}
