//! 🔑️ Bounded, allocation-free canonical tree path comparison over borrowed text chunks.

/// 📃️ One immutable UTF-8 identity as consecutive valid UTF-8 chunks.
pub trait ChunkText { fn chunk(&self, index: usize) -> Option<&str>; }

/// 🚦️ `Invalid` refuses an ambiguous or oversized candidate; no partial match is authoritative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchStep { Pending, Equal, Different, Invalid }

/// 🔍️ Compares section ␟ ancestors ␟ row ID without materializing a path.
pub struct PathMatcher<'a, T: ChunkText + ?Sized> {
    section: &'a str,
    ancestors: &'a [&'a T],
    row: &'a T,
    expected: &'a [u8],
    part: usize,
    chunk: usize,
    offset: usize,
    expected_at: usize,
    separator: Option<usize>,
    sentinel: u8,
    segment_bytes: usize,
    codepoints: usize,
    max_codepoints: usize,
    terminal: Option<MatchStep>,
}

impl<'a, T: ChunkText + ?Sized> PathMatcher<'a, T> {
    /// 🎟️ Rejects an empty or byte-oversized external path before retaining the comparison.
    pub fn new(section: &'a str, ancestors: &'a [&'a T], row: &'a T, expected: &'a str, max_bytes: usize, max_codepoints: usize) -> Self {
        let invalid = section.is_empty() || expected.is_empty() || expected.len() > max_bytes || max_codepoints == 0;
        Self { section, ancestors, row, expected: expected.as_bytes(), part: 0, chunk: 0, offset: 0, expected_at: 0, separator: None, sentinel: 0, segment_bytes: 0, codepoints: 0, max_codepoints, terminal: invalid.then_some(MatchStep::Invalid) }
    }

    /// ⏭️ Each byte or chunk/segment boundary spends one unit; zero work never advances.
    pub fn advance(&mut self, work: usize) -> MatchStep {
        if let Some(terminal) = self.terminal { return terminal; }
        let mut spent = 0;
        while spent < work {
            spent += 1;
            if let Some(index) = self.separator {
                let bytes = "␟".as_bytes();
                let value = bytes[index];
                if !self.accept_byte(value, false) { return self.terminal.unwrap(); }
                self.separator = if index + 1 == bytes.len() { None } else { Some(index + 1) };
                continue;
            }
            let text = if self.part == 0 {
                (self.chunk == 0).then_some(self.section)
            } else if self.part <= self.ancestors.len() {
                self.ancestors[self.part - 1].chunk(self.chunk)
            } else {
                self.row.chunk(self.chunk)
            };
            let Some(text) = text else {
                if self.segment_bytes == 0 { self.terminal = Some(MatchStep::Invalid); return MatchStep::Invalid; }
                if self.part == self.ancestors.len() + 1 {
                    let result = if self.expected_at == self.expected.len() { MatchStep::Equal } else { MatchStep::Different };
                    self.terminal = Some(result); return result;
                }
                self.part += 1; self.chunk = 0; self.offset = 0; self.sentinel = 0; self.segment_bytes = 0; self.separator = Some(0);
                continue;
            };
            if self.offset == text.len() {
                let Some(next) = self.chunk.checked_add(1) else { self.terminal = Some(MatchStep::Invalid); return MatchStep::Invalid };
                self.chunk = next; self.offset = 0; continue;
            }
            let value = text.as_bytes()[self.offset];
            self.offset += 1;
            if !self.accept_byte(value, true) { return self.terminal.unwrap(); }
        }
        MatchStep::Pending
    }

    fn accept_byte(&mut self, value: u8, segment: bool) -> bool {
        if segment {
            let Some(next) = self.segment_bytes.checked_add(1) else { self.terminal = Some(MatchStep::Invalid); return false };
            self.segment_bytes = next;
            if value < 0x20 || value == 0x7f { self.terminal = Some(MatchStep::Invalid); return false; }
            self.sentinel = match (self.sentinel, value) { (_, 0xe2) => 1, (1, 0x90) => 2, (2, 0x9f) => 3, _ => 0 };
            if self.sentinel == 3 { self.terminal = Some(MatchStep::Invalid); return false; }
        }
        if value & 0xc0 != 0x80 {
            let Some(next) = self.codepoints.checked_add(1) else { self.terminal = Some(MatchStep::Invalid); return false };
            self.codepoints = next;
        }
        if self.codepoints > self.max_codepoints { self.terminal = Some(MatchStep::Invalid); return false; }
        if self.expected.get(self.expected_at).copied() != Some(value) { self.terminal = Some(MatchStep::Different); return false; }
        self.expected_at += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Pieces<'a>(&'a [&'a str]);
    impl ChunkText for Pieces<'_> { fn chunk(&self, index: usize) -> Option<&str> { self.0.get(index).copied() } }
    fn run(ancestors: &[&Pieces<'_>], row: &Pieces<'_>, expected: &str, grant: usize) -> MatchStep {
        let mut matcher = PathMatcher::new("drawing-play-layers", ancestors, row, expected, 1024, 256);
        assert_eq!(matcher.advance(0), MatchStep::Pending);
        for _ in 0..1000 { let step = matcher.advance(grant); if step != MatchStep::Pending { return step; } }
        panic!("matcher did not terminate")
    }
    #[test]
    fn segmented_unicode_paths_match_only_the_exact_branch() {
        let parent = Pieces(&["g", "α"]); let child = Pieces(&["𝄞", "tail"]);
        for grant in [1, 2, 7, 1024] {
            assert_eq!(run(&[&parent], &child, "drawing-play-layers␟gα␟𝄞tail", grant), MatchStep::Equal);
            assert_eq!(run(&[&parent], &child, "drawing-play-layers␟other␟𝄞tail", grant), MatchStep::Different);
            assert_eq!(run(&[&parent], &child, "drawing-play-layers␟gα␟𝄞tail-extra", grant), MatchStep::Different);
        }
    }
    #[test]
    fn ambiguous_control_and_oversized_paths_fail_closed() {
        let bad = Pieces(&["g", "␟", "tail"]); let end = Pieces(&["x"]);
        assert_eq!(run(&[&bad], &end, "drawing-play-layers␟g␟tail␟x", 1), MatchStep::Invalid);
        let bad = Pieces(&["a\nb"]);
        assert_eq!(run(&[], &bad, "drawing-play-layers␟a\nb", 2), MatchStep::Invalid);
        let mut oversized = PathMatcher::new("drawing-play-layers", &[], &end, "drawing-play-layers␟x", 3, 256);
        assert_eq!(oversized.advance(1), MatchStep::Invalid);
        let empty = Pieces(&["", ""]);
        assert_eq!(run(&[], &empty, "drawing-play-layers␟", 1), MatchStep::Invalid);
        let long = "é".repeat(240);
        let pieces = Pieces(&[&long]);
        let expected = format!("drawing-play-layers␟{long}");
        assert_eq!(run(&[], &pieces, &expected, 7), MatchStep::Invalid);
    }
}
