"""🧾 Stage the snapshot close packet receipt through the existing original-turn dispatcher."""
import difflib
import hashlib
from pathlib import Path

ticket = Path(__file__).parent
emitter = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗺️archive-plan-emitter.rs")
baseline = emitter.read_bytes()
assert hashlib.sha256(baseline).hexdigest() == "7805a8fdc67e69204952c27b8eb8a6a398ce6c0413aea070971f017ca10ff45f"
original = baseline.decode()
lines = original.splitlines(keepends=True)
start = next(i for i, line in enumerate(lines) if line.lstrip().startswith("Phase::BuildClose=>{"))
assert lines[start].endswith("self.phase=Phase::Prepare}Ok(false)}\n")
lines[start:start+1] = ['''            Phase::BuildClose => {
                let extra = std::mem::size_of::<Option<ArchivePlanPreparation>>() + std::mem::size_of::<Phase>();
                if grant.maximum_copy_bytes < extra {
                    return Ok(false);
                }
                let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
                let Some((answer, work)) = cx.with_original_effect(child, |_, effect| PlanBytes::close_funded(self.operation, effect))? else {
                    return Ok(false);
                };
                let result = answer.map(|packet| match packet {
                    Some((packet, mut progress)) => {
                        self.preparation = Some(ArchivePlanPreparation::new(packet, true));
                        self.phase = Phase::Prepare;
                        progress.copied_bytes += extra;
                        RetainedCloneStep::Complete(progress)
                    }
                    None => RetainedCloneStep::Progress(Default::default()),
                });
                receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
                Ok(false)
            }
''']
candidate = "".join(lines).replace(
    "use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};",
    "use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,receive_original_retained_work};",
).replace(
    "use semio_framework_value::{RetainedCloneProgress,RetainedWorkPoll,ValueError,retirement::controlled::ControlledRetirement};",
    "use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,retirement::controlled::ControlledRetirement};",
)
patch = difflib.unified_diff(
    original.splitlines(keepends=True),
    candidate.splitlines(keepends=True),
    fromfile="a/" + str(emitter),
    tofile="b/" + str(emitter),
)
if __name__ == "__main__":
    with (ticket / "draw-snapshot-build-close-receipt-dec12.DRAFT.patch").open("x") as output:
        output.writelines(patch)
    print(hashlib.sha256(candidate.encode()).hexdigest())
