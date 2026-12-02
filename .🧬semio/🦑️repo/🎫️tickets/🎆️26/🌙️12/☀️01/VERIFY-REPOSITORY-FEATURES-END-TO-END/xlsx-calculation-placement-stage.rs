//! 🔁️ Staged workbook-root selection for the array calculation request.
use super::{XmlNode, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};

/// 🧮 Existing calculation properties and their first full recalculation flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalculationLocation {
    pub index: usize,
    pub full_calc_attribute: Option<usize>,
    pub already_enabled: bool,
}

/// 🚦 The canonical insertion or existing properties after scanning the whole workbook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalculationPlacement {
    pub insertion: usize,
    pub existing: Option<CalculationLocation>,
}

/// 🧭 Retains only positions across the verified workbook-root scan.
#[derive(Default)]
pub struct CalculationPlacementCursor {
    child: usize,
    attribute: usize,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    resolving: bool,
    scanned_children: bool,
    insertion: Option<usize>,
    existing: Option<CalculationLocation>,
    complete: bool,
}

impl CalculationPlacementCursor {
    /// ⏭ Performs at most one unit on the same verified workbook root and namespace.
    pub fn advance(&mut self, root: &XmlNode, uri: &str, fuel: usize) -> Result<(usize, Option<CalculationPlacement>), &'static str> {
        let XmlNode::Element { children, .. } = root else { return Err("missing workbook element") };
        if self.complete {
            return Ok((0, Some(CalculationPlacement { insertion: self.insertion.unwrap_or(children.len()), existing: self.existing })));
        }
        if fuel == 0 { return Ok((0, None)); }
        if self.scanned_children {
            if let Some(location) = &mut self.existing {
                let Some(XmlNode::Element { attrs, .. }) = children.get(location.index) else { return Err("calculation properties source changed") };
                if let Some(attr) = attrs.get(self.attribute) {
                    if attr.name == "fullCalcOnLoad" {
                        location.full_calc_attribute = Some(self.attribute);
                        location.already_enabled = matches!(attr.value.as_str(), "1" | "true");
                    } else {
                        self.attribute += 1;
                        return Ok((1, None));
                    }
                }
            }
            self.complete = true;
            return Ok((1, Some(CalculationPlacement { insertion: self.insertion.unwrap_or(children.len()), existing: self.existing })));
        }
        let Some(node) = children.get(self.child) else {
            self.scanned_children = true;
            return Ok((1, None));
        };
        let XmlNode::Element { name, .. } = node else {
            self.child += 1;
            return Ok((1, None));
        };
        if !self.resolving {
            self.resolving = self.name.advance(name, 1).1;
            return Ok((1, None));
        }
        let (prefix, local) = self.name.parts(name).ok_or("workbook child name changed")?;
        let scope = [root, node];
        if !self.namespace.advance(&scope, prefix, 1).1 { return Ok((1, None)); }
        let namespace = match self.namespace.namespace(&scope) {
            Some(namespace) => namespace,
            None if prefix.is_empty() => "",
            None => return Err("unbound workbook child namespace"),
        };
        if namespace == uri {
            match local {
                "calcPr" => {
                    if self.existing.is_some() { return Err("duplicate workbook calculation properties"); }
                    self.existing = Some(CalculationLocation { index: self.child, full_calc_attribute: None, already_enabled: false });
                }
                "oleSize" | "customWorkbookViews" | "pivotCaches" | "smartTagPr" | "smartTagTypes" | "webPublishing" | "fileRecoveryPr" | "webPublishObjects" | "extLst" => {
                    self.insertion.get_or_insert(self.child);
                }
                _ => {}
            }
        }
        self.child += 1;
        self.name = WorksheetQualifiedNameCursor::default();
        self.namespace = WorksheetNamespaceCursor::default();
        self.resolving = false;
        Ok((1, None))
    }
}
