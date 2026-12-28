//! 🚪️ Selects and issues one native retained grant against a fresh host and locked roster.

pub use semio_framework_capacity_ledger::{CommandScope,ScopedOutcome};

#[path = "policy.rs"]
mod policy;

mod learning;

pub mod current;

pub mod notice;
pub use notice::{Cadence,Capacity,Facts,Notice};

use semio_framework_capacity_lanes as lanes;
use semio_framework_capacity_ledger::{AdmissionReceipt, BorrowedAdmission, FootprintSample, HolderSample, LedgerTransaction, Value};
use semio_framework_capacity_run_request::{self as request, Plan, Policy, Prepared, ReservationMode};
use semio_framework_capacity_sampling::{self as sampling, Sample};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::json;
use std::{io, path::Path, sync::LazyLock, time::{Duration, Instant}};

/// 🔬 Identifies a stable, readable incompatible pair of capacity contract documents.
pub fn stable_contract_mismatch(schema:&Path,policy:&Path,incompatible:impl Fn(&Value,&Value)->bool)->bool{
    fn document(path:&Path)->Option<Vec<u8>>{
        use std::io::Read;
        let mut bytes=Vec::new();
        std::fs::File::open(path).ok()?.take((1<<20)+1).read_to_end(&mut bytes).ok()?;
        (bytes.len()<=1<<20).then_some(bytes)
    }
    let read=||Some((document(schema)?,document(policy)?));
    let Some((schema,policy))=read() else{return false};
    if read().as_ref()!=Some(&(schema.clone(),policy.clone())){return false;}
    let (Ok(schema),Ok(policy))=(serde_json::from_slice::<Value>(&schema),serde_json::from_slice::<Value>(&policy)) else{return false};
    incompatible(&schema,&policy)
}

/// 📐️ The authored host gate policy used for the request, lane and plan together.
pub struct GatePolicy {
    plan: Policy,
    lanes: lanes::Policy,
    poll: Duration,
    progress: Duration,
    lock_wait: Duration,
    maximum_sample_age: u64,
    maximum_waiters: usize,
    current: Option<current::Current>,
}

impl GatePolicy {
    /// 📝 The already-validated policy for preparing a public request.
    pub fn request_policy(&self)->&Policy { &self.plan }

    /// 🌋️ Uses the same policy pressure and swap law as the admission evaluator.
    pub fn pressured(&self,host:&Value)->bool { semio_framework_capacity_decision::under_pressure(self.plan.document(),host) }

    pub fn from_host_policy(source: &[u8]) -> Result<Self, Error> {
        Self::from_policy(Policy::from_host_policy(source).map_err(Error::Request)?)
    }

    /// 📜 Validates the decoded repository policy once for both admission and planning.
    pub fn from_document(host: Value) -> Result<Self, Error> {
        Self::from_policy(Policy::from_document(host).map_err(Error::Request)?)
    }

    fn from_policy(plan: Policy) -> Result<Self, Error> {
        let wait = &plan.document()["wait"];
        let positive = |name| wait[name].as_u64().filter(|value| *value > 0).ok_or(Error::InvalidObservation("capacity timing"));
        Ok(Self {
            poll: Duration::from_millis(positive("pollMilliseconds")?), progress: Duration::from_millis(positive("progressMilliseconds")?),
            lock_wait: Duration::from_millis(positive("lockStaleMilliseconds")?), maximum_sample_age: positive("sampleMaximumAgeMilliseconds")?,
            maximum_waiters: usize::try_from(positive("maximumWaiters")?).map_err(io::Error::other).map_err(Error::Ledger)?,
            plan, lanes: policy::lanes_policy(), current: None,
        })
    }

    /// 🔁️ Evaluates admissions with the decision code that is current (see `current`): a waiter whose loaded version is not the one on disk asks a fresh process, with the whole queue as data.
    pub fn with_current_decision(self, current: current::Current) -> Self { Self { current: Some(current), ..self } }

    pub fn monitor(&self) -> Result<semio_framework_capacity_ledger::MonitorPolicy, Error> {
        let wait = &self.plan.document()["wait"];
        let duration = |name| wait[name].as_u64().map(Duration::from_millis).ok_or(Error::InvalidObservation("holder timing"));
        let policy = semio_framework_capacity_ledger::MonitorPolicy::new(duration("heartbeatMilliseconds")?, self.poll,
            duration("staleMilliseconds")?, self.lock_wait, duration("custodyLostMilliseconds")?)?.with_lend_after(duration("lendAfterMilliseconds")?)?;
        Ok(match self.idle_release() { Some(idle) => policy.with_idle_release(idle), None => policy })
    }

    /// ♻️ The holder-side release of an orphaned empty grant under `memory.idle`, judged by the same `reclaim` law as the ledger and announced with `grantReleased`.
    /// @see ../../🧪️tests/♻️reclaim/🦀️.rs
    fn idle_release(&self) -> Option<semio_framework_capacity_ledger::IdleRelease> {
        let document = self.plan.document().clone();
        let idle = document["memory"].get("idle")?;
        let (observed, release) = (idle["observedBasisPoints"].as_u64()?, idle["releaseBasisPoints"].as_u64().or(idle["observedBasisPoints"].as_u64())?);
        let busy = idle["ownBusyBasisPoints"].as_u64().unwrap_or(1000);
        let judged = document.clone();
        Some(semio_framework_capacity_ledger::IdleRelease {
            observed_basis_points: observed, release_basis_points: release, busy_basis_points: busy,
            reclaimable: std::sync::Arc::new(move |row, now| semio_framework_capacity_decision::reclaim(&judged, row, now, true) == Some("idle")),
            released: std::sync::Arc::new(move |row, now| { let _ = notice::write_released(&mut io::stderr(), row, now); }),
            cpu: semio_framework_process_identity::cpu_microseconds,
        })
    }

    /// 🔨️ The question of a holder that rebuilds: does the host carry the whole reservation of its serving grant again? It samples the host with `probe`, quotes the grant as an upgrade to its whole reservation (the twin of `placeInPlace` in the TypeScript holder) and asks the decision for it; the answer is yes when the decision admits the quote.
    /// @see ../../🧪️tests/🔨️rebuild-wait/🔣️.json
    pub fn rebuild_port(&self, probe: std::sync::Arc<dyn Fn(&str, &[&str]) -> Option<String> + Send + Sync>, total: Option<u64>, cores: Option<u64>) -> semio_framework_capacity_ledger::RebuildPort {
        let document = self.plan.document().clone();
        semio_framework_capacity_ledger::RebuildPort { carries: std::sync::Arc::new(move |grant, ledger, waiters, now| {
            let Some(sample) = sampling::sample(&document, sampling::SwapBaseline::default(), total, cores, &|| now, &|binary, args| probe(binary, args), &|| false) else { return false; };
            semio_framework_capacity_decision::rebuild_carries(&document, &sample.host, grant, ledger, waiters, now)
        }) }
    }

    pub fn sample_host(&self, previous: &Value, total: Option<u64>, cores: Option<u64>, now: &dyn Fn() -> u64,
        query: &sampling::Probe<'_>, cancelled: &dyn Fn() -> bool) -> Option<Sample> {
        sampling::sample(self.plan.document(), sampling::SwapBaseline::from_record(previous), total, cores, now, query, cancelled)
    }
}

/// 🪪️ Samples current boot and process birth using the native host identity reader.
pub fn observe_holder(pid: u64) -> Option<HolderSample> {
    let owner = semio_framework_process_identity::observe(pid)?;
    Some(HolderSample { pid:owner.pid, start_ms:owner.start_ms, boot_at_ms:owner.boot_at_ms,
        now_ms:owner.now_ms, footprint:FootprintSample::Unmeasured })
}

/// 🧭️ An issued session contribution to queue fairness.
pub struct Session {
    address: String,
    weight: u64,
}

impl Session {
    pub fn new(address: &str, weight: u64) -> Result<Self, Error> {
        static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
            let properties = &sampling::SCHEMA["definitions"]["Waiter"]["properties"];
            OwnedJsonSchemaValidator::compile(&json!({"type":"object","required":["session","weight"],
                "properties":{"session":properties["session"],"weight":properties["weight"]}}).to_string())
                .expect("closed session address and weight")
        });
        VALIDATOR.validate_json(&json!({"session":address,"weight":weight}).to_string())
            .map_err(|_| Error::InvalidObservation("capacity session"))?;
        Ok(Self { address:address.into(), weight })
    }
}

/// 🧰️ The gate caller's existing physical and cancellation authorities.
pub struct Ports<'a> {
    pub session: Option<&'a Session>,
    pub sample: &'a mut dyn FnMut() -> Option<Sample>,
    pub holder: &'a dyn Fn(u64) -> Option<HolderSample>,
    pub now: &'a dyn Fn() -> u64,
    pub warden: &'a dyn Fn() -> io::Result<Option<Value>>,
    pub cancelled: &'a dyn Fn() -> bool,
    pub progress: &'a mut dyn FnMut(&Wait),
    pub deadline: Option<Instant>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Wait {
    FreshSample,
    Ledger,
    Warden,
    Capacity(Capacity),
    Lane,
    Loan,
    ExactReservation,
}

#[derive(Debug)]
pub enum Error {
    Cancelled,
    Deadline,
    Unavailable(&'static str),
    InvalidObservation(&'static str),
    Refused(String),
    Unreachable { text: String, requested_megabytes: u64, grantable_megabytes: u64 },
    Request(request::Error),
    Ledger(io::Error),
    Cleanup { prior: Box<Error>, source: io::Error },
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::Interrupted { Self::Cancelled } else { Self::Ledger(error) }
    }
}

/// 📜️ A physical booking and the tool's nominal plan from the same closed decision.
pub struct Grant {
    pub receipt: AdmissionReceipt,
    pub plan: Plan,
    pub reserved_megabytes: u64,
    available_megabytes:u64,
    reason:&'static str,
    preferred_jobs:u64,
    waited_seconds:u64,
    soft_reason:&'static str,
    wire_plan: String,
    minimum: semio_framework_capacity_ledger::Minimum,
    learning: Option<learning::Class>,
    wanted_megabytes: u64,
    minimum_megabytes: u64,
}

/// 📌️ Whether a locked roster row is the arrival this waiter published: the row itself, or the row under the `top` class that a live mark projects onto it on every roster read (never for a `lent` request).
/// @see ./🧪️tests/marked-waiter.json
fn same_waiter(original: &Value, projected: &Value) -> bool {
    if original == projected { return true; }
    if original["request"]["priority"] == "lent" { return false; }
    let mut marked = original.clone();
    marked["request"]["priority"] = "top".into();
    &marked == projected
}

/// 🧮️ The memory the compiler broker of a cargo launch may spread over its units: the whole reservation the launch holds in the ledger, never less than the nominal plan, so a unit that the reservation already pays for never asks the host for growth again.
pub fn compiler_grant_megabytes(plan_megabytes: u64, reserved_megabytes: u64) -> u64 { plan_megabytes.max(reserved_megabytes) }

impl Grant {
    /// 🧮️ The memory the compiler broker of this launch may spread over its units (`compiler_grant_megabytes`); a launch admitted with less than it asked (`shrunk`) may spread only what it holds and grows its grant unit by unit.
    pub fn compiler_megabytes(&self) -> u64 { if self.reason == "shrunk" { self.reserved_megabytes } else { compiler_grant_megabytes(self.plan.memory_megabytes, self.reserved_megabytes) } }

    /// 📣 Describes this physical booking using the sample from its admission decision.
    pub fn admission_message(&self,operation:&str,language:&str)->Option<String>{
        let messages=&sampling::SCHEMA["definitions"]["Messages"]["const"][language];
        let key=match self.reason{"reduced"=>"reduced","override"=>"override","shrunk"=>"shrunk",_=>"admitted"};
        Some(messages[key].as_str()?
            .replace("{operation}",operation).replace("{jobs}",&self.plan.jobs.to_string())
            .replace("{reserved}",&self.reserved_megabytes.to_string()).replace("{available}",&self.available_megabytes.to_string())
            .replace("{floor}",&self.plan.floor_megabytes.to_string()).replace("{preferred}",&self.preferred_jobs.to_string())
            .replace("{wanted}",&self.wanted_megabytes.to_string()).replace("{spare}",&self.reserved_megabytes.to_string()).replace("{minimum}",&self.minimum_megabytes.to_string())
            .replace("{seconds}",&self.waited_seconds.to_string()).replace("{reason}",messages["reasons"][self.soft_reason].as_str().unwrap_or(self.soft_reason)))
    }

    /// 🧭️ Prepares a child from this verified live grant before its session is configured.
    pub fn prepare_child(&self,command:&mut std::process::Command,policy:&semio_framework_capacity_ledger::MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&(dyn Fn()->Option<semio_framework_capacity_ledger::Stop>+Sync),
    )->Result<u64,semio_framework_capacity_ledger::ScopeError>{
        self.receipt.prepare_child(&self.wire_plan,self.minimum,command,policy,observe,stop)
    }

    pub fn run_with_start(
        self, command: std::process::Command, policy: &semio_framework_capacity_ledger::MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync),
        stop: &(dyn Fn() -> Option<semio_framework_capacity_ledger::Stop> + Sync),
        start: &dyn Fn() -> io::Result<()>,
    ) -> Result<i32, semio_framework_capacity_ledger::ExecuteError> {
        self.receipt.run_with_start(&self.wire_plan,self.minimum,command,policy,observe,stop,start)
    }
    /// 📸️ Keeps the one physical booking for every admitted stage of a bounded capture.
    pub fn run_scope<T>(self,policy:&semio_framework_capacity_ledger::MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&(dyn Fn()->Option<semio_framework_capacity_ledger::Stop>+Sync),
        body:impl FnOnce(&CommandScope<'_>)->T,
    )->Result<ScopedOutcome<T>,semio_framework_capacity_ledger::ExecuteError>{
        self.receipt.run_scope(&self.wire_plan,self.minimum,policy,observe,stop,body)
    }

}

#[derive(Clone, Copy)]
enum Ownership<'a> {
    Ordinary,
    FixedRebuild,
    GraphPlan,
    Supplemental(&'a BorrowedAdmission),
}

struct Pending<'a> {
    root: &'a Path,
    prepared: &'a Prepared,
    waiter: Value,
    wire: Vec<u8>,
    owner: HolderSample,
    arrived_at: u64,
    minimum_memory: u64,
    retained: bool,
    published: bool,
    ownership: Ownership<'a>,
    unreachable_since: Option<u64>,
}

impl<'a> Pending<'a> {
    #[cfg(test)]
    fn new(root: &'a Path, prepared: &'a Prepared, owner: HolderSample, session: Option<&Session>) -> Result<Self, Error> {
        Self::with_ownership(root, prepared, owner, session, Ownership::Ordinary)
    }

    fn with_ownership(root: &'a Path, prepared: &'a Prepared, owner: HolderSample, session: Option<&Session>,
        ownership: Ownership<'a>,
    ) -> Result<Self, Error> {
        if owner.pid != u64::from(std::process::id()) || owner.start_ms == 0 || owner.start_ms > owner.now_ms {
            return Err(Error::InvalidObservation("holder identity"));
        }
        let typed=&prepared.request;
        let request: Value = serde_json::from_str(&typed.wire().map_err(Error::Request)?).map_err(io::Error::other)?;
        let graph_sizing=typed.graph_plan_sizing();
        if graph_sizing.is_some()!=matches!(ownership, Ownership::GraphPlan) {
            return Err(Error::Unavailable("dedicated graph plan owner required"));
        }
        let retained=match prepared.reservation {
            ReservationMode::Policy if graph_sizing.is_some() && typed.retain_reservation => true,
            ReservationMode::Exact { memory,cpu,.. } if typed.retain_reservation && typed.minimum_jobs==1 && typed.preferred_jobs==1
                && typed.fixed_megabytes==0 && typed.per_job_megabytes==memory && typed.minimum_megabytes==Some(memory)
                && typed.cpu_per_job==cpu => true,
            ReservationMode::Policy if !typed.retain_reservation => false,
            _ => return Err(Error::Unavailable("changed capacity request")),
        };
        if matches!(ownership, Ownership::FixedRebuild)
            && (!retained || typed.operation != "command" || typed.priority != request::Priority::Interactive)
        { return Err(Error::Unavailable("fixed rebuild requires a retained interactive command")); }
        if matches!(ownership, Ownership::Supplemental(_)) && (retained || typed.operation != "cargo-growth") {
            return Err(Error::Unavailable("fixed rebuild borrowing requires a supplemental request"));
        }
        let minimum_memory=typed.minimum_booking().map_err(Error::Request)?;
        let maximum_age=sampling::SCHEMA["definitions"]["Protocol"]["const"]["queuedSinceMaximumMilliseconds"]
            .as_u64().expect("capacity retry age");
        let arrived_at=graph_sizing.and_then(|sizing| sizing.queued_since_ms)
            .map_or(owner.now_ms, |since| since.clamp(owner.now_ms.saturating_sub(maximum_age),owner.now_ms));
        let mut waiter = json!({"request":request,"pid":owner.pid,"startMs":owner.start_ms,"arrivedAtMs":arrived_at});
        if let Some(session) = session {
            waiter["session"] = session.address.as_str().into();
            waiter["weight"] = session.weight.into();
        }
        let wire = serde_json::to_vec(&waiter).map_err(io::Error::other)?;
        Ok(Self { root, prepared, waiter, wire, owner, arrived_at, minimum_memory, retained, published:false, ownership, unreachable_since:None })
    }

    fn withdraw(&self, policy: &GatePolicy) -> io::Result<()> {
        if !self.published { return Ok(()); }
        let until = Instant::now()+policy.lock_wait;
        loop {
            if let Some(mut transaction) = LedgerTransaction::try_acquire(self.root)? {
                transaction.withdraw(&self.wire)?;
                return Ok(());
            }
            if Instant::now() >= until { return Err(io::ErrorKind::TimedOut.into()); }
            std::thread::sleep(Duration::from_millis(25).min(policy.poll));
        }
    }

    fn set_unreachable_since(&mut self, transaction: &mut LedgerTransaction, since: Option<u64>) -> io::Result<bool> {
        if self.unreachable_since == since { return Ok(true); }
        let Some((waiter, wire)) = transaction.set_waiter_unreachable_since(&self.wire, since)? else {
            self.published = false;
            return Ok(false);
        };
        self.waiter = waiter;
        self.wire = wire;
        self.unreachable_since = since;
        Ok(true)
    }

    fn fresh(&self, host: &Value, now: u64, policy: &GatePolicy) -> bool {
        host["atMs"].as_u64().and_then(|sampled| now.checked_sub(sampled)).is_some_and(|age| age <= policy.maximum_sample_age)
    }

    fn attempt(&mut self, policy: &GatePolicy, ports: &mut Ports<'_>) -> Result<Result<Grant, Wait>, Error> {
        let Some(sample) = (ports.sample)() else { return Ok(Err(Wait::FreshSample)); };
        let host = &sample.host;
        if !self.fresh(host, (ports.now)(), policy) { return Ok(Err(Wait::FreshSample)); }
        semio_framework_capacity_schema::Definition::Host.validator().validate_json(&host.to_string()).map_err(|_| Error::InvalidObservation("host sample shape"))?;
        let warden = (ports.warden)()?;
        let holder = (ports.holder)(self.owner.pid).ok_or(Error::InvalidObservation("holder lost"))?;
        if holder.pid != self.owner.pid || holder.start_ms != self.owner.start_ms {
            return Err(Error::InvalidObservation("holder changed"));
        }
        checkpoint(ports)?;
        if self.published { LedgerTransaction::keep_waiter(self.root, &self.wire)?; }
        let Some(mut transaction) = LedgerTransaction::try_acquire(self.root)? else { return Ok(Err(Wait::Ledger)); };
        let mut roster = match transaction.roster(ports.cancelled) {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(Err(Wait::Ledger)),
            result => result?,
        };
        let vanished = policy::without_vanished(&mut roster, &semio_framework_process_identity::process_is_absent);
        let mut reclaimed = false;
        for row in vanished.iter().filter(|row| row.get("foreign").is_none()) { reclaimed |= transaction.retire(&serde_json::to_vec(row).map_err(io::Error::other)?)?; }
        if reclaimed { transaction.sweep_strays(0)?; }
        transaction.reconcile_boot(holder.boot_at_ms)?;
        let tolerance = semio_framework_capacity_schema::DOCUMENT["definitions"]["Protocol"]["const"]["bootToleranceMilliseconds"].as_u64().ok_or(Error::InvalidObservation("boot tolerance"))?;
        let mut verified = std::collections::HashMap::new();
        semio_framework_capacity_ledger::accounting::retain_charged(&mut roster.grants, |boot, pid, start| {
            boot.abs_diff(holder.boot_at_ms) <= tolerance && *verified.entry(pid).or_insert_with(|| semio_framework_process_identity::process_start(pid)) == Some(start)
        });
        if self.published && !roster.waiters.iter().any(|row| same_waiter(&self.waiter, row)) { self.published = false; }
        if let Ownership::Supplemental(parent) = self.ownership {
            if !roster.grants.iter().any(|grant| parent.matches_fixed_rebuild_scope(grant)) {
                return Err(Error::Unavailable("fixed rebuild reservation lost"));
            }
        }
        if !self.published {
            if roster.waiters.len() >= policy.maximum_waiters { return Err(Error::Refused("capacity queue full".into())); }
            transaction.enqueue(&self.wire)?;
            self.published = true;
            if !roster.waiters.iter().any(|row| same_waiter(&self.waiter, row)) { roster.waiters.push(self.waiter.clone()); }
        }
        let at = (ports.now)();
        if !self.fresh(host, at, policy) { return Ok(Err(Wait::FreshSample)); }
        let pressure = host["pressure"].as_str().unwrap_or("critical");
        let warden_admission = policy::warden_admission(warden.as_ref(), self.minimum_memory, &self.prepared.request.operation, at, pressure)?;
        if warden_admission.hold { return Ok(Err(Wait::Warden)); }
        let held_host = warden_admission.project_host(host);
        let (jobs, memory, reason, admission) = match policy::pick(policy, self, &held_host, &roster, at, ports.cancelled)? {
            policy::Choice::Admit {jobs,memory,reason,admission} => {
                if !self.set_unreachable_since(&mut transaction, None)? { return Ok(Err(Wait::Ledger)); }
                (jobs,memory,reason,admission)
            }
            policy::Choice::Wait(reason) => {
                if !self.set_unreachable_since(&mut transaction, None)? { return Ok(Err(Wait::Ledger)); }
                return Ok(Err(reason));
            }
            policy::Choice::Unreachable {capacity,facts} => {
                let since = self.unreachable_since.unwrap_or(at);
                if !self.set_unreachable_since(&mut transaction, Some(since))? { return Ok(Err(Wait::Ledger)); }
                let limit = policy.plan.document()["wait"]["unreachableMilliseconds"].as_u64();
                if limit.is_some_and(|limit| at.saturating_sub(since) >= limit) { return Err(Error::Unreachable { text: notice::unreachable_refusal(&self.prepared.request.operation, &facts, at.saturating_sub(since), &notice::holders(warden.as_ref())), requested_megabytes: facts.least_megabytes(), grantable_megabytes: facts.grantable_megabytes() }); }
                return Ok(Err(Wait::Capacity(capacity)));
            }
        };
        let current = (ports.now)();
        if !self.fresh(host, current, policy) { return Ok(Err(Wait::FreshSample)); }
        checkpoint(ports)?;
        let total = host["totalMegabytes"].as_u64().ok_or(Error::InvalidObservation("host total"))?;
        let available_megabytes=host["availableMegabytes"].as_u64().ok_or(Error::InvalidObservation("host available"))?;
        let plan = if matches!(self.ownership, Ownership::GraphPlan) {
            self.prepared.request.graph_plan_booking(total, memory, &policy.plan)
        } else {
            self.prepared.request.plan(total, jobs, &policy.plan)
        }.map_err(Error::Request)?;
        let wire_plan=plan.wire().map_err(Error::Request)?;
        let mut row = json!({"revision":1,"id":self.prepared.request.id,"operation":self.prepared.request.operation,
            "jobs":jobs,"cpu":plan.cpu,"reservedMegabytes":memory,"admittedAtMs":current,"observedMegabytes":null,
            "pid":holder.pid,"startMs":holder.start_ms,"bootAtMs":holder.boot_at_ms,
            "priority":AdmissionReceipt::declared_ladder(&self.waiter["request"]).0,"arrivedAtMs":self.arrived_at,"plan":serde_json::from_str::<Value>(&wire_plan).map_err(io::Error::other)?});
        for name in ["rampMilliseconds","rampSlot","curveMegabytes","unitPeakMegabytes","expectedMilliseconds","label"] {
            if let Some(value)=self.waiter["request"].get(name) {row[name]=value.clone();}
        }
        if let Some(admission) = admission { row["admission"] = admission; }
        if self.retained { row["retainReservation"]=true.into(); }
        if let Some(session) = self.waiter.get("session") { row["session"] = session.clone(); }
        if let Some(cwd) = self.prepared.cwd().to_str() { row["checkout"] = cwd.into(); }
        let wire = serde_json::to_vec(&row).map_err(io::Error::other)?;
        checkpoint(ports)?;
        let receipt = match self.ownership {
            Ownership::FixedRebuild => transaction.admit_fixed_rebuild(&self.wire, &wire, learning::measure_attached),
            Ownership::GraphPlan => transaction.admit_graph_plan(&self.wire, &wire, learning::measure_attached),
            _ if self.retained => transaction.admit_held(&self.wire, &wire, Some(learning::measure_attached)),
            _ => transaction.admit_planned(&self.wire, &wire),
        };
        let receipt = match receipt {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => { self.published = false; return Ok(Err(Wait::Ledger)); }
            result => result?,
        };
        self.published = false;
        receipt.declare_ladder(&AdmissionReceipt::declared_ladder(&self.waiter["request"]).1,policy.lock_wait)?;
        let minimum=semio_framework_capacity_ledger::Minimum {memory,cpu:plan.cpu};
        let learning=learning::Class::new(self.prepared,policy,host,jobs,total);
        Ok(Ok(Grant { receipt,plan,reserved_megabytes:memory,available_megabytes,reason,preferred_jobs:self.prepared.request.preferred_jobs,waited_seconds:(current.saturating_sub(self.arrived_at) as f64/1000.).round() as u64,soft_reason:semio_framework_capacity_decision::soft_reason(policy.plan.document(),host).unwrap_or("load"),wire_plan,minimum,learning,wanted_megabytes:self.prepared.request.booking(jobs).map_err(Error::Request)?,minimum_megabytes:self.minimum_memory }))
    }
}

fn checkpoint(ports: &Ports<'_>) -> Result<(), Error> {
    if (ports.cancelled)() { Err(Error::Cancelled) }
    else if ports.deadline.is_some_and(|deadline| Instant::now() >= deadline) { Err(Error::Deadline) }
    else { Ok(()) }
}

fn wait_turn(delay: Duration, ports: &Ports<'_>) -> Result<(), Error> {
    let end = Instant::now().checked_add(delay).ok_or(Error::InvalidObservation("capacity poll interval"))?;
    loop {
        checkpoint(ports)?;
        let remaining = end.saturating_duration_since(Instant::now());
        if remaining.is_zero() { return Ok(()); }
        std::thread::sleep(remaining.min(Duration::from_millis(25)));
    }
}

fn run_turns(pending: &mut Pending<'_>, policy: &GatePolicy, ports: &mut Ports<'_>) -> Result<Grant, Error> {
    let mut last = None;
    loop {
        checkpoint(ports)?;
        match pending.attempt(policy, ports)? {
            Ok(admitted) => return Ok(admitted),
            Err(reason) => {
                if last.as_ref().is_none_or(|(time, previous): &(Instant, Wait)| previous != &reason || time.elapsed() >= policy.progress) {
                    (ports.progress)(&reason);
                    last = Some((Instant::now(), reason));
                }
            }
        }
        wait_turn(policy.poll, ports)?;
    }
}

/// 🎟️ Waits for an exact fresh reservation within a caller-owned native ledger.
pub fn wait_exact(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>) -> Result<Grant, Error> {
    if !matches!(prepared.reservation,ReservationMode::Exact { .. }) { return Err(Error::Unavailable("policy-sized capacity")); }
    wait_owned(root,prepared,policy,ports)
}

/// 🎟️ Leases the owned resources actually selected for an authored explicit or policy-sized request.
pub fn wait_owned(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>) -> Result<Grant, Error> {
    wait_with_ownership(root, prepared, policy, ports, Ownership::Ordinary)
}

/// 🏗️ Issues a rebuild scope only for an ordinary exact paid interactive command.
pub fn wait_command(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>) -> Result<Grant, Error> {
    if matches!(prepared.reservation, ReservationMode::Exact { requires_fresh: false, .. })
        && !prepared.unit_sized && prepared.request.operation == "command"
        && prepared.request.priority == request::Priority::Interactive
    {
        return wait_fixed_rebuild(root, prepared, policy, ports);
    }
    wait_owned(root, prepared, policy, ports)
}

/// 🧱 Leases a fixed, fully paid rebuild scope for one retained interactive command.
pub fn wait_fixed_rebuild(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>) -> Result<Grant, Error> {
    wait_with_ownership(root, prepared, policy, ports, Ownership::FixedRebuild)
}

/// 🏡 Waits through the shared queue for the actual paid resident graph booking.
pub fn wait_graph_plan(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>) -> Result<Grant, Error> {
    wait_with_ownership(root, prepared, policy, ports, Ownership::GraphPlan)
}

/// 🌱 Adds only the requested supplement while the same fixed scope is present in the locked roster.
pub fn wait_supplemental(root: &Path, prepared: &Prepared, policy: &GatePolicy, ports: Ports<'_>,
    parent: Option<&BorrowedAdmission>,
) -> Result<Grant, Error> {
    let ownership = parent.filter(|parent| parent.is_fixed_rebuild_scope()).map_or(Ownership::Ordinary, Ownership::Supplemental);
    wait_with_ownership(root, prepared, policy, ports, ownership)
}

fn wait_with_ownership(root: &Path, prepared: &Prepared, policy: &GatePolicy, mut ports: Ports<'_>, ownership: Ownership<'_>) -> Result<Grant, Error> {
    checkpoint(&ports)?;
    if policy.plan.document()["enabled"] != true { return Err(Error::Unavailable("disabled host capacity policy")); }
    let owner = (ports.holder)(u64::from(std::process::id())).ok_or(Error::InvalidObservation("holder unavailable"))?;
    let mut pending = Pending::with_ownership(root, prepared, owner, ports.session, ownership)?;
    match run_turns(&mut pending, policy, &mut ports) {
        Ok(admitted) => Ok(admitted),
        Err(prior) => match pending.withdraw(policy) {
            Ok(()) => Err(prior),
            Err(source) => Err(Error::Cleanup { prior: Box::new(prior), source }),
        },
    }
}

#[path = "inheritance.rs"]
mod inheritance;
pub mod growth;
pub mod graph_plan;
pub use inheritance::{run_inherited,run_inherited_command,run_inherited_scope,with_inherited_observation,InheritedError};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
