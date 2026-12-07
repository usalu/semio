//! 🪢️ Runs a nested exact command under its physical ancestor's retained reservation.
use super::{io, CommandScope, Error, GatePolicy, HolderSample, Path, Prepared, ReservationMode, ScopedOutcome};
use semio_framework_capacity_ledger::{BorrowError, BorrowedAdmission, BorrowPurpose, Minimum, Stop};

#[derive(Debug)]
pub enum InheritedError {
    Admission(Error),
    Execution(BorrowError),
}

fn observe_ancestor(pid: u64) -> Option<(HolderSample, bool)> {
    let observation = semio_framework_process_identity::observe_ancestor(pid)?;
    let owner = observation.owner;
    Some((HolderSample { pid:owner.pid, start_ms:owner.start_ms, boot_at_ms:owner.boot_at_ms,
        now_ms:owner.now_ms, observed_megabytes:None }, observation.direct))
}

/// 🤝 Runs a literal exact command beneath the authority that already holds its CPU and memory.
pub fn run_inherited(root: &Path, prepared: &Prepared, gate: &GatePolicy, grant_id: &str, carried_plan: Option<&str>,
    stop: &(dyn Fn() -> Option<Stop> + Sync), start: &dyn Fn() -> io::Result<()>) -> Result<i32, InheritedError> {
    run_inherited_command(root,prepared,prepared.command(),gate,grant_id,carried_plan,stop,start)
}

/// 🧰 Keeps the registered tool owner's resolved executable, environment and streams under the parent grant.
pub fn run_inherited_command(root:&Path,prepared:&Prepared,command:std::process::Command,gate:&GatePolicy,grant_id:&str,carried_plan:Option<&str>,
    stop:&(dyn Fn()->Option<Stop>+Sync),start:&dyn Fn()->io::Result<()>)->Result<i32,InheritedError>{
    let (borrowed,policy)=open_inherited(root,prepared,gate,grant_id,carried_plan,stop)?;
    borrowed.run(command,&policy,&observe_ancestor,stop,start).map_err(InheritedError::Execution)
}

/// 🧷️ Retains one verified ancestor through both bounded tool capture stages.
pub fn run_inherited_scope<T>(root:&Path,prepared:&Prepared,gate:&GatePolicy,grant_id:&str,carried_plan:Option<&str>,
    stop:&(dyn Fn()->Option<Stop>+Sync),body:impl FnOnce(&CommandScope<'_>)->T,
)->Result<ScopedOutcome<T>,InheritedError>{
    let (borrowed,policy)=open_inherited(root,prepared,gate,grant_id,carried_plan,stop)?;
    borrowed.run_scope(&policy,&observe_ancestor,stop,body).map_err(InheritedError::Execution)
}

/// 🔍️ Keeps an explicitly carried ancestor grant alive for an observation that creates no new work booking.
pub fn with_inherited_observation<T>(root:&Path,gate:&GatePolicy,grant_id:&str,carried_plan:&str,
    stop:&(dyn Fn()->Option<Stop>+Sync),body:impl FnOnce(&CommandScope<'_>)->T,
)->Result<ScopedOutcome<T>,InheritedError>{
    let (parent,policy)=borrow(root,gate,grant_id,Some(carried_plan),BorrowPurpose::Policy{parallel:false},stop)?;
    parent.run_scope(&policy,&observe_ancestor,stop,body).map_err(InheritedError::Execution)
}

pub(super) fn with_growth_parent<T>(root: &Path, gate: &GatePolicy, grant_id: &str,
    plan: Option<&str>, stop: &(dyn Fn() -> Option<Stop> + Sync),
    body: impl FnOnce(&BorrowedAdmission, &CommandScope<'_>) -> T,
) -> Result<ScopedOutcome<T>, InheritedError> {
    let (parent, policy) = borrow(root, gate, grant_id, plan, BorrowPurpose::Policy { parallel: false }, stop)?;
    parent.run_scope(&policy, &observe_ancestor, stop, |scope| body(&parent, scope)).map_err(InheritedError::Execution)
}

fn open_inherited(root:&Path,prepared:&Prepared,gate:&GatePolicy,grant_id:&str,carried_plan:Option<&str>,
    stop:&(dyn Fn()->Option<Stop>+Sync),
)->Result<(BorrowedAdmission,semio_framework_capacity_ledger::MonitorPolicy),InheritedError>{
    let purpose=match prepared.reservation {
        ReservationMode::Exact { memory,cpu,requires_fresh:false } =>
            BorrowPurpose::Exact(Minimum {memory,cpu}),
        ReservationMode::Policy if !prepared.request.retain_reservation =>
            BorrowPurpose::Policy {parallel:prepared.request.per_job_megabytes>0},
        _ => return Err(InheritedError::Admission(Error::Unavailable("command requires fresh capacity"))),
    };
    borrow(root, gate, grant_id, carried_plan, purpose, stop)
}

fn borrow(root:&Path,gate:&GatePolicy,grant_id:&str,carried_plan:Option<&str>,purpose:BorrowPurpose,
    stop:&(dyn Fn()->Option<Stop>+Sync),
)->Result<(BorrowedAdmission,semio_framework_capacity_ledger::MonitorPolicy),InheritedError>{
    if gate.plan.document()["enabled"] != true {
        return Err(InheritedError::Admission(Error::Unavailable("disabled host capacity policy")));
    }
    let policy=gate.monitor().map_err(InheritedError::Admission)?;
    let borrowed=BorrowedAdmission::open(root,grant_id,carried_plan,purpose,&policy,&observe_ancestor,stop)
        .map_err(|error:io::Error| InheritedError::Admission(error.into()))?;
    Ok((borrowed,policy))
}
