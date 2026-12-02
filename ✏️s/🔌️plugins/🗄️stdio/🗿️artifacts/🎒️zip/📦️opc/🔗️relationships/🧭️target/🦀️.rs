//! 🧭️ Resolves OPC relationship targets in bounded turns using caller-owned output.

#[derive(Clone, Copy, Debug, Default)]
enum Phase {
    #[default]
    Start,
    Absolute,
    FindOwnerDirectory,
    Scan,
    Separator,
    Copy,
    Complete,
}

/// 🪧️ Retains byte positions while resolving a target against its owner directory.
#[derive(Clone, Copy, Debug, Default)]
pub struct RelationshipTargetCursor {
    phase: Phase,
    offset: usize,
    segment_end: usize,
    parents: usize,
    written: usize,
    in_owner: bool,
}

impl RelationshipTargetCursor {
    /// 📏️ Bounds the output capacity needed for a pair of immutable inputs.
    pub fn required_capacity(owner: &[u8], target: &str) -> usize {
        if target.starts_with('/') { target.len() - 1 } else { owner.len() + target.len() }
    }

    /// ↪️ Advances up to the supplied grant over the same inputs and output storage.
    /// Returns true once the final bytes are available at the end of the output slice.
    pub fn advance(&mut self, owner: &[u8], target: &str, output: &mut [u8], grant: &mut usize) -> bool {
        assert!(output.len() >= Self::required_capacity(owner, target));
        while *grant > 0 && !matches!(self.phase, Phase::Complete) {
            *grant -= 1;
            let source = if self.in_owner { owner } else { target.as_bytes() };
            match self.phase {
                Phase::Start => {
                    self.offset = target.len();
                    self.segment_end = self.offset;
                    self.phase = if target.starts_with('/') { Phase::Absolute } else { Phase::Scan };
                }
                Phase::Absolute => {
                    if self.offset == 1 { self.phase = Phase::Complete; continue; }
                    self.offset -= 1;
                    self.write(output, source[self.offset]);
                }
                Phase::FindOwnerDirectory => {
                    if self.offset == 0 { self.phase = Phase::Complete; continue; }
                    self.offset -= 1;
                    if source[self.offset] == b'/' {
                        self.segment_end = self.offset;
                        self.phase = Phase::Scan;
                    }
                }
                Phase::Scan => {
                    if self.offset > 0 && source[self.offset - 1] != b'/' {
                        self.offset -= 1;
                        continue;
                    }
                    match &source[self.offset..self.segment_end] {
                        [] | [b'.'] => self.previous_segment(owner.len()),
                        [b'.', b'.'] => {
                            self.parents += 1;
                            self.previous_segment(owner.len());
                        }
                        _ if self.parents > 0 => {
                            self.parents -= 1;
                            self.previous_segment(owner.len());
                        }
                        _ if self.written > 0 => self.phase = Phase::Separator,
                        _ => self.phase = Phase::Copy,
                    }
                }
                Phase::Separator => {
                    self.write(output, b'/');
                    self.phase = Phase::Copy;
                }
                Phase::Copy => {
                    if self.segment_end == self.offset { self.previous_segment(owner.len()); continue; }
                    self.segment_end -= 1;
                    self.write(output, source[self.segment_end]);
                }
                Phase::Complete => break,
            }
        }
        matches!(self.phase, Phase::Complete)
    }

    /// 📍️ Locates the complete UTF-8 bytes within the supplied output buffer.
    pub fn result_range(&self, capacity: usize) -> Option<std::ops::Range<usize>> {
        if !matches!(self.phase, Phase::Complete) { return None; }
        Some(capacity.checked_sub(self.written)?..capacity)
    }

    fn write(&mut self, output: &mut [u8], byte: u8) {
        self.written += 1;
        output[output.len() - self.written] = byte;
    }

    fn previous_segment(&mut self, owner_len: usize) {
        if self.offset > 0 {
            self.offset -= 1;
            self.segment_end = self.offset;
            self.phase = Phase::Scan;
        } else if self.in_owner {
            self.phase = Phase::Complete;
        } else {
            self.in_owner = true;
            self.offset = owner_len;
            self.phase = Phase::FindOwnerDirectory;
        }
    }
}

/// 🔗️ Resolves a relationship target against its source part's directory.
pub fn resolve_relationship_target(owner: &str, target: &str) -> String {
    let owner = owner.as_bytes();
    let mut output = vec![0; RelationshipTargetCursor::required_capacity(owner, target)];
    let mut cursor = RelationshipTargetCursor::default();
    loop {
        let mut grant = usize::MAX;
        if cursor.advance(owner, target, &mut output, &mut grant) { break; }
    }
    let range = cursor.result_range(output.len()).expect("complete relationship target");
    let len = range.len();
    output.copy_within(range, 0);
    output.truncate(len);
    String::from_utf8(output).expect("relationship target must preserve UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_grants_resume_with_the_same_path() {
        let cases = [
            ("", "xl/workbook.xml", "xl/workbook.xml"),
            ("xl/workbook.xml", "worksheets/sheet.xml", "xl/worksheets/sheet.xml"),
            ("xl/workbook.xml", "../other/./x", "other/x"),
            ("xl/workbook.xml", "/xl/../x", "xl/../x"),
            ("xl/workbook.xml", "//a", "/a"),
            ("", "../../a", "a"),
            ("xl/workbook.xml", "", "xl"),
            ("xl/ü.xml", "./表/../甲.xml", "xl/甲.xml"),
            ("a/../b/c.xml", "../../x/./y", "x/y"),
            ("x", "/", ""),
        ];
        for (owner, target, expected) in cases {
            assert_eq!(resolve_relationship_target(owner, target), expected);
            let owner = owner.as_bytes();
            let mut cursor = RelationshipTargetCursor::default();
            let mut bytes = vec![0; RelationshipTargetCursor::required_capacity(owner, target)];
            let mut no_grant = 0;
            assert!(!cursor.advance(owner, target, &mut bytes, &mut no_grant));
            let complete = (0..=(owner.len() + target.len()) * 4 + 8).any(|_| {
                let mut continued = cursor;
                let mut grant = 1;
                let done = continued.advance(owner, target, &mut bytes, &mut grant);
                assert_eq!(grant, 0);
                cursor = continued;
                done
            });
            assert!(complete);
            let mut unused = 1;
            assert!(cursor.advance(owner, target, &mut bytes, &mut unused));
            assert_eq!(unused, 1);
            assert_eq!(&bytes[cursor.result_range(bytes.len()).unwrap()], expected.as_bytes());
        }
    }
}
