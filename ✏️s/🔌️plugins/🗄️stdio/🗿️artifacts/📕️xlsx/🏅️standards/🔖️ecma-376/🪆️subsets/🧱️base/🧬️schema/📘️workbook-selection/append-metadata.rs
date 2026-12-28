//! 📑 Bounded discovery of workbook positional metadata for a worksheet append.

use semio_s_artifact_stdio_xlsx_base_vocabulary::{sheet_id::{SheetIdCursor, SheetIdStatus}, WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🏷️ A positional field encountered in workbook metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppendMetadataKind { DefinedName, ActiveTab, FirstSheet }

/// 📍 One original physical metadata field, or the end of discovery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppendMetadataStep { Pending, Field { container: usize, item: usize, attribute: usize, kind: AppendMetadataKind, value: usize }, Complete }

/// 🧭 Scans every relevant workbook field without allocating or retaining borrowed XML.
#[derive(Clone, Copy, Debug, Default)]
pub struct AppendMetadataCursor {
    root: Option<usize>, sheet_count: usize, strict: bool, phase: u8,
    container: usize, item: usize, attribute: usize, container_kind: u8, field_kind: u8,
    name: WorksheetQualifiedNameCursor, namespace: WorksheetNamespaceCursor, number: SheetIdCursor,
}

impl AppendMetadataCursor {
    /// ⏭ Examines at most `maximum_work` node, name, namespace, attribute or value units on one unchanged workbook.
    pub fn advance(&mut self, root: &XmlNode, namespace: &str, sheet_count: usize, maximum_work: usize) -> Result<(usize, AppendMetadataStep), &'static str> {
        let strict = if namespace == SML_NS { false } else if namespace == SML_NS_STRICT { true } else { return Err("invalid workbook namespace") };
        let identity = root as *const XmlNode as usize;
        if self.root.is_some_and(|previous| previous != identity || self.sheet_count != sheet_count || self.strict != strict) { return Err("workbook metadata source changed"); }
        let XmlNode::Element { children, .. } = root else { return Err("workbook root is not an element") };
        if self.phase == 8 { return Ok((0, AppendMetadataStep::Complete)); }
        if maximum_work == 0 { return Ok((0, AppendMetadataStep::Pending)); }
        self.root = Some(identity); self.sheet_count = sheet_count; self.strict = strict;
        let mut used = 0;
        while used < maximum_work {
            if self.phase == 0 {
                let Some(node) = children.get(self.container) else { self.phase = 8; return Ok((used, AppendMetadataStep::Complete)); };
                used += 1;
                if !matches!(node, XmlNode::Element { .. }) { self.container += 1; continue; }
                self.phase = 1;
            }
            if self.phase == 1 {
                let XmlNode::Element { name, .. } = &children[self.container] else { return Err("workbook child changed") };
                let (work, done) = self.name.advance(name, maximum_work - used); used += work;
                if !done { break; }
                self.phase = 2;
            }
            if self.phase == 2 {
                let node = &children[self.container];
                let XmlNode::Element { name, .. } = node else { return Err("workbook child changed") };
                let (prefix, local) = self.name.parts(name).ok_or("workbook child name changed")?;
                let ancestors = [root, node];
                let (work, done) = self.namespace.advance(&ancestors, prefix, maximum_work - used); used += work;
                if !done { break; }
                let uri = match self.namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound XML namespace prefix in workbook child") };
                self.container_kind = if uri == namespace && local == "definedNames" { 1 } else if uri == namespace && local == "bookViews" { 2 } else { 0 };
                self.name = Default::default(); self.namespace = Default::default();
                if self.container_kind == 0 { self.container += 1; self.phase = 0; continue; }
                self.item = 0; self.phase = 3;
            }
            let container = &children[self.container];
            let XmlNode::Element { children: items, .. } = container else { return Err("workbook metadata changed") };
            if self.phase == 3 {
                if used == maximum_work { break; }
                let Some(node) = items.get(self.item) else { self.container += 1; self.phase = 0; continue; };
                used += 1;
                if !matches!(node, XmlNode::Element { .. }) { self.item += 1; continue; }
                self.phase = 4;
            }
            if self.phase == 4 {
                let XmlNode::Element { name, .. } = &items[self.item] else { return Err("workbook metadata child changed") };
                let (work, done) = self.name.advance(name, maximum_work - used); used += work;
                if !done { break; }
                self.phase = 5;
            }
            if self.phase == 5 {
                let node = &items[self.item];
                let XmlNode::Element { name, .. } = node else { return Err("workbook metadata child changed") };
                let (prefix, local) = self.name.parts(name).ok_or("workbook metadata child name changed")?;
                let ancestors = [root, container, node];
                let (work, done) = self.namespace.advance(&ancestors, prefix, maximum_work - used); used += work;
                if !done { break; }
                let uri = match self.namespace.namespace(&ancestors) { Some(uri) => uri, None if prefix.is_empty() => "", None => return Err("unbound XML namespace prefix in workbook metadata") };
                let matches = uri == namespace && ((self.container_kind == 1 && local == "definedName") || (self.container_kind == 2 && local == "workbookView"));
                self.name = Default::default(); self.namespace = Default::default();
                if !matches { self.item += 1; self.phase = 3; continue; }
                self.attribute = 0; self.phase = 6;
            }
            let XmlNode::Element { attrs, .. } = &items[self.item] else { return Err("workbook metadata item changed") };
            if self.phase == 6 {
                if used == maximum_work { break; }
                let Some(attribute) = attrs.get(self.attribute) else { self.item += 1; self.phase = 3; continue; };
                used += 1;
                self.field_kind = match (self.container_kind, attribute.name.as_str()) { (1, "localSheetId") => 1, (2, "activeTab") => 2, (2, "firstSheet") => 3, _ => 0 };
                if self.field_kind == 0 { self.attribute += 1; continue; }
                self.number = Default::default(); self.phase = 7;
            }
            if self.phase == 7 {
                let attribute = attrs.get(self.attribute).ok_or("workbook metadata attribute changed")?;
                let (work, status) = self.number.advance(&attribute.value, maximum_work - used); used += work;
                match status {
                    SheetIdStatus::Pending => break,
                    SheetIdStatus::Invalid => return Err("invalid workbook sheet index"),
                    SheetIdStatus::Value(number) => {
                        let value = usize::try_from(number).map_err(|_| "invalid workbook sheet index")?;
                        let kind = match self.field_kind { 1 => AppendMetadataKind::DefinedName, 2 => AppendMetadataKind::ActiveTab, _ => AppendMetadataKind::FirstSheet };
                        if kind == AppendMetadataKind::DefinedName && value >= sheet_count { return Err("defined-name sheet index is outside the workbook"); }
                        let attribute = self.attribute; self.attribute += 1; self.phase = 6;
                        return Ok((used, AppendMetadataStep::Field { container: self.container, item: self.item, attribute, kind, value }));
                    }
                }
            }
        }
        Ok((used, AppendMetadataStep::Pending))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;

    fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
        XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
    }

    #[test]
    fn visits_every_field_and_keeps_source_bound_at_one_unit() {
        assert!(include_str!("🧪️tests/append-metadata.json").contains("hostile long zeros"));
        let root = element("workbook", &[("xmlns", SML_NS)], vec![
            element("bookViews", &[], vec![element("workbookView", &[("activeTab", "+002"), ("activeTab", "1"), ("firstSheet", "9")], vec![])]),
            element("definedNames", &[], vec![element("definedName", &[("localSheetId", "01")], vec![])]),
        ]);
        let mut cursor = AppendMetadataCursor::default();
        assert_eq!(cursor.advance(&root, SML_NS, 2, 0), Ok((0, AppendMetadataStep::Pending)));
        let mut fields = Vec::new();
        loop {
            let (work, status) = cursor.advance(&root, SML_NS, 2, 1).unwrap();
            assert!(work <= 1);
            match status { AppendMetadataStep::Pending => assert_eq!(work, 1), AppendMetadataStep::Field { container, item, attribute, kind, value } => fields.push((container, item, attribute, kind, value)), AppendMetadataStep::Complete => break }
        }
        assert_eq!(fields, vec![(0, 0, 0, AppendMetadataKind::ActiveTab, 2), (0, 0, 1, AppendMetadataKind::ActiveTab, 1), (0, 0, 2, AppendMetadataKind::FirstSheet, 9), (1, 0, 0, AppendMetadataKind::DefinedName, 1)]);
        assert_eq!(cursor.advance(&root, SML_NS, 2, 0), Ok((0, AppendMetadataStep::Complete)));
        assert_eq!(cursor.advance(&root, SML_NS, 3, 1), Err("workbook metadata source changed"));
        let other = element("workbook", &[("xmlns", SML_NS)], vec![]);
        assert_eq!(cursor.advance(&other, SML_NS, 2, 1), Err("workbook metadata source changed"));
    }

    #[test]
    fn defined_names_reject_out_of_range_but_views_remain_discoverable() {
        let root = element("workbook", &[("xmlns", SML_NS)], vec![element("bookViews", &[], vec![element("workbookView", &[("activeTab", "2")], vec![])]), element("definedNames", &[], vec![element("definedName", &[("localSheetId", "2")], vec![])])]);
        let mut cursor = AppendMetadataCursor::default();
        let mut seen = false;
        loop {
            match cursor.advance(&root, SML_NS, 2, 2) {
                Ok((_, AppendMetadataStep::Pending)) => (),
                Ok((_, AppendMetadataStep::Field { kind: AppendMetadataKind::ActiveTab, value: 2, .. })) => seen = true,
                Err(error) => { assert_eq!(error, "defined-name sheet index is outside the workbook"); break; },
                _ => panic!("unexpected metadata result"),
            }
        }
        assert!(seen);
    }
}
