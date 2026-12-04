//! 💼️ Job crossings settle issued retained turns through the selected guest runtime.

use super::{GuestInstance, GuestRuntime, GuestRuntimes, JobFunds};
use semio_framework_actor::{OriginalJobOutputState, OriginalJobSource};
use semio_plugin_guest_contract::{identity_turn_fault, JobStep, TurnFault};
use semio_framework_value::ValueError;


/// 🎫️ Issues the standalone turn budget of a headless host that runs a guest turn without any Kernel grant.
pub fn self_issued_budget(operation: u64, clock: fn() -> Option<u64>, wall_us: u64, work_fuel: u64, fuel: u64, max_effects: u32, max_patch_bytes: u32, max_frames: u32) -> Result<semio_framework::kernel::Budget, ValueError> {
    let retained = semio_plugin_host_operation::self_issued_input(operation, clock, wall_us, work_fuel)?;
    Ok(semio_framework::kernel::Budget { retained, retained_policy: retained.grant, work_fuel, fuel, deadline_us: retained.work.absolute_deadline_us, max_effects, max_patch_bytes, max_frames })
}

impl GuestRuntimes {
    const PENDING_PAGES: u32 = 1024;

    /// 📥️ Admits `kind` and `input` as guest job `job`.
    pub async fn start_job_funded(&self, inst: &mut GuestInstance, funds: &mut JobFunds, job: u64, kind: String, input: Vec<u8>) -> Result<(), TurnFault> {
        let crossing = funds.crossing().map_err(identity_turn_fault)?;
        let source = OriginalJobSource { job, kind, input: Some(input), checkpoint: None };
        let call = self.start_job(inst, Some(source), crossing.budget, crossing.execution).await;
        let reply = funds.settle_call(crossing, call.execution, call.original, |reply| (reply.spent, reply.work_units_spent, reply.refusal))?;
        if reply.admitted { Ok(()) } else { Err(TurnFault::Trapped(format!("guest job {job} was not admitted"))) }
    }

    /// ▶️ Steps guest job `job` once and collects the output it offers, page by page, into one `JobStep`.
    pub async fn step_job_funded(&self, inst: &mut GuestInstance, funds: &mut JobFunds, job: u64) -> Result<JobStep, TurnFault> {
        let crossing = funds.crossing().map_err(identity_turn_fault)?;
        let call = self.step_job(inst, job, crossing.budget, crossing.execution).await;
        let reply = funds.settle_call(crossing, call.execution, call.original, |reply| (reply.spent, reply.work_units_spent, reply.refusal))?;
        let Some(outcome) = reply.outcome else {
            return Ok(JobStep::Running { progress: None });
        };
        let bytes = self.collect_job_output(inst, funds, job, outcome.byte_length).await?;
        Ok(match outcome.state {
            OriginalJobOutputState::Running => JobStep::Running { progress: (!bytes.is_empty()).then_some(bytes) },
            OriginalJobOutputState::Done => JobStep::Done { output: bytes },
            OriginalJobOutputState::Failed => JobStep::Failed { error: bytes },
        })
    }

    /// 🛑️ Admits the cancellation of guest job `job`.
    pub async fn cancel_job_funded(&self, inst: &mut GuestInstance, funds: &mut JobFunds, job: u64) -> Result<(), TurnFault> {
        for _ in 0..=Self::PENDING_PAGES {
            let crossing = funds.crossing().map_err(identity_turn_fault)?;
            let call = self.cancel_job(inst, job, crossing.budget, crossing.execution).await;
            let reply = funds.settle_call(crossing, call.execution, call.original, |reply| (reply.spent, reply.work_units_spent, reply.refusal))?;
            if reply.admitted {
                return Ok(());
            }
        }
        Err(TurnFault::Trapped(format!("guest job {job} cancellation was not admitted")))
    }

    async fn collect_job_output(&self, inst: &mut GuestInstance, funds: &mut JobFunds, job: u64, expected: u64) -> Result<Vec<u8>, TurnFault> {
        let mut bytes = Vec::new();
        let mut pending = 0;
        loop {
            let crossing = funds.output_crossing().map_err(identity_turn_fault)?;
            let call = self.read_job_output(inst, job, crossing.budget, crossing.execution).await;
            let reply = funds.settle_call(crossing, call.execution, call.original, |reply| (reply.spent, reply.work_units_spent, reply.refusal))?;
            let Some(chunk) = reply.chunk else { break };
            let offered = chunk.bytes.is_some();
            if let Some(page) = chunk.bytes {
                if chunk.offset != bytes.len() as u64 {
                    return Err(TurnFault::Trapped(format!("guest job {job} offered an output page at offset {} after {} bytes", chunk.offset, bytes.len())));
                }
                bytes.extend_from_slice(&page);
            }
            if chunk.output_closed {
                break;
            }
            if offered {
                pending = 0;
            } else {
                pending += 1;
                if pending <= Self::PENDING_PAGES {
                    continue;
                }
                return Err(TurnFault::Trapped(format!("guest job {job} output stalled without a page or a close")));
            }
        }
        if bytes.len() as u64 != expected {
            return Err(TurnFault::Trapped(format!("guest job {job} output holds {} bytes but its outcome announced {expected}", bytes.len())));
        }
        let crossing = funds.crossing().map_err(identity_turn_fault)?;
        let call = self.acknowledge_job_output(inst, job, crossing.budget, crossing.execution).await;
        let ack = funds.settle_call(crossing, call.execution, call.original, |reply| (reply.spent, reply.work_units_spent, reply.refusal))?;
        if ack.acknowledged { Ok(bytes) } else { Err(TurnFault::Trapped(format!("guest job {job} output acknowledgement was refused"))) }
    }
}
