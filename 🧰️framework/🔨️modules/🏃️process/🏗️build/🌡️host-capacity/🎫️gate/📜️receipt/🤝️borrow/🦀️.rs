//! 🤝️ Reads a strict ancestor's live retained admission without revising or retiring it.
use super::*;
use crate::refusal;
use semio_framework_capacity_run_child::ParentBookingAuthority;

type Ancestor<'a> = dyn Fn(u64) -> Option<(HolderSample, bool)> + Sync + 'a;
type Cancellation<'a> = dyn Fn() -> Option<Stop> + Sync + 'a;

#[derive(Debug)]
pub enum BorrowError {
    Custody(io::Error),
    Child(child::Error),
}

/// 🎛️ Whether a nested command requires its own minimum or borrows the owner's issued booking.
pub enum Purpose {
    Exact(Minimum),
    Policy { parallel: bool },
}

fn resolve_plan(grant:&Value,carried:Option<&str>)->io::Result<Value> {
    let offered=carried.map(|text| {
        if text.len()>4096 { return Err(invalid()); }
        parse_record(text.as_bytes())
    }).transpose()?;
    let retained=grant["retainReservation"]==true;
    let plan=if let Some(issued)=grant.get("plan") {
        if offered.as_ref().is_some_and(|offered| offered!=issued) { return Err(invalid()); }
        issued.clone()
    } else if retained {
        offered.unwrap_or_else(||json!({"version":1,"id":grant["id"],"jobs":grant["jobs"],"cpu":grant["cpu"],
            "memoryMegabytes":grant["reservedMegabytes"],"fixedMegabytes":0,"floorMegabytes":0}))
    } else {
        return Err(unborrowable("The parent capacity grant is not retained and carries no issued plan, so it gives no authority to borrow", "Die übergeordnete Kapazitätszusage ist nicht gehalten und trägt keinen ausgegebenen Plan, sie gibt also keine Berechtigung zum Borgen"));
    };
    if !grant_plan_agrees(&plan,grant) || retained && (plan["fixedMegabytes"]!=0 || plan["memoryMegabytes"]!=grant["reservedMegabytes"]) {
        return Err(invalid());
    }
    Ok(plan)
}

fn borrowable_scope(grant: &Value) -> bool {
    if grant.get("rebuildScope").is_none() && grant.get("rebuildScopeMode").is_none() { return true; }
    fixed_rebuild_scope(grant)
}

/// 🧷️ Whether a worker may borrow this grant as the parent of a supplemental booking: its scope is plain or the fixed native one, and it carries or retains the plan it issued.
/// @see ./🧪️tests/borrowable-parent.json
pub fn borrowable_parent(grant: &Value) -> bool {
    borrowable_scope(grant) && (grant.get("plan").is_some() || grant["retainReservation"] == true)
}

fn unborrowable(english: &str, german: &str) -> io::Error { refusal(english, german) }

fn checked_revision(row: &Value, floor: u64, preempted: bool, fully_booked: bool) -> io::Result<u64> {
    let revision = field(row, "revision")?;
    if revision < floor || (fully_booked && (preempted || row.get("lentSinceMs").is_some())) { return Err(invalid()); }
    Ok(revision)
}

/// 🌳 Samples a live owner only through the current process's operating-system ancestry.
pub fn observe_ancestor(pid: u64) -> Option<(HolderSample, bool)> {
    let observation = semio_framework_process_identity::observe_ancestor(pid)?;
    let owner = observation.owner;
    Some((HolderSample { pid: owner.pid, start_ms: owner.start_ms, boot_at_ms: owner.boot_at_ms,
        now_ms: owner.now_ms, footprint: FootprintSample::Unmeasured }, observation.direct))
}

#[path = "🌱️supplement.rs"]
mod supplement;

/// 🧷️ A read-only binding to the same physical grant and a positively observed ancestor.
#[derive(Clone)]
pub struct BorrowedAdmission {
    anchor: std::sync::Arc<GrantAnchor>,
    admitted: Value,
    plan: String,
    phase_marks: bool,
    minimum: Minimum,
    nominal: Option<child::Nominal>,
    parallel: bool,
}

impl BorrowedAdmission {
    pub fn open(root: &Path, id: &str, plan: Option<&str>, purpose: Purpose, policy: &MonitorPolicy, ancestor: &Ancestor<'_>, stop: &Cancellation<'_>) -> io::Result<Self> {
        if !LedgerTransaction::recognizes(root)? { return Err(invalid()); }
        let anchor = std::sync::Arc::new(GrantAnchor::open(root)?);
        let expires = Instant::now() + policy.lock_wait;
        let (admitted, modified) = loop {
            if stop().is_some() { return Err(io::ErrorKind::Interrupted.into()); }
            anchor.verify()?;
            if let Some(transaction) = LedgerTransaction::try_acquire(root)? {
                break transaction.read_grant_stamped(id)?.ok_or_else(|| unborrowable("The parent capacity grant is not in the ledger", "Die übergeordnete Kapazitätszusage steht nicht im Register"))?;
            }
            let remaining=expires.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return Err(io::ErrorKind::TimedOut.into()); }
            std::thread::sleep(remaining.min(policy.poll).min(Duration::from_millis(25)));
        };
        field(&admitted,"revision")?;
        let pid = field(&admitted,"pid")?;
        if !borrowable_scope(&admitted) {
            return Err(unborrowable("The parent capacity grant owns a rebuild scope that is not the fixed native scope, so it cannot be borrowed",
                "Die übergeordnete Kapazitätszusage besitzt einen Neuaufbau-Bereich, der nicht der feste native Bereich ist, und kann nicht geborgt werden"));
        }
        if pid == u64::from(std::process::id()) || !stable_reservation(&admitted, &admitted) || admitted.get("handover").is_some()
            || admitted.get("holder").is_some() { return Err(invalid()); }
        let (observed, phase_marks) = ancestor(pid).ok_or_else(|| unborrowable("The owner of the parent capacity grant is not an ancestor of this process", "Der Eigentümer der übergeordneten Kapazitätszusage ist kein Vorfahre dieses Prozesses"))?;
        if !current(&admitted, modified, observed, policy.stale)? {
            return Err(unborrowable("The parent capacity grant is not current: its owner changed or stopped refreshing it", "Die übergeordnete Kapazitätszusage ist nicht aktuell: ihr Eigentümer hat gewechselt oder sie nicht mehr erneuert"));
        }
        if fixed_rebuild_scope(&admitted) && plan.is_none() { return Err(invalid()); }
        let retained=admitted["retainReservation"]==true;
        let actual=reservation(&admitted,id)?;
        let plan=resolve_plan(&admitted,plan)?;
        let nominal=if retained { None } else {
            Some(child::Nominal { variable:field(&plan,"memoryMegabytes")?,fixed:field(&plan,"fixedMegabytes")? })
        };
        let (minimum,parallel)=match purpose {
            Purpose::Exact(minimum) if retained && actual.memory>=minimum.memory && actual.cpu>=minimum.cpu => (minimum,true),
            Purpose::Exact(_) => return Err(invalid()),
            Purpose::Policy { parallel } => (Minimum {memory:actual.memory,cpu:actual.cpu},parallel),
        };
        let plan=plan.to_string();
        anchor.verify()?;
        Ok(Self { anchor,admitted,plan,phase_marks,minimum,nominal,parallel })
    }

    /// 🧷 Checks the roster row of a fixed scope under the same lock as the supplemental grant.
    pub fn matches_fixed_rebuild_scope(&self, row: &Value) -> bool {
        fixed_rebuild_scope(row) && stable_reservation(row, &self.admitted)
    }

    /// 🧱 Reports whether this borrowed receipt pins an exact fixed rebuild scope.
    pub fn is_fixed_rebuild_scope(&self) -> bool { fixed_rebuild_scope(&self.admitted) }

    fn id(&self) -> &str { self.admitted["id"].as_str().expect("borrowed grant id") }

    fn check(&self, stale: Duration, ancestor: &Ancestor<'_>, minimum_revision: u64, fully_booked: bool) -> io::Result<Option<Checked>> {
        self.check_with(stale, ancestor, minimum_revision, fully_booked, |_| Ok(())).map(|result| result.map(|(checked, ())| checked))
    }

    fn check_with<T>(&self, stale: Duration, ancestor: &Ancestor<'_>, minimum_revision: u64, fully_booked: bool, inspect: impl FnOnce(&LedgerTransaction) -> io::Result<T>) -> io::Result<Option<(Checked, T)>> {
        let pid = field(&self.admitted, "pid")?;
        let id=self.id();
        self.anchor.verify()?;
        let row = if let Some(transaction) = LedgerTransaction::try_acquire(&self.anchor.root)? {
            let (row, modified) = transaction.read_grant_stamped(id)?.ok_or_else(lost_grant)?;
            let marker = transaction.preemption(id)?;
            Some((row, modified, marker, inspect(&transaction)?))
        } else {
            None
        };
        self.anchor.verify()?;
        let (observed, direct) = ancestor(pid).ok_or_else(invalid)?;
        let boot_tolerance = protocol("bootToleranceMilliseconds").as_u64().expect("boot tolerance");
        if observed.pid != pid || observed.start_ms != field(&self.admitted,"startMs")? || direct != self.phase_marks
            || observed.boot_at_ms.abs_diff(field(&self.admitted,"bootAtMs")?) > boot_tolerance
        { return Err(invalid()); }
        let Some((row, modified, marker, extra))=row else { return Ok(None); };
        if !stable_reservation(&row, &self.admitted) || !current(&row, modified, observed, stale)?
            || row.get("handover").is_some() || !borrowable_scope(&row) || row.get("holder").is_some()
        { return Err(invalid()); }
        let preempted = marker.is_some_and(|marker| matches_marker(&marker, &row));
        let revision = checked_revision(&row, minimum_revision, preempted, fully_booked)?;
        Ok(Some((Checked { reservation: reservation(&row, id)?, preempted, revision, reading: None, released: false }, extra)))
    }

    fn parent_booking_observer(&self, stale: Duration, revision: u64) -> ParentBookingObserver {
        let issued = self.clone();
        std::sync::Arc::new(move || {
            let checked = issued.check(stale, &observe_ancestor, revision, true).ok()??;
            Some(ParentBooking {
                grant: issued.id().to_owned(),
                scope: issued.admitted["rebuildScope"].as_str().map(str::to_owned),
                pid: issued.admitted["pid"].as_u64()?,
                start_ms: issued.admitted["startMs"].as_u64()?,
                boot_at_ms: issued.admitted["bootAtMs"].as_u64()?,
                revision: checked.revision,
            })
        })
    }

    pub fn run(&self,command:Command,policy:&MonitorPolicy,ancestor:&Ancestor<'_>,stop:&Cancellation<'_>,start:&dyn Fn()->io::Result<()>)->Result<i32,BorrowError>{
        self.with_runtime(policy,ancestor,stop,|runtime,launch|child::run_booked(runtime,launch,command,start)).and_then(|value|value.map_err(BorrowError::Child))
    }

    /// 🌿️ Uses the original ancestor's grant without publishing an independent ticket or retiring it.
    pub fn run_scope<T>(&self,policy:&MonitorPolicy,ancestor:&Ancestor<'_>,stop:&Cancellation<'_>,
        body:impl FnOnce(&CommandScope<'_>)->T,
    )->Result<ScopedOutcome<T>,BorrowError>{
        self.with_runtime(policy,ancestor,stop,|runtime,launch|child::with_scope(runtime,launch,body))
            .and_then(|value|scoped(value).map_err(BorrowError::Child))
    }

    fn with_runtime<T>(&self,policy:&MonitorPolicy,ancestor:&Ancestor<'_>,stop:&Cancellation<'_>,
        body:impl FnOnce(&BorrowRuntime<'_>,child::Launch<'_>)->T,
    )->Result<T,BorrowError>{
        let now=Instant::now();
        let revision=field(&self.admitted,"revision").map_err(BorrowError::Custody)?;
        let runtime=BorrowRuntime{held:self,policy,ancestor,stop,
            pulse:Mutex::new(Pulse{next:now,checked:now,heartbeat:now,revision,preempted:false,lost:None,readings:None,released:false})};
        let launch=child::Launch{minimum:self.minimum,nominal:self.nominal.as_ref(),parallel:self.parallel};
        let outcome=body(&runtime,launch);
        if let Some(error)=runtime.pulse.into_inner().expect("borrowed capacity pulse").lost{return Err(BorrowError::Custody(error));}
        Ok(outcome)
    }
}

struct BorrowRuntime<'a> {
    held: &'a BorrowedAdmission,
    policy: &'a MonitorPolicy,
    ancestor: &'a Ancestor<'a>,
    stop: &'a Cancellation<'a>,
    pulse: Mutex<Pulse>,
}

impl BorrowRuntime<'_> {
    fn check(&self, state: &mut Pulse, now: Instant) -> Option<Reservation> {
        if state.lost.is_some() { return None; }
        state.next=now+self.policy.poll;
        match self.held.check(self.policy.stale,self.ancestor,state.revision,false) {
            Ok(Some(checked)) => {
                state.checked=now;
                state.revision=checked.revision;
                state.preempted|=checked.preempted;
                Some(checked.reservation)
            }
            Ok(None) if now.duration_since(state.checked)<self.policy.custody_lost => None,
            Ok(None) => { state.lost=Some(io::ErrorKind::TimedOut.into()); None }
            Err(error) => { state.lost=Some(error); None }
        }
    }
}

impl HeldAdmission for BorrowRuntime<'_> {
    fn inheritance(&self) -> Inheritance<'_> {
        Inheritance { id:self.held.id(),directory:&self.held.anchor.root,plan:&self.held.plan,phase_marks:self.held.phase_marks }
    }

    fn observe(&self) -> Option<Reservation> {
        loop {
            {
                let mut state=self.pulse.lock().expect("borrowed capacity pulse");
                let live=self.check(&mut state,Instant::now());
                if live.is_some() || state.preempted || state.lost.is_some() || (self.stop)().is_some() { return live; }
            }
            std::thread::sleep(self.policy.poll.min(Duration::from_millis(25)));
        }
    }

    fn parent_booking_authority(&self) -> Option<ParentBookingAuthority> {
        let state = self.pulse.lock().ok()?;
        if state.preempted || state.lost.is_some() || (self.stop)().is_some() { return None; }
        let current = self.held.parent_booking_observer(self.policy.stale, state.revision);
        let supplemental = self.held.supplemental_authority(self.policy.stale, state.revision, self.policy.poll);
        Some(ParentBookingAuthority { current, supplemental })
    }

    fn stop(&self) -> Option<Stop> {
        if let Some(stop)=(self.stop)() { return Some(stop); }
        let mut state=self.pulse.lock().expect("borrowed capacity pulse");
        let now=Instant::now();
        if now>=state.next { self.check(&mut state,now); }
        if state.preempted { Some(Stop::Preempted) }
        else { state.lost.is_some().then_some(Stop::Terminate) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
