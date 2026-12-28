//! 📅 Bounded observation of the original workbook date system.
use semio_s_artifact_stdio_xlsx_base_vocabulary::{iso_date::XlsxIsoEpoch, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 A date system is available only after the complete workbook property scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookEpochStep { Pending, Ready(XlsxIsoEpoch) }

/// 🧭 Retains bounded cursor state and an original root identity.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookEpochCursor {
    root: Option<usize>, phase: u8, child: usize, attribute: usize, strict: bool,
    seen_properties: bool, seen_flag: bool, epoch_1904: bool,
    name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor,
}

impl WorkbookEpochCursor {
    /// ⏭ Examines at most the granted original XML name, namespace and field units.
    pub fn advance(&mut self, root: &XmlNode, grant: usize) -> Result<(usize, WorkbookEpochStep), &'static str> {
        let identity = root as *const XmlNode as usize;
        if self.root.is_some_and(|previous| previous != identity) { return Err("workbook epoch source changed"); }
        let XmlNode::Element { name: root_name, children, .. } = root else { return Err("workbook root is not an element") };
        if self.phase == 6 { return Ok((0, self.result())); }
        if grant == 0 { return Ok((0, WorkbookEpochStep::Pending)); }
        self.root = Some(identity);
        let mut used = 0;
        while used < grant {
            match self.phase {
                0 => { let (work, done) = self.name.advance(root_name, grant - used); used += work; if done { self.phase = 1; } }
                1 => {
                    let (prefix, local) = self.name.parts(root_name).ok_or("workbook name changed")?;
                    let (work, done) = self.namespace.advance(&[root], prefix, grant - used); used += work;
                    if done {
                        let uri = self.namespace.namespace(&[root]).or_else(|| prefix.is_empty().then_some("")).ok_or("unbound workbook namespace")?;
                        if local != "workbook" || (uri != SML_NS && uri != SML_NS_STRICT) { return Err("invalid workbook root"); }
                        self.strict = uri == SML_NS_STRICT; self.name = Default::default(); self.namespace = Default::default(); self.phase = 2;
                    }
                }
                2 => {
                    let Some(node) = children.get(self.child) else { self.phase = 6; continue; };
                    used += 1;
                    if matches!(node, XmlNode::Element { .. }) { self.phase = 3; } else { self.child += 1; }
                }
                3 => {
                    let XmlNode::Element { name, .. } = &children[self.child] else { return Err("workbook child changed") };
                    let (work, done) = self.name.advance(name, grant - used); used += work; if done { self.phase = 4; }
                }
                4 => {
                    let node = &children[self.child]; let XmlNode::Element { name, .. } = node else { return Err("workbook child changed") };
                    let (prefix, local) = self.name.parts(name).ok_or("workbook child name changed")?;
                    let scope = [root, node]; let (work, done) = self.namespace.advance(&scope, prefix, grant - used); used += work;
                    if done {
                        let uri = self.namespace.namespace(&scope).or_else(|| prefix.is_empty().then_some("")).ok_or("unbound workbook child namespace")?;
                        let matches = local == "workbookPr" && uri == if self.strict { SML_NS_STRICT } else { SML_NS };
                        self.name = Default::default(); self.namespace = Default::default();
                        if matches { if self.seen_properties { return Err("duplicate workbook properties"); } self.seen_properties = true; self.attribute = 0; self.phase = 5; }
                        else { self.child += 1; self.phase = 2; }
                    }
                }
                5 => {
                    let XmlNode::Element { attrs, .. } = &children[self.child] else { return Err("workbook properties changed") };
                    let Some(attr) = attrs.get(self.attribute) else { self.child += 1; self.phase = 2; continue; };
                    used += 1; self.attribute += 1;
                    if attr.name == "date1904" {
                        if self.seen_flag { return Err("duplicate workbook date system"); }
                        self.seen_flag = true; self.epoch_1904 = match attr.value.as_str() {
                            "0" | "false" => false, "1" | "true" => true, _ => return Err("invalid workbook date system"),
                        };
                    }
                }
                6 => return Ok((used, self.result())),
                _ => return Err("invalid workbook epoch cursor"),
            }
        }
        Ok((used, self.result()))
    }

    fn result(&self) -> WorkbookEpochStep {
        if self.phase == 6 { WorkbookEpochStep::Ready(if self.epoch_1904 { XlsxIsoEpoch::Calendar1904 } else { XlsxIsoEpoch::Calendar1900 }) }
        else { WorkbookEpochStep::Pending }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    #[test]
    fn epoch_cursor_matches_neutral_fixture_with_one_unit_grants() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/epoch.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            for namespace in [SML_NS, SML_NS_STRICT] {
                let xml = case["xml"].as_str().unwrap().replace("{ns}", namespace);
                let document = xml_document_from_text(&xml).unwrap();
                let root = document.root.as_ref().unwrap();
                for grant in [1, 2, 7] {
                    let mut cursor = WorkbookEpochCursor::default();
                    assert_eq!(cursor.advance(root, 0), Ok((0, WorkbookEpochStep::Pending)));
                    let mut outcome = None;
                    for _ in 0..10_000 {
                        match cursor.advance(root, grant) {
                            Ok((work, WorkbookEpochStep::Pending)) => assert!(work <= grant),
                            Ok((work, WorkbookEpochStep::Ready(epoch))) => { assert!(work <= grant); outcome = Some(Ok(epoch)); break; }
                            Err(error) => { outcome = Some(Err(error)); break; }
                        }
                    }
                    let outcome = outcome.expect("epoch scan terminates");
                    if case["invalid"].as_bool().unwrap_or(false) { assert!(outcome.is_err(), "{}", case["id"]); }
                    else { assert_eq!(outcome.unwrap(), if case["epoch"].as_u64() == Some(1904) { XlsxIsoEpoch::Calendar1904 } else { XlsxIsoEpoch::Calendar1900 }); }
                }
            }
        }
        let first = xml_document_from_text(&format!("<workbook xmlns=\"{SML_NS}\"/>")).unwrap();
        let other = xml_document_from_text(&format!("<workbook xmlns=\"{SML_NS}\"/>")).unwrap();
        let mut cursor = WorkbookEpochCursor::default();
        cursor.advance(first.root.as_ref().unwrap(), 1).unwrap();
        assert_eq!(cursor.advance(other.root.as_ref().unwrap(), 1), Err("workbook epoch source changed"));
    }
}
