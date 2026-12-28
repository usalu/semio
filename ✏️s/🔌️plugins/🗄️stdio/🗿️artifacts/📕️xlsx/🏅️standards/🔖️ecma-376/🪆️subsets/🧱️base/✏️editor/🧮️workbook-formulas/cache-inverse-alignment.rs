//! 🪞️ Original-bound alignment of a cache invalidation leaf and its before-image.
use super::cache_fragments::{CacheFragmentPositions, CacheFragmentWork};
use super::cache_invalidation::CacheInvalidationPolicy;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::OriginalSourceTurnIssuerIdentity};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xml::schema::{diff::XmlElementDiff, snapshot::{XmlAttr, XmlNode}};
use std::mem::size_of;

/// 🚦 The alignment never transfers or clones its borrowed original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheInverseAlignmentStep { Waiting, Progress, Ready }

/// 📍 Borrowed original fragments, valid only while this alignment and its source remain held.
pub struct CacheInverseOriginal<'a> {
    pub positions: CacheFragmentPositions,
    pub result: Option<&'a XmlNode>,
    pub type_attribute: Option<&'a XmlAttr>,
}

#[derive(Default)]
struct AlignmentCursor { stage: u8, attr: usize, order: usize, scan: usize, offset: usize }
impl AlignmentCursor {
    fn advance(&mut self, forward: &XmlElementDiff, positions: CacheFragmentPositions, remove_type: bool, attrs: &[XmlAttr]) -> Result<(), ValueError> {
            match self.stage {
                0 => {
                    if forward.name.is_some() { return Err(fault()); }
                    let expected_child = positions.value.or(positions.inline).map(|path| path[3]);
                    match (&forward.children, expected_child) {
                        (None, None) => {},
                        (Some(children), Some(index)) if children.removed.as_slice() == [index] && children.modified.is_empty() && children.added.is_empty() => {},
                        _ => return Err(fault()),
                    }
                    match (&forward.attributes, remove_type) {
                        (None, false) => self.stage = 4,
                        (Some(patch), true) if patch.removed.len() == 1 && patch.removed[0] == "t" && patch.modified.is_empty() && patch.added.is_empty() && patch.order.len().checked_add(1) == Some(attrs.len()) => self.stage = 1,
                        _ => return Err(fault()),
                    }
                }
                1 if self.attr == attrs.len() => { if self.order != attrs.len() - 1 { return Err(fault()); } self.stage = 4; }
                1 if Some(self.attr) == positions.type_attribute => self.attr += 1,
                1 => { self.scan = 0; self.offset = 0; self.stage = 2; }
                2 if self.scan == self.attr => { self.offset = 0; self.stage = 3; }
                2 => {
                    let name = &attrs[self.attr].name; let prior = &attrs[self.scan].name;
                    if name.len() != prior.len() || self.offset < name.len() && name.as_bytes()[self.offset] != prior.as_bytes()[self.offset] { self.scan += 1; self.offset = 0; }
                    else if self.offset == name.len() { return Err(fault()); }
                    else { self.offset += 1; }
                }
                3 => {
                    let name = &attrs[self.attr].name;
                    let ordered = &forward.attributes.as_ref().ok_or_else(fault)?.order[self.order];
                    if name.len() != ordered.len() { return Err(fault()); }
                    if self.offset < name.len() {
                        if name.as_bytes()[self.offset] != ordered.as_bytes()[self.offset] { return Err(fault()); }
                        self.offset += 1;
                    }
                    if self.offset == name.len() { self.attr += 1; self.order += 1; self.offset = 0; self.stage = 1; }
                }
                _ => return Err(fault()),
            }
        Ok(())
    }
}

/// 🪞️ Rechecks one forward leaf against one held cell without allocating or authorizing publication.
pub struct CacheInverseAlignment<'s, 'f, 'a, 'b, 'c, 'd> {
    source: &'s CacheFragmentWork<'a, 'b, 'c, 'd>,
    forward: &'f XmlElementDiff,
    issuer: OriginalSourceTurnIssuerIdentity,
    positions: CacheFragmentPositions,
    remove_type: bool,
    cursor: AlignmentCursor,
    settled: bool,
    retired: bool,
}
impl Drop for CacheInverseAlignment<'_, '_, '_, '_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "cache inverse alignment requires original retirement"); }
}
impl<'s, 'f, 'a, 'b, 'c, 'd> CacheInverseAlignment<'s, 'f, 'a, 'b, 'c, 'd> {
    /// 📏 Quotes custody and retirement of the allocation-free alignment frame.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds the exact forward leaf, policy and current materialized source.
    pub fn receive(source: &'s CacheFragmentWork<'a, 'b, 'c, 'd>, forward: &'f XmlElementDiff, policy: CacheInvalidationPolicy, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let positions = source.positions(cx)?.ok_or_else(fault)?;
        let remove_type = policy.remove_type && positions.type_attribute.is_some();
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if source.positions(cx).map_err(|error| error.with_retained_progress(mark))? != Some(positions) { return Err(fault().with_retained_progress(mark)); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
            *output = Some(Self { source, forward, issuer, positions, remove_type, cursor: AlignmentCursor::default(), settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || self.source.positions(cx)? != Some(self.positions) { return Err(fault()); }
        Ok(())
    }
    fn issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        Ok(())
    }
    /// 📐 Quotes one shape, identity or name-byte comparison.
    pub fn demand() -> RetirementDemand { fixed(2 * size_of::<Self>() + 1) }
    /// ⏭️ Checks one bounded part of the original/forward correspondence.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<CacheInverseAlignmentStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.current(cx)?;
        if self.cursor.stage == 4 { return Ok(CacheInverseAlignmentStep::Ready); }
        let demand = Self::demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(CacheInverseAlignmentStep::Waiting); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(CacheInverseAlignmentStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            self.issuer(effect)?; if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false; let mark = progress(demand);
            if self.source.positions(cx).map_err(|error| error.with_retained_progress(mark))? != Some(self.positions) { return Err(fault().with_retained_progress(mark)); }
            let XmlNode::Element { attrs, .. } = self.source.source_cell(cx).map_err(|error| error.with_retained_progress(mark))? else { return Err(fault().with_retained_progress(mark)); };
            self.cursor.advance(self.forward, self.positions, self.remove_type, attrs).map_err(|error| error.with_retained_progress(mark))?;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(CacheInverseAlignmentStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; self.settled = true;
        Ok(if self.cursor.stage == 4 { CacheInverseAlignmentStep::Ready } else { CacheInverseAlignmentStep::Progress })
    }
    /// 🔎️ Borrows the exact removed result and type attribute after full alignment.
    pub fn original<'q>(&'q self, cx: &StepContext<'_>) -> Result<Option<CacheInverseOriginal<'q>>, ValueError> {
        self.current(cx)?; if self.cursor.stage != 4 { return Ok(None); }
        let XmlNode::Element { attrs, children, .. } = self.source.source_cell(cx)? else { return Err(fault()); };
        let result = match self.positions.value.or(self.positions.inline) { Some(path) => Some(children.get(path[3]).ok_or_else(fault)?), None => None };
        let type_attribute = if self.remove_type { Some(attrs.get(self.positions.type_attribute.ok_or_else(fault)?).ok_or_else(fault)?) } else { None };
        Ok(Some(CacheInverseOriginal { positions: self.positions, result, type_attribute }))
    }
    /// ♻️ Returns the borrowed frame through the same original retirement issuer.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() { return Err(fault().into()); }
        value.source.retirement_read(cx)?;
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            output.as_ref().expect("alignment checked").issuer(effect).map_err(|error| error.with_retained_progress(mark))?;
            output.as_mut().expect("alignment checked").retired = true; *output = None;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("cache inverse forward leaf or original source changed") }

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::diff::{XmlAttributesDiff, XmlChildrenDiff};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    #[test]
    fn inverse_alignment_matches_neutral_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/cache-inverse-alignment.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let document = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap();
            let XmlNode::Element { attrs, .. } = document.root.as_ref().unwrap() else { panic!("cell element expected") };
            let positions = CacheFragmentPositions { type_attribute: Some(1), value: Some([0, 0, 0, 1]), ..Default::default() };
            let strings = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect();
            let attributes = if case["removed"].is_null() { None } else { Some(XmlAttributesDiff { order: strings(&case["order"]), removed: strings(&case["removed"]), ..Default::default() }) };
            let children = case["child"].as_u64().map(|index| XmlChildrenDiff { removed: vec![index as usize], ..Default::default() });
            let forward = XmlElementDiff { attributes, children, ..Default::default() };
            let mut cursor = AlignmentCursor::default();
            let mut refused = false;
            for _ in 0..10_000 {
                if cursor.stage == 4 { break; }
                if cursor.advance(&forward, positions, case["removeType"].as_bool().unwrap(), attrs).is_err() { refused = true; break; }
            }
            assert_eq!(!refused && cursor.stage == 4, case["valid"].as_bool().unwrap(), "{case}");
        }
    }
}
