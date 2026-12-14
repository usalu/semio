//! 🔎 Paid observation of a physical XML cell on the original Store read.
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, revision::XmlNode, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xlsx_base_workbook_source::OriginalWorksheetRead;
use std::mem::size_of;

/// 🌐 Selects a SpreadsheetML namespace without retaining caller-provided text.
#[derive(Clone, Copy)]
pub enum FormulaNamespace { Transitional, Strict }
impl FormulaNamespace {
    fn uri(self) -> &'static str { match self { Self::Transitional => SML_NS, Self::Strict => SML_NS_STRICT } }
}

/// 🚦 An observation is not an owned cell or an absence certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormulaObservation { Waiting, Progress, Absent, Present }

/// 🔐 Rechecks a caller-owned source selection without producing a certificate.
pub trait FormulaObservationGuard { fn check(&self, cx: &StepContext<'_>) -> Result<(), ValueError>; }

#[derive(Default)]
struct Cursor {
    phase: u8,
    child: usize,
    offset: usize,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    result: Option<bool>,
}
impl Cursor {
    fn next_child(&mut self) {
        self.child += 1;
        self.offset = 0;
        self.name = Default::default();
        self.namespace = Default::default();
        self.phase = 3;
    }
    fn advance(&mut self, root: &XmlNode, path: [usize; 3], expected: &str) -> Result<(), ValueError> {
        let data = xml_child(root, path[0]).ok_or_else(fault)?;
        let row = xml_child(data, path[1]).ok_or_else(fault)?;
        let cell = xml_child(row, path[2]).ok_or_else(fault)?;
        let XmlNode::Element { name: cell_name, children, .. } = cell else { return Err(fault()); };
        let cell_ancestors = [root, data, row, cell];
        match self.phase {
            0 => { if self.name.advance(cell_name, 1).1 { self.phase = 1; } }
            1 => {
                let (prefix, local) = self.name.parts(cell_name).ok_or_else(fault)?;
                if local != "c" { return Err(fault()); }
                if self.namespace.advance(&cell_ancestors, prefix, 1).1 {
                    let uri = self.namespace.namespace(&cell_ancestors).or_else(|| prefix.is_empty().then_some("")).ok_or_else(fault)?;
                    if uri.len() != expected.len() { return Err(fault()); }
                    self.phase = 2;
                }
            }
            2 => {
                let uri = self.namespace.namespace(&cell_ancestors).unwrap_or("");
                if self.offset < uri.len() {
                    if uri.as_bytes()[self.offset] != expected.as_bytes()[self.offset] { return Err(fault()); }
                    self.offset += 1;
                }
                if self.offset == uri.len() { self.offset = 0; self.name = Default::default(); self.namespace = Default::default(); self.phase = 3; }
            }
            3 => match children.get(self.child) {
                None => self.result = Some(false),
                Some(XmlNode::Element { .. }) => self.phase = 4,
                Some(_) => self.next_child(),
            },
            4 => {
                let XmlNode::Element { name, .. } = &children[self.child] else { return Err(fault()); };
                if self.name.advance(name, 1).1 { self.phase = 5; }
            }
            5 => {
                let node = &children[self.child];
                let XmlNode::Element { name, .. } = node else { return Err(fault()); };
                let (prefix, local) = self.name.parts(name).ok_or_else(fault)?;
                if local != "f" { self.next_child(); return Ok(()); }
                let ancestors = [root, data, row, cell, node];
                if self.namespace.advance(&ancestors, prefix, 1).1 {
                    let uri = self.namespace.namespace(&ancestors).or_else(|| prefix.is_empty().then_some("")).ok_or_else(fault)?;
                    if uri.len() != expected.len() { self.next_child(); } else { self.phase = 6; }
                }
            }
            6 => {
                let ancestors = [root, data, row, cell, &children[self.child]];
                let uri = self.namespace.namespace(&ancestors).unwrap_or("");
                if self.offset < uri.len() {
                    if uri.as_bytes()[self.offset] != expected.as_bytes()[self.offset] { self.next_child(); return Ok(()); }
                    self.offset += 1;
                }
                if self.offset == uri.len() { self.result = Some(true); }
            }
            _ => return Err(fault()),
        }
        Ok(())
    }
}

/// 🧷 Borrows a live Original read and one physical path until paid retirement.
pub struct FormulaObservationWork<'a> {
    read: &'a OriginalWorksheetRead,
    part: usize,
    path: [usize; 3],
    namespace: FormulaNamespace,
    cursor: Cursor,
    settled: bool,
    retired: bool,
}
impl Drop for FormulaObservationWork<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "formula observation requires original retirement"); }
}
impl<'a> FormulaObservationWork<'a> {
    /// 📏 Quotes movement of the fixed borrowed observation frame.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds a physical path to the exact live Original read; it does not authorize that path as a worksheet cell.
    pub fn receive(guard: &impl FormulaObservationGuard, read: &'a OriginalWorksheetRead, part: usize, path: [usize; 3], namespace: FormulaNamespace, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        read.scratch_issuer(cx)?;
        guard.check(cx)?;
        if !read.current() || output.is_some() { return Err(fault().into()); }
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            guard.check(cx).map_err(|error| error.with_retained_progress(mark))?;
            *output = Some(Self { read, part, path, namespace, cursor: Default::default(), settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        self.read.scratch_issuer(cx)?;
        if !self.settled || !self.read.current() { return Err(fault()); }
        Ok(())
    }
    /// 📏 Quotes one cursor, namespace, or byte transition.
    pub fn demand() -> RetirementDemand { fixed(size_of::<Cursor>() + size_of::<bool>()) }
    /// ⏭️ Advances at most one fixed cursor transition under the issuing Original.
    pub fn advance(&mut self, guard: &impl FormulaObservationGuard, cx: &mut StepContext<'_>) -> Result<FormulaObservation, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(cx)?;
        guard.check(cx)?;
        if let Some(value) = self.cursor.result { return Ok(if value { FormulaObservation::Present } else { FormulaObservation::Absent }); }
        let demand = Self::demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(FormulaObservation::Waiting); }
        let read = self.read;
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false;
            let mark = progress(demand);
            guard.check(cx).map_err(|error| error.with_retained_progress(mark))?;
            let root = read.snapshot().xml_parts.get(self.part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| fault().with_retained_progress(mark))?;
            self.cursor.advance(root, self.path, self.namespace.uri()).map_err(|error| error.with_retained_progress(mark))?;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(FormulaObservation::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(match self.cursor.result { Some(true) => FormulaObservation::Present, Some(false) => FormulaObservation::Absent, None => FormulaObservation::Progress })
    }
    /// ♻️ Returns the borrowed frame on its original retirement issuer, even after source staleness.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() { return Err(fault().into()); }
        value.read.scratch_issuer(cx)?;
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            output.as_mut().expect("observation checked").retired = true;
            *output = None;
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}


fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("formula observation source or XML path changed") }
fn xml_child(node: &XmlNode, index: usize) -> Option<&XmlNode> { match node { XmlNode::Element { children, .. } => children.get(index), _ => None } }

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, attributes: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
        let mut node = XmlNode::Element { name: name.into(), attrs: Vec::new(), children };
        let XmlNode::Element { attrs, .. } = &mut node else { unreachable!() };
        for (name, value) in attributes { attrs.push(Default::default()); let attr = attrs.last_mut().unwrap(); attr.name = (*name).into(); attr.value = (*value).into(); }
        node
    }
    fn root(namespace: &str, children: Vec<XmlNode>) -> XmlNode {
        element("worksheet", &[("xmlns", namespace), ("xmlns:x", "urn:foreign")], vec![element("sheetData", &[], vec![element("row", &[], vec![element("c", &[], children)])])])
    }

    #[test]
    fn physical_formula_observations_match_neutral_cases() {
        for row in include_str!("🧪️tests/formula-shapes.tsv").lines() {
            let fields: Vec<_> = row.split('\t').collect();
            let namespace = if fields[0] == "strict" { SML_NS_STRICT } else { SML_NS };
            let children = match fields[1] {
                "value" => vec![element("v", &[], vec![])],
                "empty-formula" => vec![element("f", &[], vec![])],
                "foreign-formula" => vec![element("x:f", &[], vec![])],
                "nested-formula" => vec![element("ext", &[], vec![element("f", &[], vec![])])],
                _ => panic!("unknown case"),
            };
            let root = root(namespace, children);
            let mut cursor = Cursor::default();
            for _ in 0..10_000 {
                if cursor.result.is_some() { break; }
                cursor.advance(&root, [0, 0, 0], namespace).unwrap();
            }
            assert_eq!(cursor.result, Some(fields[2] == "present"), "{row}");
        }
    }

    #[test]
    fn a_foreign_cell_or_missing_path_is_refused() {
        let root = root("urn:foreign", vec![]);
        let mut cursor = Cursor::default();
        assert!(cursor.advance(&root, [0, 1, 0], SML_NS).is_err());
        let mut cursor = Cursor::default();
        assert!((0..10_000).any(|_| cursor.advance(&root, [0, 0, 0], SML_NS).is_err()));
    }
}
