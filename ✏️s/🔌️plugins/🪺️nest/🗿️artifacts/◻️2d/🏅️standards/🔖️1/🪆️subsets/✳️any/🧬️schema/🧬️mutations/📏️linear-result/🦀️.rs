//! 📏️ Guarded staged publication of a complete linear solve.
use crate::diff::{Nest2dDiff, Nest2dLinearStageEdit};
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};

#[path = "📤️publication-batch/🦀️.rs"]
mod publication_batch;
pub use publication_batch::LinearResultBatch;
pub use semio_s_artifact_nest_2d_linear_publication::{PreviousLinearCursor, PreviousLinearNext, PreviousLinearPage, PreviousLinearWireKind, PreviousLinearWireQuote, PreviousLinearWireSource};
#[path = "📤️publication-batch/🎒️pack-source.rs"]
mod pack_source;
pub use pack_source::{FrozenLinearAppend, LinearAppendPageFrontier, LinearAppendPageReceipt, LinearAppendPackBinding, LinearAppendPackMeasurement, LinearAppendPackQuote, LinearAppendPackSource};

#[path = "../🏁️begin-linear-result/🦀️.rs"]
mod begin_linear_result;
pub use begin_linear_result::BeginLinearResult;

#[path = "../📦️append-linear-result/🦀️.rs"]
mod append_linear_result;
pub use append_linear_result::AppendLinearResult;

#[path = "../🔒️seal-linear-result/🦀️.rs"]
mod seal_linear_result;
pub use seal_linear_result::SealLinearResult;

#[path = "../🧹️clear-linear-stage/🦀️.rs"]
mod clear_linear_stage;
pub use clear_linear_stage::ClearLinearStage;

#[path = "../✂️truncate-linear-stage/🦀️.rs"]
mod truncate_linear_stage;
pub use truncate_linear_stage::TruncateLinearStage;

#[path = "../↩️unseal-linear-result/🦀️.rs"]
mod unseal_linear_result;
pub use unseal_linear_result::UnsealLinearResult;


fn refusal() -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "invalid or stale linear result", "Ungültiges oder veraltetes lineares Ergebnis", "linearResult") }

/// 🏁️ Starts a stage after verifying the current plan identity and total coverage.
pub fn begin(payload: &BeginLinearResult, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let plan = base.rules.linear.as_ref().ok_or_else(refusal)?;
    validate_linear(plan)?;
    if base.linear_stage.is_some() || base.linear_result.as_ref().is_some_and(|result| result.run_id == payload.run_id) || payload.run_id.is_empty() || payload.source != linear_source_identity(plan) || payload.placements.checked_add(payload.unplaced).map(|total| total as usize) != Some(plan.elements.len()) { return Err(refusal()); }
    let mut next = base.clone();
    next.linear_stage = Some(Nest2dLinearResultStage { run_id: payload.run_id.clone(), source: payload.source.clone(), placement_total: payload.placements, unplaced_total: payload.unplaced, result: Nest2dLinearResult::default() });
    Ok(next)
}

/// 📥️ Requires exact offsets and bounded declared totals.
fn checked_append(payload: &AppendLinearResult, base: &Nest2dSnapshot) -> Result<(), Nest2dRefusal> {
    let stage = base.linear_stage.as_ref().ok_or_else(refusal)?;
    if stage.run_id != payload.run_id || stage.source != payload.source || stage.result.placements.len() != payload.placement_offset as usize || stage.result.unplaced.len() != payload.unplaced_offset as usize || payload.placements.is_empty() && payload.unplaced.is_empty() || stage.result.placements.len().saturating_add(payload.placements.len()) > stage.placement_total as usize || stage.result.unplaced.len().saturating_add(payload.unplaced.len()) > stage.unplaced_total as usize { return Err(refusal()); }
    let plan = base.rules.linear.as_ref().ok_or_else(refusal)?;
    validate_linear_stage(plan, stage)?;
    let offset = stage.result.placements.len().checked_add(stage.result.unplaced.len()).ok_or_else(refusal)?;
    if !linear_batch_matches(plan, offset, &payload.placements, &payload.unplaced) { return Err(refusal()); }
    Ok(())
}

pub fn append(payload: &AppendLinearResult, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    checked_append(payload, base)?;
    let mut next = base.clone();
    let result = &mut next.linear_stage.as_mut().expect("stage checked").result;
    result.placements.extend(payload.placements.iter().cloned());
    result.unplaced.extend(payload.unplaced.iter().cloned());
    Ok(next)
}

/// 🔒️ Validates full coverage, poses and source, then atomically installs the result.
pub fn seal(payload: &SealLinearResult, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let stage = base.linear_stage.as_ref().ok_or_else(refusal)?;
    let plan = base.rules.linear.as_ref().ok_or_else(refusal)?;
    if stage.run_id != payload.run_id || stage.source != payload.source || stage.source != linear_source_identity(plan) || stage.result.placements.len() != stage.placement_total as usize || stage.result.unplaced.len() != stage.unplaced_total as usize || !linear_result_matches(plan, &stage.result) { return Err(refusal()); }
    let mut next = base.clone();
    next.linear_result = Some(Nest2dStoredLinearResult { run_id: stage.run_id.clone(), source: stage.source.clone(), result: stage.result.clone() });
    next.linear_stage = None;
    Ok(next)
}

/// 🧹️ Clears only the still-empty matching stage.
pub fn clear(payload: &ClearLinearStage, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let stage = base.linear_stage.as_ref().ok_or_else(refusal)?;
    if stage.run_id != payload.run_id || stage.source != payload.source || !stage.result.placements.is_empty() || !stage.result.unplaced.is_empty() { return Err(refusal()); }
    let mut next = base.clone(); next.linear_stage = None; Ok(next)
}

fn checked_truncate(payload: &TruncateLinearStage, base: &Nest2dSnapshot) -> Result<(), Nest2dRefusal> {
    let stage = base.linear_stage.as_ref().ok_or_else(refusal)?;
    if stage.run_id != payload.run_id || stage.source != payload.source
        || stage.result.placements.len() != payload.expected_placements as usize
        || stage.result.unplaced.len() != payload.expected_unplaced as usize
        || payload.placement_offset > payload.expected_placements || payload.unplaced_offset > payload.expected_unplaced {
        return Err(refusal());
    }
    let placements = &stage.result.placements[payload.placement_offset as usize..];
    let unplaced = &stage.result.unplaced[payload.unplaced_offset as usize..];
    if linear_result_identity(placements, unplaced) != payload.expected_tail { return Err(refusal()); }
    let plan = base.rules.linear.as_ref().ok_or_else(refusal)?;
    validate_linear_stage(plan, stage)?;
    let offset = (payload.placement_offset as usize).checked_add(payload.unplaced_offset as usize).ok_or_else(refusal)?;
    if !linear_batch_matches(plan, offset, placements, unplaced) { return Err(refusal()); }
    Ok(())
}

/// ✂️ Truncates only the expected matching stage.
pub fn truncate(payload: &TruncateLinearStage, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    checked_truncate(payload, base)?;
    let mut next = base.clone();
    let result = &mut next.linear_stage.as_mut().expect("stage checked").result;
    result.placements.truncate(payload.placement_offset as usize);
    result.unplaced.truncate(payload.unplaced_offset as usize);
    Ok(next)
}

/// ↩️ Reinstates a stage only while its exact publication remains installed.
pub fn unseal(payload: &UnsealLinearResult, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let result = base.linear_result.as_ref().ok_or_else(refusal)?;
    if base.linear_stage.is_some() || result.run_id != payload.run_id || result.source != payload.source || base.rules.linear.as_ref().map(linear_source_identity).as_deref() != Some(payload.source.as_str()) { return Err(refusal()); }
    if linear_result_identity(&result.result.placements, &result.result.unplaced) != payload.expected_result { return Err(refusal()); }
    if let Some(previous) = &payload.previous {
        if previous.run_id.is_empty() || previous.source.is_empty() || base.rules.linear.as_ref().is_some_and(|plan| previous.source == linear_source_identity(plan) && !linear_result_matches(plan, &previous.result)) { return Err(refusal()); }
    }
    let mut next = base.clone();
    next.linear_stage = Some(Nest2dLinearResultStage { run_id: result.run_id.clone(), source: result.source.clone(), placement_total: result.result.placements.len() as u32, unplaced_total: result.result.unplaced.len() as u32, result: result.result.clone() });
    next.linear_result = payload.previous.clone(); Ok(next)
}

trait PublicationChange {
    fn checked_diff(&self, base: &Nest2dSnapshot) -> Result<Option<Nest2dDiff>, Nest2dRefusal>;
}

macro_rules! successor_diff {
    ($ty:ty, $successor:ident) => {
        impl PublicationChange for $ty {
            fn checked_diff(&self, base: &Nest2dSnapshot) -> Result<Option<Nest2dDiff>, Nest2dRefusal> {
                let next = $successor(self, base)?;
                Ok((next != *base).then(|| Nest2dDiff::between(base, &next)))
            }
        }
    };
}
successor_diff!(BeginLinearResult, begin);
successor_diff!(SealLinearResult, seal);
successor_diff!(ClearLinearStage, clear);
successor_diff!(UnsealLinearResult, unseal);

impl PublicationChange for AppendLinearResult {
    fn checked_diff(&self, base: &Nest2dSnapshot) -> Result<Option<Nest2dDiff>, Nest2dRefusal> {
        checked_append(self, base)?;
        Ok(Some(Nest2dDiff { linear_stage_edits: vec![Nest2dLinearStageEdit { run_id: self.run_id.clone(), source: self.source.clone(), placement_offset: self.placement_offset, unplaced_offset: self.unplaced_offset, remove_placements: 0, remove_unplaced: 0, placements: self.placements.clone(), unplaced: self.unplaced.clone() }], ..Default::default() }))
    }
}

impl PublicationChange for TruncateLinearStage {
    fn checked_diff(&self, base: &Nest2dSnapshot) -> Result<Option<Nest2dDiff>, Nest2dRefusal> {
        checked_truncate(self, base)?;
        let remove_placements = self.expected_placements - self.placement_offset;
        let remove_unplaced = self.expected_unplaced - self.unplaced_offset;
        if remove_placements == 0 && remove_unplaced == 0 { return Ok(None); }
        Ok(Some(Nest2dDiff { linear_stage_edits: vec![Nest2dLinearStageEdit { run_id: self.run_id.clone(), source: self.source.clone(), placement_offset: self.placement_offset, unplaced_offset: self.unplaced_offset, remove_placements, remove_unplaced, placements: Vec::new(), unplaced: Vec::new() }], ..Default::default() }))
    }
}

fn publication_outcome(result: Result<Option<Nest2dDiff>, Nest2dRefusal>) -> protocol::MutationOutcome<Nest2dDiff> {
    match result {
        Ok(Some(diff)) => protocol::MutationOutcome::new(diff),
        Ok(None) => protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts."),
        Err(refusal) if refusal.code == NEST_2D_MISSING => protocol::MutationOutcome::error(refusal.code, refusal.message, refusal.targets),
        Err(refusal) => protocol::MutationOutcome::fatal(refusal.code, refusal.message, refusal.targets),
    }
}

macro_rules! mutation {
    ($ty:ty, $verb:literal, $kind:literal, $record:literal, $en:literal, $de:literal, $inverse:expr) => {
        impl<Op> MutationKind<Nest2dSnapshot, Op> for $ty where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<$ty> {
            const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: $verb, entity: "linear-result", kind: $kind, record: $record };
            fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&$en.to_string(), &$de.to_string()) }
            fn target(&self) -> Vec<String> { vec!["linearResult".into()] }
        }
        impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for $ty where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<$ty> + From<BeginLinearResult> + From<AppendLinearResult> + From<SealLinearResult> + From<ClearLinearStage> + From<TruncateLinearStage> + From<UnsealLinearResult> {
            fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { publication_outcome(self.checked_diff(base)) }
            fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
                if self.checked_diff(base).map_or(true, |diff| diff.is_none()) { return Ok(Vec::new()); }
                Ok(vec![($inverse)(self, base).into()])
            }
        }
    };
}
mutation!(BeginLinearResult, "start", "begin-linear-result", "BeganLinearResult", "Begin linear result", "Lineares Ergebnis beginnen", |p: &BeginLinearResult, _: &Nest2dSnapshot| ClearLinearStage { run_id: p.run_id.clone(), source: p.source.clone() });
mutation!(AppendLinearResult, "append", "append-linear-result", "AppendedLinearResult", "Append linear result", "Lineares Ergebnis ergänzen", |p: &AppendLinearResult, _: &Nest2dSnapshot| TruncateLinearStage { run_id: p.run_id.clone(), source: p.source.clone(), placement_offset: p.placement_offset, unplaced_offset: p.unplaced_offset, expected_placements: p.placement_offset + p.placements.len() as u32, expected_unplaced: p.unplaced_offset + p.unplaced.len() as u32, expected_tail: linear_result_identity(&p.placements, &p.unplaced) });
mutation!(SealLinearResult, "seal", "seal-linear-result", "SealedLinearResult", "Seal linear result", "Lineares Ergebnis abschließen", |p: &SealLinearResult, b: &Nest2dSnapshot| {
    let sealed = &b.linear_stage.as_ref().expect("stage checked").result;
    UnsealLinearResult { run_id: p.run_id.clone(), source: p.source.clone(), previous: b.linear_result.clone(), expected_result: linear_result_identity(&sealed.placements, &sealed.unplaced) }
});
mutation!(ClearLinearStage, "clear", "clear-linear-stage", "ClearedLinearStage", "Clear staged linear result", "Vorläufiges lineares Ergebnis leeren", |p: &ClearLinearStage, b: &Nest2dSnapshot| { let stage = b.linear_stage.as_ref().expect("stage checked"); BeginLinearResult { run_id: p.run_id.clone(), source: p.source.clone(), placements: stage.placement_total, unplaced: stage.unplaced_total } });
mutation!(TruncateLinearStage, "remove", "truncate-linear-stage", "TruncatedLinearStage", "Truncate staged linear result", "Vorläufiges lineares Ergebnis kürzen", |p: &TruncateLinearStage, b: &Nest2dSnapshot| { let stage = b.linear_stage.as_ref().expect("stage checked"); AppendLinearResult { run_id: p.run_id.clone(), source: p.source.clone(), placement_offset: p.placement_offset, unplaced_offset: p.unplaced_offset, placements: stage.result.placements[p.placement_offset as usize..].to_vec(), unplaced: stage.result.unplaced[p.unplaced_offset as usize..].to_vec() } });
mutation!(UnsealLinearResult, "restore", "unseal-linear-result", "UnsealedLinearResult", "Reopen linear result", "Lineares Ergebnis wieder öffnen", |p: &UnsealLinearResult, _: &Nest2dSnapshot| SealLinearResult { run_id: p.run_id.clone(), source: p.source.clone() });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_rejects_noncontiguous_tail_even_with_matching_digest() {
        let element = |copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None };
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0]], elements: vec![element(0), element(1), element(2)], gap: 0.0 };
        let source = linear_source_identity(&plan);
        let row = |copy| Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy }, distance: 0.5, translation: [0.0, 0.0], angle: 0.0 };
        let placements = vec![row(0), row(2)];
        let mut base = Nest2dSnapshot::default(); base.rules.linear = Some(plan);
        base.linear_stage = Some(Nest2dLinearResultStage { run_id: "run".into(), source: source.clone(), placement_total: 2, unplaced_total: 1, result: Nest2dLinearResult { placements: placements.clone(), unplaced: vec![Nest2dInstanceKey { part_id: "beam".into(), copy: 1 }] } });
        let op = TruncateLinearStage { run_id: "run".into(), source, placement_offset: 0, unplaced_offset: 1, expected_placements: 2, expected_unplaced: 1, expected_tail: linear_result_identity(&placements, &[]) };
        assert!(truncate(&op, &base).is_err());
    }

    #[test]
    fn guarded_stage_seals_and_restores_without_touching_other_fields() {
        let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: None }], gap: 0.0 };
        let source = linear_source_identity(&plan);
        let mut base = Nest2dSnapshot::default(); base.rules.linear = Some(plan);
        let begin_op = BeginLinearResult { run_id: "run".into(), source: source.clone(), placements: 1, unplaced: 0 };
        let staged = begin(&begin_op, &base).unwrap();
        assert!(begin(&begin_op, &staged).is_err());
        let append_op = AppendLinearResult { run_id: "run".into(), source: source.clone(), placement_offset: 0, unplaced_offset: 0, placements: vec![Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy: 0 }, distance: 1.0, translation: [0.0, 0.0], angle: 0.0 }], unplaced: vec![] };
        let staged = append(&append_op, &staged).unwrap();
        assert!(append(&append_op, &staged).is_err());
        let seal_op = SealLinearResult { run_id: "run".into(), source: source.clone() };
        let sealed = seal(&seal_op, &staged).unwrap();
        assert!(sealed.linear_stage.is_none());
        assert!(begin(&begin_op, &sealed).is_err());
        let result = &sealed.linear_result.as_ref().unwrap().result;
        let restored = unseal(&UnsealLinearResult { run_id: "run".into(), source: source.clone(), previous: None, expected_result: linear_result_identity(&result.placements, &result.unplaced) }, &sealed).unwrap();
        assert_eq!(restored, staged);
        let shorter = truncate(&TruncateLinearStage { run_id: "run".into(), source: source.clone(), placement_offset: 0, unplaced_offset: 0, expected_placements: 1, expected_unplaced: 0, expected_tail: linear_result_identity(&restored.linear_stage.as_ref().unwrap().result.placements, &[]) }, &restored).unwrap();
        assert_eq!(clear(&ClearLinearStage { run_id: "run".into(), source }, &shorter).unwrap(), base);
    }
}
