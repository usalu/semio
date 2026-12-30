//! 💼️ Funded job crossings preserve the original turn and settle each retained receipt.

use semio_framework_actor::{OriginalActorTurnLoan, OriginalActorTurnWork, OriginalGuestExecutionBudget, OriginalGuestExecutionReceipt, OriginalJobBudget, OriginalJobCallFailure, RetainedTurnInput};
use semio_plugin_guest_contract::{identity_turn_fault, TurnFault};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError, ValueRefusalKind};

/// 🎟️ One funded crossing: the logical job budget and the independent backend instruction authorization of the same original input.
#[derive(Clone, Copy, Debug)]
pub struct JobCrossing {
    pub budget: OriginalJobBudget,
    pub execution: OriginalGuestExecutionBudget,
}

/// 🧾️ The issued retained turn that funds every crossing of one job operation; each actual receipt shrinks what the next crossing may spend.
#[derive(Debug)]
pub struct JobFunds {
    input: RetainedTurnInput,
    loan: OriginalActorTurnLoan,
    spent: RetainedCloneProgress,
    work: u64,
    instruction_fuel: u64,
}

impl JobFunds {
    /// 🪙️ A self-issued job turn carries this retained span grant — large enough for one relayed job output.
    pub const SELF_ISSUED_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 4096 };

    /// 🎫️ Funds crossings from the Kernel-issued `input`, bounded by its semantic `loan`.
    pub fn issued(input: RetainedTurnInput, loan: OriginalActorTurnLoan, instruction_fuel: u64) -> Result<Self, ValueError> {
        loan.validate_for(input)?;
        Ok(Self { input, loan, spent: Default::default(), work: 0, instruction_fuel })
    }

    /// 🏭️ Issues a standalone job turn for a host that has no Kernel grant, on `clock` for `wall_us`.
    pub fn self_issued(operation: u64, clock: fn() -> Option<u64>, wall_us: u64, work_fuel: u64, instruction_fuel: u64) -> Result<Self, ValueError> {
        let input = self_issued_input(operation, clock, wall_us, work_fuel)?;
        Self::issued(input, OriginalActorTurnLoan { retained_policy: input.grant, work_fuel, deadline_us: input.work.absolute_deadline_us }, instruction_fuel)
    }

    /// 🎟️ Quotes the next crossing from the remaining paid turn.
    pub fn crossing(&self) -> Result<JobCrossing, ValueError> {
        if self.loan.work_fuel == 0 {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original job turn has no logical work left for another crossing"));
        }
        let deadline_us = self.loan.deadline_us;
        Ok(JobCrossing { budget: OriginalJobBudget { input: self.input, retained_policy: self.loan.retained_policy, fuel: self.loan.work_fuel, deadline_us, cancelled: false }, execution: OriginalGuestExecutionBudget { input: self.input, fuel: self.instruction_fuel, deadline_us } })
    }

    /// 📄️ Quotes a crossing for a bounded output page.
    pub fn output_crossing(&self) -> Result<JobCrossing, ValueError> {
        let crossing = self.crossing()?;
        Ok(JobCrossing { budget: crossing.budget.for_output_page(), ..crossing })
    }

    fn settle(&mut self, progress: RetainedCloneProgress, work: u64) -> Result<(), ValueError> {
        let spent = self.spent.checked_add(progress)?;
        let total = self.work.checked_add(work).ok_or_else(|| refused("original job work counter overflows"))?;
        self.input.return_original(spent, total)?;
        self.loan = self.loan.remaining(progress, work)?;
        self.spent = spent;
        self.work = total;
        Ok(())
    }


    /// ✅️ Validates the original execution receipt before settling the paid job result.
    pub fn settle_call<T>(&mut self, crossing: JobCrossing, execution: OriginalGuestExecutionReceipt, original: Result<T, TurnFault>, receipt: impl FnOnce(&T) -> (RetainedCloneProgress, u64, Option<OriginalJobCallFailure>)) -> Result<T, TurnFault> {
        execution.validate_for(crossing.execution).map_err(identity_turn_fault)?;
        let reply = original?;
        let (progress, work, refusal) = receipt(&reply);
        self.settle(progress, work).map_err(identity_turn_fault)?;
        match refusal {
            None => Ok(reply),
            Some(OriginalJobCallFailure::Authority(kind)) => Err(identity_turn_fault(ValueError::literal(kind, "original job call refused by its guest authority"))),
            Some(OriginalJobCallFailure::Semantic) => Err(TurnFault::Trapped("original job call refused by its guest semantics".to_string())),
        }
    }
}

/// 🎫️ Issues the original retained input for a standalone host turn.
pub fn self_issued_input(operation: u64, clock: fn() -> Option<u64>, wall_us: u64, work_fuel: u64) -> Result<RetainedTurnInput, ValueError> {
    let now = clock().ok_or_else(|| refused("self-issued turn requires its caller clock"))?;
    let deadline_us = now.checked_add(wall_us).ok_or_else(|| refused("self-issued deadline overflows its clock"))?;
    Ok(RetainedTurnInput { operation: operation.max(1), generation: 1, epoch: 1, work: OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: deadline_us, fuel: work_fuel }, grant: JobFunds::SELF_ISSUED_GRANT })
}


fn refused(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message)
}
