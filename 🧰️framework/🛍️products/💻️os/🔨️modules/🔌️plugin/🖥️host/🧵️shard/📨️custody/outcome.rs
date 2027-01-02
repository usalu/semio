//! 📤️ The owned shard outcome wire.
use super::*;
/// 📤️ Owned pack-coded outcome sent from a shard to its scheduler-side consumer.
#[derive(Clone, Debug, PartialEq)]
pub enum ShardOutcome {
    OriginalMesh{actor:u64,input:semio_framework_actor::RetainedTurnInput,retained_policy:semio_framework_value::RetainedCloneGrant,work_fuel:u64,deadline_us:u64,receiving_sequence:u64,source_spent:semio_framework_value::RetainedCloneProgress,source_work_units_spent:u64,bytes:[u8;semio_ui_runtime::UI_NATIVE_MESH_MESSAGE_BYTES]},
    /// 📏️ One bounded original range request held under its actor checkout.
    OriginalRange{actor:u64,input:semio_framework_actor::RetainedTurnInput,retained_policy:semio_framework_value::RetainedCloneGrant,work_fuel:u64,deadline_us:u64,receiving_sequence:u64,source_spent:semio_framework_value::RetainedCloneProgress,source_work_units_spent:u64,bytes:[u8;ORIGINAL_RANGE_SOURCE_BYTES]},
    /// 🧾️ One original raw call is returned before the Kernel may issue a continuation.
    OriginalCall{actor:u64,returned:OriginalActorGuestReturn,continuation:bool,call:Option<semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall>},
    /// 🔁️ One granted turn's result, with the step authority of every live job the turn's
    /// `Effect::SpawnJob`s admitted — the host needs a job's exact `JobTurn` to grant its steps
    /// (`Payload::JobStep`), and only this shard mints it.
    Turn {
        actor: u64,
        result: semio_framework_actor::TurnResult,
        jobs: Vec<JobTurn>,
    },
    Job {
        actor: u64,
        authority: JobTurn,
        request: JobReplayRequest,
        placement: JobPlacement,
        publication: JobPublication,
    },
    Fault {
        actor: u64,
        message: String,
    },
    /// 📸️ `Payload::Suspend`'s operation-bound checkpoint and committed progress boundary.
    Checkpoint {
        actor: u64,
        operation: JobOperation,
        checkpoint: JobCheckpoint,
    },
    /// ▶️ `Payload::Resume`'s success outcome after restoring its explicit checkpoint bytes.
    Resumed {
        actor: u64,
        operation: JobOperation,
    },
    /// 🛑️ `Payload::Cancel`'s outcome: every one of the actor's `running_jobs` was cancelled via
    /// [`super::GuestRuntime::cancel_job`] and its [`super::GuestInstance`] was unregistered
    /// (dropped) — see `ShardLoop::pump`'s dispatch arm for the semantics this variant confirms.
    Cancelled {
        actor: u64,
    },
    /// ✅️ The exact registered shard allocation has finished instance retirement.
    Unregistered { actor: u64, registration: u64, close_generation: u64 },
    /// ⏸️ The grant ended before the guest's turn returned: a resumable (owned) instance was cut on
    /// its wall or fuel grant and owns the host's next call, which must resume it with no events —
    /// an `Event::Wake` grant (see [`turn_events`]). Distinct from a turn whose guest answered
    /// `MoreWork`: that turn COMPLETED and a host may hand it back to its caller, while a preempted
    /// actor refuses every new event until a later grant completes its turn.
    Preempted {
        actor: u64,
    },
}

impl ShardOutcome {
    /// 🎭️ The actor this outcome answers — the granted one, or the one whose deferred
    /// `Event::JobCompleted` turn this shard ran without a grant of its own.
    pub fn actor(&self) -> u64 {
        match self {
            Self::OriginalRange{actor,..}|Self::OriginalMesh{actor,..}|Self::OriginalCall{actor,..}|Self::Turn { actor, .. } | Self::Job { actor, .. } | Self::Fault { actor, .. } | Self::Checkpoint { actor, .. } | Self::Resumed { actor, .. } | Self::Cancelled { actor } | Self::Unregistered { actor, .. } | Self::Preempted { actor } => *actor,
        }
    }

    pub async fn pack_encode(&self, out: &mut Vec<u8>) -> Result<(), semio_framework_actor::pack::PackError> {
        if let Self::Turn { result, .. } = self {
            if result.lifecycle_receipt.is_some_and(|receipt| !receipt.is_valid()) {
                return Err(semio_framework_actor::pack::PackError::InvalidLifecycle("invalid turn receipt authority"));
            }
        }
        match self {
            Self::OriginalMesh{actor,input,retained_policy,work_fuel,deadline_us,receiving_sequence,source_spent,source_work_units_spent,bytes}=>{semio_framework_actor::pack::write_u8(out,8).await;semio_framework_actor::pack::write_u64(out,*actor).await;semio_framework_actor::OriginalActorGuestReturn{input:*input,spent:*source_spent,work_units_spent:*source_work_units_spent,claimed_remaining:None,claimed_remaining_fuel:None}.pack_encode(out).await;semio_framework_actor::retained_turn::pack_encode_grant(out,*retained_policy).await;semio_framework_actor::pack::write_u64(out,*work_fuel).await;semio_framework_actor::pack::write_u64(out,*deadline_us).await;semio_framework_actor::pack::write_u64(out,*receiving_sequence).await;out.extend_from_slice(bytes);},
            Self::OriginalRange{actor,input,retained_policy,work_fuel,deadline_us,receiving_sequence,source_spent,source_work_units_spent,bytes}=>{semio_framework_actor::pack::write_u8(out,9).await;semio_framework_actor::pack::write_u64(out,*actor).await;semio_framework_actor::OriginalActorGuestReturn{input:*input,spent:*source_spent,work_units_spent:*source_work_units_spent,claimed_remaining:None,claimed_remaining_fuel:None}.pack_encode(out).await;semio_framework_actor::retained_turn::pack_encode_grant(out,*retained_policy).await;semio_framework_actor::pack::write_u64(out,*work_fuel).await;semio_framework_actor::pack::write_u64(out,*deadline_us).await;semio_framework_actor::pack::write_u64(out,*receiving_sequence).await;out.extend_from_slice(bytes);},
            Self::OriginalCall{actor,returned,continuation,call}=>{semio_framework_actor::pack::write_u8(out,7).await;semio_framework_actor::pack::write_u64(out,*actor).await;returned.pack_encode(out).await;semio_framework_actor::pack::write_bool(out,*continuation).await;semio_framework_actor::pack::write_bool(out,call.is_some()).await;if let Some(call)=call{let mut receipt=semio_plugin_guest_contract::original_actor_context::OriginalActorFixedReceipt::empty();receipt.write(*call,semio_plugin_guest_contract::original_actor_context::OriginalEscrowExtent{pointer:0,length:0}).expect("an original fixed call without escrow is always writable");out.extend_from_slice(receipt.bytes())}},
            Self::Turn { actor, result, jobs } => {
                semio_framework_actor::pack::write_u8(out, 0).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
                result.pack_encode(out).await?;
                semio_framework_actor::pack::write_u64(out, jobs.len() as u64).await;
                for job in jobs {
                    job.pack_encode(out).await;
                }
            }
            Self::Job { actor, authority, request, placement, publication } => {
                semio_framework_actor::pack::write_u8(out, 1).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
                authority.pack_encode(out).await;
                request.pack_encode(out).await;
                semio_framework_actor::pack::write_u8(
                    out,
                    match placement {
                        JobPlacement::Inline => 0,
                        JobPlacement::Isolated => 1,
                        JobPlacement::Exclusive => 2,
                    },
                )
                .await;
                publication.pack_encode(out).await;
            }
            Self::Fault { actor, message } => {
                semio_framework_actor::pack::write_u8(out, 2).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
                semio_framework_actor::pack::write_str(out, message).await;
            }
            Self::Checkpoint { actor, operation, checkpoint } => {
                semio_framework_actor::pack::write_u8(out, 3).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
                operation.pack_encode(out).await;
                checkpoint.pack_encode(out).await;
            }
            Self::Resumed { actor, operation } => {
                semio_framework_actor::pack::write_u8(out, 4).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
                operation.pack_encode(out).await;
            }
            Self::Cancelled { actor } => {
                semio_framework_actor::pack::write_u8(out, 5).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
            }
            Self::Unregistered { actor, registration, close_generation } => {
                semio_framework_actor::pack::write_u8(out,10).await;
                semio_framework_actor::pack::write_u64(out,*actor).await;
               
                semio_framework_actor::pack::write_u64(out,*registration).await;
                semio_framework_actor::pack::write_u64(out,*close_generation).await;
            }
            Self::Preempted { actor } => {
                semio_framework_actor::pack::write_u8(out, 6).await;
                semio_framework_actor::pack::write_u64(out, *actor).await;
            }
        }
        Ok(())
    }

    pub async fn pack_decode(bytes: &[u8], pos: &mut usize) -> Result<Self, semio_framework_actor::pack::PackError> {
        let tag = semio_framework_actor::pack::read_u8(bytes, pos, "ShardOutcome").await?;
        let actor = semio_framework_actor::pack::read_u64(bytes, pos, "ShardOutcome::actor").await?;
        match tag {
            0 => {
                let result = semio_framework_actor::TurnResult::pack_decode(bytes, pos).await?;
                let count = semio_framework_actor::pack::read_u64(bytes, pos, "ShardOutcome::Turn::jobs").await?;
                if count > SHARD_TURN_ADMITTED_JOBS_MAXIMUM as u64 {
                    return Err(semio_framework_actor::pack::PackError::InvalidTag { what: "ShardOutcome::Turn::jobs", tag: u8::MAX, offset: *pos });
                }
                let mut jobs = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    jobs.push(JobTurn::pack_decode(bytes, pos).await?);
                }
                Ok(Self::Turn { actor, result, jobs })
            }
            1 => {
                let authority = JobTurn::pack_decode(bytes, pos).await?;
                let request = JobReplayRequest::pack_decode(bytes, pos).await?;
                let placement = match semio_framework_actor::pack::read_u8(bytes, pos, "ShardOutcome::Job::placement").await? {
                    0 => JobPlacement::Inline,
                    1 => JobPlacement::Isolated,
                    2 => JobPlacement::Exclusive,
                    tag => return Err(semio_framework_actor::pack::PackError::InvalidTag { what: "ShardOutcome::Job::placement", tag, offset: *pos }),
                };
                Ok(Self::Job { actor, authority, request, placement, publication: JobPublication::pack_decode(bytes, pos).await? })
            }
            2 => Ok(Self::Fault { actor, message: semio_framework_actor::pack::read_str(bytes, pos, "ShardOutcome::Fault::message").await? }),
            3 => Ok(Self::Checkpoint { actor, operation: JobOperation::pack_decode(bytes, pos).await?, checkpoint: JobCheckpoint::pack_decode(bytes, pos).await? }),
            4 => Ok(Self::Resumed { actor, operation: JobOperation::pack_decode(bytes, pos).await? }),
            5 => Ok(Self::Cancelled { actor }),
            6 => Ok(Self::Preempted { actor }),
            10 => Ok(Self::Unregistered { actor, registration: semio_framework_actor::pack::read_u64(bytes,pos,"Unregistered::registration").await?, close_generation: semio_framework_actor::pack::read_u64(bytes,pos,"Unregistered::generation").await? }),
            7=>{let returned=OriginalActorGuestReturn::pack_decode(bytes,pos).await?;let continuation=semio_framework_actor::pack::read_bool(bytes,pos,"OriginalCall::continuation").await?;let call=if semio_framework_actor::pack::read_bool(bytes,pos,"OriginalCall::fixed").await?{let end=pos.checked_add(semio_plugin_guest_contract::original_actor_context::OriginalActorFixedReceipt::empty().bytes().len()).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original fixed call extent overflow"))?;let source=bytes.get(*pos..end).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original fixed call is truncated"))?;let(call,_)=semio_plugin_guest_contract::original_actor_context::OriginalActorFixedReceipt::read(source).map_err(|_|semio_framework_actor::pack::PackError::InvalidRetainedTurn("original fixed call header is malformed"))?;*pos=end;Some(call)}else{None};Ok(Self::OriginalCall{actor,returned,continuation,call})},
            8=>{let raw=OriginalActorGuestReturn::pack_decode(bytes,pos).await?;let retained_policy=semio_framework_actor::retained_turn::pack_decode_grant(bytes,pos).await?;let work_fuel=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalMesh::work-fuel").await?;let deadline_us=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalMesh::deadline-us").await?;let receiving_sequence=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalMesh::sequence").await?;let end=pos.checked_add(semio_ui_runtime::UI_NATIVE_MESH_MESSAGE_BYTES).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original mesh fixed extent overflow"))?;let source=bytes.get(*pos..end).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original mesh packet truncated"))?;let mut packet=[0;semio_ui_runtime::UI_NATIVE_MESH_MESSAGE_BYTES];packet.copy_from_slice(source);*pos=end;Ok(Self::OriginalMesh{actor,input:raw.input,retained_policy,work_fuel,deadline_us,receiving_sequence,source_spent:raw.spent,source_work_units_spent:raw.work_units_spent,bytes:packet})},
            9=>{let raw=OriginalActorGuestReturn::pack_decode(bytes,pos).await?;let retained_policy=semio_framework_actor::retained_turn::pack_decode_grant(bytes,pos).await?;let work_fuel=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalRange::work-fuel").await?;let deadline_us=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalRange::deadline-us").await?;let receiving_sequence=semio_framework_actor::pack::read_u64(bytes,pos,"OriginalRange::sequence").await?;let end=pos.checked_add(ORIGINAL_RANGE_SOURCE_BYTES).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original range fixed extent overflow"))?;let source=bytes.get(*pos..end).ok_or(semio_framework_actor::pack::PackError::InvalidRetainedTurn("original range packet truncated"))?;let mut packet=[0;ORIGINAL_RANGE_SOURCE_BYTES];packet.copy_from_slice(source);*pos=end;Ok(Self::OriginalRange{actor,input:raw.input,retained_policy,work_fuel,deadline_us,receiving_sequence,source_spent:raw.spent,source_work_units_spent:raw.work_units_spent,bytes:packet})},
            other => Err(semio_framework_actor::pack::PackError::InvalidTag { what: "ShardOutcome", tag: other, offset: *pos }),
        }
    }
}
