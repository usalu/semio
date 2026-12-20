//! 🌱️ Grant growth of the broker: a unit above the parent memory grant asks the host to grow the grant, waits for it, is queued for a larger machine, or runs alone with the rest of the grant.
//! The law (`decide`), the rounds, the waits and the texts are those of the TypeScript broker; the booking itself is a `Port`, so a test injects a fake and the session injects the native one.
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts (`decideGrantGrowthV1`, `hostHoldableMegabytesV1`)
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts (`growParent`)
//! @see ./🧬️schema/🔣️.json

#[path = "🛤️port/🦀️.rs"]
pub mod native;
#[path = "🔐️pending/🦀️.rs"]
pub mod pending;

pub use semio_framework_capacity_growth_client::{Ask, Refusal};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::{Duration, Instant};

static GROWTH: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("growth schema"));

const MEBI: u64 = 1 << 20;

fn constant(name: &str) -> u64 { GROWTH["definitions"]["Growth"]["const"][name].as_u64().expect("growth policy number") }

/// 📈️ The memory facts of one machine that decide whether it can hold a unit: its total, the free-memory floor and interactive reserve it keeps back, the share of the rest reservations may take and, for the machine the unit runs on, what is available now and what processes outside our grants hold (`foreign_megabytes`: already out of the available memory, so the interactive reserve is kept back only for the part they do not hold).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub origin: String,
    pub total_megabytes: u64,
    pub floor_megabytes: u64,
    pub interactive_reserve_megabytes: u64,
    pub budget_basis_points: u64,
    #[serde(default)]
    pub available_megabytes: Option<u64>,
    #[serde(default)]
    pub foreign_megabytes: Option<u64>,
}

/// 🧱️ The most memory reservations on one machine can ever hold: its total less the floor and the interactive reserve, times the share the policy lets reservations take.
pub fn holdable_megabytes(host: &Host) -> u64 {
    (u128::from(host.total_megabytes.saturating_sub(host.floor_megabytes + host.interactive_reserve_megabytes)) * u128::from(host.budget_basis_points) / 10000) as u64
}

/// 📈️ What a unit needing more than its memory grant is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum Verdict {
    Fits,
    Grow { extra_megabytes: u64, room_megabytes: u64, holdable_megabytes: u64 },
    Step { extra_megabytes: u64, wanted_megabytes: u64, room_megabytes: u64, holdable_megabytes: u64 },
    Wait { extra_megabytes: u64, room_megabytes: u64, holdable_megabytes: u64 },
    Alone { holdable_megabytes: u64, physical_megabytes: u64, largest_megabytes: u64, largest_origin: String },
    BeyondHost { holdable_megabytes: u64, largest_megabytes: u64, largest_origin: String },
    Refused { largest_megabytes: u64, largest_origin: String },
}

/// 📈️ The law of grant growth (an ask above the free memory is shrunk to its minimal `step`, never waited for whole): a unit that needs `need` megabytes under a grant of `grant` is carried, grown into when this host has the free room above its floor and interactive reserve, waited for while the room is short, compiled here alone when no larger machine holds it (or `offered` says the fleet was offered the unit without a taker) and the physical memory beside the floor does, queued for a larger machine when this host can never hold it and refused only when no machine of the fleet can; an unknown fleet queues, it never refuses.
pub fn decide(need: u64, grant: u64, local: &Host, fleet: Option<&[Host]>, offered: bool, step: Option<u64>) -> Verdict {
    if need <= grant { return Verdict::Fits; }
    let (holdable, extra) = (holdable_megabytes(local), need - grant);
    if need <= holdable {
        let room = local.available_megabytes.map(|available| available.saturating_sub(local.floor_megabytes + local.interactive_reserve_megabytes.saturating_sub(local.foreign_megabytes.unwrap_or(0))));
        let (extra_megabytes, room_megabytes, holdable_megabytes) = (extra, room.unwrap_or(holdable), holdable);
        if room.is_none_or(|room| extra <= room) { return Verdict::Grow { extra_megabytes, room_megabytes, holdable_megabytes }; }
        let attainable = local.available_megabytes.map_or(u64::MAX, |available| available.saturating_sub(local.floor_megabytes));
        return match step { Some(step) if step > 0 && step <= attainable => Verdict::Step { extra_megabytes: extra.min(step), wanted_megabytes: extra, room_megabytes, holdable_megabytes }, _ => Verdict::Wait { extra_megabytes, room_megabytes, holdable_megabytes } };
    }
    let mut largest = (holdable, local.origin.clone());
    for host in fleet.unwrap_or_default().iter().filter(|host| host.origin != local.origin) {
        let held = holdable_megabytes(host);
        if held > largest.0 { largest = (held, host.origin.clone()); }
    }
    let physical = local.total_megabytes.saturating_sub(local.floor_megabytes);
    if (largest.0 < need || offered) && need <= physical { return Verdict::Alone { holdable_megabytes: holdable, physical_megabytes: physical, largest_megabytes: largest.0, largest_origin: largest.1 }; }
    if fleet.is_none() || largest.0 >= need { Verdict::BeyondHost { holdable_megabytes: holdable, largest_megabytes: largest.0, largest_origin: largest.1 } } else { Verdict::Refused { largest_megabytes: largest.0, largest_origin: largest.1 } }
}

/// ⏱️ The authored numbers of growth: how long a unit waits for its grant, how often it says so and how many rounds it asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy { pub wait: Duration, pub retry_wait: Duration, pub overhead_wait: Duration, pub progress: Duration, pub grace: Duration, pub rounds: u32 }

impl Default for Policy {
    fn default() -> Self {
        let time = |name: &str| Duration::from_millis(constant(name));
        Self { wait: time("waitMilliseconds"), retry_wait: time("retryWaitMilliseconds"), overhead_wait: time("overheadWaitMilliseconds"), progress: time("progressMilliseconds"), grace: time("graceMilliseconds"), rounds: constant("rounds") as u32 }
    }
}

/// 🎟️ A booking beside the grant: give it back with `release`; `revoked` yields why the host took it back; `megabytes` is what the host really booked when that is less than the ask (`None`: all of it), which the broker counts exactly.
pub struct Booking { pub release: Release, pub revoked: Option<Receiver<String>>, pub megabytes: Option<u64> }

/// 🔓️ Gives one booking back; it never blocks the caller.
pub type Release = Box<dyn FnOnce() + Send>;

/// 🔌️ What the broker needs of the host to grow a parent grant: the memory facts of this machine now, those of the other machines of the fleet and `acquire`, which books `extra_megabytes` more beside the grant in the fair queue of the host capacity gate, waits at most `ask.wait`, ends at once when `ask.cancelled` says so and returns the booking or why there is none.
pub trait Port: Send + Sync {
    fn local(&self) -> Option<Host>;
    fn fleet(&self) -> Option<Vec<Host>>;
    fn acquire(&self, ask: &Ask) -> Result<Booking, Refusal>;
}

type Log = Arc<dyn Fn(&str) + Send + Sync>;
type Revoked = Arc<dyn Fn(&str) + Send + Sync>;

/// 🌱️ The growth wiring of a broker: the port, the policy, where the lines go and what happens when the host revokes a booking.
#[derive(Clone)]
pub struct Growth { port: Arc<dyn Port>, policy: Policy, log: Log, revoked: Option<Revoked> }

impl Growth {
    pub fn new(port: Arc<dyn Port>) -> Self { Self { port, policy: Policy::default(), log: Arc::new(|line| eprintln!("{line}")), revoked: None } }
    pub fn with_policy(mut self, policy: Policy) -> Self { self.policy = policy; self }
    pub fn with_log(mut self, log: impl Fn(&str) + Send + Sync + 'static) -> Self { self.log = Arc::new(log); self }
    pub fn on_revoked(mut self, revoked: impl Fn(&str) + Send + Sync + 'static) -> Self { self.revoked = Some(Arc::new(revoked)); self }
}

/// 📣️ One step of a grant growth (`GrowthMessages`) in the given language, values filled in.
pub fn format(language: &str, name: &str, values: &[(&str, String)]) -> String {
    values.iter().fold(GROWTH["definitions"]["GrowthMessages"]["const"][language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value))
}

fn say(growth: &Growth, name: &str, values: &[(&str, String)]) {
    let line = format!("[admission] {} / {}", format("en", name, values), format("de", name, values));
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (growth.log)(&line)));
}

/// 📚️ The bookings a unit holds beside the grant, and how much they add to it.
#[derive(Default)]
pub struct Grown { pub extra_bytes: u64, releases: Vec<Release>, settling: Arc<Settling> }

/// ⏳️ The revocations whose custody callback is still running: a booking is given back only once none is, so the host never gets memory back while a compiler it was granted for still runs.
#[derive(Default)]
pub struct Settling { open: Mutex<usize>, changed: Condvar }

impl Settling {
    fn begin(&self) { *self.open.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) += 1; }
    fn end(&self) { let mut open = self.open.lock().unwrap_or_else(|poisoned| poisoned.into_inner()); *open -= 1; self.changed.notify_all(); }
    fn pending(&self) -> bool { *self.open.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) > 0 }
    fn wait(&self) { let mut open = self.open.lock().unwrap_or_else(|poisoned| poisoned.into_inner()); while *open > 0 { open = self.changed.wait(open).unwrap_or_else(|poisoned| poisoned.into_inner()); } }
}

impl Grown {
    pub fn merge(self, other: Grown) -> Grown { Grown { extra_bytes: self.extra_bytes + other.extra_bytes, releases: self.releases.into_iter().chain(other.releases).collect(), settling: self.settling } }
    pub fn release(self) {
        let Grown { releases, settling, .. } = self;
        let give = move || for release in releases { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(release)); };
        if settling.pending() { std::thread::spawn(move || { settling.wait(); give(); }); } else { give(); }
    }
}

/// 🚫️ Why a unit above its grant is refused: the reason of the wire refusal, the memory the refusal names and whether the unit waited for its growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Denied { pub reason: &'static str, pub allowance_bytes: u64, pub waited: bool }

enum Outcome { Grown(Grown), Denied(Denied), Alone, Cancelled }

/// ⏳️ One unit that waits for the growth of its grant, as `repo capacity status` shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting { pub unit: String, pub predicted_megabytes: u64, pub seconds: u64 }

struct Listed<'a> { account: &'a Account, serial: u64 }

impl<'a> Listed<'a> {
    fn new(account: &'a Account, unit: &str, predicted_megabytes: u64, started: Instant) -> Self {
        let mut list = account.growing.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let serial = list.last().map_or(0, |row| row.0 + 1);
        list.push((serial, unit.to_owned(), predicted_megabytes, started));
        Self { account, serial }
    }
}

impl Drop for Listed<'_> {
    fn drop(&mut self) { self.account.growing.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).retain(|row| row.0 != self.serial); }
}

type Growing = Mutex<Vec<(u64, String, u64, Instant)>>;

fn waiting(account: &Account) -> Vec<Waiting> {
    account.growing.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).iter().map(|row| Waiting { unit: row.1.clone(), predicted_megabytes: row.2, seconds: row.3.elapsed().as_secs() }).collect()
}

fn poll() -> Duration { Duration::from_millis(20) }

/// 🌱️ Asks the host to grow the grant for a unit that needs `predicted_bytes`: carried, refused (beyond the host, no host fits), cancelled when the client leaves, or grown by what the host books; `queued` is called at every progress line to keep the client's connection alive and answers whether it is still there.
fn grow_parent(account: &Arc<Account>, unit: &str, predicted_bytes: u64, allowance_bytes: u64, gone: &Arc<AtomicBool>, queued: &mut dyn FnMut() -> bool, wait: Duration, offered: bool) -> Outcome {
    let growth = account.growth.as_ref().expect("growth wiring");
    let held = |waited: bool| Outcome::Denied(Denied { reason: "parent-memory", allowance_bytes, waited });
    let port = &growth.port;
    let Some(local) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| port.local())).ok().flatten() else { return held(false) };
    let (need, grant) = (predicted_bytes.div_ceil(MEBI), allowance_bytes / MEBI);
    let fleet = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| port.fleet())).ok().flatten();
    let base = [("unit", unit.to_owned()), ("predicted", need.to_string()), ("grant", grant.to_string())];
    let with = |more: &[(&'static str, String)]| base.iter().cloned().chain(more.iter().cloned()).collect::<Vec<_>>();
    let extra = match decide(need, grant, &local, fleet.as_deref(), offered, None) {
        Verdict::Fits => return Outcome::Grown(Grown::default()),
        Verdict::Alone { holdable_megabytes, physical_megabytes, .. } => {
            say(growth, "alone", &with(&[("holdable", holdable_megabytes.to_string()), ("physical", physical_megabytes.to_string())]));
            return Outcome::Alone;
        }
        Verdict::BeyondHost { holdable_megabytes, largest_megabytes, .. } => {
            say(growth, "beyondHost", &with(&[("holdable", holdable_megabytes.to_string()), ("largest", largest_megabytes.to_string())]));
            return Outcome::Denied(Denied { reason: "beyond-host", allowance_bytes: holdable_megabytes * MEBI, waited: false });
        }
        Verdict::Refused { largest_megabytes, largest_origin } => {
            say(growth, "refused", &with(&[("origin", largest_origin), ("largest", largest_megabytes.to_string())]));
            return Outcome::Denied(Denied { reason: "no-host-fits", allowance_bytes: largest_megabytes * MEBI, waited: false });
        }
        Verdict::Grow { extra_megabytes, .. } | Verdict::Step { extra_megabytes, .. } | Verdict::Wait { extra_megabytes, .. } => extra_megabytes,
    };
    let (started, minutes) = (Instant::now(), wait.as_millis().div_ceil(60000));
    let seconds = || started.elapsed().as_secs().to_string();
    say(growth, "asking", &with(&[("extra", extra.to_string()), ("minutes", minutes.to_string())]));
    queued();
    let _listed = Listed::new(account, unit, need, started);
    let inner = Arc::new(AtomicBool::new(false));
    let cancelled: semio_framework_capacity_growth_client::Stop = { let (inner, gone, stop) = (inner.clone(), gone.clone(), account.stop.clone()); Arc::new(move || inner.load(Ordering::Acquire) || gone.load(Ordering::Acquire) || stop.load(Ordering::Acquire)) };
    let write: semio_framework_capacity_growth_client::Say = { let log = growth.log.clone(); Arc::new(move |line| { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| log(line))); }) };
    let ask = Ask { unit: unit.to_owned(), extra_megabytes: extra, floor_megabytes: None, wait, cancelled, write };
    let (sender, receiver) = mpsc::channel();
    let thread_port = port.clone();
    std::thread::spawn(move || {
        let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| thread_port.acquire(&ask))).unwrap_or(Err(Refusal::Timeout));
        if let Err(mpsc::SendError(Ok(booking))) = sender.send(answer) { (booking.release)(); }
    });
    let (progress, guard) = (growth.policy.progress, wait + growth.policy.grace);
    let mut next = started + progress;
    let answer = loop {
        match receiver.recv_timeout(poll()) { Ok(answer) => break answer, Err(RecvTimeoutError::Disconnected) => break Err(Refusal::Timeout), Err(RecvTimeoutError::Timeout) => {} }
        if gone.load(Ordering::Acquire) || account.stop.load(Ordering::Acquire) { inner.store(true, Ordering::Release); }
        if Instant::now() >= next {
            let facts = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| port.local())).ok().flatten();
            say(growth, "waiting", &with(&[("extra", extra.to_string()), ("available", facts.as_ref().and_then(|facts| facts.available_megabytes).map_or("?".into(), |available| available.to_string())), ("reserve", facts.as_ref().map_or("?".into(), |facts| (facts.floor_megabytes + facts.interactive_reserve_megabytes).to_string())), ("seconds", seconds())]));
            if !queued() { gone.store(true, Ordering::Release); }
            next += progress;
        }
        if started.elapsed() >= guard { inner.store(true, Ordering::Release); break Err(Refusal::Timeout); }
    };
    match answer {
        Ok(booking) => {
            if let (Some(revoked), Some(notify)) = (booking.revoked, growth.revoked.clone()) { let settling = account.settling.clone(); std::thread::spawn(move || if let Ok(reason) = revoked.recv() { settling.begin(); notify(&reason); settling.end(); }); }
            say(growth, "grown", &with(&[("granted", need.to_string()), ("seconds", seconds())]));
            Outcome::Grown(Grown { extra_bytes: booking.megabytes.map_or(extra, |paid| paid.min(extra)) * MEBI, releases: vec![booking.release], settling: account.settling.clone() })
        }
        Err(Refusal::Cancelled) if gone.load(Ordering::Acquire) || account.stop.load(Ordering::Acquire) => { say(growth, "cancelled", &with(&[("seconds", seconds())])); Outcome::Cancelled }
        Err(Refusal::Authentication) => { say(growth, "authentication", &with(&[])); held(true) }
        Err(_) => { say(growth, "timeout", &with(&[("minutes", minutes.to_string())])); held(true) }
    }
}

/// 🧮️ The growth books of one broker: the grant it started with, the memory its units grew it by, who waits for growth, and the wiring that grows it (`None` leaves the grant as it is).
pub struct Account { base: Option<u64>, grown: AtomicU64, growing: Growing, stop: Arc<AtomicBool>, growth: Option<Growth>, settling: Arc<Settling> }

impl Account {
    pub fn new(base: Option<u64>, growth: Option<Growth>, stop: Arc<AtomicBool>) -> Arc<Self> { Arc::new(Self { base, grown: AtomicU64::new(0), growing: Mutex::default(), stop, growth, settling: Arc::default() }) }

    /// 🪪️ The memory grant of the build now: what it started with plus what its units grew it by.
    pub fn allowance(&self) -> Option<u64> { self.base.map(|bytes| bytes.saturating_add(self.grown.load(Ordering::Acquire))) }

    /// 🚗️ The memory other processes of the build hold beside the compilers; the native broker does not measure it yet.
    pub fn non_compiler_bytes(&self) -> u64 { 0 }

    /// 📉️ Takes `bytes` of growth back from the grant.
    pub fn shrink(&self, bytes: u64) {
        let mut held = self.grown.load(Ordering::Acquire);
        while let Err(current) = self.grown.compare_exchange_weak(held, held.saturating_sub(bytes), Ordering::AcqRel, Ordering::Acquire) { held = current; }
    }

    /// 🔓️ Gives the bookings of a unit back and shrinks the grant by them.
    pub fn give_back(&self, grown: Option<Grown>) {
        let Some(grown) = grown else { return };
        self.shrink(grown.extra_bytes);
        grown.release();
    }

    /// ⏳️ The units that wait for the growth of their memory grant right now.
    pub fn waiting(&self) -> Vec<Waiting> { waiting(self) }
}

/// 🧭️ What a unit asking for admission carries through the growth stage.
pub struct Stage { pub predicted: u64, pub grown: Option<Grown>, pub refusal: Option<Denied>, pub overhead_tried: bool, pub serial: bool, pub offered: bool, pub alone: bool }

impl Stage {
    pub fn new(predicted: u64) -> Self { Self { predicted, grown: None, refusal: None, overhead_tried: false, serial: false, offered: false, alone: false } }

    fn take(&mut self, grown: Grown, account: &Account, gone: &AtomicBool) -> bool {
        if gone.load(Ordering::Acquire) { grown.release(); return false; }
        account.grown.fetch_add(grown.extra_bytes, Ordering::AcqRel);
        self.grown = Some(match self.grown.take() { Some(before) => before.merge(grown), None => grown });
        true
    }

    fn rounds(&mut self, account: &Arc<Account>, unit: &str, gone: &Arc<AtomicBool>, queued: &mut dyn FnMut() -> bool) -> bool {
        let Some(growth) = account.growth.as_ref() else { return true };
        for _ in 0..growth.policy.rounds {
            let Some(allowance) = account.allowance().filter(|allowance| *allowance > 0) else { break };
            if self.alone || self.refusal.is_some() || self.predicted <= allowance { break; }
            match grow_parent(account, unit, self.predicted, allowance, gone, queued, growth.policy.wait, self.offered) {
                Outcome::Cancelled => return false,
                Outcome::Alone => { self.alone = true; break; }
                Outcome::Denied(denied) => self.refusal = Some(denied),
                Outcome::Grown(grown) => if !self.take(grown, account, gone) { return false; },
            }
        }
        if let (None, false, Some(allowance)) = (self.refusal, self.alone, account.allowance().filter(|allowance| *allowance > 0)) {
            if self.predicted > allowance { self.refusal = Some(Denied { reason: "parent-memory", allowance_bytes: allowance, waited: true }); }
        }
        true
    }

    /// 🌱️ The growth rounds of one admission: grow while the unit is above the grant, once more for the overhead of the driver, then run it alone with the rest of the grant when it is cold and no wider grant came; `false` when the client left.
    pub fn settle(&mut self, account: &Arc<Account>, unit: &str, strict: bool, cold: bool, gone: &Arc<AtomicBool>, queued: &mut dyn FnMut() -> bool) -> bool {
        let overhead = account.non_compiler_bytes();
        if !self.rounds(account, unit, gone, queued) { return false; }
        if let Some(growth) = account.growth.as_ref() {
            if let Some(allowance) = account.allowance().filter(|allowance| *allowance > 0) {
                if self.refusal.is_none() && self.grown.is_none() && self.predicted <= allowance && self.predicted + overhead > allowance {
                    self.overhead_tried = true;
                    match grow_parent(account, unit, self.predicted + overhead, allowance, gone, queued, growth.policy.overhead_wait, false) {
                        Outcome::Cancelled => return false,
                        Outcome::Grown(grown) => if !self.take(grown, account, gone) { return false; },
                        Outcome::Denied(_) | Outcome::Alone => {}
                    }
                }
            }
        }
        if !self.rounds(account, unit, gone, queued) { return false; }
        if let (true, None, Some(allowance)) = (self.alone, self.refusal, account.allowance()) {
            self.predicted = self.predicted.min(allowance);
            self.serial = true;
        }
        if let Some(allowance) = account.allowance() {
            let permitted = self.refusal.is_none_or(|denied| denied.reason == "parent-memory");
            let lone = (cold && self.refusal.is_none_or(|denied| !denied.waited)) || (self.overhead_tried && self.predicted <= allowance);
            if !strict && self.predicted + overhead > allowance && permitted && lone {
                if let Some(growth) = account.growth.as_ref() { say(growth, "serial", &[("unit", unit.to_owned()), ("predicted", self.predicted.div_ceil(MEBI).to_string()), ("grant", (allowance / MEBI).to_string())]); }
                self.predicted = self.predicted.min(allowance);
                self.serial = true;
                self.refusal = None;
            }
        }
        true
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
