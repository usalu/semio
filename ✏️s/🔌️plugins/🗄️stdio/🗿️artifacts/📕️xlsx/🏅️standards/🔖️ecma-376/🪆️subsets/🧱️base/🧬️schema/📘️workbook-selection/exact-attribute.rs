//! 🔗️ Paid exact comparison of an authored XML attribute.

use crate::WorksheetAttributeCursor;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 One original-source attribute comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactAttributeResult { Missing, Ambiguous, Different, Equal }

/// 📐 Resolves a unique unqualified attribute and compares only within the granted work.
pub struct ExactAttributeCursor {
    field: &'static str,
    attribute: WorksheetAttributeCursor,
    duplicate: Option<WorksheetAttributeCursor>,
    ancestors: [usize; 3],
    count: usize,
    expected: usize,
    expected_len: usize,
    offset: usize,
    phase: u8,
    result: Option<ExactAttributeResult>,
}

impl Default for ExactAttributeCursor {
    fn default() -> Self {
        Self { field: "ref", attribute: Default::default(), duplicate: None, ancestors: [0; 3], count: 0, expected: 0, expected_len: 0, offset: 0, phase: 0, result: None }
    }
}

impl ExactAttributeCursor {
    /// 🏷️ Creates the same duplicate-aware stage for an authored worksheet name.
    pub fn sheet_name() -> Self { Self { field: "name", ..Default::default() } }

    /// ⏭ Advances under a caller's work grant against the same immutable original source.
    pub fn advance(&mut self, ancestors: &[&XmlNode], expected: &str, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if ancestors.is_empty() || ancestors.len() > self.ancestors.len() { return Err("invalid hyperlink ancestry"); }
        if self.phase != 0 && (self.count != ancestors.len() || ancestors.iter().enumerate().any(|(i, node)| self.ancestors[i] != std::ptr::from_ref(*node) as usize)
            || self.expected != expected.as_ptr() as usize || self.expected_len != expected.len()) {
            return Err("hyperlink reference source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            self.count = ancestors.len();
            for (index, node) in ancestors.iter().enumerate() { self.ancestors[index] = std::ptr::from_ref(*node) as usize; }
            self.expected = expected.as_ptr() as usize;
            self.expected_len = expected.len();
            self.phase = 1;
            used += 1;
        }
        if self.phase == 1 && used < maximum_work {
            let (work, complete) = self.attribute.advance_for(ancestors, self.field, &[""], maximum_work - used)?;
            used += work;
            if complete {
                if self.attribute.value(ancestors[ancestors.len() - 1]).is_none() {
                    self.result = Some(ExactAttributeResult::Missing);
                } else {
                    self.duplicate = self.attribute.after_match();
                    self.phase = 2;
                }
            }
        }
        if self.phase == 2 && used < maximum_work {
            let duplicate = self.duplicate.as_mut().ok_or("hyperlink reference cursor changed")?;
            let (work, complete) = duplicate.advance_for(ancestors, self.field, &[""], maximum_work - used)?;
            used += work;
            if complete {
                if duplicate.value(ancestors[ancestors.len() - 1]).is_some() {
                    self.result = Some(ExactAttributeResult::Ambiguous);
                } else {
                    self.phase = 3;
                }
            }
        }
        if self.phase == 3 && self.result.is_none() && used < maximum_work {
            let value = self.attribute.value(ancestors[ancestors.len() - 1]).ok_or("hyperlink reference changed")?;
            used += 1;
            if value.len() != expected.len() {
                self.result = Some(ExactAttributeResult::Different);
            } else if value.is_empty() {
                self.result = Some(ExactAttributeResult::Equal);
            } else {
                self.phase = 4;
            }
        }
        if self.phase == 4 && used < maximum_work {
            let value = self.attribute.value(ancestors[ancestors.len() - 1]).ok_or("hyperlink reference changed")?;
            while used < maximum_work && self.offset < value.len() {
                if value.as_bytes()[self.offset] != expected.as_bytes()[self.offset] {
                    self.result = Some(ExactAttributeResult::Different);
                    used += 1;
                    break;
                }
                self.offset += 1;
                used += 1;
            }
            if self.result.is_none() && self.offset == value.len() { self.result = Some(ExactAttributeResult::Equal); }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed comparison without retaining a source reference.
    pub fn result(&self) -> Option<ExactAttributeResult> { self.result }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    #[test]
    fn duplicate_reference_is_ambiguous() {
        let node = XmlNode::Element { name: "hyperlink".into(), attrs: vec![XmlAttr { name: "ref".into(), value: "A1".into() }, XmlAttr { name: "ref".into(), value: "A1".into() }], children: vec![] };
        let mut cursor = ExactAttributeCursor::default();
        for _ in 0..1024 {
            let (used, done) = cursor.advance(&[&node], "A1", 1).unwrap();
            assert!(used <= 1);
            if done { break; }
        }
        assert_eq!(cursor.result(), Some(ExactAttributeResult::Ambiguous));
    }

    #[test]
    fn neutral_references_advance_with_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/hyperlink-ref.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let attrs = case["reference"].as_str().map(|value| vec![XmlAttr { name: "ref".into(), value: value.into() }]).unwrap_or_default();
            let node = XmlNode::Element { name: "hyperlink".into(), attrs, children: vec![] };
            let expected = case["expected"].as_str().unwrap();
            let mut cursor = ExactAttributeCursor::default();
            for _ in 0..1024 {
                let (used, done) = cursor.advance(&[&node], expected, 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result() == Some(ExactAttributeResult::Equal), case["matches"].as_bool().unwrap());
        }
    }
}
