//! 🛡️ Issues and retires the worksheet authority under the original Store turn.
use super::{ingress::ArrayWorksheetIngress, scratch::run_work};
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands};
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{
    WorksheetAddressCursor, XlsxWorksheetAddress, XlsxWorksheetAuthority,
};
use std::{mem::size_of, sync::{Arc, Weak}};

type IssuedSource = (OriginalSourceBinding, (usize, u16, u64));

#[derive(Default)]
pub struct WorksheetAuthorityWork {
    issued: Option<IssuedSource>,
    authority: Option<XlsxWorksheetAuthority>,
    address: Option<XlsxWorksheetAddress>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl WorksheetAuthorityWork {
    /// 📏 Quotes transfer of already allocated address fields and the weak snapshot binding.
    pub fn finish_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: 2 * size_of::<XlsxWorksheetAddress>() + size_of::<Option<XlsxWorksheetAuthority>>()
                + size_of::<Option<IssuedSource>>() + size_of::<Weak<XlsxSnapshot>>() + size_of::<u8>(),
            depth: 1, ..Default::default()
        }
    }

    /// 📥 Publishes only the issuer-bound cursor's completed address without copying its payload.
    pub fn finish(
        &mut self, ingress: &ArrayWorksheetIngress, cursor: &mut WorksheetAddressCursor, source: &OriginalWorksheetRead,
        owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.issued.is_some() || !self.terminal_is_empty() {
            return Err(ValueError::invariant("worksheet authority was already issued").into());
        }
        ingress.check_cursor(cursor, source)?;
        let (read, generation, revision) = source.scratch_issuer(cx)?;
        if !std::ptr::eq(read.get(), owner.as_ref()) {
            return Err(ValueError::invariant("worksheet authority requires its original snapshot").into());
        }
        let lease = read.lease_identity().ok_or_else(|| ValueError::invariant("worksheet authority requires its original lease"))?;
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::finish_demand();
        run_work(cx, demand, |effect| {
            let result = (|| {
                if !read.commit_authority_matches(generation, revision) {
                    return Err(ValueError::invariant("worksheet authority Store revision changed"));
                }
                if effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                self.authority = Some(cursor.finish_authority(owner).map_err(ValueError::invariant)?);
                self.issued = Some((binding, lease));
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                }))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })
    }

    /// 🧷 Lends the exact issued output to the preview's own funded transfer.
    pub fn preview_input(&mut self, source: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<&mut Option<XlsxWorksheetAuthority>, ValueError> {
        self.check_source(source, cx)?;
        Ok(&mut self.authority)
    }

    /// 📉 Quotes weak-binding removal or one address retirement step.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.authority.is_some() {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Option<XlsxWorksheetAuthority>>() + size_of::<Option<XlsxWorksheetAddress>>(),
                depth: 1, ..Default::default()
            });
        }
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, copy); }
        artifact_retirement_owned_birth_demands(&self.address)
    }

    /// ♻️ Returns the authority and its variable-sized address before original Store read retirement.
    pub fn close_step(
        &mut self, source: &OriginalWorksheetRead, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if !cx.original_retirement_active() {
            return Err(ValueError::invariant("worksheet authority needs original retirement").into());
        }
        self.check_source(source, cx)?;
        let snapshot = source.snapshot();
        if self.authority.as_ref().is_some_and(|authority| !authority.matches_snapshot(snapshot)) {
            return Err(ValueError::invariant("worksheet authority snapshot changed before close").into());
        }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(copy)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if self.retirement.is_some() {
                return artifact_retirement_box_close_step(&mut self.retirement, copy, effect);
            }
            if self.authority.is_some() {
                let result = (|| {
                    if self.address.is_some() {
                        return Err(ValueError::invariant("worksheet authority address slot is occupied"));
                    }
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    let (address, _) = self.authority.take().expect("checked original worksheet authority")
                        .into_parts(snapshot).map_err(ValueError::invariant)?;
                    self.address = Some(address);
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                    }))
                })().map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            let turn = artifact_retirement_admit_owned(&mut self.address, &mut self.retirement, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }

    pub(super) fn address_resident(&self) -> bool { self.authority.is_some() }

    pub(super) fn has_issued(&self) -> bool { self.issued.is_some() }

    pub fn terminal_is_empty(&self) -> bool { self.authority.is_none() && self.address.is_none() && self.retirement.is_none() }

    fn check_source(&self, source: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        let (read, _, _) = source.scratch_issuer(cx)?;
        if !self.issued.is_some_and(|(binding, lease)| binding.matches(cx) && read.lease_identity() == Some(lease)) {
            return Err(ValueError::invariant("worksheet authority requires its initiating Store lease"));
        }
        Ok(())
    }
}

impl Drop for WorksheetAuthorityWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "worksheet authority requires original retirement");
    }
}
