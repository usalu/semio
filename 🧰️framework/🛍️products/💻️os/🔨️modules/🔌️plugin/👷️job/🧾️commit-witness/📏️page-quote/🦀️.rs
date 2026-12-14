//! 📏️ Bounded canonical JSON fragment quotes for the operation witness page.

/// 🧮️ The largest schema-valid fragment fitting the caller’s remaining page and work budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FragmentQuote { pub bytes: usize, pub encoded_bytes: usize }

fn digits(mut value: u64) -> usize {
    let mut count = 1;
    while value >= 10 { value /= 10; count += 1; }
    count
}

/// 💳️ Distinguishes paid source inspection from bytes admitted to the current page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FragmentQuoteAdvance { pub accepted: usize, pub examined: usize }

/// 🪜️ Keeps one page boundary stable across separately funded input turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FragmentQuoteCursor { encoded: usize, bytes: usize, limit: usize, full: bool }

impl FragmentQuoteCursor {
    /// 🌱️ Freezes the birth identity, fragment ordinal and available page size.
    pub fn new(operation: u64, generation: u64, index: u8, page_bytes: usize) -> Self {
        let overhead = concat!(r#"{"version":1,"kind":"fragment","operationId":""#, r#"","generation":""#, r#"","index":"#, r#","bytes":[]}"#).len();
        Self { encoded: overhead + digits(operation) + digits(generation) + digits(index.into()), bytes: 0, limit: page_bytes.min(4096), full: false }
    }
    /// 🧱️ Examines at most the funded octet count and returns accepted source octets.
    pub fn advance(&mut self, source: impl IntoIterator<Item = u8>, work_bytes: usize) -> FragmentQuoteAdvance {
        let before = self.bytes;
        let mut examined = 0;
        if self.full { return FragmentQuoteAdvance::default(); }
        for value in source.into_iter().take(work_bytes) {
            examined += 1;
            let addition = digits(value.into()) + usize::from(self.bytes != 0);
            if self.bytes == 4000 || self.encoded + addition > self.limit { self.full = true; break; }
            self.bytes += 1;
            self.encoded += addition;
        }
        if self.bytes == 4000 { self.full = true; }
        FragmentQuoteAdvance { accepted: self.bytes - before, examined }
    }
    /// 🪟️ A nonempty partial quote can be frozen only at source exhaustion or a full page.
    pub fn quote(&self) -> Option<FragmentQuote> { (self.bytes != 0).then_some(FragmentQuote { bytes: self.bytes, encoded_bytes: self.encoded }) }
    /// 🏁️ Reports that no further source octet can enter this page.
    pub fn is_full(&self) -> bool { self.full }
}

/// 📐️ Quotes canonical JSON without allocating or inspecting more than the paid octet budget.
pub fn quote_fragment(operation: u64, generation: u64, index: u8, source: impl IntoIterator<Item = u8>, page_bytes: usize, work_bytes: usize) -> Option<FragmentQuote> {
    let mut cursor = FragmentQuoteCursor::new(operation, generation, index, page_bytes);
    cursor.advance(source, work_bytes);
    cursor.quote()
}

/// 🏁️ Bounds the canonical terminal body before funding a page.
pub fn quote_terminal(operation: u64, generation: u64, fragments: u16, total_bytes: usize, committed_count: u64, outcome: &str, coverage: &str, page_bytes: usize) -> Option<usize> {
    if fragments > 256 || total_bytes > 1_024_000 || !matches!(outcome, "complete" | "fault" | "cancelled") || !matches!(coverage, "complete" | "unavailable") { return None; }
    let overhead = concat!(r#"{"version":1,"kind":"terminal","operationId":""#, r#"","generation":""#, r#"","fragments":"#, r#","totalBytes":"#, r#","committedCount":"#, r#","outcome":""#, r#"","coverage":""#, r#"","sha256":""#, r#""}"#).len();
    let bytes = overhead + digits(operation) + digits(generation) + digits(fragments.into()) + digits(total_bytes as u64) + digits(committed_count) + outcome.len() + coverage.len() + 64;
    (bytes <= page_bytes.min(4096)).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_quote_obeys_neutral_fixture_and_work_bound() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let bytes: Vec<u8> = if let Some(array) = case["bytes"].as_array() { array.iter().map(|value| value.as_u64().unwrap() as u8).collect() } else { vec![case["bytes"]["repeat"].as_u64().unwrap() as u8; case["bytes"]["count"].as_u64().unwrap() as usize] };
            let quote = quote_fragment(case["operationId"].as_str().unwrap().parse().unwrap(), case["generation"].as_str().unwrap().parse().unwrap(), case["index"].as_u64().unwrap() as u8, bytes.iter().copied(), case["limit"].as_u64().unwrap() as usize, 4000);
            assert_eq!(quote.map_or(0, |value| value.bytes), case["accepted"].as_u64().unwrap() as usize);
            assert_eq!(quote.map_or(0, |value| value.encoded_bytes), case["encodedBytes"].as_u64().unwrap() as usize);
        }
        assert_eq!(quote_fragment(0, 0, 0, [1, 2, 3], 4096, 2).unwrap().bytes, 2);
        assert!(quote_fragment(0, 0, 0, [1], 4096, 0).is_none());
        for case in fixture["terminals"].as_array().unwrap() {
            assert_eq!(quote_terminal(case["operationId"].as_str().unwrap().parse().unwrap(), case["generation"].as_str().unwrap().parse().unwrap(), case["fragments"].as_u64().unwrap() as u16, case["totalBytes"].as_u64().unwrap() as usize, case["committedCount"].as_u64().unwrap(), case["outcome"].as_str().unwrap(), case["coverage"].as_str().unwrap(), 4096), Some(case["encodedBytes"].as_u64().unwrap() as usize));
        }
        let mut cursor = FragmentQuoteCursor::new(0, 0, 0, 4096);
        assert_eq!(cursor.advance([1, 2, 3], 2), FragmentQuoteAdvance { accepted: 2, examined: 2 });
        assert!(!cursor.is_full());
        assert_eq!(cursor.advance([3], 1), FragmentQuoteAdvance { accepted: 1, examined: 1 });
        assert_eq!(cursor.quote(), quote_fragment(0, 0, 0, [1, 2, 3], 4096, 3));
    }
}

#[path="🗺️plan.rs"]
pub mod plan;
