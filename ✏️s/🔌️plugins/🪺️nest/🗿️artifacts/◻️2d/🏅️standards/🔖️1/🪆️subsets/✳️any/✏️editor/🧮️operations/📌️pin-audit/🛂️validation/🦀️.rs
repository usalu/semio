//! 🛂️ Binds exact preview pin validation to the immutable authored packing inputs.

use super::{PinAudit, PinAuditInput, PinAuditInputError, PinAuditRows, PinAuditVerdict, PinFrame, Violation};
use crate::inferences::conversion::ProblemPreparation;
use crate::schema::snapshot::{Nest2dPlacement, Nest2dSnapshot, PackingSourcePreparation};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::change_copy_states::ChangeCopyStates;
use semio_s_plugin_nest_engine::planar::AuditorPreparation;
use std::sync::Arc;

type Source = Arc<Nest2dSnapshot>;

enum Setup {
    Input(PinAuditInput),
    Problem { rows: PinAuditRows, batch: ChangeCopyStates, cursor: ProblemPreparation<Source> },
    Auditor { rows: PinAuditRows, batch: ChangeCopyStates, cursor: AuditorPreparation },
    Audit { batch: ChangeCopyStates, cursor: PinAudit },
    Identity { batch: ChangeCopyStates, cursor: PackingSourcePreparation<Source> },
}

/// 📤️ A proof-bound mutation or an exact refusal, ready for the command's final authority check.
pub enum PinValidationOutcome {
    Accepted(ChangeCopyStates),
    Refused { frame: PinFrame, violation: Violation },
}

/// 🛡️ Drives validation against one immutable document and its admitted displayed frame.
pub struct PinValidation {
    source: Source,
    work: Option<Setup>,
}

impl PinValidation {
    /// 📸️ Captures the exact document, displayed rows and proposed guarded mutation.
    pub fn new(source: Source, displayed: Vec<Nest2dPlacement>, batch: ChangeCopyStates) -> Self {
        let input = PinAuditInput::new(Arc::clone(&source), displayed, batch);
        Self { source, work: Some(Setup::Input(input)) }
    }

    /// ⏭️ Advances the proof by no more than the given number of logical units.
    pub fn advance(&mut self, budget: usize) -> Result<Option<PinValidationOutcome>, PinAuditInputError> {
        for _ in 0..budget {
            let Some(work) = self.work.take() else { return Ok(None) };
            self.work = Some(match work {
                Setup::Input(mut cursor) => match cursor.advance(1)? {
                    Some((batch, rows)) if rows.has_adoptions() => Setup::Problem { rows, batch, cursor: ProblemPreparation::new(Arc::clone(&self.source)) },
                    Some((batch, _)) => return Ok(Some(PinValidationOutcome::Accepted(batch))),
                    None => Setup::Input(cursor),
                },
                Setup::Problem { rows, batch, mut cursor } => match cursor.advance(1) {
                    Some(problem) => Setup::Auditor { rows, batch, cursor: AuditorPreparation::new(problem) },
                    None => Setup::Problem { rows, batch, cursor },
                },
                Setup::Auditor { rows, batch, mut cursor } => {
                    cursor.advance(1);
                    match cursor.into_auditor() {
                        Ok(auditor) => Setup::Audit { batch, cursor: rows.start(Arc::new(auditor)) },
                        Err(cursor) => Setup::Auditor { rows, batch, cursor },
                    }
                }
                Setup::Audit { batch, mut cursor } => {
                    cursor.advance(1);
                    if cursor.verdict().is_none() {
                        Setup::Audit { batch, cursor }
                    } else {
                        match cursor.into_verdict().expect("completed pin audit") {
                            PinAuditVerdict::Accepted => Setup::Identity { batch, cursor: PackingSourcePreparation::new(Arc::clone(&self.source)) },
                            PinAuditVerdict::Refused { frame, violation } => return Ok(Some(PinValidationOutcome::Refused { frame, violation })),
                        }
                    }
                }
                Setup::Identity { mut batch, mut cursor } => match cursor.advance(1) {
                    Some(identity) => {
                        batch.packing_source = Some(identity);
                        return Ok(Some(PinValidationOutcome::Accepted(batch)));
                    }
                    None => Setup::Identity { batch, cursor },
                },
            });
        }
        Ok(None)
    }
}
