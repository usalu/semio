//! 🪢 Paid original projections for authored array-anchor edits.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxWorksheetAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{array_anchor_lexemes::ArrayAnchorCoordinates, formula::content::FormulaContentCursor};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🧮 Borrows the existing SetArrayAnchor payload without reconstructing any owned field.
pub struct ArrayAnchorFields<'a> {
    pub worksheet: &'a XlsxWorksheetAddress,
    pub first_row: u32, pub first_col: u32, pub last_row: u32, pub last_col: u32,
    pub row_index: Option<usize>, pub child_index: usize,
    pub result_revision: &'a String, pub formula: &'a Option<String>,
}

/// 🪢 Selects only the original vocabulary-specific array-anchor leaf in constant work.
pub trait ArrayAnchorMutationSource { fn array_anchor_fields(&self) -> Option<ArrayAnchorFields<'_>>; }

/// 🧷 Original Store-issued worksheet, revisions and formula slot, plus bounded coordinates.
#[derive(Clone, Copy)]
pub struct ArrayAnchorOriginalSources<'a> {
    mutation: Identity, issuer: OriginalSourceTurnIssuerIdentity,
    worksheet: RetainedCloneRef<'a, XlsxWorksheetAddress>, path: RetainedCloneRef<'a, String>, worksheet_revision: RetainedCloneRef<'a, String>,
    result_revision: RetainedCloneRef<'a, String>, formula: RetainedCloneRef<'a, Option<String>>,
    coordinates: ArrayAnchorCoordinates, row_index: Option<usize>, child_index: usize,
}
impl<'a> ArrayAnchorOriginalSources<'a> {
    /// 📍 Borrows the exact issued worksheet address.
    pub fn worksheet(&self) -> RetainedCloneRef<'a, XlsxWorksheetAddress> { self.worksheet }
    /// 📂 Borrows the exact original worksheet part path.
    pub fn part_path(&self) -> RetainedCloneRef<'a, String> { self.path }
    /// 🔑 Borrows the original worksheet revision token.
    pub fn worksheet_revision(&self) -> RetainedCloneRef<'a, String> { self.worksheet_revision }
    /// 🔐 Borrows the originally authored result revision token.
    pub fn result_revision(&self) -> RetainedCloneRef<'a, String> { self.result_revision }
    /// 🧮 Borrows the exact optional formula slot, including removal's `None`.
    pub fn formula_slot(&self) -> RetainedCloneRef<'a, Option<String>> { self.formula }
    /// 📐 Borrows validated bounded coordinate lexemes.
    pub fn coordinates(&self) -> &ArrayAnchorCoordinates { &self.coordinates }
    /// 📍 Reports the original optional physical row index.
    pub fn row_index(&self) -> Option<usize> { self.row_index }
    /// 📍 Reports the original physical child index.
    pub fn child_index(&self) -> usize { self.child_index }
    /// ✅ Distinguishes creation from removal without reading cached worksheet values.
    pub fn is_creation(&self) -> bool { self.formula.get().is_some() }

    /// 📏 Quotes reissuing the exact authored formula string when present.
    pub fn formula_quote() -> Result<(RetirementDemand, u64), ValueError> { quote::<Option<String>, String>(1) }

    /// 📤 Projects the original formula string under the same Store issuer.
    pub fn formula(&self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, String>, RetainedCloneProgress)>> {
        run(effect, |effect| {
            self.check(effect)?;
            if self.formula.get().is_none() { return Ok(None); }
            let (demand, work) = Self::formula_quote()?;
            if !granted(effect, demand, work)? { return Ok(None); }
            let mut mark = RetainedCloneProgress::default();
            let value = project(self.formula, 0, 1, Option::as_ref, effect, &mut mark)?;
            Ok(Some((value, mark)))
        })
    }

    fn identities(&self) -> [Identity; 4] { [self.mutation, self.worksheet.reference_identity(), self.result_revision.reference_identity(), self.formula.reference_identity()] }
    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> { if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); } Ok(()) }
}

/// 📏 Quotes five exact Store projections and bounded coordinate validation.
pub fn array_anchor_source_quote<M>() -> Result<(RetirementDemand, u64), ValueError> {
    let mut total = (fixed(size_of::<ArrayAnchorOriginalSources<'_>>()), 64);
    for next in [quote::<M, XlsxWorksheetAddress>(2)?, quote::<XlsxWorksheetAddress, String>(1)?, quote::<XlsxWorksheetAddress, String>(1)?, quote::<M, String>(2)?, quote::<M, Option<String>>(2)?] { total = add(total, next)?; }
    Ok(total)
}

/// 📥 Projects all exact original fields without cloning authored strings or formula text.
/// The result proves payload identity and coordinate bounds; it does not prove worksheet vacancy or revision.
pub fn project_array_anchor_sources<'a, M: ArrayAnchorMutationSource>(mutation: RetainedCloneRef<'a, M>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(ArrayAnchorOriginalSources<'a>, RetainedCloneProgress)>> {
    let before = effect.performed_work(); let mut mark = RetainedCloneProgress::default();
    let result = (|| {
        let (demand, work) = array_anchor_source_quote::<M>()?;
        if !granted(effect, demand, work)? { return Ok(None); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
        let worksheet = project(mutation, 0, 2, |value| Some(value.array_anchor_fields()?.worksheet), effect, &mut mark)?;
        let path = project(worksheet, 0, 1, |value| Some(&value.part_path), effect, &mut mark)?;
        let worksheet_revision = project(worksheet, 1, 1, |value| Some(&value.revision), effect, &mut mark)?;
        let result_revision = project(mutation, 1, 2, |value| Some(value.array_anchor_fields()?.result_revision), effect, &mut mark)?;
        let formula = project(mutation, 2, 2, |value| Some(value.array_anchor_fields()?.formula), effect, &mut mark)?;
        if !effect.performed(64)? { return Err(fault()); }
        mark = mark.checked_add(progress(fixed(size_of::<ArrayAnchorOriginalSources<'_>>())))?;
        let fields = mutation.get().array_anchor_fields().ok_or_else(fault)?;
        if !std::ptr::eq(fields.worksheet, worksheet.get()) || !std::ptr::eq(fields.result_revision, result_revision.get()) || !std::ptr::eq(fields.formula, formula.get()) { return Err(fault()); }
        let coordinates = ArrayAnchorCoordinates::new(fields.first_row, fields.first_col, fields.last_row, fields.last_col).map_err(ValueError::invariant)?;
        Ok(Some((ArrayAnchorOriginalSources { mutation: mutation.reference_identity(), issuer, worksheet, path, worksheet_revision, result_revision, formula, coordinates, row_index: fields.row_index, child_index: fields.child_index }, mark)))
    })().map_err(|error| { let total = mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) });
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}

/// 🚦 Reports one authored formula-content scan or its exact completed result.
pub enum ArrayAnchorContentStep { Progress(RetainedCloneProgress), NeedWork(usize), Ready(RetainedCloneProgress, bool) }

/// 🧮 Checks the original creation formula incrementally; removal has no authored formula.
pub struct ArrayAnchorContentGuard {
    sources: [Identity; 4], issuer: OriginalSourceTurnIssuerIdentity, cursor: FormulaContentCursor, result: Option<bool>,
}
impl ArrayAnchorContentGuard {
    /// 📏 Quotes fixed guard admission or return.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }
    /// 📥 Binds the exact original formula slot and issuing Source.
    pub fn receive(sources: ArrayAnchorOriginalSources<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::custody_demand(); if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand); sources.check(effect).map_err(|error| error.with_retained_progress(mark))?;
        *output = Some(Self { sources: sources.identities(), issuer: sources.issuer, cursor: Default::default(), result: sources.formula.get().is_none().then_some(true) });
        Ok(RetainedCloneStep::Complete(mark))
    }
    /// 📏 Quotes one bounded Unicode-content scan.
    pub fn next_demand(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.result.is_some() { return Ok((RetirementDemand::default(), 0)); }
        let work = u64::try_from(maximum.min(128)).ok().and_then(|n| n.checked_add(1)).ok_or_else(fault)?;
        Ok((fixed(size_of::<Self>()), work))
    }
    /// ⏭ Checks no more than the requested formula characters.
    pub fn advance(&mut self, sources: ArrayAnchorOriginalSources<'_>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<ArrayAnchorContentStep> {
        run(effect, |effect| {
            if self.sources != sources.identities() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            if let Some(result) = self.result { return Ok(ArrayAnchorContentStep::Ready(Default::default(), result)); }
            if maximum == 0 { return Ok(ArrayAnchorContentStep::NeedWork(1)); }
            let (demand, work) = self.next_demand(maximum)?; if !granted(effect, demand, work)? || !effect.performed(1)? { return Ok(ArrayAnchorContentStep::Progress(Default::default())); }
            let mark = progress(demand); let formula = sources.formula.get().as_deref().ok_or_else(|| fault().with_retained_progress(mark))?;
            let (used, result) = self.cursor.advance(formula, maximum.min(128));
            if used > maximum.min(128) || !effect.performed(used as u64)? { return Err(fault().with_retained_progress(mark)); }
            self.result = result;
            Ok(match result { Some(valid) => ArrayAnchorContentStep::Ready(mark, valid), None => ArrayAnchorContentStep::Progress(mark) })
        })
    }
    /// 🔎 Reads content eligibility only for the same original projected fields.
    pub fn content_valid(&self, sources: ArrayAnchorOriginalSources<'_>) -> Option<bool> { (self.sources == sources.identities() && self.issuer == sources.issuer).then_some(self.result).flatten() }
    /// ♻ Returns the allocation-free guard under its original Source issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = Self::custody_demand(); if !granted(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand); if effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(mark)); }
        *output = None; Ok(RetainedCloneStep::Complete(mark))
    }
}

fn quote<T, U>(accessor: u64) -> Result<(RetirementDemand, u64), ValueError> { Ok((RetainedCloneRef::<T>::projection_demand::<U>(), RetainedCloneRef::<T>::projection_work_demand(accessor)?)) }
fn add(a: (RetirementDemand,u64), b: (RetirementDemand,u64)) -> Result<(RetirementDemand,u64), ValueError> { Ok((RetirementDemand { copy_bytes: a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?, depth: a.0.depth.max(b.0.depth), ..Default::default() }, a.1.checked_add(b.1).ok_or_else(fault)?)) }
fn project<'a, T, U>(source: RetainedCloneRef<'a,T>, discriminator: usize, accessor: u64, read: impl FnOnce(&'a T) -> Option<&'a U>, effect: &mut RetainedAllocationEffect<'_>, mark: &mut RetainedCloneProgress) -> Result<RetainedCloneRef<'a,U>,ValueError> {
    let (_,work)=quote::<T,U>(accessor)?; if !effect.performed(work)? { return Err(fault()); }
    let turn=source.project_paid(discriminator,accessor,work,effect.grant(),|value|RetainedWorkOutcome{result:read(value).ok_or_else(fault),work:u128::from(accessor)});
    if turn.work!=u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); }
    let (value,progress)=turn.result?.ok_or_else(fault)?; *mark=mark.checked_add(progress)?; Ok(value)
}
fn run<T>(effect:&mut RetainedAllocationEffect<'_>,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->RetainedWorkOutcome<T>{let before=effect.performed_work();let result=f(effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}
fn granted(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("array anchor changed its original payload or Source issuer")}
