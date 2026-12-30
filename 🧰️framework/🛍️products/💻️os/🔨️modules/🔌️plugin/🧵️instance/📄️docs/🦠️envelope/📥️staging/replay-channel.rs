//! 🧾️ Adapts the mounted single-frame archive proof to the replay coverage channel.
use crate::{EnvelopeJobs, ReplayIngressPoll};
use protocol::channel::replay_coverage_wire::{Action, Command, Reply, ReplyKind, Scope, State};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_instance_children::children_components::ChildComposition;
use semio_plugin_instance_stores::stores_components::InstanceStores;
use store::{MemberFactory, ReferenceSpaceMember};

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "replay coverage operation is unavailable")
}

fn run_turn<T>(
    cx: &mut StepContext<'_>,
    step: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<(T, RetainedCloneProgress)>, ValueError>,
) -> Result<Option<T>, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_effect(grant, |_, effect| step(effect))? else {
        return Ok(None);
    };
    cx.consume_work(work);
    match result {
        Ok(Some((value, progress))) => {
            cx.consume_retained(progress)?;
            Ok(Some(value))
        }
        Ok(None) => Ok(None),
        Err(error) => {
            cx.consume_retained(error.retained_progress())?;
            Err(error.into())
        }
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> EnvelopeJobs<A, M> {
    /// 🧾️ Advances one replay command against this instance's exact held archive.
    pub fn replay_coverage_turn(
        &mut self,
        stores: &mut InstanceStores<A>,
        children: &ChildComposition<M>,
        request: Command<'_>,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Reply<'static>>, OriginalTurnFailure> {
        let reply = |scope, kind| Some(Reply { sequence: request.sequence, scope, kind });
        if let Action::Begin { document, inspection, frames, bytes } = request.action {
            if frames != 1 || A::parent_replay_probe_factory().is_none() {
                return Err(invalid().into());
            }
            let bytes = usize::try_from(bytes).map_err(|_| invalid())?;
            let generation = run_turn(cx, |effect| self.begin_replay_ingress(
                stores, children, request.sequence, inspection, document, bytes, effect,
            ))?;
            return Ok(generation.and_then(|generation| reply(
                Scope { operation: request.sequence, generation },
                ReplyKind::Begun,
            )));
        }
        let (scope, kind) = match request.action {
            Action::Append { scope, ordinal: 0, offset, frame_bytes, chunk } => {
                let accepted = run_turn(cx, |effect| self.append_replay_ingress(
                    stores, children, scope.operation, scope.generation,
                    offset as usize, frame_bytes as usize, chunk, effect,
                ).map(Some))?;
                let Some(accepted) = accepted else { return Ok(None) };
                (scope, ReplyKind::Appended(u32::try_from(accepted).map_err(|_| invalid())?))
            }
            Action::Seal(scope) => {
                if run_turn(cx, |effect| self.seal_replay_ingress(
                    stores, children, scope.operation, scope.generation, effect,
                ).map(|value| value.map(|progress| ((), progress))))?.is_none() {
                    return Ok(None);
                }
                (scope, ReplyKind::Sealed)
            }
            Action::Poll(scope) => {
                let state = match self.poll_replay_ingress(
                    stores, children, scope.operation, scope.generation, cx,
                )? {
                    ReplayIngressPoll::Running => State::Running,
                    ReplayIngressPoll::Ready(_) => State::Ready,
                    ReplayIngressPoll::Cancelled => State::Cancelled,
                    ReplayIngressPoll::Fault => State::Fault,
                };
                (scope, ReplyKind::Status { state, completed: 0, total: 0 })
            }
            Action::Read { scope, offset: 0, .. } => {
                let matched = run_turn(cx, |effect| self.provisional_replay_ingress(
                    stores, children, scope.operation, scope.generation, effect,
                ))?;
                let Some(matched) = matched else { return Ok(None) };
                (scope, ReplyKind::Page { offset: 0, indices: if matched { &[0] } else { &[] }, done: true })
            }
            Action::Cancel(scope) => {
                if run_turn(cx, |effect| self.cancel_replay_ingress(
                    scope.operation, scope.generation, effect,
                ).map(|value| value.map(|progress| ((), progress))))?.is_none() {
                    return Ok(None);
                }
                (scope, ReplyKind::Cancelled)
            }
            Action::Acknowledge(scope) => {
                let cancelled = self.replay_ingress_cancelled(scope.operation, scope.generation)?;
                let removed = run_turn(cx, |effect| {
                    if cancelled {
                        self.acknowledge_cancelled_replay_ingress(scope.operation, scope.generation, effect)
                    } else {
                        self.acknowledge_replay_ingress(
                            stores, children, scope.operation, scope.generation, effect,
                        ).map(|value| value.map(|(_, progress)| progress))
                    }.map(|value| value.map(|progress| ((), progress)))
                })?;
                if removed.is_none() { return Ok(None) }
                (scope, ReplyKind::Acknowledged)
            }
            _ => return Err(invalid().into()),
        };
        Ok(reply(scope, kind))
    }
}
