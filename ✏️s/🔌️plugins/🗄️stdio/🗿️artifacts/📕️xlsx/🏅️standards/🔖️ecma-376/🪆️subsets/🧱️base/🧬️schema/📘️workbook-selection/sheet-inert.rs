//! 🧮 Bounded formula and table absence on one original worksheet.
use crate::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_vocabulary::{FormulaCellKind,FormulaScan,WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,revision::MaterializedRevisionView,SML_NS,SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🧮 Classifies one unchanged worksheet; callers authenticate and pay for each turn.
#[derive(Default)]
pub struct SheetInertScan {
    phase: u8,
    dialect: u8,
    child: usize,
    compared: usize,
    candidate: u8,
    seen_data: bool,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    cells: WorksheetCellCursor,
    held: Option<WorksheetCellPosition>,
    formula: FormulaScan,
}
impl SheetInertScan {
    /// ✅ Returns the completed formula/table absence decision.
    pub fn decision(&self) -> Option<bool> { match self.phase { 9 => Some(true), 10 => Some(false), _ => None } }
    fn next_child(&mut self) {
        self.child += 1; self.compared = 0; self.candidate = 0;
        self.name = Default::default(); self.namespace = Default::default(); self.phase = 3;
    }
    fn expected(&self) -> Result<&'static str, &'static str> {
        match self.dialect { 1 => Ok(SML_NS), 2 => Ok(SML_NS_STRICT), _ => Err("worksheet namespace changed") }
    }
    /// ⏭️ Advances one bounded unit against the same immutable worksheet root.
    pub fn advance(&mut self, root: &XmlNode) -> Result<(), &'static str> {
        let XmlNode::Element { name: root_name, children, .. } = root else { return Err("worksheet root is not an element"); };
        match self.phase {
            0 => if self.name.advance(root_name, 1).1 { self.phase = 1; },
            1 => {
                let (prefix, local) = self.name.parts(root_name).ok_or("worksheet name changed")?;
                if local != "worksheet" { return Err("worksheet root name changed"); }
                if self.namespace.advance(&[root], prefix, 1).1 {
                    let uri = self.namespace.namespace(&[root]).or_else(|| prefix.is_empty().then_some("")).ok_or("worksheet namespace unbound")?;
                    self.dialect = u8::from(uri.len() == SML_NS.len()) | (u8::from(uri.len() == SML_NS_STRICT.len()) << 1);
                    if self.dialect == 0 { return Err("worksheet namespace unsupported"); }
                    self.phase = 2;
                }
            }
            2 => {
                let uri = self.namespace.namespace(&[root]).unwrap_or("");
                if self.compared < uri.len() {
                    let byte = uri.as_bytes()[self.compared];
                    if self.dialect & 1 != 0 && byte != SML_NS.as_bytes()[self.compared] { self.dialect &= !1; }
                    if self.dialect & 2 != 0 && byte != SML_NS_STRICT.as_bytes()[self.compared] { self.dialect &= !2; }
                    if self.dialect == 0 { return Err("worksheet namespace unsupported"); }
                    self.compared += 1;
                }
                if self.compared == uri.len() { self.name = Default::default(); self.namespace = Default::default(); self.compared = 0; self.phase = 3; }
            }
            3 => match children.get(self.child) {
                None => self.phase = 7,
                Some(XmlNode::Element { .. }) => self.phase = 4,
                Some(_) => self.next_child(),
            },
            4 => {
                let XmlNode::Element { name, .. } = &children[self.child] else { return Err("worksheet child changed"); };
                if self.name.advance(name, 1).1 { self.phase = 5; }
            }
            5 => {
                let node = &children[self.child]; let XmlNode::Element { name, .. } = node else { return Err("worksheet child changed"); };
                let (prefix, local) = self.name.parts(name).ok_or("worksheet child name changed")?;
                self.candidate = match local { "tableParts" => 1, "sheetData" => 2, _ => { self.next_child(); return Ok(()); } };
                let scope = [root, node];
                if self.namespace.advance(&scope, prefix, 1).1 {
                    let uri = self.namespace.namespace(&scope).or_else(|| prefix.is_empty().then_some("")).ok_or("worksheet child namespace unbound")?;
                    if uri.len() != self.expected()?.len() { self.next_child(); } else { self.phase = 6; }
                }
            }
            6 => {
                let scope = [root, &children[self.child]]; let uri = self.namespace.namespace(&scope).unwrap_or(""); let expected = self.expected()?;
                if self.compared < uri.len() {
                    if uri.as_bytes()[self.compared] != expected.as_bytes()[self.compared] { self.next_child(); return Ok(()); }
                    self.compared += 1;
                }
                if self.compared == uri.len() {
                    if self.candidate == 1 { self.phase = 10; }
                    else { if self.seen_data { return Err("duplicate worksheet sheetData"); } self.seen_data = true; self.next_child(); }
                }
            }
            7 => {
                let (_, step) = self.cells.advance_in(&MaterializedRevisionView::new(root), 1)?;
                match step {
                    WorksheetCellStatus::Cell(position) => { self.held = Some(position); self.formula = FormulaScan::default(); self.phase = 8; }
                    WorksheetCellStatus::Complete => { self.cells.sheet_data_index(root)?; self.phase = 9; }
                    WorksheetCellStatus::Progress | WorksheetCellStatus::Row { .. } => {},
                }
            }
            8 => {
                let position = self.held.ok_or("worksheet cell changed")?;
                let expected = self.expected()?;
                self.formula.advance(&MaterializedRevisionView::new(root), position.path, expected)?;
                if let Some(kind) = self.formula.result() {
                    if kind == FormulaCellKind::Scalar { self.held = None; self.phase = 7; }
                    else { self.phase = 10; }
                }
            }
            9 | 10 => {},
            _ => return Err("worksheet gate state invalid"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    #[test]
    fn original_worksheet_eligibility_matches_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/sheet-inert-gate.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let document = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
            let root = document.root.as_ref().unwrap();
            let mut scan = SheetInertScan::default();
            for _ in 0..100_000 { if scan.decision().is_some() { break; } scan.advance(root).unwrap(); }
            assert_eq!(scan.decision(), case["eligible"].as_bool(), "{}", case["name"]);
        }
    }
}
