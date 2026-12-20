//! 🎟️ Launches one command while its live retained reservation is borrowed from the gate owner.

use semio_framework_process_owned_child::{run_admitted, run_admitted_observed, Settlement};
pub use semio_framework_process_owned_child::Stop;
use serde_json::Value;
use std::{io, path::Path, process::Command, sync::LazyLock};

static HOST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🧬️schema/🗜️runtime/🔣️.json")).expect("host capacity contract"));
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("admitted child contract"));

/// 📌️ Memory in MiB and CPU slots the explicit command requires.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Minimum { pub memory: u64, pub cpu: u64 }

/// 🧾️ Facts returned by the owning gate's physical live-reservation check.
#[derive(Debug, Eq, PartialEq)]
pub struct Reservation {
    pub id: String,
    pub jobs: u64,
    pub cpu: u64,
    pub memory: u64,
    pub retained: bool,
}

/// 🪪️ The authoritative inheritance values issued by a still-held grant.
pub struct Inheritance<'a> {
    pub id: &'a str,
    pub directory: &'a Path,
    pub plan: &'a str,
    pub phase_marks: bool,
}

/// 📒️ The stable identity and current revision of a physically observed parent booking.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParentBooking {
    pub grant: String,
    pub scope: Option<String>,
    pub pid: u64,
    pub start_ms: u64,
    pub boot_at_ms: u64,
    pub revision: u64,
}

/// 🔍️ Revalidates one originally authorized parent booking before using it again.
pub type ParentBookingObserver = std::sync::Arc<dyn Fn() -> Option<ParentBooking> + Send + Sync>;

type SupplementalSpawn = std::sync::Arc<dyn Fn(&str, u64) -> io::Result<std::process::Child> + Send + Sync>;
type SupplementalAttest = std::sync::Arc<dyn Fn(&str, u32, u64, &str) -> bool + Send + Sync>;

/// 🌱 Starts and verifies one memory supplement against the owning parent's physical ledger.
#[derive(Clone)]
pub struct SupplementalAuthority {
    pub spawn: SupplementalSpawn,
    pub attest: SupplementalAttest,
}

/// 📙 The parent witness and the optional supplement authority issued by the same held scope.
pub struct ParentBookingAuthority {
    pub current: ParentBookingObserver,
    pub supplemental: Option<SupplementalAuthority>,
}

/// 🔏️ A gate-owned live token. Its borrow lasts until the process tree settles.
pub trait HeldAdmission: Sync {
    fn inheritance(&self) -> Inheritance<'_>;
    fn observe(&self) -> Option<Reservation>;
    fn stop(&self) -> Option<Stop>;
    fn parent_booking_authority(&self) -> Option<ParentBookingAuthority> { None }
}

#[derive(Debug)]
pub enum Error {
    Reservation { minimum: Minimum, live: Option<Reservation> },
    Process(io::Error),
}

fn env(name: &str) -> &'static str {
    HOST["definitions"]["Protocol"]["const"][name].as_str().expect("authored capacity environment name")
}

fn code(name: &str) -> i32 {
    CONTRACT["definitions"]["Exit"]["const"][name].as_i64().expect("authored exit status") as i32
}

fn status(result: Settlement) -> i32 {
    match result {
        Settlement::Exited(code) => code,
        Settlement::Signaled(2) | Settlement::Stopped(Stop::Interrupt) => code("interrupt"),
        Settlement::Signaled(0) => code("abnormal"),
        Settlement::Signaled(_) | Settlement::Stopped(Stop::Terminate) => code("terminate"),
        Settlement::Stopped(Stop::Preempted) => code("preempt"),
    }
}

/// 📐️ The variable and fixed fields of the plan owned by a nonretained scheduler grant.
#[derive(Clone, Copy)]
pub struct Nominal { pub variable: u64, pub fixed: u64 }

fn authorizes(minimum: Minimum, live: &Reservation, inherited: &Inheritance<'_>, nominal: Option<&Nominal>) -> bool {
    if minimum.memory == 0 || minimum.cpu == 0 || live.retained != nominal.is_none() || live.memory < minimum.memory || live.cpu < minimum.cpu
        || live.id != inherited.id || !(1..=1024).contains(&live.jobs) || !inherited.directory.is_absolute()
        || inherited.plan.len() > 4096 || !(8..=32).contains(&live.id.len())
        || !live.id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    { return false; }
    let Ok(plan) = serde_json::from_str::<Value>(inherited.plan) else { return false; };
    plan.as_object().is_some_and(|fields| fields.len() == 7)
        && plan["version"] == 1
        && plan["id"] == live.id
        && plan["jobs"].as_u64() == Some(live.jobs)
        && plan["cpu"].as_u64() == Some(live.cpu)
        && match nominal {
            Some(nominal) => plan["memoryMegabytes"].as_u64() == Some(nominal.variable)
                && plan["fixedMegabytes"].as_u64() == Some(nominal.fixed),
            None => plan["memoryMegabytes"].as_u64() == Some(live.memory)
                && plan["fixedMegabytes"].as_u64().is_some_and(|fixed| fixed <= live.memory),
        }
        && plan["floorMegabytes"].as_u64().is_some()
}

/// 🎬️ Executes the literal command only after a current reservation and inheritance agree.
pub fn run(held: &impl HeldAdmission, minimum: Minimum, command: Command) -> Result<i32, Error> {
    run_with_start(held, minimum, command, &|| Ok(()))
}

/// 📣️ Notifies the caller after custody validates and immediately before the owned launch.
pub fn run_with_start(held: &impl HeldAdmission, minimum: Minimum, command: Command,
    start: &dyn Fn() -> io::Result<()>) -> Result<i32, Error> {
    run_booked(held,Launch {minimum,nominal:None,parallel:true},command,start)
}

/// 🧮️ The physical booking, nominal plan and parallelism export for just this child.
pub struct Launch<'a> {
    pub minimum: Minimum,
    pub nominal: Option<&'a Nominal>,
    pub parallel: bool,
}

/// 📊️ Executes an owned or borrowed live booking and its issued plan.
pub fn run_booked(held: &impl HeldAdmission, launch: Launch<'_>, command: Command,
    start: &dyn Fn() -> io::Result<()>) -> Result<i32, Error> {
    with_child(held, launch, command, |command, held| {
        start()?;
        run_admitted(command, &|| held.stop())
    })
}

/// ⛔️ Distinguishes physical custody failure from the externally requested stop.
#[derive(Debug)]
pub enum ScopeError { Child(Error), Stopped(Stop) }

impl ScopeError {
    pub fn stopped_status(&self)->Option<i32>{
        match self {Self::Stopped(reason)=>Some(status(Settlement::Stopped(*reason))),Self::Child(_)=>None}
    }
}

/// 🔌️ Holds the admission across multiple sequential child preparations and observations.
pub struct CommandScope<'a> {
    held:&'a dyn HeldAdmission,
    launch:Launch<'a>,
}

impl CommandScope<'_> {
    pub fn stop(&self)->Option<Stop>{self.held.stop()}

    /// 🏃 Runs one configured child with the current grant and propagates the owner's stop reason.
    pub fn run_configured(&self, command: Command, configure: impl FnOnce(&mut Command,u64)->io::Result<()>) -> Result<i32,ScopeError> {
        self.run_configured_observed(command, configure, |_| {}, |_, _| {})
    }

    /// 🛰️ Observes an actual child only after live custody authorizes its configured launch.
    pub fn run_configured_observed(&self, mut command: Command, configure: impl FnOnce(&mut Command, u64) -> io::Result<()>,
        started: impl FnOnce(u32), settled: impl FnOnce(u32, i32)) -> Result<i32, ScopeError> {
        let jobs = self.prepare(&mut command)?;
        configure(&mut command, jobs).map_err(|error| ScopeError::Child(Error::Process(error)))?;
        self.checked()?;
        run_admitted_observed(command, &|| self.stop(), started, |pid, result| settled(pid, status(result)))
            .map(status).map_err(|error| ScopeError::Child(Error::Process(error)))
    }

    /// 🎟️ Reads the paid physical booking while the owner still holds this scope.
    pub fn reserved_megabytes(&self) -> Result<u64, ScopeError> {
        self.checked().map(|reservation| reservation.memory)
    }

    /// 📌️ Captures a read-only observer from this verified child scope, when the authority supports it.
    pub fn parent_booking_authority(&self) -> Result<Option<ParentBookingAuthority>, ScopeError> {
        self.checked()?;
        Ok(self.held.parent_booking_authority())
    }

    /// 🧮️ Reads the live CPU limit from the same authorized booking.
    pub fn reserved_cpu(&self) -> Result<u64, ScopeError> {
        self.checked().map(|reservation| reservation.cpu)
    }

    fn checked(&self)->Result<Reservation,ScopeError>{
        if let Some(reason)=self.stop(){return Err(ScopeError::Stopped(reason));}
        let inherited=self.held.inheritance();
        let live=self.held.observe();
        if let Some(reason)=self.stop(){return Err(ScopeError::Stopped(reason));}
        match live{
            Some(row) if authorizes(self.launch.minimum,&row,&inherited,self.launch.nominal)=>Ok(row),
            other=>Err(ScopeError::Child(Error::Reservation{minimum:self.launch.minimum,live:other})),
        }
    }

    /// 🧭️ Applies the same verified environment to one concrete child and returns the live job count.
    pub fn prepare(&self,command:&mut Command)->Result<u64,ScopeError>{
        let confirmed=self.checked()?;
        let inherited=self.held.inheritance();
        command.env(env("grantEnvironment"),inherited.id)
            .env(env("planEnvironment"),inherited.plan)
            .env(env("directoryEnvironment"),inherited.directory)
            .env(env("marksEnvironment"),if inherited.phase_marks{"on"}else{"off"})
            .env_remove(env("handoverEnvironment"));
        if self.launch.parallel{command.env("SEMIO_BUILD_PARALLEL",confirmed.jobs.to_string());}
        Ok(confirmed.jobs)
    }
}

/// 🧷️ Checks the original booking before and after the callback, fencing stale or preempted output.
pub fn with_scope<T>(held:&dyn HeldAdmission,launch:Launch<'_>,body:impl FnOnce(&CommandScope<'_>)->T)->Result<T,ScopeError>{
    let scope=CommandScope{held,launch};
    scope.checked()?;
    let result=body(&scope);
    scope.checked()?;
    Ok(result)
}

fn with_child<H: HeldAdmission>(
    held:&H,launch:Launch<'_>,mut command:Command,execute:impl FnOnce(Command,&H)->io::Result<Settlement>,
)->Result<i32,Error>{
    let scope=CommandScope{held,launch};
    match scope.prepare(&mut command){
        Ok(_)=>execute(command,held).map(status).map_err(Error::Process),
        Err(ScopeError::Stopped(reason))=>Ok(status(Settlement::Stopped(reason))),
        Err(ScopeError::Child(error))=>Err(error),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
