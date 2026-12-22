//! 🚪️ The native door's side of parking: waits for a place in the queue before the runtime is spawned, and names the requester the runtime's waiter records.

use super::{ledger::Ledger, Limits, Names, Outcome, Ticket};
use semio_framework_process_identity as identity;
use serde_json::Value;

fn constants() -> Value { crate::repo_cli::host_capacity::SCHEMA["definitions"]["Protocol"]["const"].clone() }

fn name(protocol: &Value, key: &str) -> String { protocol[key].as_str().unwrap_or_default().to_owned() }

/// 🧷️ The `pid:startMs` of this process, the requester every runtime and every waiter record below it names.
pub fn requester() -> Option<(String, String)> {
    let pid = u64::from(std::process::id());
    Some((name(&constants(), "requesterEnvironment"), format!("{pid}:{}", identity::observe(pid)?.start_ms)))
}

const FULL: (&str, &str) = ("This session already has {limit} requests waiting for host capacity; wait for one to finish or cancel one, then ask again", "Diese Sitzung hat bereits {limit} Anfragen, die auf Rechnerkapazität warten; eine abwarten oder abbrechen und dann erneut anfragen");
const PARKED: (&str, &str) = ("Waiting for host capacity before starting (no runtime is running for this request yet)", "Warte auf Rechnerkapazität vor dem Start (für diese Anfrage läuft noch keine Laufzeit)");

const UNAVAILABLE: (&str, &str) = ("Could not publish the host-capacity waiting ticket. Try again when the capacity ledger is writable.", "Das Warteticket für Rechnerkapazität konnte nicht veröffentlicht werden. Erneut versuchen, wenn das Kapazitätsregister beschreibbar ist.");

const UNREADABLE: (&str, &str) = ("Could not read the host-capacity waiting queue within its limits.", "Die Warteschlange für Rechnerkapazität konnte innerhalb ihrer Grenzen nicht gelesen werden.");

fn say(language: &str, text: (&str, &str)) -> String { if language == "de" { text.1 } else { text.0 }.to_owned() }

/// 🅿️ Parks the request when runtime waiters fill the queue and returns a terminal code if the request cannot proceed.
pub fn park(owner: Option<&str>, args: &[String], env: &dyn Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    let protocol = constants();
    let names = Names { grant: name(&protocol, "grantEnvironment"), handover: name(&protocol, "handoverEnvironment") };
    let limits = Limits::shipped()?;
    if !super::applies(owner, args, env, &names) { return None; }
    let directory = crate::repo_cli::host_capacity::directory(env)?;
    let pid = u64::from(std::process::id());
    let parent = crate::repo_cli::session_store::parent_process_id();
    let session = env(crate::repo_cli::session_store::policy()["environment"]["session"].as_str().unwrap_or_default()).filter(|value| !value.is_empty()).unwrap_or_else(|| format!("shell:{parent}"));
    let me = Ticket { pid, start_ms: identity::observe(pid)?.start_ms, session, arrived_ms: crate::repo_cli::session_store::now() };
    let alive = |pid: u64, start: u64| identity::observe(pid).is_some_and(|owner| owner.start_ms.abs_diff(start) <= 2000);
    let current = crate::repo_cli::session_store::parent_process_id;
    let language = env("SEMIO_LANGUAGE").unwrap_or_default();
    let announced = std::cell::Cell::new(false);
    let ledger = Ledger { root: directory, alive: &alive, parent: &current, started_under: parent, announce: &|| if !announced.replace(true) { eprintln!("{}", say(&language, PARKED)); } };
    let message = match super::wait(&ledger, &limits, &me, cancelled) {
        Outcome::Go => return None,
        Outcome::Refused { limit } => say(&language, FULL).replace("{limit}", &limit.to_string()),
        Outcome::PublicationFailed => say(&language, UNAVAILABLE),
        Outcome::ObservationFailed => say(&language, UNREADABLE),
        Outcome::Cancelled | Outcome::Abandoned => return Some(130),
    };
    eprintln!("{message}");
    Some(75)
}
