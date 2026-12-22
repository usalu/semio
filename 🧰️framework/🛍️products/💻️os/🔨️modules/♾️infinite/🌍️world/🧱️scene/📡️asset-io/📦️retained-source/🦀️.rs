//! 📦️ Shared immutable source ownership and cancellable bounded reads.

use std::sync::Arc;
use std::ops::Range;

#[derive(Clone, Debug)]
pub struct RetainedSource {
    source: Arc<String>,
    range: Range<usize>,
}

impl RetainedSource {
    /// 📥️ Takes the original persisted source without copying its payload.
    pub fn new(source: String, maximum_bytes: usize) -> Result<Self, String> {
        if !source.starts_with("data:") || source.len() > maximum_bytes { return Err(source); }
        let length = source.len();
        Ok(Self { source: Arc::new(source), range: 0..length })
    }

    /// 🪟️ Borrows a data URL range from an existing shared request owner without copying it.
    pub fn from_backing(source: Arc<String>, range: Range<usize>, maximum_bytes: usize) -> Result<Self, Arc<String>> {
        let valid = range.start <= range.end && range.end <= source.len() && range.end - range.start <= maximum_bytes
            && source.get(range.clone()).is_some_and(|text| text.starts_with("data:"));
        if !valid { return Err(source); }
        Ok(Self { source, range })
    }

    /// 📄️ Borrows the exact source bytes.
    pub fn bytes(&self) -> &[u8] { &self.source.as_bytes()[self.range.clone()] }

    /// 🧵️ Creates an independent bounded reader for another consumer.
    pub fn reader(&self, page_bytes: usize) -> Option<SourceReader> {
        (page_bytes > 0).then(|| SourceReader { source: self.clone(), position: 0, page_bytes, cancelled: false })
    }
}

pub struct SourceReader {
    source: RetainedSource,
    position: usize,
    page_bytes: usize,
    cancelled: bool,
}

impl SourceReader {
    /// ⏭️ Borrows the next contiguous page without a payload allocation.
    pub fn next(&mut self) -> Option<&[u8]> {
        let source = self.source.bytes();
        if self.cancelled || self.position == source.len() { return None; }
        let start = self.position;
        self.position = start.saturating_add(self.page_bytes).min(source.len());
        Some(&source[start..self.position])
    }

    /// 🛑️ Cancels this reader without affecting the source or other readers.
    pub fn cancel(&mut self) { self.cancelled = true; }
}

#[cfg(all(test, feature = "testkit"))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
