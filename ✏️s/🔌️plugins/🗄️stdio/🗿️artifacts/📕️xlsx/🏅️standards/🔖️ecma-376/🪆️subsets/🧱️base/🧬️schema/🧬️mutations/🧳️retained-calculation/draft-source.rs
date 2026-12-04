//! 🧭 Authenticates canonical calculation fields against the selected workbook part.

use super::workbook_source::{project_store_field, projection_quote, WorkbookPart};
use semio_framework_value::{
    retained_clone::{retained_clone_grant_admits, OriginalSourceTurnIssuerIdentity, RetainedCloneRef},
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
const TURN_UNITS: usize = 64;

/// 📋 Borrows the authored workbook target and optional SpreadsheetML node.
pub struct CalculationMutationFields<'a> {
    pub path: &'a String,
    pub node: Option<&'a XmlNode>,
    pub index: Option<usize>,
}

/// 🔌 Lends fields of the canonical typed calculation mutation.
pub trait CalculationMutationSource {
    fn calculation_fields(&self) -> Option<CalculationMutationFields<'_>>;
}

/// 🪪 Binds the authored target to the exact original part before preparing a delta.
pub struct CalculationDraftBinding {
    mutation: Identity,
    part: Identity,
    root: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    compared: usize,
    leading: usize,
    ready: bool,
}

impl CalculationDraftBinding {
    /// 📏 Quotes fixed admission and retirement of the draft proof.
    pub fn custody_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🎟 Receives the canonical mutation and the issued workbook part proof.
    pub fn receive<M: CalculationMutationSource>(
        mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'_>, output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let issuer = issuer(effect)?;
            if output.is_some() || !workbook.issued_by(issuer) { return Err(changed()); }
            let demand = Self::custody_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            let progress = mark(demand);
            if mutation.get().calculation_fields().is_none() {
                return Err(changed().with_retained_progress(progress));
            }
            *output = Some(Self {
                mutation: mutation.reference_identity(), part: workbook.part().reference_identity(),
                root: workbook.root().reference_identity(), issuer, compared: 0, leading: 0, ready: false,
            });
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the next bounded authored path comparison before it runs.
    pub fn quote<M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'_>, maximum: usize,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        let fields = self.fields(mutation, workbook)?;
        if self.ready || maximum == 0 { return Ok((RetirementDemand::default(), 0)); }
        if fields.path.as_bytes().get(self.leading) == Some(&b'/') {
            return Ok((fixed(size_of::<usize>() + size_of::<bool>()), 1));
        }
        let length = fields.path.len().checked_sub(self.leading).ok_or_else(changed)?;
        let expected = workbook.part().get().path.len();
        let bytes = if length == expected {
            length.checked_sub(self.compared).ok_or_else(changed)?.min(maximum).min(TURN_UNITS)
        } else { 0 };
        Ok((fixed(size_of::<usize>() + size_of::<bool>()), bytes.max(1) as u64))
    }

    /// ⏭ Compares immutable path bytes under the exact bound issuer.
    pub fn advance<M: CalculationMutationSource>(
        &mut self, mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'_>, maximum: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            self.check_issuer(effect)?;
            let fields = self.fields(mutation, workbook)?;
            if self.ready { return Ok(Some((true, Default::default()))); }
            let (demand, work) = self.quote(mutation, workbook, maximum)?;
            if !pay(effect, demand, work)? { return Ok(None); }
            let progress = mark(demand);
            let bytes = fields.path.as_bytes();
            if bytes.get(self.leading) == Some(&b'/') {
                self.leading += 1;
                return Ok(Some((false, progress)));
            }
            let name = bytes.get(self.leading..).ok_or_else(changed)?;
            let original = workbook.part().get().path.as_bytes();
            let end = self.compared.saturating_add(work as usize).min(name.len());
            if name.len() != original.len() || name[self.compared..end] != original[self.compared..end] {
                return Err(wrong_part().with_retained_progress(progress));
            }
            self.compared = end;
            self.ready = self.compared == name.len();
            Ok(Some((self.ready, progress)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🎯 Reports the authored presence and insertion position after target authorization.
    pub fn intent<M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'_>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(bool, Option<usize>), ValueError> {
        self.check_issuer(effect)?;
        self.intent_quote(mutation, workbook)
    }

    /// 🔎 Reads presence and insertion position for a demand on the exact authorized sources.
    pub fn intent_quote<M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'_>,
    ) -> Result<(bool, Option<usize>), ValueError> {
        let fields = self.fields(mutation, workbook)?;
        if !self.ready { return Err(changed()); }
        Ok((fields.node.is_some(), fields.index))
    }

    /// 📏 Quotes one paid authored-node projection.
    pub fn authored_quote<M>() -> Result<(RetirementDemand, u64), ValueError> { projection_quote::<M, XmlNode>() }

    /// 📤 Projects the exact authored node, leaving absent nodes and short grants unaltered.
    pub fn authored<'a, M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'a, M>, workbook: &WorkbookPart<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let (present, _) = self.intent(mutation, workbook, effect)?;
            if !present { return Ok(None); }
            project_store_field(mutation, 1, effect, |value| {
                value.calculation_fields().and_then(|fields| fields.node).ok_or_else(changed)
            })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes one paid projection of the original part path.
    pub fn path_quote() -> Result<(RetirementDemand, u64), ValueError> { projection_quote::<XlsxXmlPart, String>() }

    /// 📤 Projects the selected original part path for the independently funded diff and inverse.
    pub fn path<'a, M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'_, M>, workbook: &WorkbookPart<'a>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, String>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            self.intent(mutation, workbook, effect)?;
            project_store_field(workbook.part(), 0, effect, |part| Ok(&part.path))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes the authored canonical path projection for the inverse mutation.
    pub fn inverse_path_quote<M>() -> Result<(RetirementDemand, u64), ValueError> { projection_quote::<M, String>() }

    /// 📤 Projects the exact authored path, distinct from the stored XML part key.
    pub fn inverse_path<'a, M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'a, M>, workbook: &WorkbookPart<'_>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, String>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            self.intent(mutation, workbook, effect)?;
            project_store_field(mutation, 0, effect, |value| value.calculation_fields().map(|fields| fields.path).ok_or_else(changed))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ♻ Retires the proof under the original Source issuer without any source borrow.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(proof) = output.as_ref() else { return Ok(None); };
            proof.check_issuer(effect)?;
            let demand = Self::custody_demand();
            if !pay(effect, demand, 1)? { return Ok(None); }
            *output = None;
            Ok(Some(mark(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn fields<'a, M: CalculationMutationSource>(
        &self, mutation: RetainedCloneRef<'a, M>, workbook: &WorkbookPart<'_>,
    ) -> Result<CalculationMutationFields<'a>, ValueError> {
        if self.mutation != mutation.reference_identity() || self.part != workbook.part().reference_identity()
            || self.root != workbook.root().reference_identity() || !workbook.issued_by(self.issuer)
        { return Err(changed()); }
        mutation.get().calculation_fields().ok_or_else(changed)
    }

    fn check_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if issuer(effect)? == self.issuer { Ok(()) } else { Err(changed()) }
    }
}

fn issuer(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
    effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(changed)
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && retained_clone_grant_admits(effect.grant(), demand)
        && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

fn mark(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("calculation draft changed its original workbook or mutation") }
fn wrong_part() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "calculation properties require the workbook part") }
