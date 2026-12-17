use session::{ReservedWorksheetRevisionSession, WorksheetRevisionSessionPhase};
use reserved_revision_source::ReservedWorksheetRevisionSource;
impl<'a> WorksheetReadView<'a> { fn snapshot(self) -> &'a XlsxSnapshot { self.read.get() } }


#[derive(Debug)]
enum InteractiveJobCloseStep {
    Pending { progress: RetainedCloneProgress },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WorksheetDiscoveryStep { Waiting, Progress, Refused(&'static str) }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status { Revision }

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorksheetLookupOutcome { Step(Status) }

struct WorksheetCursorBirth { identity: usize }
impl WorksheetCursorBirth {
    fn published_cursor_matches(&self, cursor: &WorksheetAddressCursor) -> bool {
        std::ptr::from_ref(cursor) as usize == self.identity
    }
}
struct WorksheetDiscoveryContext<'a>(&'a WorksheetCursorBirth);
impl<'a> WorksheetDiscoveryContext<'a> {
    fn ordinal(birth: &'a WorksheetCursorBirth) -> Result<Self, ValueError> { Ok(Self(birth)) }
    fn check_cursor(&self, cursor: &WorksheetAddressCursor, _: WorksheetReadView<'_>) -> Result<(), ValueError> {
        if self.0.published_cursor_matches(cursor) { Ok(()) } else { Err(invalid()) }
    }
}

struct WorksheetDiscoveryWork { outcome: Option<WorksheetLookupOutcome>, completed_revisions: u8 }
impl WorksheetDiscoveryWork {
    fn revision_pending(&self) -> bool { self.outcome == Some(WorksheetLookupOutcome::Step(Status::Revision)) }
    fn revision_acknowledgement_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 32, depth: 1, ..Default::default() }
    }
}
fn invalid() -> ValueError { ValueError::invariant("native worksheet cursor changed source or snapshot") }
fn paid_input_step(cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, apply: impl FnOnce()) -> Result<bool, ValueError> {
    if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work || !cx.effect { return Ok(false); }
    apply();
    cx.copied += demand.copy_bytes;
    cx.work += u128::from(work);
    Ok(true)
}
