#[cfg(test)]
mod effect_probe {
    use super::*;
    use crate::{byte_writer,retirement};
    use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,
        RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
    use semio_framework_value_clone_source_testing::drive::drive;

    fn pause_png_without_work(job: &mut SvgWriteJob, effect: &mut RetainedAllocationEffect<'_>)
        -> OriginalRetirementPoll
    {
        let grant = effect.grant();
        let mut ledger = RetainedWorkLedger::new(grant);
        let mut child = effect.nested_within(grant,0);
        let result=job.advance_step(&mut Storage::Original(&mut ledger,&mut child));
        let result=result.map(|()|RetainedCloneStep::Progress(ledger.receipt()))
            .map_err(|error|ValueError::invariant(error).into());
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work:effect.performed_work() })
    }

    fn assert_png_decline(transfer: bool) {
        let (plan,image)=crate::witness::plan(2,1);
        let mut job=SvgWriteJob::new(plan,crate::witness::limits(2,1));
        for _ in 0..1000 {
            if job.phase==21 && (!transfer || job.owners.encoder.as_ref().unwrap().0.output_ready()) { break; }
            job.advance(1).unwrap();
        }
        assert_eq!(job.phase,21);
        assert_eq!(job.owners.encoder.as_ref().unwrap().0.output_ready(),transfer);
        let before=job.work;
        let grant=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,
            maximum_release_bytes:1<<20,maximum_depth:64};
        let dry=drive(grant,1,|effect|pause_png_without_work(&mut job,effect));
        let after=job.work;
        let after_phase=job.phase;
        let resumed=job.advance(1).unwrap().work;
        job.cancel();
        let (pending,pages)=job.into_retirement();
        assert!(pages.is_none());
        byte_writer::physical_close(pending);
        assert_eq!(std::sync::Arc::strong_count(&image),1);
        byte_writer::physical_close(retirement::PagedRasterLease(image));
        assert_eq!(dry.work,0);
        assert_eq!(dry.result.unwrap().progress(),Default::default());
        assert_eq!(after_phase,21);
        assert_eq!(after,before,"unfunded PNG turn charged SVG Work");
        assert_eq!(resumed,before+1);
    }

    #[test]
    fn png_child_decline_leaves_svg_work_and_retained_receipt_unchanged() {
        assert_png_decline(false);
    }

    #[test]
    fn ready_png_uri_transfer_defers_without_original_work() {
        assert_png_decline(true);
    }
}
