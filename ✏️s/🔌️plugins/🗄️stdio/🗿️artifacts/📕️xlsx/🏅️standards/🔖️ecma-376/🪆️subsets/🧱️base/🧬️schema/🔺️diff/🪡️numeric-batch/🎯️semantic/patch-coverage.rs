//! 🧩️ Exact semantic coverage of one original worksheet patch.

use crate::{
    coordinate::{NumericCoordinateSource, NumericWorksheetSources, batch::OriginalBatchCoordinateSelection},
    effect::{Identity, OriginalNumericSourcesBinding, fixed, paid},
    array_coverage::OriginalArrayExclusionProof,
    numeric_value::OriginalNumericValue,
    sparse_text::{OriginalSparseTextLeaf, OriginalSparseTextPatch, SparseTextSites},
};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    XLSX_NUMERIC_BATCH_MAX_CELLS, XLSX_NUMERIC_LEXEME_MAX_BYTES, is_finite_numeric_lexeme,
};
use semio_s_artifact_stdio_xlsx_base_numeric_batch::lexeme::NumericLexemeSource;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Authority {
    source: OriginalNumericSourcesBinding,
    diff: Identity,
}

impl Authority {
    fn from_sources<M>(sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<Self, ValueError> {
        let root = sources.root.reference_identity();
        if root != patch.original.reference_identity() { return Err(invalid()); }
        Ok(Self { source: OriginalNumericSourcesBinding::borrow(sources, effect)?, diff: patch.diff.reference_identity() })
    }

    fn verify<M>(&self, sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if *self != Self::from_sources(sources, patch, effect)? { return Err(invalid()); }
        Ok(())
    }
}

/// 🚦️ Reports whether an original coordinate consumes its matching patch leaf.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumericPatchDecision { Keep, Replace }

/// 📑️ Checks one-to-one physical coverage under the exact original mutation and diff.
pub struct OriginalNumericPatchCoverage {
    authority: Authority,
    authored: usize,
    checked: usize,
    changed: usize,
    previous_path: Option<[usize; 5]>,
}

/// 🛡️ Shows that every authored change is represented exactly once in the original diff.
pub struct OriginalNumericPatchReceipt {
    authority: Authority,
    changed: usize,
}

impl OriginalNumericPatchCoverage {
    /// 📏 Quotes fixed batch coverage state.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🌱 Binds the original mutation, snapshot, worksheet and patch under the same issuer.
    pub fn receive<M: NumericCoordinateSource>(sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::receive_demand(), 6, |effect| {
            let authored = sources.mutation.get().coordinate_count();
            if output.is_some() || !(1..=XLSX_NUMERIC_BATCH_MAX_CELLS).contains(&authored) { return Err(invalid()); }
            *output = Some(Self {
                authority: Authority::from_sources(sources, patch, effect)?,
                authored, checked: 0, changed: 0, previous_path: None,
            });
            Ok(())
        })
    }

    /// 📏 Quotes exact source paths and one physical ordering decision.
    pub fn observe_demand() -> RetirementDemand {
        RetirementDemand { depth: 6, ..fixed(size_of::<Option<[usize; 5]>>() + 2 * size_of::<usize>() + size_of::<Option<NumericPatchDecision>>()) }
    }

    /// ⏱ Covers two comparisons and one finite lexeme validation.
    pub const OBSERVE_WORK: u64 = 56 + 4 * XLSX_NUMERIC_LEXEME_MAX_BYTES as u64;

    /// 🔗 Requires the first physical numeric value and the next remaining leaf from the original patch.
    pub fn observe<M: NumericCoordinateSource + NumericLexemeSource>(&mut self, sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, cell: &OriginalNumericValue, leaf: Option<&OriginalSparseTextLeaf>, output: &mut Option<NumericPatchDecision>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::observe_demand(), Self::OBSERVE_WORK, |effect| {
            self.authority.verify(sources, patch, effect)?;
            let (index, path, original) = cell.borrowed(sources, effect)?;
            if output.is_some() || self.checked == self.authored || self.previous_path.is_some_and(|previous| previous >= path) {
                return Err(invalid());
            }
            let authored = sources.mutation.get().numeric_lexeme(index).filter(|text| is_finite_numeric_lexeme(text)).ok_or_else(invalid)?;
            let candidate = leaf.map(|leaf| leaf.borrowed(patch, effect)).transpose()?;
            let decision = match candidate {
                Some(site) if site.path < path => return Err(invalid()),
                Some(site) if site.path == path => {
                    if authored == original || !std::ptr::eq(site.old, original) || site.new != authored { return Err(invalid()); }
                    NumericPatchDecision::Replace
                }
                _ if authored == original => NumericPatchDecision::Keep,
                _ => return Err(invalid()),
            };
            self.checked += 1;
            self.changed += usize::from(decision == NumericPatchDecision::Replace);
            self.previous_path = Some(path);
            *output = Some(decision);
            Ok(())
        })
    }

    /// 📏 Quotes transfer of the finished coverage receipt.
    pub fn finish_demand() -> RetirementDemand { fixed(size_of::<Option<OriginalNumericPatchReceipt>>()) }

    /// 🧾 Issues coverage only after checking all coordinates and the entire exact sparse patch.
    pub fn finish<M>(&self, sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, coordinates: &OriginalBatchCoordinateSelection, scanned: &OriginalSparseTextPatch, exclusion: &OriginalArrayExclusionProof, output: &mut Option<OriginalNumericPatchReceipt>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::finish_demand(), 10, |effect| {
            self.authority.verify(sources, patch, effect)?;
            if output.is_some() || self.checked != self.authored
                || self.authored != coordinates.completed_coordinate_count(sources, effect)?
                || self.changed != scanned.completed_leaf_count(patch, effect)?
            {
                return Err(invalid());
            }
            exclusion.verify(&self.authority.source)?;
            *output = Some(OriginalNumericPatchReceipt { authority: self.authority, changed: self.changed });
            Ok(())
        })
    }
}

impl OriginalNumericPatchReceipt {
    /// 🔎 Rechecks the original sources before lending the verified replacement count.
    pub fn check<M>(&self, sources: &NumericWorksheetSources<'_, M>, patch: &SparseTextSites<'_>, output: &mut Option<usize>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, fixed(size_of::<Option<usize>>()), 6, |effect| {
            self.authority.verify(sources, patch, effect)?;
            if output.is_some() { return Err(invalid()); }
            *output = Some(self.changed);
            Ok(())
        })
    }
}

fn invalid() -> ValueError { ValueError::invariant("numeric patch does not cover the exact original authored decisions") }
