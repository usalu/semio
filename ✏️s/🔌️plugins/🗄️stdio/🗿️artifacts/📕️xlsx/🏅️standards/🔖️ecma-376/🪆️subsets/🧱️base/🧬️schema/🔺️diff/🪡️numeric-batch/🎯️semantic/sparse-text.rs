//! 🧷 Bounded structure verification for worksheet text-only sparse patches.

use crate::effect::{Identity, fixed, paid, progress};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{XLSX_NUMERIC_BATCH_MAX_CELLS, XLSX_NUMERIC_LEXEME_MAX_BYTES, is_finite_numeric_lexeme};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};
use std::mem::size_of;

const PATH_DEPTH: usize = 5;

#[derive(Clone, Copy)]
struct Binding {
    original: Identity,
    diff: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
}

impl Binding {
    fn verify(&self, sources: &SparseTextSites<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.original != sources.original.reference_identity() || self.diff != sources.diff.reference_identity()
            || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
        {
            return Err(ValueError::invariant("numeric patch original sources changed"));
        }
        Ok(())
    }
}

/// 🔒 Holds the original worksheet root and its issued original sparse document patch.
pub struct SparseTextSites<'a> {
    pub original: RetainedCloneRef<'a, XmlNode>,
    pub diff: RetainedCloneRef<'a, XmlDiff>,
}

/// 🚦 Reports whether the text-only shape has been fully authenticated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SparseTextStatus { Pending, Complete, Refused }

/// 🔎 Traverses one original sparse patch in physical index order with fixed traversal state.
pub struct OriginalSparseTextPatch {
    binding: Binding,
    slots: [usize; PATH_DEPTH],
    depth: usize,
    yielded: usize,
    status: SparseTextStatus,
}

/// 📍 Identifies one text replacement within the exact original worksheet and patch.
pub struct OriginalSparseTextLeaf {
    binding: Binding,
    slots: [usize; PATH_DEPTH],
    path: [usize; PATH_DEPTH],
}

/// 🪪 Borrows exact old and new text under a successfully verified leaf.
pub struct SparseTextSite<'a> {
    pub path: [usize; PATH_DEPTH],
    pub old: &'a str,
    pub new: &'a str,
}

impl OriginalSparseTextPatch {
    /// 📏 Quotes fixed initialization from the held original sources.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🌱 Binds the exact worksheet and patch before inspecting any child changes.
    pub fn receive(sources: &SparseTextSites<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::receive_demand(), 2, |effect| {
            let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric patch requires original Source"))?.issuer();
            if output.is_some() { return Err(ValueError::invariant("numeric patch cursor output occupied")); }
            let diff = sources.diff.get();
            if diff.prolog.is_some() || diff.epilog.is_some() || diff.declaration.is_some() || diff.doctype.is_some() || diff.root.is_none() {
                return Err(invalid_shape());
            }
            *output = Some(Self {
                binding: Binding { original: sources.original.reference_identity(), diff: sources.diff.reference_identity(), issuer },
                slots: [0; PATH_DEPTH], depth: 0, yielded: 0, status: SparseTextStatus::Pending,
            });
            Ok(())
        })
    }

    /// 🛑 Reports the status without publishing any edit.
    pub fn status(&self) -> SparseTextStatus { self.status }

    pub(crate) fn completed_leaf_count(&self, sources: &SparseTextSites<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
        self.binding.verify(sources, effect)?;
        if self.status != SparseTextStatus::Complete { return Err(invalid_shape()); }
        Ok(self.yielded)
    }

    /// 📐 Quotes one fixed tree transition and possible leaf proof.
    pub fn advance_demand() -> RetirementDemand {
        RetirementDemand { depth: PATH_DEPTH + 1, ..fixed(size_of::<Option<OriginalSparseTextLeaf>>() + 3 * size_of::<usize>() + size_of::<SparseTextStatus>()) }
    }

    /// ⏱ Quotes a fixed tree transition and at most the two bounded lexemes at one leaf.
    pub fn advance_work(&self, sources: &SparseTextSites<'_>) -> u64 {
        if self.depth != PATH_DEPTH { return 34; }
        let text = project(sources, &self.slots).and_then(|(old, new, _)| text_leaf(old, new));
        let Ok((old, new)) = text else { return 34; };
        34 + (old.len().min(XLSX_NUMERIC_LEXEME_MAX_BYTES) + new.len().min(XLSX_NUMERIC_LEXEME_MAX_BYTES)) as u64
    }

    /// ⏭ Visits a single sparse branch transition or returns one original-bound text leaf.
    pub fn advance(&mut self, sources: &SparseTextSites<'_>, output: &mut Option<OriginalSparseTextLeaf>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if self.status != SparseTextStatus::Pending { return RetainedWorkOutcome { result: Ok(Some(Default::default())), work: 0 }; }
        let demand = Self::advance_demand();
        paid(effect, demand, self.advance_work(sources), |effect| {
            self.binding.verify(sources, effect)?;
            if output.is_some() { return Err(ValueError::invariant("numeric patch leaf output occupied")); }
            if let Err(error) = self.visit(sources, output) {
                self.status = SparseTextStatus::Refused;
                return Err(error.with_retained_progress(progress(demand)));
            }
            Ok(())
        })
    }

    fn visit(&mut self, sources: &SparseTextSites<'_>, output: &mut Option<OriginalSparseTextLeaf>) -> Result<(), ValueError> {
        let (original, delta, path) = project(sources, &self.slots[..self.depth])?;
        if self.depth == PATH_DEPTH {
            let (old, new) = text_leaf(original, delta)?;
            if self.yielded == XLSX_NUMERIC_BATCH_MAX_CELLS || !is_finite_numeric_lexeme(old) || !is_finite_numeric_lexeme(new) {
                return Err(invalid_shape());
            }
            self.yielded += 1;
            *output = Some(OriginalSparseTextLeaf { binding: self.binding, slots: self.slots, path });
            self.leave();
            return Ok(());
        }
        if !matches!(original, XmlNode::Element { .. }) { return Err(invalid_shape()); }
        let modified = text_branch(delta)?;
        let slot = self.slots[self.depth];
        if let Some(child) = modified.get(slot) {
            if slot > 0 && modified[slot - 1].index >= child.index { return Err(invalid_shape()); }
            self.depth += 1;
            if self.depth < PATH_DEPTH { self.slots[self.depth] = 0; }
        } else if self.depth == 0 {
            self.status = SparseTextStatus::Complete;
        } else {
            self.leave();
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
        self.slots[self.depth] += 1;
    }
}

impl OriginalSparseTextLeaf {
    /// 📑 Quotes projection of the two exact immutable strings through the same sources.
    pub fn inspect_demand() -> RetirementDemand {
        RetirementDemand { depth: PATH_DEPTH + 1, ..fixed(size_of::<Option<SparseTextSite<'_>>>()) }
    }

    /// ⏳ Quotes path resolution through the original trees and final text checks.
    pub fn inspect_work() -> u64 { 34 }

    /// 🔍 Reborrows this leaf from the exact patch and original worksheet.
    pub fn inspect<'a>(&self, sources: &SparseTextSites<'a>, output: &mut Option<SparseTextSite<'a>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::inspect_demand(), Self::inspect_work(), |effect| {
            if output.is_some() { return Err(invalid_shape()); }
            *output = Some(self.borrowed(sources, effect)?);
            Ok(())
        })
    }

    pub(crate) fn borrowed<'a>(&self, sources: &SparseTextSites<'a>, effect: &RetainedAllocationEffect<'_>) -> Result<SparseTextSite<'a>, ValueError> {
        self.binding.verify(sources, effect)?;
        let (original, delta, path) = project(sources, &self.slots)?;
        if path != self.path { return Err(invalid_shape()); }
        let (old, new) = text_leaf(original, delta)?;
        Ok(SparseTextSite { path, old, new })
    }
}

fn project<'a>(sources: &SparseTextSites<'a>, slots: &[usize]) -> Result<(&'a XmlNode, &'a XmlNodeDiff, [usize; PATH_DEPTH]), ValueError> {
    let mut original = sources.original.get();
    let mut delta = sources.diff.get().root.as_ref().ok_or_else(invalid_shape)?;
    let mut path = [0; PATH_DEPTH];
    for (depth, &slot) in slots.iter().enumerate() {
        let XmlNode::Element { children, .. } = original else { return Err(invalid_shape()) };
        let modification = text_branch(delta)?.get(slot).ok_or_else(invalid_shape)?;
        path[depth] = modification.index;
        original = children.get(modification.index).ok_or_else(invalid_shape)?;
        delta = &modification.diff;
    }
    Ok((original, delta, path))
}

fn text_branch(delta: &XmlNodeDiff) -> Result<&[XmlChildModified], ValueError> {
    let XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(children) }) = delta else { return Err(invalid_shape()) };
    if !children.removed.is_empty() || !children.added.is_empty() || children.modified.is_empty() { return Err(invalid_shape()); }
    Ok(&children.modified)
}

fn text_leaf<'a>(original: &'a XmlNode, delta: &'a XmlNodeDiff) -> Result<(&'a str, &'a str), ValueError> {
    let (XmlNode::Text { text: old }, XmlNodeDiff::Replace { node: Some(XmlNode::Text { text: new }) }) = (original, delta) else { return Err(invalid_shape()) };
    Ok((old, new))
}

fn invalid_shape() -> ValueError { ValueError::invariant("numeric worksheet patch is not a bounded ordered finite numeric text replacement") }
