//! 📜️ Carries a conditional physical admission through a child lifetime.

use super::holder_lend::{action, Action, Facts};
use super::{bounded, grant_id, invalid, parse_record, record_schema, rows::{same_grant,PhaseMark}, LedgerTransaction, HOST_SCHEMA, LAYOUT};
use semio_framework_capacity_run_child::{self as child, HeldAdmission, Inheritance, Reservation};
pub use semio_framework_capacity_run_child::{CommandScope,Minimum,ParentBooking,ParentBookingObserver,ScopeError,Stop};
use semio_framework_filesystem_workspace::ObservedDirectory;
use serde_json::{json, Value};
use std::{
    cell::Cell, fs, io, path::{Path, PathBuf}, process::Command, sync::{LazyLock, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("admission receipt contract"));

fn protocol(name: &str) -> &'static Value { &HOST_SCHEMA["definitions"]["Protocol"]["const"][name] }
fn field(row: &Value, name: &str) -> io::Result<u64> { row[name].as_u64().ok_or_else(invalid) }
fn custody_stage(stage: &str, error: io::Error) -> io::Error { io::Error::new(error.kind(), format!("{stage}: {error}")) }
fn lost_grant() -> io::Error {
    super::refusal("The capacity grant vanished from the ledger while its command ran: another process reclaimed it as stale",
        "Die Kapazitätszusage ist während der Ausführung aus dem Register verschwunden: ein anderer Prozess hat sie als veraltet eingezogen")
}
fn closed_marker(row: &Value) -> bool { record_schema::validates(row, &SCHEMA["definitions"]["Preemption"], &SCHEMA) }

fn matches_marker(marker: &Value, owner: &Value) -> bool {
    closed_marker(marker) && same_grant(marker, owner) && marker["atMs"].as_u64() >= owner["admittedAtMs"].as_u64()
}

fn stable_reservation(row: &Value, owner: &Value) -> bool {
    same_grant(row, owner) && ["operation", "jobs", "cpu", "reservedMegabytes", "plan", "rebuildScope", "rebuildScopeMode", "processAttachmentMode", "mandatoryMegabytes"].iter().all(|key| row[*key] == owner[*key])
        && (row["retainReservation"] == true) == (owner["retainReservation"] == true) && row["quiet"] != true
        && (row.get("lentSinceMs").is_none() || lends(owner) && owner.get("lentSinceMs").is_none())
}

/// 🍽️ Whether a grant may be marked serving now: a resident service that is neither lent nor serving yet.
/// @see ../🧪️tests/🍽️serve-marker/🔣️.json
pub fn may_serve(grant: &Value) -> bool {
    grant["operation"] == "interactive-service" && grant.get("lentSinceMs").is_none() && grant.get("servingSinceMs").is_none()
}

fn lends(owner: &Value) -> bool { owner["retainReservation"] == true && owner.get("rebuildScopeMode").is_none() && owner.get("mandatoryMegabytes").is_none() }

fn grant_plan_agrees(plan:&Value,grant:&Value) -> bool {
    record_schema::validates(plan, &HOST_SCHEMA["definitions"]["Plan"], &HOST_SCHEMA)
        && ["id","jobs","cpu"].iter().all(|key| plan[*key]==grant[*key])
}

/// 🧱 Identifies the fixed, non-lending subset issued by the native scope owner.
pub fn fixed_rebuild_scope(grant: &Value) -> bool {
    let plan = &grant["plan"];
    grant["rebuildScopeMode"] == "fixed-retained" && grant["rebuildScope"] == grant["id"]
        && grant["rebuildScope"].is_string() && grant["operation"] == "command"
        && grant["priority"] == "interactive" && grant["retainReservation"] == true && grant["jobs"] == 1
        && grant["reservedMegabytes"].as_u64().is_some_and(|memory| memory > 0)
        && grant["quiet"] != true
        && ["lentSinceMs", "handover", "holder", "rebuildBookedAtMs", "wantedMegabytes", "foreign"].iter()
            .all(|key| grant.get(*key).is_none())
        && grant_plan_agrees(plan, grant) && plan["fixedMegabytes"] == 0
        && plan["memoryMegabytes"] == grant["reservedMegabytes"]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReceiptKind { Retained, Planned, FixedRebuild, GraphPlan }

fn admitted_request(waiter: &Value, grant: &Value, kind: ReceiptKind) -> io::Result<Option<child::Nominal>> {
    let retained = kind != ReceiptKind::Planned;
    let graph_plan = kind == ReceiptKind::GraphPlan;
    let request = &waiter["request"];
    let jobs = field(grant, "jobs")?;
    let cpu = field(request, "cpuPerJob")?.checked_mul(jobs).ok_or_else(invalid)?;
    let variable=field(request,"perJobMegabytes")?.checked_mul(jobs).ok_or_else(invalid)?;
    let envelope=match request.get("envelopePerJobMegabytes") {
        None=>variable,
        Some(value) if !retained=>value.as_u64().and_then(|per_job|per_job.checked_mul(jobs)).ok_or_else(invalid)?,
        Some(_)=>return Err(invalid()),
    };
    let fixed=field(request,"fixedMegabytes")?;
    let wanted=fixed.checked_add(variable).ok_or_else(invalid)?;
    let declared_minimum = request["minimumMegabytes"].as_u64();
    let floor = request["floorMegabytes"].as_u64();
    let minimum = floor.or(declared_minimum).unwrap_or(wanted);
    let reserved=field(grant,"reservedMegabytes")?;
    if graph_plan && (request["operation"] != "graph-plan" || request["priority"] != "interactive"
        || grant["priority"] != "interactive" || grant["label"] != "graph-plan"
        || request["minimumJobs"] != 1 || request["preferredJobs"] != 1 || jobs != 1 || cpu != 1 || variable != 0
        || minimum == 0 || declared_minimum.is_some_and(|minimum| minimum > wanted)
        || floor.is_some_and(|floor| declared_minimum.is_none_or(|minimum| floor > minimum))
        || ["quiet", "holder", "inherit", "elastic", "envelopePerJobMegabytes"].iter().any(|key| request.get(*key).is_some()))
    { return Err(invalid()); }
    if (request["retainReservation"]==true)!=retained || (grant["retainReservation"]==true)!=retained
        || request["operation"]!=grant["operation"] || !(field(request,"minimumJobs")?..=field(request,"preferredJobs")?).contains(&jobs)
        || field(grant,"cpu")?!=cpu || reserved<minimum || if retained && !graph_plan { reserved<wanted } else { reserved>wanted }
    { return Err(invalid()); }
    if let Some(plan)=grant.get("plan") {
        if !grant_plan_agrees(plan,grant) || plan["memoryMegabytes"].as_u64()!=Some(if graph_plan {reserved} else {envelope})
            || plan["fixedMegabytes"].as_u64()!=Some(if graph_plan {0} else {fixed}) { return Err(invalid()); }
    } else if !retained || graph_plan { return Err(invalid()); }
    Ok((!retained).then_some(child::Nominal { variable:envelope,fixed }))
}

fn reservation(row: &Value, id: &str) -> io::Result<Reservation> {
    Ok(Reservation { id: id.into(), jobs: field(row, "jobs")?, cpu: field(row, "cpu")?, memory: field(row, "reservedMegabytes")?, retained: row["retainReservation"]==true })
}

#[path = "footprint-sample.rs"]
mod footprint_sample;
pub use footprint_sample::FootprintSample;

/// 🧭️ Host identity and the caller's physical footprint sampling outcome.
#[derive(Clone, Copy, Debug)]
pub struct HolderSample {
    pub pid: u64,
    pub start_ms: u64,
    pub boot_at_ms: u64,
    pub now_ms: u64,
    pub footprint: FootprintSample,
}

fn current(row: &Value, modified: SystemTime, observed: HolderSample, stale: Duration) -> io::Result<bool> {
    let boot_tolerance = protocol("bootToleranceMilliseconds").as_u64().expect("boot tolerance");
    let touched = modified.duration_since(UNIX_EPOCH).map_err(io::Error::other)?.as_millis();
    Ok(field(row, "pid")? == observed.pid && field(row, "startMs")? == observed.start_ms
        && field(row, "bootAtMs")?.abs_diff(observed.boot_at_ms) <= boot_tolerance
        && u128::from(observed.now_ms).saturating_sub(touched) <= stale.as_millis())
}

/// 🌳 Samples the pressure-accounted union of the grant owner and its physically registered roots.
pub type AttachmentMeter = fn(HolderSample, &[super::GrantProcessAttachment], &dyn Fn() -> bool) -> Option<u64>;

/// 🔨️ Whether the host carries the whole reservation of a serving grant again: the grant row (ladder merged), every live grant row including it, the waiters and the time. The holder asks it at each heartbeat while a rebuild marker waits.
/// @see ../🧪️tests/🔨️rebuild-wait/🔣️.json
#[derive(Clone)]
pub struct RebuildPort { pub carries: std::sync::Arc<dyn Fn(&Value, &[Value], &[Value], u64) -> bool + Send + Sync> }

/// ⏱️ The existing gate owner's polling and heartbeat schedule.
pub struct MonitorPolicy { heartbeat: Duration, poll: Duration, stale: Duration, lock_wait: Duration, custody_lost: Duration, lend_after: Option<Duration>, table: fn() -> Option<super::holder_lend::Children>, idle: Option<IdleRelease>, rebuild: Option<RebuildPort> }

/// ♻️ How the holder gives back an orphaned empty grant at its heartbeat: it keeps the idle clocks of its own row (`lowSinceMs` while its tree holds under `observed_basis_points`, from then on under `release_basis_points`; `childlessSinceMs` while no child and no attached root runs), and releases the row when `reclaimable` says the ledger would take it back and its own process used less than `busy_basis_points` of one core since the last heartbeat. `released` is told about every release.
/// @see ../../../../📏️decision/🦀️.rs (`reclaim`)
#[derive(Clone)]
pub struct IdleRelease {
    pub observed_basis_points: u64,
    pub release_basis_points: u64,
    pub busy_basis_points: u64,
    pub reclaimable: std::sync::Arc<dyn Fn(&Value, u64) -> bool + Send + Sync>,
    pub released: std::sync::Arc<dyn Fn(&Value, u64) + Send + Sync>,
    pub cpu: fn() -> Option<u64>,
}

impl MonitorPolicy {
    pub fn new(heartbeat: Duration, poll: Duration, stale: Duration, lock_wait: Duration, custody_lost: Duration) -> io::Result<Self> {
        if heartbeat.is_zero() || poll.is_zero() || lock_wait.is_zero() || heartbeat >= stale || poll > stale || lock_wait > stale || custody_lost < lock_wait || custody_lost > stale
            || [heartbeat, poll, stale, lock_wait, custody_lost].iter().any(|duration| Instant::now().checked_add(*duration).is_none())
        { return Err(io::ErrorKind::InvalidInput.into()); }
        Ok(Self { heartbeat, poll, stale, lock_wait, custody_lost, lend_after: None, table: super::holder_lend::children_table, idle: None, rebuild: None })
    }

    /// 🌳️ Reads the process table through another source (a law pins the tree of the holder without the other children of its process).
    #[cfg(test)]
    pub(crate) fn with_process_table(self, table: fn() -> Option<super::holder_lend::Children>) -> Self { Self { table, ..self } }

    /// 🔨️ Lets the holder of a serving grant answer the `<id>.rebuild` marker: the grant stops serving once the host carries its whole reservation again (see `RebuildPort`); without it the marker stays unanswered.
    pub fn with_rebuild_port(self, rebuild: RebuildPort) -> Self { Self { rebuild: Some(rebuild), ..self } }

    /// ♻️ Lets the holder release its own orphaned empty grant at a heartbeat (see `IdleRelease`); without it only the ledger reclaims one.
    pub fn with_idle_release(self, idle: IdleRelease) -> Self { Self { idle: Some(idle), ..self } }

    /// 🫳️ Lets the holder of a retained grant lend its reservation after its whole process tree waited this long (see `holder_lend`); without it the holder never lends.
    pub fn with_lend_after(self, lend_after: Duration) -> io::Result<Self> {
        if lend_after.is_zero() || Instant::now().checked_add(lend_after).is_none() { return Err(io::ErrorKind::InvalidInput.into()); }
        Ok(Self { lend_after: Some(lend_after), ..self })
    }
}

struct GrantAnchor {
    root: PathBuf,
    ledger_directory: ObservedDirectory,
    grants_directory: ObservedDirectory,
}

impl GrantAnchor {
    fn open(root: &Path) -> io::Result<Self> {
        Ok(Self {
            root: root.to_owned(),
            ledger_directory: ObservedDirectory::open(root).map_err(io::Error::other)?,
            grants_directory: ObservedDirectory::open(&root.join(&LAYOUT.grants)).map_err(io::Error::other)?,
        })
    }

    fn verify(&self) -> io::Result<()> {
        let ledger = ObservedDirectory::open(&self.root).map_err(io::Error::other)?;
        if ledger.identity().map_err(io::Error::other)? != self.ledger_directory.identity().map_err(io::Error::other)? {
            return Err(invalid());
        }
        let named = ObservedDirectory::open(&self.root.join(&LAYOUT.grants)).map_err(io::Error::other)?;
        if named.identity().map_err(io::Error::other)? != self.grants_directory.identity().map_err(io::Error::other)? {
            return Err(invalid());
        }
        Ok(())
    }
}

/// 🔏️ A single-use receipt emitted only by a successful conditional admission.
#[must_use]
pub struct AdmissionReceipt {
    attachment_meter: Option<AttachmentMeter>,
    anchor: GrantAnchor,
    admitted: Value,
    wire: Vec<u8>,
    nominal: Option<child::Nominal>,
    cpu_mark: Mutex<Option<(u64, u64)>>,
}

#[derive(Debug)]
pub enum ExecuteError {
    Child(child::Error),
    Custody(io::Error),
    Retirement { completion: Option<i32>, source: io::Error },
}

impl std::fmt::Display for ExecuteError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Child(error) => write!(formatter, "capacity child failed: {error:?}"),
            Self::Custody(error) => write!(formatter, "capacity custody lost: {error}"),
            Self::Retirement { completion, source } => write!(formatter, "capacity grant retirement failed after completion {completion:?}: {source}"),
        }
    }
}

/// 📥️ A checked scope either produces its result or observes a physical stop.
pub enum ScopedOutcome<T> { Completed(T), Stopped(i32) }

fn scoped<T>(result:Result<T,ScopeError>)->Result<ScopedOutcome<T>,child::Error>{
    match result{
        Ok(value)=>Ok(ScopedOutcome::Completed(value)),
        Err(ScopeError::Child(error))=>Err(error),
        Err(stopped)=>Ok(ScopedOutcome::Stopped(stopped.stopped_status().expect("scope stopped"))),
    }
}

impl LedgerTransaction {
    /// 🎫️ Consumes the transaction and issues at most one running receipt for the same admission.
    pub fn admit_held(self, waiter: &[u8], grant: &[u8], meter: Option<AttachmentMeter>) -> io::Result<AdmissionReceipt> {
        self.admit_owned(waiter, grant, ReceiptKind::Retained, meter)
    }

    /// 📊️ Consumes the gate transaction and holds the exact nonretained scheduler booking.
    pub fn admit_planned(self, waiter: &[u8], grant: &[u8]) -> io::Result<AdmissionReceipt> {
        self.admit_owned(waiter, grant, ReceiptKind::Planned, None)
    }

    /// 🧱 Atomically publishes the exact native scope alongside its fixed booking.
    pub fn admit_fixed_rebuild(self, waiter: &[u8], grant: &[u8], meter: AttachmentMeter) -> io::Result<AdmissionReceipt> {
        self.admit_owned(waiter, grant, ReceiptKind::FixedRebuild, Some(meter))
    }

    /// 🏡 Atomically issues the actually paid resident graph booking and its real tree meter.
    pub fn admit_graph_plan(self, waiter: &[u8], grant: &[u8], meter: AttachmentMeter) -> io::Result<AdmissionReceipt> {
        self.admit_owned(waiter, grant, ReceiptKind::GraphPlan, Some(meter))
    }

    fn admit_owned(
        mut self, waiter: &[u8], grant: &[u8], kind: ReceiptKind, meter: Option<AttachmentMeter>,
    ) -> io::Result<AdmissionReceipt> {
        let retained = kind != ReceiptKind::Planned;
        let fixed_rebuild = kind == ReceiptKind::FixedRebuild;
        let mut admitted = parse_record(grant)?;
        let id = grant_id(&admitted)?.to_owned();
        if field(&admitted, "pid")? != u64::from(std::process::id()) || field(&admitted, "startMs")? == 0
            || !stable_reservation(&admitted, &admitted) || field(&admitted, "reservedMegabytes")? == 0
            || ["rebuildScope", "rebuildScopeMode", "handover", "processAttachmentMode", "attachments"]
                .iter().any(|key| admitted.get(key).is_some())
        { return Err(invalid()); }
        let waiting = parse_record(waiter)?;
        let nominal=admitted_request(&waiting, &admitted,kind)?;
        if fixed_rebuild {
            admitted["rebuildScope"] = id.as_str().into();
            admitted["rebuildScopeMode"] = "fixed-retained".into();
            if waiting["request"]["priority"] != "interactive" || !fixed_rebuild_scope(&admitted) { return Err(invalid()); }
        }
        let attachment_meter = meter.filter(|_| fixed_rebuild || retained && admitted["operation"] == "graph-plan");
        if attachment_meter.is_some() {
            admitted["processAttachmentMode"] = super::attachments::mode().clone();
        }
        let wire = if fixed_rebuild || attachment_meter.is_some() {
            serde_json::to_vec(&admitted).map_err(io::Error::other)?
        } else { grant.to_vec() };
        if self.grant_present(&id)? { return Err(io::ErrorKind::AlreadyExists.into()); }
        let anchor = GrantAnchor::open(&self.root)?;
        self.admit_record(waiter, &wire, attachment_meter.is_some())?;
        Ok(AdmissionReceipt { anchor, admitted, wire, nominal, attachment_meter, cpu_mark: Mutex::new(None) })
    }

    /// 🛑️ Marks exactly this physical admission for graceful preemption.
    pub fn mark_preempted(&mut self, expected: &[u8], from: &str, at_ms: u64) -> io::Result<bool> {
        let owner = parse_record(expected)?;
        let id = grant_id(&owner)?;
        let marker = json!({"version":1,"id":id,"pid":owner["pid"],"startMs":owner["startMs"],"bootAtMs":owner["bootAtMs"],
            "admittedAtMs":owner["admittedAtMs"],"by":from,"atMs":at_ms});
        if !matches_marker(&marker, &owner) { return Err(invalid()); }
        let Some(published) = self.read_grant(id)? else { return Ok(false); };
        if !same_grant(&published, &owner) { return Ok(false); }
        if self.preemption(id)?.is_some_and(|earlier| matches_marker(&earlier, &owner)) { return Ok(true); }
        let wire = serde_json::to_vec(&marker).map_err(io::Error::other)?;
        self.replace(&self.root.join(&LAYOUT.grants), &preemption_name(id), &wire)?;
        Ok(true)
    }

    fn preemption(&self, id: &str) -> io::Result<Option<Value>> {
        let maximum = protocol("maximumPreemptBytes").as_u64().expect("preemption bound") as usize;
        self.read_stamped_row(&LAYOUT.grants, &preemption_name(id), maximum).map(|row| row.map(|(marker, _)| marker))
    }
}

fn preemption_name(id: &str) -> String { format!("{id}{}", protocol("preemptSuffix").as_str().expect("preemption suffix")) }

impl AdmissionReceipt {
    pub fn id(&self) -> &str { self.admitted["id"].as_str().expect("issued grant id") }

    fn transaction(&self) -> io::Result<Option<LedgerTransaction>> {
        if field(&self.admitted, "pid")? != u64::from(std::process::id()) { return Err(invalid()); }
        self.anchor.verify()?;
        let transaction = LedgerTransaction::try_acquire(&self.anchor.root)?;
        self.anchor.verify()?;
        Ok(transaction)
    }

    fn relock_unchanged(&self, row: &Value) -> io::Result<Option<LedgerTransaction>> {
        let Some(locked) = self.transaction().map_err(|error| custody_stage("ledger relock", error))? else { return Ok(None); };
        let latest = locked.read_grant(self.id()).map_err(|error| custody_stage("grant reread", error))?.ok_or_else(|| custody_stage("grant reread", invalid()))?;
        if !stable_reservation(&latest, &self.admitted) { return Err(custody_stage("grant reservation after relock", invalid())); }
        Ok((latest == *row).then_some(locked))
    }

    fn check(&self, policy: &MonitorPolicy, sample: &dyn Fn(u64) -> Option<HolderSample>, beat: bool, minimum_revision: u64, cancelled: &dyn Fn() -> bool) -> io::Result<Option<Checked>> {
        let pid = field(&self.admitted, "pid").map_err(|error| custody_stage("holder identity", error))?;
        let mut observation = sample(pid).ok_or_else(|| custody_stage("holder sample", invalid()))?;
        let waiting = policy.lend_after.filter(|_| lends(&self.admitted)).map(|after| {
            let alive = |waiter: u64, start: u64| semio_framework_process_identity::process_start(waiter) == Some(start);
            let since = super::holder_lend::tree_since(&self.anchor.root.join(&LAYOUT.grants), self.id(), pid, protocol("waitSuffix").as_str().expect("wait suffix"),
                protocol("maximumWaitMarkers").as_u64().expect("wait marker bound") as usize, &alive, &policy.table);
            (after, since)
        });
        let Some(mut transaction) = self.transaction().map_err(|error| custody_stage("ledger transaction", error))? else { return Ok(None); };
        let id = self.id();
        let (row, modified) = transaction.read_grant_stamped(id).map_err(|error| custody_stage("grant read", error))?.ok_or_else(lost_grant)?;
        self.anchor.verify().map_err(|error| custody_stage("ledger identity", error))?;
        if !stable_reservation(&row, &self.admitted) { return Err(custody_stage("grant reservation", invalid())); }
        if !current(&row, modified, observation, policy.stale).map_err(|error| custody_stage("holder freshness", error))? { return Err(custody_stage("holder freshness", invalid())); }
        if self.admitted.get("rebuildScopeMode").is_some() && !fixed_rebuild_scope(&row) { return Err(custody_stage("rebuild scope", invalid())); }
        let mut revision = field(&row, "revision").map_err(|error| custody_stage("grant revision", error))?;
        if revision < minimum_revision { return Err(custody_stage("grant revision", invalid())); }
        let attached = row["attachments"].as_array().is_some_and(|roots| !roots.is_empty());
        if attached {
            observation.footprint = FootprintSample::Unmeasured;
            if beat {
                let meter = self.attachment_meter.ok_or_else(|| custody_stage("attachment meter", invalid()))?;
                let identity = super::GrantIdentity::from_grant(&self.admitted)?;
                let (observed_revision, roots) = transaction.process_attachments(id, identity).map_err(|error| custody_stage("attachment read", error))?.ok_or_else(|| custody_stage("attachment missing", invalid()))?;
                if observed_revision != revision { return Err(custody_stage("attachment revision", invalid())); }
                drop(transaction);
                observation.footprint = FootprintSample::from_attempt(meter(observation, &roots, cancelled));
                let Some(locked) = self.relock_unchanged(&row)? else { return Ok(None); };
                transaction = locked;
            }
        }
        let mut overlapping = false;
        if beat && observation.footprint.attributable(false).is_some_and(|megabytes| megabytes > 0) {
            let owners = transaction.credited_holders(id, observation.boot_at_ms)?;
            if !owners.is_empty() {
                drop(transaction);
                let started = Instant::now();
                overlapping = super::attachments::overlaps_credit(&row, &owners, &|| cancelled() || started.elapsed() >= policy.poll)?;
                if cancelled() { return Ok(None); }
                let Some(locked) = self.relock_unchanged(&row)? else { return Ok(None); };
                if locked.credited_holders(id, observation.boot_at_ms)? != owners { return Ok(None); }
                transaction = locked;
            }
        }
        let attributable = observation.footprint.attributable(overlapping);
        let preempted = transaction.preemption(id)?.is_some_and(|marker| matches_marker(&marker, &row));
        let verdict = waiting.map_or(Action::Keep, |(after, tree_since)| {
            let at = observation.now_ms;
            let started = row["resumedAtMs"].as_u64().or(row["admittedAtMs"].as_u64()).unwrap_or(at);
            action(&Facts { lent: row.get("lentSinceMs").is_some(), retained: true, own: 0, tree_since, at, since_ms: at.saturating_sub(started),
                lend_after_ms: u64::try_from(after.as_millis()).unwrap_or(u64::MAX), rebuild_booked: row.get("rebuildBookedAtMs").is_some() }, || false)
        });
        let mut released = None;
        if beat || verdict != Action::Keep {
            let previous = serde_json::to_vec(&row).map_err(io::Error::other)?;
            let mut next = row.clone();
            revision = revision.checked_add(1).ok_or_else(invalid)?;
            next["revision"] = revision.into();
            match verdict {
                Action::Lend => { next["lentSinceMs"] = observation.now_ms.into(); }
                Action::Resume => { next.as_object_mut().expect("grant row").remove("lentSinceMs"); next["resumedAtMs"] = observation.now_ms.into(); }
                Action::Keep => {}
            }
            if beat {
                if observation.footprint != FootprintSample::Unmeasured {
                    next["observedMegabytes"] = attributable.map_or(Value::Null, Value::from);
                    if observation.footprint == FootprintSample::Unknown {
                        next["footprintUnknown"] = Value::Bool(true);
                    } else {
                        next.as_object_mut().expect("grant row").remove("footprintUnknown");
                    }
                }
                if let Some(idle) = &policy.idle {
                    released = self.tend_idle(idle, policy, &transaction, &next, attributable, attached, observation.now_ms, pid)?;
                }
                self.tend_serving(&transaction, &next, observation.now_ms)?;
                if let Some(port) = &policy.rebuild { self.tend_rebuilding(&transaction, &next, observation.now_ms, port)?; }
            }
            self.anchor.verify()?;
            if let Some(judged) = &released {
                if !transaction.retire(&self.wire)? { return Err(invalid()); }
                self.remove_sidecars(false)?;
                if let Some(idle) = &policy.idle { (idle.released)(judged, observation.now_ms); }
            } else if !transaction.revise_grant(&previous, &serde_json::to_vec(&next).map_err(io::Error::other)?)? { return Err(invalid()); }
        }
        self.anchor.verify()?;
        Ok(Some(Checked { reservation: reservation(&row, id)?, preempted, revision, reading:attributable.map(|peak|(observation.now_ms,peak)), released: released.is_some() }))
    }

    /// 🕰️ Keeps the idle clocks of this grant in its `<id>.stats` sidecar (schema `GrantStats`, merged into the row by every reader; the row itself is closed) and returns the row as the ledger reads it when the grant is to be released.
    fn tend_idle(&self, idle: &IdleRelease, policy: &MonitorPolicy, transaction: &LedgerTransaction, next: &Value, observed: Option<u64>, attached: bool, now: u64, pid: u64) -> io::Result<Option<Value>> {
        if next.get("mandatoryMegabytes").is_some() { return Ok(None); }
        let name = format!("{}.stats", self.id());
        let before = transaction.read_stamped_row(&LAYOUT.grants, &name, 4096).ok().flatten().map(|(stats, _)| stats);
        let known = |key: &str| before.as_ref().and_then(|stats| stats[key].as_u64());
        let reserved = next["reservedMegabytes"].as_u64().unwrap_or(0);
        let basis = if known("lowSinceMs").is_some() { idle.release_basis_points } else { idle.observed_basis_points };
        let low = next.get("lentSinceMs").is_none() && observed.is_some_and(|held| u128::from(held) * 10_000 < u128::from(reserved) * u128::from(basis));
        let Some(held) = observed.filter(|_| low) else {
            if before.is_some() { match fs::remove_file(self.anchor.root.join(&LAYOUT.grants).join(&name)) { Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error), _ => {} } }
            return Ok(None);
        };
        let low_since = known("lowSinceMs").unwrap_or(now);
        let bare = !attached && (policy.table)().is_some_and(|children| children.get(&pid).is_none_or(Vec::is_empty));
        let bare_since = bare.then(|| known("childlessSinceMs").unwrap_or(now));
        let mut stats = json!({"peakMegabytes":known("peakMegabytes").unwrap_or(0).max(held),"observations":known("observations").unwrap_or(0).saturating_add(1),
            "deviationMegabytes":known("deviationMegabytes").unwrap_or(0),"lowSinceMs":low_since});
        if let Some(since) = bare_since { stats["childlessSinceMs"] = since.into(); }
        self.anchor.verify()?;
        transaction.replace(&self.anchor.root.join(&LAYOUT.grants), &name, &serde_json::to_vec(&stats).map_err(io::Error::other)?)?;
        let used = (idle.cpu)().map(|used| (now, used));
        let earlier = std::mem::replace(&mut *self.cpu_mark.lock().expect("capacity cpu mark"), used);
        let busy = match (earlier, used) {
            (Some((from, then)), Some((to, used))) if to > from => u128::from(used.saturating_sub(then)) * 10_000 >= u128::from(to - from) * 1000 * u128::from(idle.busy_basis_points),
            _ => true,
        };
        let mut judged = next.clone();
        judged.as_object_mut().expect("grant row").extend(stats.as_object().expect("stats").clone());
        Ok((!busy && (idle.reclaimable)(&judged, now)).then_some(judged))
    }

    /// 🍽️ Answers the `<id>.serve` marker of a resident service: the marker is removed and, when the grant may serve, `servingSinceMs` joins its `<id>.ladder` sidecar (schema `GrantLadder`), from which the ledger charges what the service measurably holds.
    /// @see ../🧪️tests/🍽️serve-marker/🔣️.json
    fn tend_serving(&self, transaction: &LedgerTransaction, next: &Value, now: u64) -> io::Result<()> {
        let folder = self.anchor.root.join(&LAYOUT.grants);
        let marker = folder.join(format!("{}{}", self.id(), protocol("serveSuffix").as_str().expect("serve suffix")));
        if !marker.exists() { return Ok(()); }
        let name = format!("{}{}", self.id(), protocol("ladderSuffix").as_str().expect("ladder suffix"));
        let mut ladder = transaction.read_stamped_row(&LAYOUT.grants, &name, 4096).ok().flatten().map(|(row, _)| row).filter(Value::is_object).unwrap_or_else(|| json!({}));
        let mut view = next.clone();
        view.as_object_mut().expect("grant row").extend(ladder.as_object().expect("ladder").clone());
        match fs::remove_file(&marker) { Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error), _ => {} }
        if !may_serve(&view) { return Ok(()); }
        ladder["servingSinceMs"] = now.into();
        self.anchor.verify()?;
        transaction.replace(&folder, &name, &serde_json::to_vec(&ladder).map_err(io::Error::other)?)
    }

    /// 🧗️ The ladder sidecar and the row priority of a grant of this request: a speculative, background or tooling grant keeps `batch` in its row, the class and the pausable flag go beside it (the twin of `splitHostGrantLadderV1`).
    /// @see ../🧪️tests/🧗️declare-ladder/🔣️.json
    pub fn declared_ladder(request: &Value) -> (Value, Value) {
        let speculative = request["priority"] == "speculative";
        let mut ladder = serde_json::json!({});
        if speculative { ladder["priority"] = "speculative".into(); }
        if request["pausable"] == true { ladder["pausable"] = true.into(); }
        (if speculative || request["priority"] == "background" || request["priority"] == "tooling" { "batch".into() } else { request["priority"].clone() }, ladder)
    }

    /// 🧗️ Declares the priority ladder of the grant beside its row (`<id>.ladder`, schema `GrantLadder`): the speculative class and the pausable flag its request declared, so a row that an older process reads stays a batch grant.
    /// @see ../🧪️tests/🧗️declare-ladder/🔣️.json
    pub fn declare_ladder(&self, ladder: &Value, wait: Duration) -> io::Result<()> {
        if !ladder.as_object().is_some_and(|fields| !fields.is_empty()) { return Ok(()); }
        let until = Instant::now() + wait;
        loop {
            if let Some(transaction) = self.transaction()? {
                let name = format!("{}{}", self.id(), protocol("ladderSuffix").as_str().expect("ladder suffix"));
                self.anchor.verify()?;
                return transaction.replace(&self.anchor.root.join(&LAYOUT.grants), &name, &serde_json::to_vec(ladder).map_err(io::Error::other)?);
            }
            if Instant::now() >= until { return Err(io::ErrorKind::TimedOut.into()); }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// 🔨️ Answers the `<id>.rebuild` marker of a resident service: a grant that does not serve has nothing to take back and the marker is removed; a serving grant waits (marker kept) until `port.carries` says the host holds its whole reservation, then `servingSinceMs` leaves its `<id>.ladder` sidecar and the marker is removed, so the service is charged its build memory again.
    /// @see ../🧪️tests/🔨️rebuild-wait/🔣️.json
    fn tend_rebuilding(&self, transaction: &LedgerTransaction, next: &Value, now: u64, port: &RebuildPort) -> io::Result<()> {
        let folder = self.anchor.root.join(&LAYOUT.grants);
        let marker = folder.join(format!("{}{}", self.id(), protocol("rebuildSuffix").as_str().expect("rebuild suffix")));
        if !marker.exists() { return Ok(()); }
        let name = format!("{}{}", self.id(), protocol("ladderSuffix").as_str().expect("ladder suffix"));
        let mut ladder = transaction.read_stamped_row(&LAYOUT.grants, &name, 4096).ok().flatten().map(|(row, _)| row).filter(Value::is_object).unwrap_or_else(|| json!({}));
        if ladder.get("servingSinceMs").is_some() {
            let mut view = next.clone();
            view.as_object_mut().expect("grant row").extend(ladder.as_object().expect("ladder").clone());
            let roster = transaction.roster(&|| false)?;
            let mut rows: Vec<Value> = roster.grants.into_iter().filter(|row| row["id"] != view["id"]).collect();
            rows.push(view.clone());
            if !(port.carries)(&view, &rows, &roster.waiters, now) { return Ok(()); }
            ladder.as_object_mut().expect("ladder").remove("servingSinceMs");
            self.anchor.verify()?;
            if ladder.as_object().is_some_and(|fields| fields.is_empty()) {
                match fs::remove_file(folder.join(&name)) { Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error), _ => {} }
            } else {
                transaction.replace(&folder, &name, &serde_json::to_vec(&ladder).map_err(io::Error::other)?)?;
            }
        }
        match fs::remove_file(&marker) { Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error), _ => Ok(()) }
    }

    /// 🪶️ Withdraws a receipt that never started, using only its admitted physical identity.
    pub fn retire(self, policy: &MonitorPolicy) -> io::Result<bool> { self.retire_after(policy) }

    fn retire_after(&self, policy: &MonitorPolicy) -> io::Result<bool> {
        self.settle_after(policy,false).map(|(retired,_)|retired)
    }

    fn settle_after(&self, policy: &MonitorPolicy, measure: bool) -> io::Result<(bool, Option<Sidecars>)> {
        let expires = Instant::now() + policy.lock_wait;
        loop {
            if let Some(mut transaction) = self.transaction()? {
                let id = self.id();
                let owned_marker = transaction.preemption(id).ok().flatten().is_some_and(|marker| matches_marker(&marker, &self.admitted));
                self.anchor.verify()?;
                let sidecars=if measure && transaction.read_grant(id)?.is_some_and(|row|stable_reservation(&row,&self.admitted)) {
                    transaction.read_need(id).ok().zip(transaction.read_phase_marks(id).ok())
                        .map(|(need,phases)|Sidecars{need,phases})
                } else {None};
                let retired = transaction.retire(&self.wire)?;
                if retired { self.remove_sidecars(owned_marker)?; }
                return Ok((retired,sidecars));
            }
            let remaining = expires.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
            std::thread::sleep(remaining.min(policy.poll));
        }
    }

    fn remove_sidecars(&self, owned_marker: bool) -> io::Result<()> {
        let id = self.id();
        let directory = self.anchor.root.join(&LAYOUT.grants);
        let suffixes = SCHEMA["definitions"]["Sidecars"]["const"].as_array().expect("capacity sidecars");
        let wait_prefix = format!("{id}{}", protocol("waitSuffix").as_str().expect("wait marker suffix"));
        let mut names: Vec<_> = suffixes.iter().map(|suffix| format!("{id}{}", suffix.as_str().expect("sidecar suffix"))).collect();
        if owned_marker { names.push(preemption_name(id)); }
        for entry in fs::read_dir(&directory)? {
            let Ok(name) = entry?.file_name().into_string() else { continue; };
            if name.strip_prefix(&wait_prefix).is_some_and(|pid| !pid.is_empty() && pid.bytes().all(|byte| byte.is_ascii_digit())) { names.push(name); }
        }
        let mut failure = None;
        for name in names {
            let path = directory.join(name);
            bounded(&path)?;
            self.anchor.verify()?;
            if let Err(error) = fs::remove_file(path) {
                if error.kind() != io::ErrorKind::NotFound { failure.get_or_insert(error); }
            }
        }
        failure.map_or(Ok(()), Err)
    }

    fn launch(&self, minimum: Minimum) -> child::Launch<'_> {
        child::Launch { minimum, nominal: self.nominal.as_ref(), parallel: self.nominal.as_ref().is_none_or(|value| value.variable > 0) }
    }

    /// 🪪️ Checks the live receipt and applies the issued child environment before configuration.
    pub fn prepare_child(
        &self, plan: &str, minimum: Minimum, command: &mut Command, policy: &MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync), stop: &(dyn Fn() -> Option<Stop> + Sync),
    ) -> Result<u64, ScopeError> {
        let runtime = self.runtime(plan, policy, observe, stop, false);
        child::with_scope(&runtime, self.launch(minimum), |scope| scope.prepare(command))?
    }

    /// 🛫️ Executes under the issued reservation and conditionally retires it after physical settlement.
    pub fn run(
        self, plan: &str, minimum: Minimum, command: Command, policy: &MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync), stop: &(dyn Fn() -> Option<Stop> + Sync),
    ) -> Result<i32, ExecuteError> {
        self.run_with_start(plan, minimum, command, policy, observe, stop, &|| Ok(()))
    }

    /// 📣️ Reports that the owned child can start, after checking the live reservation.
    pub fn run_with_start(
        self, plan: &str, minimum: Minimum, command: Command, policy: &MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync), stop: &(dyn Fn() -> Option<Stop> + Sync),
        start: &dyn Fn() -> io::Result<()>,
    ) -> Result<i32, ExecuteError> {
        self.execute(plan,minimum,command,policy,observe,stop,start,false).map(|(code,_)|code)
    }

    /// 📊️ Consumes owned evidence exactly once, together with the generation's successful retirement.
    pub fn run_observed(
        self, plan: &str, minimum: Minimum, command: Command, policy: &MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync), stop: &(dyn Fn() -> Option<Stop> + Sync),
        start: &dyn Fn() -> io::Result<()>,
    ) -> Result<(i32, Option<Finished>), ExecuteError> {
        self.execute(plan,minimum,command,policy,observe,stop,start,true)
    }

    /// 🧭️ Holds a single reservation across a tool's optional probe and final command.
    pub fn run_scope<T>(self,plan:&str,minimum:Minimum,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&(dyn Fn()->Option<Stop>+Sync),
        body:impl FnOnce(&CommandScope<'_>)->T,
    )->Result<ScopedOutcome<T>,ExecuteError>{
        self.run_scope_measuring(plan,minimum,policy,observe,stop,false,body).map(|(result,_)|result)
    }

    /// 📊 Settles a scoped grant and returns eligible samples collected during its owned child stages.
    pub fn run_scope_measuring<T>(self,plan:&str,minimum:Minimum,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&(dyn Fn()->Option<Stop>+Sync),measure:bool,
        body:impl FnOnce(&CommandScope<'_>)->T,
    )->Result<(ScopedOutcome<T>,Option<Finished>),ExecuteError>{
        let runtime=self.runtime(plan,policy,observe,stop,measure);
        let started=Cell::new(None);
        let output=scoped(child::with_scope(&runtime,self.launch(minimum),|scope|{
            if measure{started.set(wall());}
            body(scope)
        }));
        let ended=measure.then(wall).flatten();
        let pulse=runtime.pulse.into_inner().expect("capacity pulse lock");
        self.finish_observation(policy,started.get(),ended,pulse,None,output)
    }

    fn runtime<'a>(&'a self,plan:&'a str,policy:&'a MonitorPolicy,
        observe:&'a(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&'a(dyn Fn()->Option<Stop>+Sync),measure:bool,
    )->Runtime<'a>{
        let now=Instant::now();
        Runtime{receipt:self,plan,policy,observe,stop,
            pulse:Mutex::new(Pulse{next:now+policy.poll,checked:now,heartbeat:now,revision:1,preempted:false,lost:None,
                readings:measure.then(Vec::new),released:false})}
    }

    fn execute(
        self, plan: &str, minimum: Minimum, command: Command, policy: &MonitorPolicy,
        observe: &(dyn Fn(u64) -> Option<HolderSample> + Sync), stop: &(dyn Fn() -> Option<Stop> + Sync),
        start: &dyn Fn() -> io::Result<()>, measure: bool,
    ) -> Result<(i32, Option<Finished>), ExecuteError> {
        let runtime=self.runtime(plan,policy,observe,stop,measure);
        let started=Cell::new(None);
        let announce=||{
            start()?;
            if measure {started.set(wall());}
            Ok(())
        };
        let outcome = child::run_booked(&runtime,self.launch(minimum),command,&announce);
        let ended=measure.then(wall).flatten();
        let pulse = runtime.pulse.into_inner().expect("capacity pulse lock");
        let completion=outcome.as_ref().ok().copied();
        self.finish_observation(policy,started.get(),ended,pulse,completion,outcome)
    }

    fn finish_observation<T>(self,policy:&MonitorPolicy,started:Option<u64>,ended:Option<u64>,pulse:Pulse,
        completion:Option<i32>,outcome:Result<T,child::Error>)->Result<(T,Option<Finished>),ExecuteError>{
        let (retired,sidecars) = self.settle_after(policy,started.is_some() && pulse.lost.is_none())
            .map_err(|source| ExecuteError::Retirement { completion, source })?;
        match (pulse.lost, retired || pulse.released) {
            (Some(error), _) => Err(ExecuteError::Custody(error)),
            (None, false) => Err(ExecuteError::Custody(lost_grant())),
            (None, true) => outcome.map(|code|{
                let evidence=started.zip(ended).zip(sidecars).map(|((started_ms,ended_ms),sidecars)|Finished{
                    started_ms,ended_ms,need_megabytes:sidecars.need,phases:sidecars.phases,readings:pulse.readings.unwrap_or_default(),
                });
                (code,evidence)
            }).map_err(ExecuteError::Child),
        }
    }

}

fn wall()->Option<u64> { SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok() }

struct Sidecars { need: Option<u64>, phases: Vec<PhaseMark> }

/// 📈️ Physical evidence from one settled owner before its sidecars were retired.
pub struct Finished {
    pub started_ms: u64,
    pub ended_ms: u64,
    pub need_megabytes: Option<u64>,
    pub phases: Vec<PhaseMark>,
    pub readings: Vec<(u64,u64)>,
}

struct Checked { reservation: Reservation, preempted: bool, revision: u64, reading:Option<(u64,u64)>, released: bool }

struct Pulse { next: Instant, checked: Instant, heartbeat: Instant, revision: u64, preempted: bool, lost: Option<io::Error>, readings:Option<Vec<(u64,u64)>>, released: bool }

struct Runtime<'a> {
    receipt: &'a AdmissionReceipt,
    plan: &'a str,
    policy: &'a MonitorPolicy,
    observe: &'a (dyn Fn(u64) -> Option<HolderSample> + Sync),
    stop: &'a (dyn Fn() -> Option<Stop> + Sync),
    pulse: Mutex<Pulse>,
}

/// 🕰️ Whether a failed custody check is still a transient ledger or row race: a busy lock, an absent result or a row that is being rewritten (`WouldBlock`) is retried until the custody window has passed, any other error ends custody at once.
/// @see ./🧪️tests/custody-retry.json
fn custody_retries(error: Option<&io::Error>, elapsed: Duration, window: Duration) -> bool {
    error.is_none_or(|error| error.kind() == io::ErrorKind::WouldBlock) && elapsed < window
}

impl Runtime<'_> {
    fn holder_context(&self, error: io::Error) -> io::Error {
        let (id, pid) = (self.receipt.id(), self.receipt.admitted["pid"].as_u64().unwrap_or_default());
        io::Error::new(error.kind(), format!("capacity grant {id} of holder process {pid}: {error}"))
    }

    fn apply(&self, pulse: &mut Pulse, now: Instant, beat: bool) -> Option<Reservation> {
        if pulse.lost.is_some() || pulse.released { return None; }
        pulse.next = now + self.policy.poll;
        let observed = self.receipt.check(self.policy, self.observe, beat, pulse.revision, &|| (self.stop)().is_some())
            .or_else(|error| if error.kind() == io::ErrorKind::WouldBlock { Ok(None) } else { Err(error) });
        match observed {
            Ok(Some(checked)) => {
                pulse.checked = now;
                pulse.revision = checked.revision;
                pulse.released |= checked.released;
                if beat { pulse.heartbeat = now; }
                if let Some((at,peak))=checked.reading {
                    const MAXIMUM_READINGS:usize=16_384;
                    if let Some(readings)=&mut pulse.readings {
                        if readings.len()==MAXIMUM_READINGS {pulse.readings=None;}
                        else if readings.last().is_none_or(|(last,_)|*last<at) {readings.push((at,peak));}
                    }
                }
                pulse.preempted |= checked.preempted;
                Some(checked.reservation)
            }
            outcome => {
                let error = outcome.err();
                if custody_retries(error.as_ref(), now.duration_since(pulse.checked), self.policy.custody_lost) { return None; }
                pulse.lost = Some(self.holder_context(error.unwrap_or_else(|| io::ErrorKind::TimedOut.into())));
                None
            }
        }
    }
}

impl HeldAdmission for Runtime<'_> {
    fn inheritance(&self) -> Inheritance<'_> {
        Inheritance { id: self.receipt.id(), directory: &self.receipt.anchor.root, plan: self.plan, phase_marks: true }
    }

    fn observe(&self) -> Option<Reservation> {
        loop {
            {
                let mut pulse = self.pulse.lock().expect("capacity pulse lock");
                let live = self.apply(&mut pulse, Instant::now(), false);
                if live.is_some() || pulse.lost.is_some() || pulse.released || (self.stop)().is_some() { return live; }
            }
            std::thread::sleep(self.policy.poll.min(self.policy.lock_wait));
        }
    }

    fn stop(&self) -> Option<Stop> {
        let stopped = (self.stop)();
        let mut pulse = self.pulse.lock().expect("capacity pulse lock");
        let now = Instant::now();
        if now >= pulse.next {
            let beat = now.duration_since(pulse.heartbeat) >= self.policy.heartbeat;
            self.apply(&mut pulse, now, beat);
        }
        if pulse.preempted { Some(Stop::Preempted) }
        else { stopped.or_else(|| (pulse.lost.is_some() || pulse.released).then_some(Stop::Terminate)) }
    }
}

#[path = "🤝️borrow/🦀️.rs"]
mod borrow;
pub use borrow::{borrowable_parent, observe_ancestor, BorrowedAdmission, BorrowError, Purpose as BorrowPurpose};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
