//! 📐️ Worksheet insertion positions and implicit-cell anchors.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{positioned_worksheet_children, PositionedWorksheetChild, WorksheetAxis};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttrAdded, XmlAttributesDiff, XmlElementDiff, XmlNodeDiff}, snapshot::{XmlAttr, XmlNode}};

/// 📍️ One allowed insertion slot and its neighbors.
pub struct WorksheetInsertion<'a> {
    pub index: usize,
    pub previous: Option<u32>,
    pub next: Option<PositionedWorksheetChild<'a>>,
}

/// 📏️ Retains the first insertion successor and its preceding position without storing worksheet nodes.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetInsertionProbe { previous: Option<u32>, after_previous: usize, next: Option<(usize, u32, bool)> }

impl WorksheetInsertionProbe {
    /// 📍️ Records one physical child until the first coordinate at or beyond the target.
    pub fn record(&mut self, index: usize, position: u32, explicit: bool, target: u32) {
        if self.next.is_some() { return; }
        if position >= target { self.next = Some((index, position, explicit)); }
        else { self.previous = Some(position); self.after_previous = index + 1; }
    }

    /// 🧭️ Checks the saved successor and returns the insertion index and preceding coordinate.
    pub fn resolve(&self, axis: WorksheetAxis, target: u32) -> Result<(usize, Option<u32>), String> {
        validate_insertion_next(axis, target, self.next.map(|(_, position, explicit)| (position, explicit)))?;
        Ok((self.next.map_or(self.after_previous, |(index, _, _)| index), self.previous))
    }
}

fn validate_insertion_next(axis: WorksheetAxis, coordinate: u32, next: Option<(u32, bool)>) -> Result<(), String> {
    if let Some((position, explicit)) = next {
        if position == coordinate || (!explicit && axis.coordinate(None, Some(coordinate))? != position) { return Err("XLSX insertion would overwrite or move a worksheet coordinate".into()); }
    }
    Ok(())
}

/// 📐️ Finds the span within which a physical insertion has the requested logical coordinate.
pub fn worksheet_insertion<'a>(children: &'a [XmlNode], scope: &'a [(String, String)], namespace: &'a str, axis: WorksheetAxis, coordinate: u32, physical: Option<usize>) -> Result<WorksheetInsertion<'a>, String> {
    let mut previous = None;
    let mut after_previous = 0;
    let mut next = None;
    for child in positioned_worksheet_children(children, scope, namespace, axis) {
        let child = child?;
        if child.position >= coordinate { next = Some(child); break; }
        previous = Some(child.position);
        after_previous = child.index + 1;
    }
    let before_next = next.as_ref().map_or(children.len(), |child| child.index);
    let index = physical.unwrap_or_else(|| next.as_ref().map_or(after_previous, |child| child.index));
    if !(after_previous..=before_next).contains(&index) { return Err("XLSX cell placement does not match its worksheet coordinate".into()); }
    validate_insertion_next(axis, coordinate, next.as_ref().map(|child| (child.position, child.explicit)))?;
    Ok(WorksheetInsertion { index, previous, next })
}

/// 🔩️ Describes adding or removing an explicit reference without touching the cell's children.
pub fn cell_anchor_diff(attrs: &[XmlAttr], reference: Option<String>) -> XmlNodeDiff {
    let mut diff = XmlAttributesDiff::default();
    diff.order = attrs.iter().filter(|attr| attr.name != "r").map(|attr| attr.name.clone()).collect();
    if let Some(reference) = reference {
        diff.added.push(XmlAttrAdded { name: "r".into(), value: reference });
        diff.order.push("r".into());
    } else {
        diff.removed.push("r".into());
    }
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: Some(diff), children: None })
}

#[cfg(test)]
mod retained_tests {
    use super::*;

    #[test]
    fn retained_slot_preserves_first_successor_and_implicit_refusals() {
        for (target, events, expected) in [
            (2, vec![(0, 0, true), (2, 3, true)], Ok((2, Some(0)))),
            (2, vec![(0, 0, true), (3, 5, true), (5, 1, true)], Ok((3, Some(0)))),
            (2, vec![(0, 0, true), (4, 3, false)], Ok((4, Some(0)))),
            (2, vec![(0, 0, true), (4, 5, false)], Err("XLSX insertion would overwrite or move a worksheet coordinate")),
            (2, vec![(0, 0, true), (4, 2, true)], Err("XLSX insertion would overwrite or move a worksheet coordinate")),
            (2, vec![(0, 0, true), (3, 1, false)], Ok((4, Some(1)))),
        ] {
            let mut probe = WorksheetInsertionProbe::default();
            for (index, position, explicit) in events { probe.record(index, position, explicit, target); }
            assert_eq!(probe.resolve(WorksheetAxis::Columns(1), target), expected.map_err(String::from));
        }
    }
}
