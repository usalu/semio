//! 📐 Paid semantic comparison of an authored hyperlink rectangle.

use crate::WorksheetAttributeCursor;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 The outcome of comparing one source rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkAreaResult { Missing, Invalid, Ambiguous, Different, Equal }

/// 📐 Parses and compares the unique authored reference one byte per work unit.
#[derive(Default)]
pub struct HyperlinkAreaCursor {
    attribute: WorksheetAttributeCursor,
    duplicate: Option<WorksheetAttributeCursor>,
    ancestors: [usize; 3],
    expected: ((u32, u32), (u32, u32)),
    first: Option<(u32, u32)>,
    row: u32,
    column: u32,
    length: usize,
    offset: usize,
    letters: bool,
    digits: bool,
    phase: u8,
    result: Option<HyperlinkAreaResult>,
}

impl HyperlinkAreaCursor {
    fn point(&self) -> Option<(u32, u32)> {
        (self.letters && self.digits && self.row > 0 && self.column > 0 && self.row <= 1_048_576 && self.column <= 16_384)
            .then(|| (self.row, self.column - 1))
    }

    /// ⏭ Advances under the work grant against the same immutable hyperlink entry.
    pub fn advance(&mut self, ancestors: &[&XmlNode], expected: ((u32, u32), (u32, u32)), maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if ancestors.len() != 3 { return Err("invalid hyperlink ancestry"); }
        if self.phase != 0 && (self.expected != expected || ancestors.iter().enumerate().any(|(i, node)| self.ancestors[i] != std::ptr::from_ref(*node) as usize)) {
            return Err("hyperlink area source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            for (index, node) in ancestors.iter().enumerate() { self.ancestors[index] = std::ptr::from_ref(*node) as usize; }
            self.expected = expected;
            self.phase = 1;
            used += 1;
        }
        if self.phase == 1 && used < maximum_work {
            let (work, done) = self.attribute.advance_for(ancestors, "ref", &[""], maximum_work - used)?;
            used += work;
            if done {
                if self.attribute.value(ancestors[2]).is_none() { self.result = Some(HyperlinkAreaResult::Missing); }
                else { self.duplicate = self.attribute.after_match(); self.phase = 2; }
            }
        }
        if self.phase == 2 && used < maximum_work {
            let duplicate = self.duplicate.as_mut().ok_or("hyperlink area cursor changed")?;
            let (work, done) = duplicate.advance_for(ancestors, "ref", &[""], maximum_work - used)?;
            used += work;
            if done {
                if duplicate.value(ancestors[2]).is_some() { self.result = Some(HyperlinkAreaResult::Ambiguous); }
                else { self.phase = 3; }
            }
        }
        if self.phase == 3 && used < maximum_work && self.result.is_none() {
            let value = self.attribute.value(ancestors[2]).ok_or("hyperlink area changed")?;
            used += 1;
            if value.is_empty() || value.len() > 21 { self.result = Some(HyperlinkAreaResult::Invalid); }
            else { self.phase = 4; }
        }
        if self.phase == 4 && used < maximum_work {
            let value = self.attribute.value(ancestors[2]).ok_or("hyperlink area changed")?;
            while used < maximum_work && self.offset < value.len() && self.result.is_none() {
                let byte = value.as_bytes()[self.offset];
                self.offset += 1;
                used += 1;
                if byte == b':' {
                    if self.first.is_some() { self.result = Some(HyperlinkAreaResult::Invalid); continue; }
                    self.first = self.point();
                    if self.first.is_none() { self.result = Some(HyperlinkAreaResult::Invalid); continue; }
                    self.row = 0; self.column = 0; self.length = 0; self.letters = false; self.digits = false;
                    continue;
                }
                self.length += 1;
                if self.length > 10 { self.result = Some(HyperlinkAreaResult::Invalid); continue; }
                if byte.is_ascii_alphabetic() && !self.digits {
                    self.letters = true;
                    self.column = self.column.checked_mul(26).and_then(|value| value.checked_add(u32::from(byte.to_ascii_uppercase() - b'A' + 1))).unwrap_or(u32::MAX);
                    if self.column > 16_384 { self.result = Some(HyperlinkAreaResult::Invalid); }
                } else if byte.is_ascii_digit() && self.letters {
                    self.digits = true;
                    self.row = self.row.checked_mul(10).and_then(|value| value.checked_add(u32::from(byte - b'0'))).unwrap_or(u32::MAX);
                    if self.row > 1_048_576 { self.result = Some(HyperlinkAreaResult::Invalid); }
                } else { self.result = Some(HyperlinkAreaResult::Invalid); }
            }
            if self.offset == value.len() && self.result.is_none() && used < maximum_work {
                used += 1;
                self.result = Some(match self.point() {
                    None => HyperlinkAreaResult::Invalid,
                    Some(last) => {
                        let first = self.first.unwrap_or(last);
                        if first.0 > last.0 || first.1 > last.1 { HyperlinkAreaResult::Invalid }
                        else if (first, last) == self.expected { HyperlinkAreaResult::Equal }
                        else { HyperlinkAreaResult::Different }
                    }
                });
            }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed comparison.
    pub fn result(&self) -> Option<HyperlinkAreaResult> { self.result }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    #[test]
    fn neutral_areas_advance_one_byte_at_a_time() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/hyperlink-area.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let root = XmlNode::Element { name: "worksheet".into(), attrs: vec![], children: vec![] };
            let group = XmlNode::Element { name: "hyperlinks".into(), attrs: vec![], children: vec![] };
            let attrs = case["ref"].as_str().map(|reference| vec![XmlAttr { name: "ref".into(), value: reference.into() }]).unwrap_or_default();
            let link = XmlNode::Element { name: "hyperlink".into(), attrs, children: vec![] };
            let point = |index| (case["area"][index][0].as_u64().unwrap() as u32, case["area"][index][1].as_u64().unwrap() as u32);
            let area = (point(0), point(1));
            let expected = match case["result"].as_str().unwrap() {
                "equal" => HyperlinkAreaResult::Equal,
                "different" => HyperlinkAreaResult::Different,
                "missing" => HyperlinkAreaResult::Missing,
                _ => HyperlinkAreaResult::Invalid,
            };
            let mut cursor = HyperlinkAreaCursor::default();
            for _ in 0..8192 {
                let (used, done) = cursor.advance(&[&root, &group, &link], area, 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), Some(expected));
        }
    }
}
