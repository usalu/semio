//! ✍️ Funds bounded turns of the shared paged scene JSON writer.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{JsonBorrowedPagedOutput, JsonWriteSource};
use semio_framework_value::{
    NativeEncodeControl, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome,
    RetirementDemand, ValueError,
};
use std::mem::size_of;

use super::SceneLaneBytes;

const BODY_BYTES: usize = 64;
const ACTIONS_PER_TURN: usize = 64;

/// 🧾️ Moves a complete, paid lane into its private mounted slot.
pub(super) fn write_scene_json_turn(
    cursor: &mut JsonBorrowedPagedOutput,
    source: &impl JsonWriteSource,
    output: &mut Option<SceneLaneBytes>,
    cx: &mut StepContext<'_>,
) -> Result<(), OriginalTurnFailure> {
    for _ in 0..ACTIONS_PER_TURN {
        if cx.is_cancelled() || cx.should_yield() {
            break;
        }
        if cursor.output_ready() {
            let slot = size_of::<Option<SceneLaneBytes>>();
            let demand = RetirementDemand {
                copy_bytes: slot * 2 + size_of::<bool>(), depth: 1, ..Default::default()
            };
            let mut grant = cx.retained_grant();
            if grant.maximum_items < 2 || cx.fuel_remaining() < 2 || !cx.admit_work_step(demand)? {
                break;
            }
            grant.maximum_copy_bytes -= slot;
            grant.maximum_items -= 1;
            let issued = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(issued, |_, effect| {
                if !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                let Some((lane, mut progress)) = cursor.take_output(&mut effect.nested(grant))? else {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                };
                *output = Some(lane);
                progress.copied_items += 1;
                progress.copied_bytes += slot;
                Ok::<_, ValueError>(RetainedCloneStep::Complete(progress))
            })? else {
                break;
            };
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
            break;
        }

        if !cx.admit_work_step(cursor.demands(BODY_BYTES)?)? {
            break;
        }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |cx, effect| {
            let mut current = |_| !cx.is_cancelled();
            let mut control = NativeEncodeControl::new_retained(&mut current);
            cursor.advance(source, BODY_BYTES, effect, &mut control)
        })? else {
            break;
        };
        let step = semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if step.progress() == RetainedCloneProgress::default() && work == 0 {
            break;
        }
    }
    Ok(())
}
