//! 📦 Admits the validated worksheet part as an original retained field source.

use super::{RetainedWorksheetAppendProof, WorksheetAppendLane, WorksheetAppendProjection, WorksheetAppendSourcePreflight, XlsxDiff, XlsxSnapshot};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
use crate::protocol::RetainedFieldPreparation;
use semio_framework_value::{
    OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError,
    retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, RetainedCloneRef, RetainedOwnedProjection, RetainedOwnedProjectionAdmission, retained_clone_grant_admits},
};

impl WorksheetAppendSourcePreflight {
    /// 📏 Quotes both original projections and the worksheet part's exclusive admission slot.
    pub fn inserted_part_admission_quote(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, output: &RetainedOwnedProjectionAdmission<XlsxXmlPart>,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        if !output.terminal_is_empty() { return Err(changed()); }
        let (mut projection, work) = self.lane_quote(original, diff, proof, WorksheetAppendLane::Part)?;
        let (admission, admission_work) = self.with_quote_lane(original, diff, proof, WorksheetAppendLane::Part, |selected| {
            let WorksheetAppendProjection::Part(part) = selected else { return Err(changed()); };
            Ok((output.demand(part)?, output.work_demand(part)?))
        })?;
        projection.copy_bytes = projection.copy_bytes.checked_add(admission.copy_bytes).ok_or_else(changed)?;
        projection.depth = projection.depth.max(admission.depth);
        Ok((projection, work.checked_add(admission_work).ok_or_else(changed)?))
    }

    /// 🎟 Captures the exact inserted part on the candidate lease for later paid cloning.
    pub fn admit_inserted_part_into<'r>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, output: &mut RetainedOwnedProjectionAdmission<XlsxXmlPart>,
        effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>,
    ) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        let (demand, work) = self.inserted_part_admission_quote(original, diff, proof, output)?;
        if effect.remaining_work_units()? < work || !retained_clone_grant_admits(effect.grant(), demand) {
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
        }
        let (projection, paid) = self.project_lane(original, diff, proof, WorksheetAppendLane::Part, effect)
            .result?.ok_or_else(changed)?;
        let WorksheetAppendProjection::Part(part) = projection else { return Err(changed().with_retained_progress(paid)); };
        let mut recorded = None;
        drop(output.admit(part, effect, OriginalEffectReply::borrow(&mut recorded)?)?);
        let result = recorded.ok_or_else(|| changed().with_retained_progress(paid))?;
        let result = result.map(|step| {
            let progress = paid.saturating_add(step.progress());
            match step {
                RetainedCloneStep::Progress(_) => RetainedCloneStep::Progress(progress),
                RetainedCloneStep::Complete(_) => RetainedCloneStep::Complete(progress),
            }
        }).map_err(|error| {
            let progress = paid.saturating_add(error.retained_progress());
            error.with_retained_progress(progress)
        });
        Ok(reply.complete(result))
    }

    /// 📐 Quotes paid cloning of an already admitted worksheet part.
    pub fn inserted_part_preparation_quote(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, source: &RetainedOwnedProjection<XlsxXmlPart>,
        preparation: &RetainedFieldPreparation<XlsxXmlPart>, body: usize, maximum: u64,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        self.check_part_source(original, diff, proof, source)?;
        let part = source.borrow()?;
        Ok((preparation.demand(part, body, maximum)?, preparation.advance_work_demand(part, body, maximum)?))
    }

    /// ⏭ Clones the admitted part through the native field preparation's recoverable lifecycle.
    pub fn prepare_inserted_part_into<'r>(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, source: &RetainedOwnedProjection<XlsxXmlPart>,
        preparation: &mut RetainedFieldPreparation<XlsxXmlPart>, body: usize, maximum: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>,
        recover: bool,
    ) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if !self.issued_by(effect) { return Err(changed()); }
        self.check_part_source(original, diff, proof, source)?;
        let part = source.borrow()?;
        if recover {
            preparation.recover_advance_into(part, body, maximum, effect, reply)
        } else {
            preparation.advance_into(part, body, maximum, effect, reply)
        }
    }

    fn check_part_source(
        &self, original: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        proof: &RetainedWorksheetAppendProof, source: &RetainedOwnedProjection<XlsxXmlPart>,
    ) -> Result<(), ValueError> {
        self.with_quote_lane(original, diff, proof, WorksheetAppendLane::Part, |selected| {
            let WorksheetAppendProjection::Part(part) = selected else { return Err(changed()); };
            if !source.matches_source(part) { return Err(changed()); }
            Ok(())
        })
    }
}

fn changed() -> ValueError { ValueError::invariant("worksheet append part admission changed") }
