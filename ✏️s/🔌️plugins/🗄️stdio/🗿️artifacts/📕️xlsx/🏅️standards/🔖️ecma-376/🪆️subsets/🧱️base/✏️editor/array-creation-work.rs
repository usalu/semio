//! 🧮 Drives retained XLSX array creation from the original command to a Store emission.

use super::{
    array_anchor_work::ArrayAnchorWork,
    array_creation_publication::ArrayCreationPublication,
};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::{Emit, retained_command::{ArtifactCommandSnapshotRead, __job::{OriginalTurnFailure, StepContext}}};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use semio_s_artifact_stdio_xlsx_base_reference_work::array_anchor_revision::{ArrayAnchorRevision, ArrayAnchorRevisionStep};
use semio_s_artifact_stdio_xlsx_base_commands::{
    XlsxEditorCommand, array_preview::{ArrayVacancyScan, NumericPreview},
    retained_source::{array_creation_transfer::ArrayCreationTransfer, preview_close::ArrayPreviewRetirement}, worksheet_work::{ArrayWorksheetStep, ArrayWorksheetWork},
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
    XlsxMutation, recalculation::ArrayCreationPreview,
};
use std::sync::Arc;

/// 🚦 Reports the next host action for one array creation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayCreationStep {
    Pending,
    InvalidRange,
    InvalidFormula,
    Unavailable,
    Refused(&'static str),
    CloseRequired,
    Emitted,
}

/// 🔗 Retains the initiating command's exact worksheet and all intermediate owners.
#[derive(Default)]
pub struct ArrayCreationWork {
    worksheet: ArrayWorksheetWork,
    preview: Option<ArrayCreationPreview>,
    numeric: Option<NumericPreview>,
    vacancy: ArrayVacancyScan,
    anchor: ArrayAnchorWork,
    revision: ArrayAnchorRevision,
    publication: ArrayCreationPublication,
    preview_close: Option<ArrayPreviewRetirement>,
}

impl ArrayCreationWork {
    /// 📥 Admits the original owned command input.
    pub fn receive(
        &mut self,
        command: &mut SnapshotEditingCommand<XlsxEditorCommand>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.worksheet.receive(command, cx)
    }

    /// 📏 Reports the staged Store work rows, including the inverse footprint.
    pub fn declared_rows(&self) -> usize { self.publication.declared_rows() }

    /// 📣️ Localizes the current work phase while the original command remains in flight.
    pub fn progress_preview(&self) -> &'static [u8] {
        if self.publication.has_proof() {
            r#"{"en":"Saving the array formula","de":"Matrixformel wird gespeichert"}"#.as_bytes()
        } else if self.preview.is_some() || self.numeric.is_some() {
            r#"{"en":"Calculating the array formula","de":"Matrixformel wird berechnet"}"#.as_bytes()
        } else {
            r#"{"en":"Checking the worksheet and array range","de":"Arbeitsblatt und Matrixbereich werden geprüft"}"#.as_bytes()
        }
    }

    /// 📏 Quotes the next command action for the host scheduler.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.numeric.is_none() && self.preview.is_none() { return self.worksheet.demand(copy); }
        if self.vacancy.unavailable() { return Ok(RetirementDemand::default()); }
        if self.revision.proof().is_some() && !self.publication.has_proof() {
            return Ok(ArrayCreationTransfer::receive_demand());
        }
        if self.publication.has_proof() {
            if !self.revision.is_retired() { return self.revision.close_demand(); }
            if !self.anchor.is_retired() {
                return self.anchor.close_demand(self.numeric.as_ref().ok_or_else(missing_numeric)?, copy);
            }
            if self.publication.declared_rows() != 0 && !self.publication.is_complete() {
                return Ok(ArrayCreationPublication::seal_demand());
            }
            return self.publication.demand(1);
        }
        if self.anchor.is_staged() || self.revision.has_started() { return self.revision.demand(); }
        let Some(numeric) = self.numeric.as_ref() else { return Ok(NumericPreview::receive_demand()); };
        if self.anchor_input_ready(numeric) {
            self.anchor.demand(numeric, self.worksheet.original_read().ok_or_else(missing_read)?)
        } else {
            self.vacancy.demand(numeric)
        }
    }

    /// 📉 Quotes the next original-source retirement without external snapshot inputs.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.revision.is_retired() { return self.revision.close_demand(); }
        if self.worksheet.original_read().is_some() {
            if !self.publication.is_retired() { return self.publication.close_demand(copy); }
            if let Some(numeric) = self.numeric.as_ref() {
                if !self.anchor.is_retired() { return self.anchor.close_demand(numeric, copy); }
                let vacancy = self.vacancy.close_demand();
                if vacancy.copy_bytes != 0 { return Ok(vacancy); }
                if numeric.has_preview() {
                    let demand = numeric.preview_close_demand()?;
                    return Ok(if has_preview_close_work(demand) { demand } else { NumericPreview::return_preview_demand() });
                }
            }
            if let Some(retirement) = self.preview_close.as_ref() {
                return if retirement.is_empty() { Ok(ArrayPreviewRetirement::retirement_demand()) } else { retirement.demand(copy) };
            }
            if self.preview.is_some() { return Ok(ArrayPreviewRetirement::receive_demand()); }
        }
        self.worksheet.close_demand(copy)
    }

    fn anchor_input_ready(&self, numeric: &NumericPreview) -> bool {
        self.anchor.has_target() || numeric.anchor_ready() && self.vacancy.close_demand().copy_bytes == 0
    }

    /// ⏭ Performs one paid command action or returns the terminal emission.
    pub fn advance(
        &mut self,
        source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>,
        snapshot: &Arc<XlsxSnapshot>,
        output: &mut Option<Emit<XlsxMutation>>,
        cx: &mut StepContext<'_>,
    ) -> Result<ArrayCreationStep, OriginalTurnFailure> {
        use ArrayCreationStep as Step;
        if cx.is_cancelled() { return Ok(Step::CloseRequired); }
        if output.is_some() {
            return Err(ValueError::invariant("array creation emission slot is occupied").into());
        }
        if self.vacancy.unavailable() { return Ok(Step::Unavailable); }
        let generation = source.operation.generation;
        let revision = source.operation.canonical_base_revision;
        if self.numeric.is_none() && self.preview.is_none() {
            let step = self.worksheet.advance(source, snapshot, &mut self.preview, cx)?;
            return Ok(match step {
                ArrayWorksheetStep::InvalidRange => Step::InvalidRange,
                ArrayWorksheetStep::InvalidFormula => Step::InvalidFormula,
                ArrayWorksheetStep::Refused(reason) => Step::Refused(reason),
                _ => Step::Pending,
            });
        }
        if let Some(proof) = self.revision.proof().filter(|_| !self.publication.has_proof()) {
            let numeric = self.numeric.as_ref().ok_or_else(missing_numeric)?;
            self.publication.capture(numeric, proof, generation, revision, snapshot, cx)?;
            return Ok(Step::Pending);
        }
        if self.publication.has_proof() {
            if !self.revision.is_retired() {
                let (staging, target, _, _) = self.anchor.insertion_slots();
                cx.with_original_retirement(|cx| self.revision.close(&mut self.worksheet, target, staging, cx))?;
                return Ok(Step::Pending);
            }
            let read = self.worksheet.original_read().ok_or_else(missing_read)?;
            if !self.anchor.is_retired() {
                let numeric = self.numeric.as_mut().ok_or_else(missing_numeric)?;
                cx.with_original_retirement(|cx| self.anchor.close(numeric, read, cx))?;
            } else if self.publication.declared_rows() == 0 {
                let numeric = self.numeric.as_mut().ok_or_else(missing_numeric)?;
                self.publication.advance(numeric, read, 1, cx)?;
            } else if !self.publication.is_complete() {
                self.publication.seal(read, 1, cx)?;
            } else if self.publication.finish(read, output, cx)? {
                return Ok(Step::Emitted);
            }
            return Ok(Step::Pending);
        }
        if self.anchor.is_staged() || self.revision.has_started() {
            let (staging, target, _, _) = self.anchor.insertion_slots();
            let step = self.revision.advance(&mut self.worksheet, target, staging, source, snapshot, cx)?;
            return Ok(if step == ArrayAnchorRevisionStep::CloseRequired { Step::CloseRequired } else { Step::Pending });
        }
        if self.numeric.as_ref().is_some_and(|numeric| self.anchor_input_ready(numeric)) {
            let numeric = self.numeric.as_mut().expect("selected original numeric preview");
            let read = self.worksheet.original_read().ok_or_else(missing_read)?;
            self.anchor.advance(numeric, read, generation, revision, snapshot, cx)?;
        } else {
            self.worksheet.advance_numeric_preview(source, snapshot, &mut self.preview, &mut self.numeric, &mut self.vacancy, cx)?;
        }
        Ok(Step::Pending)
    }

    /// ♻️ Returns the owned command, read and intermediate allocations after completion or cancellation.
    pub fn close(
        &mut self,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.revision.is_retired() {
            let (staging, target, _, _) = self.anchor.insertion_slots();
            self.revision.close(&mut self.worksheet, target, staging, cx)?;
            return Ok(false);
        }
        if let Some(read) = self.worksheet.original_read() {
            if !self.publication.is_retired() {
                self.publication.close(read, cx)?;
                return Ok(false);
            }
            if let Some(numeric) = self.numeric.as_mut() {
                if !self.anchor.is_retired() {
                    self.anchor.close(numeric, read, cx)?;
                    return Ok(false);
                }
                if self.vacancy.close_demand().copy_bytes != 0 {
                    self.vacancy.close(numeric, read, cx)?;
                    return Ok(false);
                }
                if numeric.has_preview() {
                    let demand = numeric.preview_close_demand()?;
                    if has_preview_close_work(demand) {
                        numeric.close_preview_step(read, cx)?;
                    } else {
                        numeric.return_preview(read, &mut self.preview, cx)?;
                    }
                    return Ok(false);
                }
            }
            if let Some(retirement) = self.preview_close.as_mut() {
                if retirement.is_empty() {
                    ArrayPreviewRetirement::retire(&mut self.preview_close, read, cx)?;
                } else {
                    retirement.close_step(read, cx)?;
                }
                return Ok(false);
            }
            if self.preview.is_some() {
                ArrayPreviewRetirement::receive(read, &mut self.preview, &mut self.preview_close, cx)?;
                return Ok(false);
            }
        }
        if !self.worksheet.terminal_is_empty() {
            self.worksheet.close_step(cx)?;
        }
        if self.worksheet.terminal_is_empty() && !self.terminal_is_empty() {
            return Err(ValueError::invariant("array command still retains owners after the worksheet read returned").into());
        }
        Ok(self.terminal_is_empty())
    }

    /// ✅ Reports complete retirement of the command, worksheet and all dependent owners.
    pub fn terminal_is_empty(&self) -> bool {
        self.worksheet.terminal_is_empty() && self.preview.is_none()
            && self.numeric.as_ref().is_none_or(|numeric| !numeric.has_preview())
            && self.vacancy.close_demand().copy_bytes == 0
            && self.anchor.is_retired() && self.revision.is_retired() && self.publication.is_retired()
            && self.preview_close.is_none()
    }
}

fn missing_numeric() -> ValueError { ValueError::invariant("array creation original numeric preview is absent") }
fn missing_read() -> ValueError { ValueError::invariant("array creation original worksheet read is absent") }

fn has_preview_close_work(demand: RetirementDemand) -> bool {
    demand.copy_bytes != 0 || demand.capacity_bytes != 0 || demand.release_bytes != 0
}
