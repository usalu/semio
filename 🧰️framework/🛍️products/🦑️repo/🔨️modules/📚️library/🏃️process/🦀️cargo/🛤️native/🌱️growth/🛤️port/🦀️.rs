//! 🛤️ The native growth port of one `repo cargo` launch: this machine's memory facts from the host and the capacity policy, the other machines from the fleet store mirror, and the booking itself from the capacity growth worker.
//! @see ../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-client/🦀️.rs
//! @see ../../../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts (`createGrantGrowthPortV1`, `readFleetGrowthHostsV1`)

use super::{constant, Ask, Booking, Host, Port, Refusal};
use semio_framework_capacity_growth_client::{launch_worker, ledger_attest, protocol, Client};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MEBI: u64 = 1 << 20;

fn text(name: &str) -> &'static str { super::GROWTH["definitions"]["Growth"]["const"][name].as_str().expect("growth policy text") }
fn number(memory: &Value, name: &str) -> Option<u64> { memory[name].as_u64() }

/// 📈️ The memory facts of one machine for grant growth: its total, the free-memory floor and interactive reserve of the capacity policy at that total, the share of the rest reservations may take and, for this machine, what is available now.
pub fn growth_host(memory: &Value, origin: &str, total_megabytes: u64, available_megabytes: Option<u64>) -> Host {
    let share = |name: &str| number(memory, name).map_or(0, |points| (u128::from(total_megabytes) * u128::from(points) / 10000) as u64);
    let floor = total_megabytes.min(number(memory, "floorMinimumMegabytes").unwrap_or(0).max(number(memory, "floorMaximumMegabytes").unwrap_or(u64::MAX).min(share("floorBasisPoints"))));
    let interactive = if number(memory, "interactiveReserveBasisPoints").is_none() { 0 } else {
        total_megabytes.min(number(memory, "interactiveReserveMinimumMegabytes").unwrap_or(0).max(number(memory, "interactiveReserveMaximumMegabytes").unwrap_or(total_megabytes).min(share("interactiveReserveBasisPoints"))))
    };
    Host { origin: origin.to_owned(), total_megabytes, floor_megabytes: floor, interactive_reserve_megabytes: interactive, budget_basis_points: number(memory, "budgetBasisPoints").unwrap_or(10000), available_megabytes, foreign_megabytes: None }
}

/// 🗺️ The machines of the fleet as the warden of each mirrors them to the group store (`<store>/v1/origins/<origin>/memory.json`: host total and time of the sample): only mirrors younger than `maximum_age_ms` count; `None` when the store cannot be read, so a caller never mistakes an unknown fleet for a small one.
pub fn read_fleet(store: &Path, memory: &Value, now_ms: u64, maximum_age_ms: u64) -> Option<Vec<Host>> {
    let base = store.join(text("fleetStoreVersion")).join(text("fleetDirectory"));
    let mut hosts = Vec::new();
    for entry in std::fs::read_dir(base).ok()?.flatten() {
        let Some(origin) = entry.file_name().to_str().map(str::to_owned) else { continue };
        let Some(row) = std::fs::read(entry.path().join(text("fleetFile"))).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        let (Some(total), Some(at)) = (row["host"]["totalMegabytes"].as_f64().filter(|total| total.is_finite() && *total > 0.0), row["atMs"].as_f64()) else { continue };
        if now_ms as f64 - at <= maximum_age_ms as f64 { hosts.push(growth_host(memory, &origin, total.floor() as u64, None)); }
    }
    Some(hosts)
}

/// 🌐️ The megabytes processes outside our grants hold now, from the fresh state the host warden writes below the capacity directory (`warden/state.json`); `None` when it is missing, unreadable or older than `wardenStaleMilliseconds`, so the whole interactive reserve is kept back then.
pub fn read_foreign(directory: &Path, now_ms: u64) -> Option<u64> {
    let state: Value = serde_json::from_slice(&std::fs::read(directory.join(text("wardenStateFile"))).ok()?).ok()?;
    let at = state["atMs"].as_f64()?;
    if now_ms as f64 - at > constant("wardenStaleMilliseconds") as f64 { return None; }
    state["foreign"]["megabytes"].as_f64().filter(|megabytes| megabytes.is_finite() && *megabytes >= 0.0).map(|megabytes| megabytes.floor() as u64)
}

fn wall_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🌡️ What the host says now: its physical memory and the memory it has available, in bytes.
pub type Facts = Arc<dyn Fn() -> (Option<u64>, Option<u64>) + Send + Sync>;

fn local_host(memory: &Value, facts: &Facts) -> Option<Host> {
    let (total, available) = facts();
    Some(growth_host(memory, text("origin"), total? / MEBI, available.map(|bytes| bytes / MEBI)))
}

/// 🪶️ The port of a launch without a capacity ledger: nothing can be booked, so the grant grows on the free memory of this machine alone, waiting (until `ask.wait` or cancellation) for the room above its floor and interactive reserve; a unit that fits the machine is never refused for want of a ledger.
pub struct Unbooked { memory: Value, facts: Facts }

impl Unbooked {
    pub fn new(host_policy: &Value, facts: Facts) -> Self { Self { memory: host_policy["memory"].clone(), facts } }
}

impl Port for Unbooked {
    fn local(&self) -> Option<Host> { local_host(&self.memory, &self.facts) }
    fn fleet(&self) -> Option<Vec<Host>> { None }

    fn acquire(&self, ask: &Ask) -> Result<Booking, Refusal> {
        let started = std::time::Instant::now();
        loop {
            if (ask.cancelled)() { return Err(Refusal::Cancelled); }
            let room = self.local().and_then(|host| host.available_megabytes.map(|available| available.saturating_sub(host.floor_megabytes + host.interactive_reserve_megabytes.saturating_sub(host.foreign_megabytes.unwrap_or(0)))));
            if room.is_none_or(|room| ask.extra_megabytes <= room) { return Ok(Booking { release: Box::new(|| {}), revoked: None, megabytes: None }); }
            if started.elapsed() >= ask.wait { return Err(Refusal::Timeout); }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

type CheckedSpawn = Arc<dyn Fn(&str, u64) -> std::io::Result<std::process::Child> + Send + Sync>;

/// 🔏 A supplemental client with no unbooked or environment-derived fallback.
pub struct CheckedSupplement {
    parent: String,
    client: Client,
}

impl CheckedSupplement {
    pub fn new(parent: String, spawn: CheckedSpawn, attest: semio_framework_capacity_growth_client::Attest) -> Option<Self> {
        semio_framework_capacity_growth_client::valid_id(&parent).then_some(())?;
        let launch = Arc::new(move |args: &[String]| {
            let [_, id, amount, floor] = args else { return Err(std::io::ErrorKind::InvalidInput.into()); };
            if floor != "0" { return Err(std::io::ErrorKind::InvalidInput.into()); }
            let amount = amount.parse().map_err(std::io::Error::other)?;
            spawn(id, amount)
        });
        let pause = Duration::from_millis(constant("progressMilliseconds"));
        let client = Client::new(launch, attest, Some(parent.clone()), pause);
        Some(Self { parent, client })
    }

    pub fn acquire(&self, parent: &str, unit: &str, megabytes: u64, wait: Duration, cancelled: semio_framework_capacity_growth_client::Stop) -> Result<Booking, Refusal> {
        if self.parent != parent || megabytes == 0 { return Err(Refusal::Authentication); }
        let ask = Ask {
            unit: unit.to_owned(), extra_megabytes: megabytes, floor_megabytes: None,
            wait, cancelled, write: Arc::new(|line| eprintln!("{line}")),
        };
        self.client.acquire(&ask).map(booking)
    }
}

fn booking(mut held: semio_framework_capacity_growth_client::Held) -> Booking {
    let revoked = held.take_revoked();
    let megabytes = Some(held.megabytes);
    Booking { release: Box::new(move || held.release()), revoked, megabytes }
}

/// 🛤️ The port of a native launch: it books through the registered `repo` executable as the growth worker.
pub struct Native { memory: Value, enabled: bool, client: Client, store: Option<PathBuf>, facts: Facts, ledger: PathBuf }

impl Native {
    /// 🆕 The port of a launch whose environment is read through `environment` (the grant, its plan, the ledger directory, the fleet store): `None` without a ledger directory, since nothing can be booked then.
    pub fn from_environment(host_policy: &Value, executable: PathBuf, environment: &dyn Fn(&str) -> Option<String>, facts: Facts) -> Option<Self> {
        let setting = |name: &str| environment(protocol(name)).filter(|value| !value.is_empty());
        let directory = PathBuf::from(setting("directoryEnvironment")?);
        let parent = setting("grantEnvironment").filter(|id| semio_framework_capacity_growth_client::valid_id(id));
        let mut carried = Vec::new();
        if let Some(parent) = &parent { carried.push((protocol("grantEnvironment").to_owned(), parent.clone())); }
        if let (Some(plan), true) = (setting("planEnvironment"), parent.is_some()) { carried.push((protocol("planEnvironment").to_owned(), plan)); }
        let removed = if parent.is_some() { Vec::new() } else { vec![protocol("grantEnvironment").to_owned(), protocol("planEnvironment").to_owned()] };
        let pause = Duration::from_millis(host_policy["wait"]["progressMilliseconds"].as_u64().unwrap_or_else(|| constant("progressMilliseconds")));
        let ledger = directory.clone();
        let client = Client::new(launch_worker(executable, directory.clone(), carried, removed), ledger_attest(directory.clone()), parent, pause).with_parent_ledger(directory);
        let store = environment(text("fleetStoreEnvironment")).filter(|root| !root.is_empty()).map(PathBuf::from);
        Some(Self { memory: host_policy["memory"].clone(), enabled: host_policy["enabled"] == true && setting("switchEnvironment").as_deref() != Some("off"), client, store, facts, ledger })
    }
}

impl Port for Native {
    fn local(&self) -> Option<Host> { local_host(&self.memory, &self.facts).map(|host| Host { foreign_megabytes: read_foreign(&self.ledger, wall_ms()), ..host }) }

    fn fleet(&self) -> Option<Vec<Host>> {
        let store = self.store.clone()?;
        if semio_framework_store_gate::probe_observed(&store, None) != "ok" { return None; }
        let memory = self.memory.clone();
        semio_framework_store_gate::read_bounded(move || read_fleet(&store, &memory, wall_ms(), constant("fleetStalenessMilliseconds"))).flatten()
    }

    fn acquire(&self, ask: &Ask) -> Result<Booking, Refusal> {
        if !self.enabled { return Ok(Booking { release: Box::new(|| {}), revoked: None, megabytes: None }); }
        self.client.acquire(ask).map(booking)
    }
}
