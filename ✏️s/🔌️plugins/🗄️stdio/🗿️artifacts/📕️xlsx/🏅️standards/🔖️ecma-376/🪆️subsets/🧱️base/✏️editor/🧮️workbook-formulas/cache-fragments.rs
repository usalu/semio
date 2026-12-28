//! 🧷 Paid, original-bound cache fragment observation for one held worksheet cell.
use super::{sheet_cells::{SheetCellView, SheetCellWork}, sheet_groups::SheetGroupWork, OriginalWorksheetRead};
use super::formula_observation::FormulaNamespace;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor, revision::XmlNode, SML_NS, SML_NS_STRICT};
use std::mem::size_of;

/// 📍 Physical before-image coordinates, valid only while the same held cell and Original read remain current.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheFragmentPositions {
    pub part_index: usize,
    pub cell: [usize; 3],
    pub row: u32,
    pub column: u32,
    pub value: Option<[usize; 4]>,
    pub inline: Option<[usize; 4]>,
    pub type_attribute: Option<usize>,
}

/// 🚦 The completed observation describes fragments, not permission to mutate them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheFragmentStep { Waiting, Progress, Ready }

#[derive(Default)]
struct Cursor {
    phase: u8,
    index: usize,
    offset: usize,
    name: WorksheetQualifiedNameCursor,
    namespace: WorksheetNamespaceCursor,
    kind: u8,
    value: Option<usize>,
    inline: Option<usize>,
    type_attribute: Option<usize>,
}
impl Cursor {
    fn next_child(&mut self) {
        self.index += 1;
        self.offset = 0;
        self.name = Default::default();
        self.namespace = Default::default();
        self.kind = 0;
        self.phase = 4;
    }
    fn advance(&mut self, root: &XmlNode, path: [usize; 3], expected: &str) -> Result<(), ValueError> {
        let data = child(root, path[0]).ok_or_else(fault)?;
        let row = child(data, path[1]).ok_or_else(fault)?;
        let cell = child(row, path[2]).ok_or_else(fault)?;
        let XmlNode::Element { name: cell_name, attrs, children } = cell else { return Err(fault()); };
        let ancestors = [root, data, row, cell];
        match self.phase {
            0 => if self.name.advance(cell_name, 1).1 { self.phase = 1; },
            1 => {
                let (prefix, local) = self.name.parts(cell_name).ok_or_else(fault)?;
                if local != "c" { return Err(fault()); }
                if self.namespace.advance(&ancestors, prefix, 1).1 {
                    let uri = self.namespace.namespace(&ancestors).or_else(|| prefix.is_empty().then_some("")).ok_or_else(fault)?;
                    if uri.len() != expected.len() { return Err(fault()); }
                    self.phase = 2;
                }
            }
            2 => {
                let uri = self.namespace.namespace(&ancestors).unwrap_or("");
                if self.offset < uri.len() {
                    if uri.as_bytes()[self.offset] != expected.as_bytes()[self.offset] { return Err(fault()); }
                    self.offset += 1;
                }
                if self.offset == uri.len() { self.phase = 3; self.index = 0; }
            }
            3 => match attrs.get(self.index) {
                Some(attr) => {
                    if attr.name == "t" {
                        if self.type_attribute.replace(self.index).is_some() { return Err(fault()); }
                    }
                    self.index += 1;
                }
                None => { self.index = 0; self.name = Default::default(); self.namespace = Default::default(); self.phase = 4; }
            },
            4 => match children.get(self.index) {
                None => self.phase = 8,
                Some(XmlNode::Element { .. }) => self.phase = 5,
                Some(_) => self.next_child(),
            },
            5 => {
                let XmlNode::Element { name, .. } = &children[self.index] else { return Err(fault()); };
                if self.name.advance(name, 1).1 { self.phase = 6; }
            }
            6 => {
                let node = &children[self.index];
                let XmlNode::Element { name, .. } = node else { return Err(fault()); };
                let (prefix, local) = self.name.parts(name).ok_or_else(fault)?;
                self.kind = match local { "v" => 1, "is" => 2, _ => { self.next_child(); return Ok(()); } };
                let scope = [root, data, row, cell, node];
                if self.namespace.advance(&scope, prefix, 1).1 {
                    let uri = self.namespace.namespace(&scope).or_else(|| prefix.is_empty().then_some("")).ok_or_else(fault)?;
                    if uri.len() != expected.len() { self.next_child(); } else { self.phase = 7; }
                }
            }
            7 => {
                let scope = [root, data, row, cell, &children[self.index]];
                let uri = self.namespace.namespace(&scope).unwrap_or("");
                if self.offset < uri.len() {
                    if uri.as_bytes()[self.offset] != expected.as_bytes()[self.offset] { self.next_child(); return Ok(()); }
                    self.offset += 1;
                }
                if self.offset == uri.len() {
                    let slot = if self.kind == 1 { &mut self.value } else { &mut self.inline };
                    if slot.replace(self.index).is_some() || self.value.is_some() && self.inline.is_some() { return Err(fault()); }
                    self.next_child();
                }
            }
            8 => {},
            _ => return Err(fault()),
        }
        Ok(())
    }
}

/// 🧷 Holds the selected materialized cell, revision and original read while locating cache fragments.
pub struct CacheFragmentWork<'a, 'b, 'c, 'd> {
    selection: &'a SheetCellWork<'b, 'c, 'd>,
    group: Option<&'a SheetGroupWork<'b, 'c, 'd>>,
    read: &'a OriginalWorksheetRead,
    part: usize,
    path: [usize; 3],
    row: u32,
    column: u32,
    namespace: FormulaNamespace,
    cursor: Cursor,
    settled: bool,
    retired: bool,
}
impl Drop for CacheFragmentWork<'_, '_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "cache fragment observation requires original retirement"); }
}
impl<'a, 'b, 'c, 'd> CacheFragmentWork<'a, 'b, 'c, 'd> {
    /// 📏 Quotes custody of the held cell and original read.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Accepts only a held materialized cell from this exact Original read.
    pub fn receive(selection: &'a SheetCellWork<'b, 'c, 'd>, read: &'a OriginalWorksheetRead, namespace: FormulaNamespace, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::receive_inner(selection, None, read, namespace, output, cx)
    }
    /// 🧮️ Binds a cache member to a held, overlap-validated array group on the same worksheet target.
    pub fn receive_array_member(selection: &'a SheetCellWork<'b, 'c, 'd>, group: &'a SheetGroupWork<'b, 'c, 'd>, read: &'a OriginalWorksheetRead, namespace: FormulaNamespace, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::receive_inner(selection, Some(group), read, namespace, output, cx)
    }
    fn receive_inner(selection: &'a SheetCellWork<'b, 'c, 'd>, group: Option<&'a SheetGroupWork<'b, 'c, 'd>>, read: &'a OriginalWorksheetRead, namespace: FormulaNamespace, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        if let Some(group) = group { if !group.contains_held_cell(selection, cx)? { return Err(fault().into()); } }
        let (part, path, row, column) = selected(selection, read, cx)?;
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if selected(selection, read, cx).map_err(|error| error.with_retained_progress(mark))? != (part, path, row, column) { return Err(fault().with_retained_progress(mark)); }
            if let Some(group) = group { if !group.contains_held_cell(selection, cx).map_err(|error| error.with_retained_progress(mark))? { return Err(fault().with_retained_progress(mark)); } }
            *output = Some(Self { selection, group, read, part, path, row, column, namespace, cursor: Cursor::default(), settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || selected(self.selection, self.read, cx)? != (self.part, self.path, self.row, self.column) { return Err(fault()); }
        if let Some(group) = self.group { if !group.contains_held_cell(self.selection, cx)? { return Err(fault()); } }
        Ok(())
    }
    /// 📐 Quotes one attribute, qualified-name, namespace or byte transition.
    pub fn demand() -> RetirementDemand { fixed(size_of::<Cursor>() + size_of::<bool>()) }
    /// ⏭️ Advances one paid transition after reauthenticating the held cell.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<CacheFragmentStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(cx)?;
        if self.cursor.phase == 8 { return Ok(CacheFragmentStep::Ready); }
        let demand = Self::demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(CacheFragmentStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false;
            let mark = progress(demand);
            if selected(self.selection, self.read, cx).map_err(|error| error.with_retained_progress(mark))? != (self.part, self.path, self.row, self.column) { return Err(fault().with_retained_progress(mark)); }
            if let Some(group) = self.group { if !group.contains_held_cell(self.selection, cx).map_err(|error| error.with_retained_progress(mark))? { return Err(fault().with_retained_progress(mark)); } }
            let root = self.read.snapshot().xml_parts.get(self.part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| fault().with_retained_progress(mark))?;
            let namespace = match self.namespace { FormulaNamespace::Transitional => SML_NS, FormulaNamespace::Strict => SML_NS_STRICT };
            self.cursor.advance(root, self.path, namespace).map_err(|error| error.with_retained_progress(mark))?;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(CacheFragmentStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        self.settled = true;
        Ok(if self.cursor.phase == 8 { CacheFragmentStep::Ready } else { CacheFragmentStep::Progress })
    }
    /// 📍 Borrows physical coordinates after the entire cell was scanned and checked.
    pub fn positions(&self, cx: &StepContext<'_>) -> Result<Option<CacheFragmentPositions>, ValueError> {
        self.current(cx)?;
        if self.cursor.phase != 8 { return Ok(None); }
        let path = self.path;
        Ok(Some(CacheFragmentPositions { part_index: self.part, cell: path, row: self.row, column: self.column, value: self.cursor.value.map(|child| [path[0], path[1], path[2], child]), inline: self.cursor.inline.map(|child| [path[0], path[1], path[2], child]), type_attribute: self.cursor.type_attribute }))
    }
    pub(super) fn source_cell(&self, cx: &StepContext<'_>) -> Result<&XmlNode, ValueError> {
        self.current(cx)?;
        if self.cursor.phase != 8 { return Err(fault()); }
        let root = self.read.snapshot().xml_parts.get(self.part).and_then(|part| part.document.root.as_ref()).ok_or_else(fault)?;
        let data = child(root, self.path[0]).ok_or_else(fault)?;
        let row = child(data, self.path[1]).ok_or_else(fault)?;
        child(row, self.path[2]).ok_or_else(fault)
    }
    pub(super) fn retirement_read(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        self.read.scratch_issuer(cx)?;
        self.selection.retirement_read(cx)
    }
    /// ♻️ Returns the frame to its original issuer, including after stale-source cancellation.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() { return Err(fault().into()); }
        value.read.scratch_issuer(cx)?;
        value.selection.retirement_read(cx)?;
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            output.as_mut().expect("cache observation checked").retired = true;
            *output = None;
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}
fn selected(selection: &SheetCellWork<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(usize, [usize; 3], u32, u32), ValueError> {
    match selection.materialized_cell(read, cx)? {
        SheetCellView::Materialized(cell) => Ok((cell.part_index, cell.position.path, cell.position.row, cell.position.col)),
        SheetCellView::Missing | SheetCellView::Staged => Err(fault()),
    }
}
fn child(node: &XmlNode, index: usize) -> Option<&XmlNode> { match node { XmlNode::Element { children, .. } => children.get(index), _ => None } }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("cache fragment source or XML structure changed") }

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    #[test]
    fn physical_cache_fragments_follow_neutral_xml_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/cache-fragments.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let document = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
            let root = document.root.as_ref().unwrap();
            let mut cursor = Cursor::default();
            let mut refused = false;
            for _ in 0..10_000 {
                if cursor.phase == 8 { break; }
                if cursor.advance(root, [0, 0, 0], case["namespace"].as_str().unwrap()).is_err() { refused = true; break; }
            }
            assert_eq!(refused, case["invalid"].as_bool().unwrap(), "{case}");
            if !refused {
                assert_eq!(cursor.phase, 8, "{case}");
                assert_eq!(cursor.value, case["value"].as_u64().map(|value| value as usize), "{case}");
                assert_eq!(cursor.inline, case["inline"].as_u64().map(|value| value as usize), "{case}");
                assert_eq!(cursor.type_attribute, case["typeAttribute"].as_u64().map(|value| value as usize), "{case}");
            }
        }
    }
}
