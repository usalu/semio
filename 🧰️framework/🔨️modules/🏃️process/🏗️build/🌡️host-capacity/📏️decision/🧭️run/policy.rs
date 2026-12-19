//! 📋️ Projects the authored capacity policy and its closed gate wire.

use super::{cargo, number, word, Error};
use semio_framework_capacity_schema::{Definition,DOCUMENT as SCHEMA};
use serde_json::{json, Value};
use std::ffi::OsStr;

fn unsigned(value: &Value, name: &str) -> u64 { value[name].as_u64().expect("validated capacity policy integer") }

/// 🚦 The local classes accepted from the original invocation environment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Priority { Batch, Interactive, Speculative }

impl Priority {
    pub(super) fn from_environment(value: Option<&OsStr>) -> Option<Self> {
        match value.and_then(OsStr::to_str) {
            Some("batch") => Some(Self::Batch),
            Some("interactive") => Some(Self::Interactive),
            _ => None,
        }
    }
    /// 🏷️ The class a `--class` flag names (`Protocol` words `classInteractive`, `classBatch`, `classSpeculative`).
    pub(super) fn named(name: &str) -> Option<Self> {
        [(word("classInteractive"), Self::Interactive), (word("classBatch"), Self::Batch), (word("classSpeculative"), Self::Speculative)]
            .into_iter().find(|(text, _)| *text == name).map(|(_, class)| class)
    }
    fn text(self) -> &'static str { match self { Self::Batch => "batch", Self::Interactive => "interactive", Self::Speculative => "speculative" } }
}

/// 📥️ A checked host policy drawn from the actual repository build declaration.
pub struct Policy(Value);

impl Policy {
    pub fn from_build_policy(source: &[u8]) -> Result<Self, Error> {
        let mut build: Value = serde_json::from_slice(source).map_err(|error| Error::InvalidPolicy(error.to_string()))?;
        let policy = build.as_object_mut().and_then(|object| object.remove("hostCapacity"))
            .ok_or_else(|| Error::InvalidPolicy("hostCapacity missing".into()))?;
        Self::from_document(policy)
    }

    pub fn from_host_policy(source: &[u8]) -> Result<Self, Error> {
        Self::from_document(serde_json::from_slice(source).map_err(|error| Error::InvalidPolicy(error.to_string()))?)
    }

    /// 📖 Returns the exact validated policy used by the planner and its gate.
    pub fn document(&self) -> &Value { &self.0 }

    /// 🔍 Validates an already decoded document without parsing it a second time.
    pub fn from_document(value: Value) -> Result<Self, Error> {
        Definition::Policy.validator().validate_json(&value.to_string()).map_err(|error| Error::InvalidPolicy(error.to_string()))?;
        Ok(Self(value))
    }

    /// 🧰 Selects registered tool classes with a fixed host-policy booking.
    pub fn accepts_fixed_tool(&self,operation:&str,kind:&str)->bool{
        self.0["kinds"].get(kind).is_some() && self.0["operations"].as_array().expect("validated operations")
            .iter().any(|row|row["name"]==operation && row["shape"]=="fixed")
    }

    /// 📥 Sizes a fixed tool without introducing a scheduler submission or compiler estimates.
    pub fn fixed_tool(&self,id:&str,operation:&str,kind:&str,priority:Option<&OsStr>,total_megabytes:u64)->Result<Request,Error>{
        if !self.accepts_fixed_tool(operation,kind){return Err(Error::Deferred);}
        let mut request=self.request(id,operation,Priority::from_environment(priority),1)?;
        let available=total_megabytes-self.floor(total_megabytes);
        let share=u128::from(unsigned(&self.0["estimates"],"maximumShareBasisPoints"));
        let reach=(u128::from(available)*share/10_000).min(u128::from(u64::MAX)) as u64;
        request.fixed_megabytes=request.fixed_megabytes.min(reach.max(request.minimum_megabytes.unwrap_or(0)));
        request.verify()?;
        Ok(request)
    }

    /// 🧮 Prices an ordinary Cargo invocation against its host and learned class while retaining its nominal child plan.
    pub fn size_cargo(&self, id:&str, priority:Option<&OsStr>, total:u64, jobs:u64,
        ratio_basis_points:u64, ramp_milliseconds:u64, measured:bool, unit_megabytes:u64, reduced_start_megabytes:u64) -> Result<SizedCargo,Error> {
        let rules=&self.0["estimates"];
        if !(unsigned(rules,"minimumRatioBasisPoints")..=unsigned(rules,"maximumRatioBasisPoints")).contains(&ratio_basis_points) {
            return Err(Error::InvalidRequest("Cargo forecast ratio outside authored limits".into()));
        }
        let available=total-self.floor(total);
        let ceiling=(u128::from(available)*u128::from(unsigned(rules,"maximumShareBasisPoints"))/10_000) as u64;
        let mut base=self.request(id,"cargo",Priority::from_environment(priority),jobs)?;
        let declared=base.per_job_megabytes;
        if declared==0 {return Err(Error::Deferred);}
        base.fixed_megabytes=base.fixed_megabytes.min(ceiling);
        let minimum=unsigned(rules,"minimumMegabytes");
        base.per_job_megabytes=declared.min(minimum.max(ceiling.saturating_sub(base.fixed_megabytes)));
        base.envelope_per_job_megabytes=(base.per_job_megabytes<declared).then_some(declared);
        base.verify()?;

        let scale=|amount:u64| ((u128::from(amount)*u128::from(ratio_basis_points)+5000)/10_000) as u64;
        let mut request=base.clone();
        let variable=scale(base.per_job_megabytes);
        let fixed=scale(base.fixed_megabytes).max(minimum.saturating_sub(variable));
        let need=fixed.checked_add(variable).ok_or_else(||Error::InvalidRequest("Cargo booking overflow".into()))?;
        let shrink=|amount:u64| if need>ceiling {(u128::from(amount)*u128::from(ceiling)/u128::from(need)) as u64} else {amount};
        let fixed=shrink(fixed);
        let variable=shrink(variable);
        request.ramp=Some(Ramp {
            milliseconds:ramp_milliseconds,
            slot:!measured && (fixed<base.fixed_megabytes || variable<base.per_job_megabytes),
            curve:measured.then_some((fixed+variable).max(1)),
            expected:None,
        });
        request.fixed_megabytes=fixed;
        request.per_job_megabytes=variable.max(unit_megabytes);
        request.unit_peak_megabytes=Some(unit_megabytes);
        request.envelope_per_job_megabytes=Some(base.per_job_megabytes);
        request.preferred_jobs=request.preferred_jobs.min(cargo::units_fitting(ceiling.saturating_sub(fixed))).max(request.minimum_jobs);
        let least=request.booking(request.minimum_jobs)?;
        if least>reduced_start_megabytes {request.minimum_megabytes=Some(least);request.floor=Some(reduced_start_megabytes);}
        let request=self.shaped(request,total);
        request.verify()?;
        Ok(SizedCargo {base,request})
    }

    /// 🛰 Prices a Cargo invocation whose compiler units the fleet takes (`fleet_slots` free slots were probed): one job that books the orchestrator plus a wrapper footprint for every job the fleet carries, so the jobs follow the fleet and not the memory of one compiler unit each. A host with less memory than the whole is admitted with the reduced start (the orchestrator and the wrapper of the least jobs) and its launch carries as many jobs as it was granted wrappers for. `None` when the local formula applies (no free slot, a subcommand that runs a binary here).
    /// @see ../../🦀️cargo-grant/🦀️.rs (`offload_grant`)
    pub fn offloaded_cargo(&self, id: &str, priority: Option<&OsStr>, args: &[String], fleet_slots: Option<&str>, cores: u64) -> Option<SizedCargo> {
        let mut request = self.request(id, "cargo", Priority::from_environment(priority), 1).ok()?;
        if request.per_job_megabytes == 0 { return None; }
        let orchestration = cargo::orchestration_floor(request.fixed_megabytes, None);
        let grant = cargo::offload_grant(args, fleet_slots, cores, orchestration)?;
        let whole = grant.fixed_megabytes.checked_add(grant.jobs.checked_mul(grant.per_job_megabytes)?)?;
        let least = grant.fixed_megabytes + grant.jobs.min(cargo::offload_minimum_jobs()) * grant.per_job_megabytes;
        request.fixed_megabytes = whole;
        request.per_job_megabytes = 0;
        request.minimum_megabytes = (least < whole).then_some(least);
        request.offload = Some(Offload { orchestration_megabytes: grant.fixed_megabytes, wrapper_megabytes: grant.per_job_megabytes });
        request.verify().ok()?;
        Some(SizedCargo { base: request.clone(), request })
    }

    /// 🪢 Uses the enclosing booking for a nested Cargo process with grant-directed parallelism.
    pub fn borrowed_cargo(&self,id:&str,priority:Option<&OsStr>)->Result<Request,Error>{
        let request=self.request(id,"cargo",Priority::from_environment(priority),1)?;
        if request.per_job_megabytes==0 { return Err(Error::Deferred); }
        request.verify()?;
        Ok(request)
    }

    pub fn priority_environment() -> &'static str {
        SCHEMA["definitions"]["Protocol"]["const"]["priorityEnvironment"].as_str().expect("capacity priority environment")
    }

    pub(super) fn request(&self, id: &str, operation: &str, override_: Option<Priority>, jobs: u64) -> Result<Request, Error> {
        let row = self.0["operations"].as_array().expect("validated capacity operations").iter()
            .find(|row| row["name"] == operation).ok_or_else(|| Error::UnknownOperation(operation.into()))?;
        let priority = match override_ { Some(Priority::Speculative) => Priority::Speculative, _ if override_ == Some(Priority::Interactive) || row["priority"] == "interactive" => Priority::Interactive, _ => Priority::Batch };
        let fixed_jobs = number("fixedJobs");
        let mut request = Request { id: id.into(), operation: operation.into(), priority, minimum_jobs: fixed_jobs,
            preferred_jobs: fixed_jobs, fixed_megabytes: unsigned(row, "fixedMegabytes"), per_job_megabytes: 0,
            cpu_per_job: unsigned(row, "cpu"), minimum_megabytes: row["minimumMegabytes"].as_u64(),
            prerequisite: row["prerequisite"] == true, retain_reservation: false, envelope_per_job_megabytes:None, ramp:None, supplemental:None, queued_since:None, graph_plan:None, floor:None, unit_peak_megabytes:None, pausable:false, elastic:false, offload:None };
        if row["shape"] == "fixed" { return Ok(request); }
        let base = &self.0["kinds"]["build"];
        let kind = row["kind"].as_str().map_or(base, |kind| &self.0["kinds"][kind]);
        let maximum = unsigned(&SCHEMA["definitions"]["Protocol"]["const"], "maximumJobs");
        request.preferred_jobs = jobs.clamp(fixed_jobs, maximum);
        request.per_job_megabytes = unsigned(base, "megabytes").max(unsigned(kind, "megabytes"));
        request.cpu_per_job = unsigned(base, "cpu").max(unsigned(kind, "cpu"));
        request.minimum_megabytes = row["minimumMegabytes"].as_u64().filter(|minimum| request.booking(fixed_jobs).is_ok_and(|booking| *minimum < booking));
        request.prerequisite = false;
        Ok(request)
    }

    /// 🧶️ The most memory one request may ever be booked at on a host of `total_megabytes`: what lies above the floor and the interactive reserve within the budget share, the limit above which the decision calls a request infeasible.
    /// @see ../../../🧶️reshape/🐍️.py
    pub fn limit(&self, total: u64) -> u64 {
        let memory = &self.0["memory"];
        let reserve = memory["interactiveReserveBasisPoints"].as_u64().map_or(0, |basis| {
            let share = (u128::from(total) * u128::from(basis) / 10_000) as u64;
            total.min(share.min(memory["interactiveReserveMaximumMegabytes"].as_u64().unwrap_or(total)).max(memory["interactiveReserveMinimumMegabytes"].as_u64().unwrap_or(0)))
        });
        let cap = total.saturating_sub(self.floor(total));
        (u128::from(cap.saturating_sub(reserve)) * u128::from(unsigned(memory, "budgetBasisPoints")) / 10_000) as u64
    }

    /// 🧶️ The one true hard floor of every request: the least memory a reduced start needs (`estimates.minimumMegabytes`).
    pub fn hard_floor(&self) -> u64 { unsigned(&self.0["estimates"], "minimumMegabytes") }

    /// 🧶️ Shapes a request to a host of `total_megabytes` so it never asks for more than the host can give out; a request that fits is returned as it is, one whose hard floor exceeds the host as well (the decision then refuses it by name).
    pub fn shaped(&self, request: Request, total_megabytes: u64) -> Request {
        let (limit, hard) = (self.limit(total_megabytes), self.hard_floor());
        request.reshaped(limit, hard).unwrap_or(request)
    }

    fn floor(&self, total: u64) -> u64 {
        let memory = &self.0["memory"];
        let share = ((total as u128 * unsigned(memory, "floorBasisPoints") as u128) / 10_000) as u64;
        total.min(unsigned(memory, "floorMinimumMegabytes").max(unsigned(memory, "floorMaximumMegabytes").min(share)))
    }
}

/// 🛰 What a Cargo booking of an offloaded build is made of: the orchestrator and the wrapper footprint of every job. It is not part of the wire; the launch derives its jobs from the memory it was granted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offload { pub orchestration_megabytes: u64, pub wrapper_megabytes: u64 }

/// 🧮 The declared request used for learning and the forecasted request used for admission.
pub struct SizedCargo { pub base: Request, pub request: Request }

#[derive(Clone, Debug, Eq, PartialEq)]
struct Ramp { milliseconds:u64, slot:bool, curve:Option<u64>, expected:Option<u64> }

/// 📃️ The typed request given to the existing scheduler and physical gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub id: String,
    pub operation: String,
    pub priority: Priority,
    pub minimum_jobs: u64,
    pub preferred_jobs: u64,
    pub fixed_megabytes: u64,
    pub per_job_megabytes: u64,
    pub cpu_per_job: u64,
    pub minimum_megabytes: Option<u64>,
    pub prerequisite: bool,
    pub retain_reservation: bool,
    envelope_per_job_megabytes:Option<u64>,
    unit_peak_megabytes:Option<u64>,
    ramp:Option<Ramp>,
    supplemental:Option<(String, Option<u64>)>,
    queued_since:Option<u64>,
    graph_plan:Option<GraphPlanSizing>,
    pub(crate) floor:Option<u64>,
    pausable:bool,
    elastic:bool,
    offload:Option<Offload>,
}

impl Request {
    /// 🧶️ Reshapes the request to the memory `limit` that its host can give out: memory per job and the fixed block scale down together, never below `hard`, the preferred jobs shrink to what fits, the declared minimum and the reduced-start floor never exceed the new least need. `None` only when `hard` itself exceeds `limit`. The twin of `reshapeHostRequestV1`; both read the vectors of the oracle.
    /// @see ../../../🧶️reshape/🧪️tests/🧬️vectors.json
    pub fn reshaped(&self, limit: u64, hard: u64) -> Option<Self> {
        if hard > limit { return None; }
        let (limit, hard, jobs) = (u128::from(limit), u128::from(hard), u128::from(self.minimum_jobs));
        let (mut fixed, mut per) = (u128::from(self.fixed_megabytes), u128::from(self.per_job_megabytes));
        let need = fixed + jobs * per;
        if need > limit {
            fixed = fixed * limit / need;
            per = per * limit / need;
            fixed = fixed.max(hard.saturating_sub(jobs * per));
        }
        let least = fixed + jobs * per;
        let preferred = if per > 0 { u128::from(self.preferred_jobs).min(limit.saturating_sub(fixed) / per).max(jobs) } else { u128::from(self.preferred_jobs) };
        let mut shaped = self.clone();
        shaped.fixed_megabytes = fixed as u64;
        shaped.per_job_megabytes = per as u64;
        shaped.preferred_jobs = preferred as u64;
        shaped.minimum_megabytes = self.minimum_megabytes.map(|minimum| u128::from(minimum).min(least) as u64);
        shaped.floor = self.floor.map(|floor| u128::from(floor).min(shaped.minimum_megabytes.map_or(least, u128::from)) as u64);
        Some(shaped)
    }

    /// ⏱️ Gives a sized request the duration its class learned (`expectedMilliseconds`), so a head of the line can name the shadow at which this request releases its memory.
    pub fn expecting(mut self,expected_milliseconds:Option<u64>)->Self{if let Some(ramp)=self.ramp.as_mut(){ramp.expected=expected_milliseconds;}self}

    /// 🌱 Books the additional memory of one compiler, optionally associated with its verified parent.
    pub fn supplemental(id: &str, parent: Option<&str>, extra: u64, floor: u64) -> Result<Self, Error> {
        if extra == 0 || floor > extra || parent.is_some_and(|parent|
            parent == id || !(8..=32).contains(&parent.len()) || !parent.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))) {
            return Err(Error::InvalidRequest("invalid supplemental booking".into()));
        }
        let floor = (floor > 0 && floor < extra).then_some(floor);
        let label = parent.map_or_else(|| "unit-growth".into(), |id| format!("unit-growth:{id}"));
        let request = Self { id:id.into(), operation:"cargo-growth".into(), priority:Priority::Batch,
            minimum_jobs:1, preferred_jobs:1, fixed_megabytes:extra, per_job_megabytes:0, cpu_per_job:1,
            minimum_megabytes:floor.map(|_| extra), prerequisite:false, retain_reservation:false,
            envelope_per_job_megabytes:None, ramp:None, supplemental:Some((label,floor)), queued_since:None, graph_plan:None, floor:None, unit_peak_megabytes:None, pausable:false, elastic:false, offload:None };
        request.verify()?;
        Ok(request)
    }

    /// 🏡 Books one resident graph reservation: the wanted memory is retained by a single interactive job and may be paid down to the declared minimum, or to the independent floor.
    pub fn graph_plan(id: &str, sizing: GraphPlanSizing) -> Result<Self, Error> {
        let GraphPlanSizing { wanted_megabytes, minimum_megabytes, floor_megabytes, queued_since_ms, .. } = sizing;
        let valid = wanted_megabytes > 0 && minimum_megabytes.is_none_or(|minimum| minimum <= wanted_megabytes)
            && floor_megabytes.is_none_or(|floor| minimum_megabytes.is_some_and(|minimum| floor <= minimum));
        if !valid { return Err(Error::InvalidRequest("invalid graph plan sizing".into())); }
        let jobs = number("fixedJobs");
        let request = Self { id: id.into(), operation: "graph-plan".into(), priority: Priority::Interactive, minimum_jobs: jobs, preferred_jobs: jobs,
            fixed_megabytes: wanted_megabytes, per_job_megabytes: 0, cpu_per_job: 1, minimum_megabytes, prerequisite: false, retain_reservation: true,
            envelope_per_job_megabytes: None, ramp: None, supplemental: None, queued_since: queued_since_ms, graph_plan: Some(sizing), floor: None, unit_peak_megabytes: None, pausable: false, elastic: false, offload:None };
        request.verify()?;
        Ok(request)
    }

    /// 📐 Returns the sizing of a graph reservation, `None` for every other request.
    pub fn graph_plan_sizing(&self) -> Option<&GraphPlanSizing> { self.graph_plan.as_ref() }

    /// 🧾 Projects the physically paid memory of a graph reservation into its plan; the payment must lie between the least the sizing accepts and the wanted memory.
    pub fn graph_plan_booking(&self, total_megabytes: u64, paid_megabytes: u64, policy: &Policy) -> Result<Plan, Error> {
        let sizing = self.graph_plan.as_ref().ok_or_else(|| Error::InvalidPlan("graph plan request required".into()))?;
        let least = self.minimum_booking()?;
        if paid_megabytes < least || paid_megabytes > sizing.wanted_megabytes {
            return Err(Error::InvalidPlan("graph booking outside the paid range".into()));
        }
        let plan = Plan { id: self.id.clone(), jobs: self.minimum_jobs, cpu: self.cpu_per_job, memory_megabytes: paid_megabytes,
            fixed_megabytes: 0, floor_megabytes: policy.floor(total_megabytes) };
        plan.wire()?;
        Ok(plan)
    }

    /// 🕰️ Carries the time the command first queued, so a run submitted again after a preemption keeps its place in the line.
    pub(super) fn queued_since(mut self, milliseconds: Option<u64>) -> Self { self.queued_since = milliseconds; self }

    /// ⏸️ Declares that the job may be paused with SIGSTOP and continued with SIGCONT for a higher class (`Request.pausable`).
    pub(super) fn pausable(mut self, pausable: bool) -> Self { self.pausable = pausable; self }

    /// 🪶 Marks optional capacity that must queue after ordinary requests without reducing the exact memory floor.
    pub(super) fn elastic(mut self, elastic: bool) -> Self { self.elastic = elastic; self }

    pub(super) fn exact(id: &str, operation: &str, priority: Priority, memory: u64, cpu: u64) -> Self {
        let jobs = number("fixedJobs");
        Self { id: id.into(), operation: operation.into(), priority, minimum_jobs: jobs, preferred_jobs: jobs,
            fixed_megabytes: 0, per_job_megabytes: memory, cpu_per_job: cpu, minimum_megabytes: Some(memory),
            prerequisite: false, retain_reservation: true, envelope_per_job_megabytes:None, ramp:None, supplemental:None, queued_since:None, graph_plan:None, floor:None, unit_peak_megabytes:None, pausable:false, elastic:false, offload:None }
    }

    fn document(&self) -> Value {
        let mut wire = json!({"id":self.id,"operation":self.operation,"priority":self.priority.text(),"minimumJobs":self.minimum_jobs,
            "preferredJobs":self.preferred_jobs,"fixedMegabytes":self.fixed_megabytes,"perJobMegabytes":self.per_job_megabytes,"cpuPerJob":self.cpu_per_job});
        if let Some((label, floor)) = &self.supplemental {
            wire["label"] = label.as_str().into();
            if let Some(floor) = floor { wire["floorMegabytes"] = (*floor).into(); }
        }
        if let Some(floor)=self.floor {wire["floorMegabytes"]=floor.into();}
        if let Some(envelope)=self.envelope_per_job_megabytes {wire["envelopePerJobMegabytes"]=envelope.into();}
        if let Some(peak)=self.unit_peak_megabytes {wire["unitPeakMegabytes"]=peak.into();}
        if let Some(ramp)=&self.ramp {
            wire["rampMilliseconds"]=ramp.milliseconds.into();
            wire["rampSlot"]=ramp.slot.into();
            if let Some(curve)=ramp.curve {wire["curveMegabytes"]=curve.into();}
            if let Some(expected)=ramp.expected {wire["expectedMilliseconds"]=expected.into();}
        }
        if let Some(minimum) = self.minimum_megabytes { wire["minimumMegabytes"] = minimum.into(); }
        if self.prerequisite { wire["prerequisite"] = true.into(); }
        if self.retain_reservation { wire["retainReservation"] = true.into(); }
        if let Some(since) = self.queued_since { wire["queuedSinceMs"] = since.into(); }
        if self.pausable { wire["pausable"] = true.into(); }
        if self.elastic { wire["elastic"] = true.into(); }
        if let Some(sizing) = &self.graph_plan {
            wire["label"] = self.operation.as_str().into();
            if let Some(floor) = sizing.floor_megabytes { wire["floorMegabytes"] = floor.into(); }
            if let Some(expected) = sizing.expected_milliseconds { wire["expectedMilliseconds"] = expected.into(); }
        }
        wire
    }

    pub(super) fn verify(&self) -> Result<(), Error> {
        self.wire().map(|_| ())
    }

    pub fn wire(&self) -> Result<String, Error> {
        let wire = self.document().to_string();
        Definition::Request.validator().validate_json(&wire).map_err(|error| Error::InvalidRequest(error.to_string()))?;
        Ok(wire)
    }

    /// 🧮️ Returns the least memory this request permits the scheduler to book.
    pub fn minimum_booking(&self) -> Result<u64, Error> {
        if let Some((_, Some(floor))) = &self.supplemental { return Ok(*floor); }
        if let Some(floor) = self.floor { return Ok(floor); }
        if let Some(graph) = &self.graph_plan {
            return Ok(graph.floor_megabytes.or(graph.minimum_megabytes).unwrap_or(graph.wanted_megabytes));
        }
        self.minimum_megabytes.map_or_else(|| self.booking(self.minimum_jobs), Ok)
    }

    /// 🛰 The orchestrator and wrapper sizes of an offloaded Cargo booking, `None` for every other request.
    pub fn offload(&self) -> Option<Offload> { self.offload }

    /// 🛰 The jobs an offloaded Cargo launch carries for `reserved_megabytes` of granted memory: one per wrapper above the orchestrator, at most the jobs asked for; `None` for every other request.
    pub fn offload_jobs(&self, reserved_megabytes: u64) -> Option<u64> {
        let offload = self.offload?;
        let asked = self.fixed_megabytes.saturating_sub(offload.orchestration_megabytes) / offload.wrapper_megabytes.max(1);
        Some(cargo::offload_jobs(asked, offload.orchestration_megabytes, offload.wrapper_megabytes, reserved_megabytes))
    }

    /// 🧱️ Returns the full booking for a selected job count.
    pub fn booking(&self, jobs: u64) -> Result<u64, Error> {
        self.per_job_megabytes.checked_mul(jobs).and_then(|part| self.fixed_megabytes.checked_add(part))
            .ok_or_else(|| Error::InvalidPlan("capacity booking exceeded the integer range".into()))
    }

    /// 🎁️ Projects the grant's selected jobs into the shared tool-neutral plan.
    pub fn plan(&self, total_megabytes: u64, jobs: u64, policy: &Policy) -> Result<Plan, Error> {
        if jobs < self.minimum_jobs || jobs > self.preferred_jobs {
            return Err(Error::InvalidPlan("grant jobs outside the requested range".into()));
        }
        let multiply = |value: u64| value.checked_mul(jobs).ok_or_else(|| Error::InvalidPlan("capacity plan arithmetic exceeded the integer range".into()));
        let plan = Plan { id: self.id.clone(), jobs, cpu: multiply(self.cpu_per_job)?, memory_megabytes: multiply(self.envelope_per_job_megabytes.unwrap_or(self.per_job_megabytes))?,
            fixed_megabytes: self.fixed_megabytes, floor_megabytes: policy.floor(total_megabytes) };
        plan.wire()?;
        Ok(plan)
    }
}

/// 📐 What a resident graph reservation asks for: the wanted memory, the least it accepts, an independent reduced start, and its head-of-line age and expected duration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphPlanSizing {
    pub wanted_megabytes: u64,
    pub minimum_megabytes: Option<u64>,
    pub floor_megabytes: Option<u64>,
    pub queued_since_ms: Option<u64>,
    pub expected_milliseconds: Option<u64>,
}

/// 📦️ A tool plan derived from a gate decision's known job count.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    pub id: String,
    pub jobs: u64,
    pub cpu: u64,
    pub memory_megabytes: u64,
    pub fixed_megabytes: u64,
    pub floor_megabytes: u64,
}

impl Plan {
    pub fn wire(&self) -> Result<String, Error> {
        let wire = json!({"version":1,"id":self.id,"jobs":self.jobs,"cpu":self.cpu,"memoryMegabytes":self.memory_megabytes,
            "fixedMegabytes":self.fixed_megabytes,"floorMegabytes":self.floor_megabytes}).to_string();
        Definition::Plan.validator().validate_json(&wire).map_err(|error| Error::InvalidPlan(error.to_string()))?;
        Ok(wire)
    }
}
