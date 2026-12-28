//! 🪪️ Paid resolution of a dialect-correct worksheet hyperlink relationship ID.

use crate::WorksheetAttributeCursor;
use semio_s_artifact_stdio_xlsx_base_vocabulary::{R_NS, R_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 The result of resolving the original relationship attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HyperlinkIdResult { Missing, Invalid, Ready }

/// 🔎 Holds only incremental cursor state for the immutable hyperlink entry.
#[derive(Default)]
pub struct HyperlinkIdCursor {
    attribute: WorksheetAttributeCursor,
    duplicate: Option<WorksheetAttributeCursor>,
    foreign: WorksheetAttributeCursor,
    ancestors: [usize; 3],
    strict: bool,
    phase: u8,
    result: Option<HyperlinkIdResult>,
}

impl HyperlinkIdCursor {
    /// ⏭ Resolves both dialect namespaces under the caller's work grant.
    pub fn advance(&mut self, ancestors: &[&XmlNode], strict: bool, maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if ancestors.len() != 3 { return Err("invalid hyperlink ancestry"); }
        if self.phase != 0 && (self.strict != strict || ancestors.iter().enumerate().any(|(i, node)| self.ancestors[i] != std::ptr::from_ref(*node) as usize)) {
            return Err("hyperlink ID source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            for (index, node) in ancestors.iter().enumerate() { self.ancestors[index] = std::ptr::from_ref(*node) as usize; }
            self.strict = strict;
            self.phase = 1;
            used += 1;
        }
        let namespace = if strict { R_NS_STRICT } else { R_NS };
        let other = if strict { R_NS } else { R_NS_STRICT };
        if self.phase == 1 && used < maximum_work {
            let (work, done) = self.attribute.advance_for(ancestors, "id", &[namespace], maximum_work - used)?;
            used += work;
            if done {
                self.duplicate = self.attribute.after_match();
                self.phase = if self.duplicate.is_some() { 2 } else { 3 };
            }
        }
        if self.phase == 2 && used < maximum_work {
            let duplicate = self.duplicate.as_mut().ok_or("hyperlink ID cursor changed")?;
            let (work, done) = duplicate.advance_for(ancestors, "id", &[namespace], maximum_work - used)?;
            used += work;
            if done {
                if duplicate.value(ancestors[2]).is_some() { self.result = Some(HyperlinkIdResult::Invalid); }
                else { self.phase = 3; }
            }
        }
        if self.phase == 3 && used < maximum_work && self.result.is_none() {
            let (work, done) = self.foreign.advance_for(ancestors, "id", &[other], maximum_work - used)?;
            used += work;
            if done {
                if self.foreign.value(ancestors[2]).is_some() { self.result = Some(HyperlinkIdResult::Invalid); }
                else { self.phase = 4; }
            }
        }
        if self.phase == 4 && used < maximum_work && self.result.is_none() {
            used += 1;
            self.result = Some(match self.attribute.value(ancestors[2]) {
                None => HyperlinkIdResult::Missing,
                Some("") => HyperlinkIdResult::Invalid,
                Some(_) => HyperlinkIdResult::Ready,
            });
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed ID status.
    pub fn result(&self) -> Option<HyperlinkIdResult> { self.result }

    /// 🔗 Borrows the authored ID only from the same immutable entry.
    pub fn id<'a>(&self, ancestors: &[&'a XmlNode], strict: bool) -> Option<&'a str> {
        if self.result != Some(HyperlinkIdResult::Ready) || self.strict != strict || ancestors.len() != 3
            || ancestors.iter().enumerate().any(|(i, node)| self.ancestors[i] != std::ptr::from_ref(*node) as usize) { return None; }
        self.attribute.value(ancestors[2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    #[test]
    fn neutral_ids_respect_the_worksheet_dialect() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/hyperlink-id.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let strict = case["strict"].as_bool().unwrap();
            let (chosen, other) = if strict { (R_NS_STRICT, R_NS) } else { (R_NS, R_NS_STRICT) };
            let root = XmlNode::Element { name: "worksheet".into(), attrs: vec![XmlAttr { name: "xmlns:r".into(), value: chosen.into() }, XmlAttr { name: "xmlns:s".into(), value: other.into() }], children: vec![] };
            let group = XmlNode::Element { name: "hyperlinks".into(), attrs: vec![], children: vec![] };
            let attrs = case["attrs"].as_array().unwrap().iter().map(|attribute| XmlAttr { name: attribute[0].as_str().unwrap().into(), value: attribute[1].as_str().unwrap().into() }).collect();
            let link = XmlNode::Element { name: "hyperlink".into(), attrs, children: vec![] };
            let expected = match case["result"].as_str().unwrap() {
                "ready" => HyperlinkIdResult::Ready,
                "missing" => HyperlinkIdResult::Missing,
                _ => HyperlinkIdResult::Invalid,
            };
            let mut cursor = HyperlinkIdCursor::default();
            for _ in 0..8192 {
                let (used, done) = cursor.advance(&[&root, &group, &link], strict, 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), Some(expected), "{}", case["name"]);
            assert_eq!(cursor.id(&[&root, &group, &link], strict), case["id"].as_str());
        }
    }
}
