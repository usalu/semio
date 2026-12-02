//! ♻️ Staged original-source retirement for XLSX prefix owners.
use super::{GuardedArrayPrefix, array_prefix_types::*, XlsxSnapshot};
use semio_framework_job::{close_original_retained_step, close_original_source_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use std::sync::Arc;
use store::os_store::snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_admit_shared_lease, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands, artifact_retirement_shared_lease_birth_demands};

#[derive(Default)]
pub(super) struct PrefixClose {
    text: Option<String>,
    worksheet: Option<XlsxWorksheetAddress>,
    creation: Option<CreateArrayFormula>,
    alias: Option<Arc<XlsxSnapshot>>,
    active: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl PrefixClose {
    pub(super) fn is_empty(&self) -> bool {
        self.text.is_none() && self.worksheet.is_none() && self.creation.is_none()
            && self.alias.is_none() && self.active.is_none()
    }

    fn demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(active) = &self.active { return artifact_retirement_box_demands(active, copy); }
        if self.text.is_some() { return artifact_retirement_owned_birth_demands(&self.text); }
        if self.worksheet.is_some() { return artifact_retirement_owned_birth_demands(&self.worksheet); }
        if self.creation.is_some() { return artifact_retirement_owned_birth_demands(&self.creation); }
        artifact_retirement_shared_lease_birth_demands(&self.alias)
    }

    fn receive(&mut self, payload: PrefixRetirementPayload) {
        debug_assert!(self.is_empty());
        match payload {
            PrefixRetirementPayload::Text(text) => self.text = Some(text),
            PrefixRetirementPayload::Worksheet(worksheet) => self.worksheet = Some(worksheet),
            PrefixRetirementPayload::Preview { snapshot, creation } => {
                self.creation = creation;
                self.alias = Some(snapshot);
            }
            PrefixRetirementPayload::SnapshotAlias(snapshot) => self.alias = Some(snapshot),
        }
    }

    fn settle(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = self.demands(cx.retained_grant().maximum_copy_bytes)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if self.active.is_some() {
                return artifact_retirement_box_close_step(&mut self.active, effect.grant().maximum_copy_bytes, effect);
            }
            let turn = if self.text.is_some() {
                artifact_retirement_admit_owned(&mut self.text, &mut self.active, effect)
            } else if self.worksheet.is_some() {
                artifact_retirement_admit_owned(&mut self.worksheet, &mut self.active, effect)
            } else if self.creation.is_some() {
                artifact_retirement_admit_owned(&mut self.creation, &mut self.active, effect)
            } else {
                artifact_retirement_admit_shared_lease(&mut self.alias, &mut self.active, effect)
            };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(OriginalRetirementFailure::from), work: turn.work })
        })
    }
}

impl GuardedArrayPrefix {
    /// 📏 Quotes the next owned prefix close, then the original read after those owners settle.
    pub fn close_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.retirement.is_empty() { return self.retirement.demands(copy); }
        if let PrefixDemand::Release(bytes) = self.prefix.next_release() {
            return Ok(RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() });
        }
        if let Some(bytes) = self.prefix.next_close_payload_bytes() {
            return Ok(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() });
        }
        self.source.close_demands(copy)
    }

    /// ♻️ Settles the prefix while keeping the originating Store read alive.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("xlsx prefix close was not begun").into()); }
        if !self.retirement.is_empty() { return self.retirement.settle(cx); }
        if self.prefix.terminal_is_empty() {
            if self.source.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
            return self.source.close_step(cx);
        }
        let demand = self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        close_original_retained_step(cx, demand, |grant| {
            let result = if demand.release_bytes != 0 {
                let released = self.prefix.release(grant.maximum_release_bytes);
                if released == demand.release_bytes {
                    Ok(RetainedCloneProgress { copied_items: 1, released_bytes: released, ..Default::default() })
                } else {
                    Err(ValueError::invariant("xlsx allocated scratch release differs from its quote"))
                }
            } else {
                let transfer = if !self.prefix.lookup_binding_retired() {
                    self.prefix.retire_lookup_binding(grant.maximum_copy_bytes)
                } else {
                    let mut payload = None;
                    self.prefix.take_close_payload(grant.maximum_copy_bytes, &mut payload).map(|taken| {
                        if let Some(payload) = payload { self.retirement.receive(payload); }
                        taken
                    })
                };
                match transfer {
                    Ok(true) => Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }),
                    Ok(false) => Err(ValueError::invariant("xlsx funded prefix transfer did not progress")),
                    Err(detail) => Err(ValueError::invariant(detail)),
                }
            };
            RetainedWorkOutcome { result: result.map(RetainedCloneStep::Progress), work: 1 }
        })
    }

    /// ✅ Confirms both the prefix and its Store-issued read have retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.prefix.terminal_is_empty() && self.retirement.is_empty() && self.source.terminal_is_empty()
    }
}
