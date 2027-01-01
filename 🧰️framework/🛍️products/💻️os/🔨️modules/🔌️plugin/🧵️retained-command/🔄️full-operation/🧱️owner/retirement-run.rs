//! ♻️ Paid consecutive retirement units for a mounted command owner.
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_value::{ValueError, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleFailure, PluginLifecycleStep, original_lifecycle_step};
use semio_plugin_job::{INTERACTIVE_TURN_WORKER_PUMPS, interactive_turn_worker_wall_reached};
use crate::typed_operation::MountedTypedCommandFullOperation;

/// 🧾️ Returns the consecutive granted retirement units in one original receipt.
pub fn retire_granted_typed_operation_run<A: ArtifactApp>(
    owner: &mut MountedTypedCommandFullOperation<A>,
    cx: &mut semio_framework_job::StepContext<'_>,
    started_us: Option<u64>,
    fresh: RetainedCloneGrant,
    direct: RetainedCloneProgress,
    remaining_plugin_turn_grant: fn(RetainedCloneGrant, RetainedCloneProgress) -> RetainedCloneGrant,
) -> Result<bool, PluginLifecycleFailure> {
        let (grant, mut spent) = owner.original_retirement_receipt.take().unwrap_or((fresh, direct));
        let before = spent;
        let outcome = (|| -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            for _ in 0..INTERACTIVE_TURN_WORKER_PUMPS {
                owner.clear_retire_exit();
                let remaining = remaining_plugin_turn_grant(grant, spent);
                if remaining.maximum_items == 0 || !owner.granted_retirement_ready() || !owner.granted_retirement_pending() {
                    owner.note_retire_exit("run window exhausted or not ready",None,Some(remaining),[("issued items",grant.maximum_items as u64),("spent items",spent.copied_items as u64)]);
                    break;
                }
                let actual = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, remaining);
                let demand = owner.granted_retirement_demands(actual.maximum_copy_bytes)?;
                let step = original_lifecycle_step(cx, remaining, demand, |same, actual| {
                    let step = owner.granted_retirement_step(same, actual)?;
                    Ok((PluginLifecycleStep::Progress(step.progress()), false))
                })?;
                let progress = step.progress().unwrap_or_default();
                if progress == RetainedCloneProgress::default() {
                    owner.note_retire_exit("lifecycle step made no progress",Some(demand),Some(remaining),[("yield",u64::from(cx.retirement_should_yield())),("progress route",u64::from(step.progress().is_some()))]);
                }
                if !progress.fits(remaining) {
                    return Err(ValueError::invariant("original typed operation retirement exceeded its issuer grant").with_retained_progress(progress).into());
                }
                spent = spent.checked_add(progress)?;
                if progress == RetainedCloneProgress::default() || cx.should_yield()
                    || started_us.is_some_and(|started| cx.now_us().is_some_and(|now| interactive_turn_worker_wall_reached(cx.deadline_us(), started, now)))
                {
                    break;
                }
            }
            Ok(())
        })();
        if let Err(mut failure) = outcome {
            failure.effects = spent.saturating_add(failure.effects);
            return Err(failure);
        }
        if spent != RetainedCloneProgress::default() {
            owner.original_retirement_receipt = Some((grant, spent));
        }
        Ok(spent != before)
}

