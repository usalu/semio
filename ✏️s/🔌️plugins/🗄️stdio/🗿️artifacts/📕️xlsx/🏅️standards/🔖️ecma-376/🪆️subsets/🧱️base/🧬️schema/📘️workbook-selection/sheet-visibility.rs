//! 👁️ Paid interpretation of one authored worksheet visibility.

use crate::WorksheetAttributeCursor;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 Visibility of a worksheet entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetVisibility { Visible, Hidden, Invalid }

/// 🧭 Checks one immutable sheet entry without copying its attributes.
#[derive(Default)]
pub struct SheetVisibilityCursor {
    attribute: WorksheetAttributeCursor,
    duplicate: Option<WorksheetAttributeCursor>,
    ancestors: [usize; 3],
    count: usize,
    offset: usize,
    phase: u8,
    result: Option<SheetVisibility>,
}

impl SheetVisibilityCursor {
    /// ⏭ Advances the namespace and value scans under the caller's work grant.
    pub fn advance(&mut self, ancestors: &[&XmlNode], maximum_work: usize) -> Result<(usize, bool), &'static str> {
        if ancestors.len() != 3 { return Err("invalid sheet ancestry"); }
        if self.phase != 0 && (self.count != ancestors.len() || ancestors.iter().enumerate().any(|(i, node)| self.ancestors[i] != std::ptr::from_ref(*node) as usize)) {
            return Err("sheet visibility source changed");
        }
        if maximum_work == 0 { return Ok((0, self.result.is_some())); }
        let mut used = 0;
        if self.phase == 0 {
            self.count = ancestors.len();
            for (index, node) in ancestors.iter().enumerate() { self.ancestors[index] = std::ptr::from_ref(*node) as usize; }
            self.phase = 1;
            used += 1;
        }
        if self.phase == 1 && used < maximum_work {
            let (work, done) = self.attribute.advance_for(ancestors, "state", &[""], maximum_work - used)?;
            used += work;
            if done {
                if self.attribute.value(ancestors[2]).is_none() {
                    self.result = Some(SheetVisibility::Visible);
                } else {
                    self.duplicate = self.attribute.after_match();
                    self.phase = 2;
                }
            }
        }
        if self.phase == 2 && used < maximum_work {
            let duplicate = self.duplicate.as_mut().ok_or("sheet visibility cursor changed")?;
            let (work, done) = duplicate.advance_for(ancestors, "state", &[""], maximum_work - used)?;
            used += work;
            if done {
                if duplicate.value(ancestors[2]).is_some() { self.result = Some(SheetVisibility::Invalid); }
                else { self.phase = 3; }
            }
        }
        if self.phase == 3 && used < maximum_work {
            let value = self.attribute.value(ancestors[2]).ok_or("sheet visibility changed")?;
            used += 1;
            if !matches!(value.len(), 6 | 7 | 10) { self.result = Some(SheetVisibility::Invalid); }
            else { self.phase = 4; }
        }
        if self.phase == 4 && used < maximum_work {
            let value = self.attribute.value(ancestors[2]).ok_or("sheet visibility changed")?;
            let expected = match value.len() { 6 => "hidden", 7 => "visible", _ => "veryHidden" };
            while used < maximum_work && self.offset < value.len() {
                used += 1;
                if value.as_bytes()[self.offset] != expected.as_bytes()[self.offset] {
                    self.result = Some(SheetVisibility::Invalid);
                    break;
                }
                self.offset += 1;
            }
            if self.result.is_none() && self.offset == value.len() {
                self.result = Some(if value.len() == 7 { SheetVisibility::Visible } else { SheetVisibility::Hidden });
            }
        }
        Ok((used, self.result.is_some()))
    }

    /// 📍 Returns the completed visibility.
    pub fn result(&self) -> Option<SheetVisibility> { self.result }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    #[test]
    fn duplicate_state_is_invalid() {
        let root = XmlNode::Element { name: "workbook".into(), attrs: vec![], children: vec![] };
        let sheets = XmlNode::Element { name: "sheets".into(), attrs: vec![], children: vec![] };
        let sheet = XmlNode::Element { name: "sheet".into(), attrs: vec![XmlAttr { name: "state".into(), value: "hidden".into() }, XmlAttr { name: "state".into(), value: "hidden".into() }], children: vec![] };
        let mut cursor = SheetVisibilityCursor::default();
        for _ in 0..1024 {
            let (used, done) = cursor.advance(&[&root, &sheets, &sheet], 1).unwrap();
            assert!(used <= 1);
            if done { break; }
        }
        assert_eq!(cursor.result(), Some(SheetVisibility::Invalid));
    }

    #[test]
    fn neutral_visibility_uses_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/sheet-visibility.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let root = XmlNode::Element { name: "workbook".into(), attrs: vec![], children: vec![] };
            let sheets = XmlNode::Element { name: "sheets".into(), attrs: vec![], children: vec![] };
            let attrs = case["state"].as_str().map(|value| vec![XmlAttr { name: "state".into(), value: value.into() }]).unwrap_or_default();
            let sheet = XmlNode::Element { name: "sheet".into(), attrs, children: vec![] };
            let expected = match case["result"].as_str().unwrap() {
                "visible" => SheetVisibility::Visible,
                "hidden" => SheetVisibility::Hidden,
                _ => SheetVisibility::Invalid,
            };
            let mut cursor = SheetVisibilityCursor::default();
            for _ in 0..1024 {
                let (used, done) = cursor.advance(&[&root, &sheets, &sheet], 1).unwrap();
                assert!(used <= 1);
                if done { break; }
            }
            assert_eq!(cursor.result(), Some(expected));
        }
    }
}
