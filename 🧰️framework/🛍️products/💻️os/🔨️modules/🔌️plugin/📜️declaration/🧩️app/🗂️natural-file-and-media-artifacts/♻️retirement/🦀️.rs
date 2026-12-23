//! ♻️ Bounded retirement of natural-file decoders and of the owners one natural-file job holds.
use crate::{NaturalFileDecodeFailure, NaturalFileDecodeOwner, NaturalFileDecodeStep};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::retirement::{admit_owned_retirement, record_retirement_work, RetireOwned};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use std::mem::size_of_val;

/// 🧱️ A violated ownership rule of a natural-file job.
pub fn invariant(message:&'static str)->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,message)}
/// 🧾️ One finished retirement turn with the work it performed.
pub fn settled(result:Result<RetainedCloneStep,ValueError>,work:u128)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work})}
/// 🎟️ Moves an original owner into its erased retirement within the granted effect.
pub fn admit<T:RetireOwned>(slot:&mut Option<T>,ticket:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
 let turn=admit_owned_retirement(slot,effect);
 settled(turn.result.map(|admitted|match admitted{Some((owner,progress))=>{*ticket=Some(owner);RetainedCloneStep::Progress(progress)},None=>RetainedCloneStep::Progress(Default::default())}),turn.work)
}

/// 🔀️ Maps the finished value of one decode step and keeps its progress.
pub fn decoded<T, U>(step: Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure>, into: impl FnOnce(T) -> U) -> Result<NaturalFileDecodeStep<U>, NaturalFileDecodeFailure> {
    step.map(|step| match step {
        NaturalFileDecodeStep::Yield => NaturalFileDecodeStep::Yield,
        NaturalFileDecodeStep::Progress(progress) => NaturalFileDecodeStep::Progress(progress),
        NaturalFileDecodeStep::Complete { snapshot, progress } => NaturalFileDecodeStep::Complete { snapshot: into(snapshot), progress },
    })
}

/// 📏️ Quotes the next retirement action of a decoder.
pub fn decoder_demands<T>(decoder: &NaturalFileDecodeOwner<T>, body: usize) -> Result<RetirementDemand, ValueError> {
    match decoder {
        NaturalFileDecodeOwner::Controlled(owner) if owner.terminal_is_empty() => Ok(RetirementDemand { release_bytes: size_of_val(&**owner), depth: 1, ..Default::default() }),
        NaturalFileDecodeOwner::Controlled(owner) => owner.retirement_demands(body),
        NaturalFileDecodeOwner::Synchronous(_) => Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<Vec<u8>>(), depth: 1, ..Default::default() }),
    }
}

/// ♻️ Closes a decoder one granted action at a time and keeps its original owner until it is empty.
pub fn close_decoder<T>(slot: &mut Option<NaturalFileDecodeOwner<T>>, retirement: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
    let grant = effect.grant();
    let Some(decoder) = slot.as_mut() else { return settled(Ok(RetainedCloneStep::Complete(Default::default())), 0) };
    match decoder {
        NaturalFileDecodeOwner::Controlled(owner) => {
            if owner.terminal_is_empty() {
                let released_bytes = size_of_val(&**owner);
                slot.take();
                let work = record_retirement_work(effect, 1);
                return settled(work.map(|_| RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() })).map_err(|(error, _)| error), effect.performed_work());
            }
            owner.begin_close();
            let step = owner.close_chained(effect).map_err(|_| invariant("natural-file decoder close failed while retaining its original owner"));
            let step = step.and_then(|step| {
                if step.progress().is_some_and(|progress| !progress.fits(grant)) || matches!(step, PluginLifecycleStep::Complete(_)) && !owner.terminal_is_empty() {
                    return Err(invariant("natural-file decoder violated its original retirement grant or terminal witness"));
                }
                Ok(match step {
                    PluginLifecycleStep::Progress(progress) | PluginLifecycleStep::Complete(progress) => RetainedCloneStep::Progress(progress),
                    PluginLifecycleStep::Blocked { .. } | PluginLifecycleStep::AwaitingInput { .. } => RetainedCloneStep::Progress(Default::default()),
                })
            });
            let work = record_retirement_work(effect, 1);
            settled(work.map_err(|(error, _)| error).and_then(|_| step), effect.performed_work())
        }
        NaturalFileDecodeOwner::Synchronous(raw) => {
            let mut original = Some(std::mem::take(raw));
            let poll = admit(&mut original, retirement, effect);
            match original {
                None => { slot.take(); }
                Some(original) => *raw = original,
            }
            poll
        }
    }
}
