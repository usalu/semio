//! 🔤️ Original-bound, bounded mutation and diff lexeme comparison.

use super::*;

/// 🔤️ Lends an immutable authored numeric lexeme by its original stable index.
///
/// # Safety
/// The returned slice must be part of this source, remain stable for its lifetime, and require
/// constant Work to select. Implementations must not synthesize or substitute a different value.
pub unsafe trait NumericLexemeSource {
    fn numeric_lexeme(&self, index: usize) -> Option<&str>;
}

/// 🪢️ Binds one exact mutation lexeme to one exact retained diff lexeme.
pub struct NumericLexemeMatch {
    issuer: OriginalSourceTurnIssuerIdentity,
    mutation: (u64, usize, usize, usize),
    diff: (u64, usize, usize, usize),
    mutation_index: usize,
    diff_index: usize,
    length: usize,
    offset: usize,
    result: Option<bool>,
}

/// 🪪️ A completed comparison bound to the exact original entries and Work issuer.
pub struct NumericLexemeProof {
    issuer: OriginalSourceTurnIssuerIdentity,
    mutation: (u64, usize, usize, usize),
    diff: (u64, usize, usize, usize),
    mutation_index: usize,
    diff_index: usize,
    matched: bool,
}

impl NumericLexemeProof {
    /// 📏️ Quotes the fixed source-bound proof check.
    pub fn check_demand() -> RetirementDemand { fixed(size_of::<Option<bool>>()) }

    /// ✅️ Checks the exact original entries and transfers the comparison result.
    pub fn check<M: NumericLexemeSource, D: NumericLexemeSource>(&self, mutation: RetainedCloneRef<'_, M>, mutation_index: usize, diff: RetainedCloneRef<'_, D>, diff_index: usize, output: &mut Option<bool>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric lexeme proof output occupied")); }
            let demand = Self::check_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric lexeme proof requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || diff.reference_identity() != self.diff || mutation_index != self.mutation_index || diff_index != self.diff_index { return Err(ValueError::invariant("numeric lexeme proof source changed")); }
            *output = Some(self.matched);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

impl NumericLexemeMatch {
    /// 📏️ Quotes the fixed source identities and comparison state.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥️ Binds the actual original mutation and diff without copying their lexemes.
    pub fn receive<M: NumericLexemeSource, D: NumericLexemeSource>(mutation: RetainedCloneRef<'_, M>, mutation_index: usize, diff: RetainedCloneRef<'_, D>, diff_index: usize, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric lexeme matcher output occupied")); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric lexeme match requires original Source"))?.issuer();
            let demand = Self::receive_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 { return Ok(None); }
            if !effect.performed(2)? { return Ok(None); }
            let authored = mutation.get().numeric_lexeme(mutation_index).ok_or_else(|| ValueError::invariant("numeric mutation lexeme missing"))?;
            let patch = diff.get().numeric_lexeme(diff_index).ok_or_else(|| ValueError::invariant("numeric diff lexeme missing"))?;
            if authored.is_empty() || authored.len() > 384 || patch.is_empty() || patch.len() > 384 { return Err(ValueError::invariant("numeric lexeme exceeds bound")); }
            *output = Some(Self { issuer, mutation: mutation.reference_identity(), diff: diff.reference_identity(), mutation_index, diff_index, length: authored.len(), offset: 0, result: (authored.len() != patch.len()).then_some(false) });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes one bounded comparison-state update.
    pub fn advance_demand() -> RetirementDemand { fixed(size_of::<usize>() + size_of::<Option<bool>>()) }

    /// ⏭️ Compares no more than `body` bytes of the same original sources.
    pub fn advance<M: NumericLexemeSource, D: NumericLexemeSource>(&mut self, mutation: RetainedCloneRef<'_, M>, diff: RetainedCloneRef<'_, D>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::advance_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric lexeme match requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || diff.reference_identity() != self.diff { return Err(ValueError::invariant("numeric lexeme source changed")); }
            if self.result.is_some() { return Ok(Some(Default::default())); }
            let authored = mutation.get().numeric_lexeme(self.mutation_index).ok_or_else(|| ValueError::invariant("numeric mutation lexeme changed"))?;
            let patch = diff.get().numeric_lexeme(self.diff_index).ok_or_else(|| ValueError::invariant("numeric diff lexeme changed"))?;
            if authored.len() != self.length || patch.len() != self.length { return Err(ValueError::invariant("numeric lexeme length changed")); }
            let available = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
            let count = body.min(self.length - self.offset).min(available);
            if count == 0 { return Ok(None); }
            if !effect.performed(count as u64)? { return Ok(None); }
            let end = self.offset + count;
            let equal = authored.as_bytes()[self.offset..end] == patch.as_bytes()[self.offset..end];
            self.offset = end;
            if !equal { self.result = Some(false); } else if end == self.length { self.result = Some(true); }
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅️ Reports whether a result is ready without transferring its authority.
    pub fn is_complete(&self) -> bool { self.result.is_some() }

    /// 📏️ Quotes the fixed source-bound result transfer.
    pub fn result_demand() -> RetirementDemand { fixed(size_of::<Option<NumericLexemeProof>>()) }

    /// 📤️ Transfers a completed comparison only for its same original sources and issuer.
    pub fn transfer_result<M: NumericLexemeSource, D: NumericLexemeSource>(&self, mutation: RetainedCloneRef<'_, M>, diff: RetainedCloneRef<'_, D>, output: &mut Option<NumericLexemeProof>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::invariant("numeric lexeme result output occupied")); }
            let Some(result) = self.result else { return Ok(None) };
            let demand = Self::result_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric lexeme match requires original Source"))?.issuer();
            if issuer != self.issuer || mutation.reference_identity() != self.mutation || diff.reference_identity() != self.diff { return Err(ValueError::invariant("numeric lexeme source changed")); }
            *output = Some(NumericLexemeProof { issuer, mutation: self.mutation, diff: self.diff, mutation_index: self.mutation_index, diff_index: self.diff_index, matched: result });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
