//! 🅿️ Parks a request that would queue for host capacity in the native door, so a waiting request costs a few megabytes instead of a 50 to 300 MB runtime.

use serde_json::{json, Value};

#[path = "📂️ledger/🦀️.rs"]
pub mod ledger;
#[path = "🚪️door/🦀️.rs"]
pub mod door;

/// 🔢️ What the shipped wait policy allows: how many requests may wait inside a spawned runtime, how many one session may have waiting, and how often a parked request looks again.
/// @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json `Policy.wait`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits { pub spawned: usize, pub per_session: usize, pub poll_milliseconds: u64 }

impl Limits {
    pub fn read(wait: &Value) -> Option<Self> {
        let whole = |name: &str| wait[name].as_u64().filter(|value| *value >= 1);
        Some(Self { spawned: usize::try_from(whole("maximumSpawnedWaiters")?).ok()?, per_session: usize::try_from(whole("maximumWaitersPerSession")?).ok()?, poll_milliseconds: whole("pollMilliseconds")? })
    }

    pub fn shipped() -> Option<Self> {
        let policy: Value = serde_json::from_str(include_str!("../../../../📚️library/🏗️build/🔣️policy.json")).ok()?;
        Self::read(&policy["hostCapacity"]["wait"])
    }
}

/// 🧾️ The queue totals needed to decide one request without retaining other requests' records.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Occupancy { pub queued: usize, pub mine: usize, pub ahead: usize }

impl Occupancy {
    fn queued(&mut self, session: Option<&str>, me: &Ticket) {
        self.queued += 1;
        self.mine += usize::from(session == Some(me.session.as_str()));
    }

    fn parked(&mut self, ticket: &Ticket, me: &Ticket) {
        if ticket.pid == me.pid { return; }
        self.mine += usize::from(ticket.session == me.session);
        self.ahead += usize::from((ticket.arrived_ms, ticket.pid) < (me.arrived_ms, me.pid));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationFailure { Cancelled, Unavailable, Limit }

/// 🎟️ The ticket of a parked request: its owner process, its session and when it arrived; the file name orders the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket { pub pid: u64, pub start_ms: u64, pub session: String, pub arrived_ms: u64 }

impl Ticket {
    pub fn name(&self) -> String { format!("{:014}-{}.json", self.arrived_ms, self.pid) }
    pub fn write(&self) -> Vec<u8> { json!({"pid": self.pid, "startMs": self.start_ms, "session": self.session, "arrivedAtMs": self.arrived_ms}).to_string().into_bytes() }
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        Some(Self { pid: value["pid"].as_u64()?, start_ms: value["startMs"].as_u64()?, session: value["session"].as_str()?.into(), arrived_ms: value["arrivedAtMs"].as_u64()? })
    }
}

/// 🧰️ What the door reads and changes: the queue, the parked tickets, the liveness of the requester and the clock.
pub trait Ports {
    fn occupancy(&self, me: &Ticket, cancelled: &dyn Fn() -> bool) -> Result<Occupancy, ObservationFailure>;
    fn park(&self, ticket: &Ticket) -> std::io::Result<()>;
    fn unpark(&self, ticket: &Ticket);
    fn abandoned(&self) -> bool;
    fn announce(&self) {}
    fn sleep(&self, milliseconds: u64);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict { Go, Wait, Refuse { limit: usize } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome { Go, Refused { limit: usize }, PublicationFailed, ObservationFailed, Cancelled, Abandoned }

/// ⚖️ Decides one request: refused past the session cap (queued and parked of its session), started when its place among the live parked tickets is within the room the spawned waiters leave, else it waits.
pub fn verdict(occupancy: &Occupancy, limits: &Limits) -> Verdict {
    if occupancy.mine >= limits.per_session { return Verdict::Refuse { limit: limits.per_session }; }
    let room = limits.spawned.saturating_sub(occupancy.queued);
    if occupancy.ahead < room { Verdict::Go } else { Verdict::Wait }
}

/// 🅿️ Waits for a place without spawning anything: no ticket while there is room, a ticket while parked, always given back; stops at once when the requester is gone or the request is cancelled.
pub fn wait(ports: &dyn Ports, limits: &Limits, me: &Ticket, cancelled: &dyn Fn() -> bool) -> Outcome {
    struct Parked<'a> { ports: &'a dyn Ports, ticket: &'a Ticket, held: bool }
    impl Drop for Parked<'_> { fn drop(&mut self) { if self.held { self.ports.unpark(self.ticket); } } }
    let mut parked = Parked { ports, ticket: me, held: false };
    loop {
        if ports.abandoned() { return Outcome::Abandoned; }
        if cancelled() { return Outcome::Cancelled; }
        let occupancy = ports.occupancy(me, cancelled);
        if cancelled() { return Outcome::Cancelled; }
        let occupancy = match occupancy {
            Ok(occupancy) => occupancy,
            Err(ObservationFailure::Cancelled) => return Outcome::Cancelled,
            Err(_) => return Outcome::ObservationFailed,
        };
        match verdict(&occupancy, limits) {
            Verdict::Go => return Outcome::Go,
            Verdict::Refuse { limit } => return Outcome::Refused { limit },
            Verdict::Wait => {
                if !parked.held {
                    if ports.park(me).is_err() { return Outcome::PublicationFailed; }
                    parked.held = true;
                    ports.announce();
                }
                ports.sleep(limits.poll_milliseconds);
            }
        }
    }
}

/// 🧭️ Tells whether a command is parked at all: only the commands that queue for capacity (never a read, the capacity and scheduler commands, nor the install that unblocks a starved queue) and only when no grant of a parent is inherited.
pub struct Names { pub grant: String, pub handover: String }

const QUEUEING: [&str; 9] = ["run", "run-many", "affected", "test", "test-file", "typecheck", "units", "cargo", "exec"];

pub fn applies(owner: Option<&str>, args: &[String], env: &dyn Fn(&str) -> Option<String>, names: &Names) -> bool {
    let Some(owner) = owner else { return false };
    if !QUEUEING.contains(&owner) { return false; }
    if [&names.grant, &names.handover].into_iter().any(|name| env(name).is_some_and(|value| !value.is_empty())) { return false; }
    !args.iter().take_while(|word| *word != "--").any(|word| word == "repo-mcp:install")
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
