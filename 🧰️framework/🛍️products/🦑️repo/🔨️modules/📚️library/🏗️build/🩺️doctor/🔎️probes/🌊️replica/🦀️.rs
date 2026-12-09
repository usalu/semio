//! 🌊️ The replication backlog of the group store as doctor facts: the replicas behind the declared bound with the busiest source of the events they still have to read, and the ticket files that look like tool output; the one native reader of `repo fleet status` answers it.
//! @see ../../../../🚢️fleet-status/📥️readers/🌊️backlog/🦀️.rs

use super::{Ctx, Input, Outcome};
use crate::repo_cli::fleet::readers::{self, Base};
use semio_framework_repo_doctor::{Json, Q};
use std::{collections::BTreeMap, path::Path, sync::{atomic::{AtomicBool, Ordering}, Arc}, time::Duration};

/// 🧾️ The doctor facts of a fleet reading: its `backlog` fact, or two empty lists when nothing is over; a failed source is the error it reported.
pub fn facts_of(reading: &Json) -> Result<Json, String> {
    if let Some(source) = reading.g("sources").as_array().iter().find(|row| row.g("id").s() == "backlog" && row.g("ok").as_bool() == Some(false)) { return Err(source.g("error").s().to_owned()); }
    let backlog = reading.g("backlog");
    Ok(Json::obj().with("over", Json::Arr(backlog.g("over").as_array().to_vec())).with("toolOutput", Json::Arr(backlog.g("toolOutput").as_array().to_vec())))
}

/// 📋️ Why the store had to be walked in this run: the record that this run published names it, when it was written at or after `since`; nothing when a fresh record served the reading.
pub fn status_of(record: &Path, since: u64) -> Option<Json> {
    let text = std::fs::read_to_string(record).ok()?;
    let row = Json::parse(&text)?;
    (row.g("source").as_str() == Some("reader") && row.g("wallMs").n() >= since as f64).then(|| Json::obj().with("reason", row.g("reason").clone()))
}

/// 📖️ Reads the backlog of the store under the probe deadline; cancelling the run stops the readers.
pub fn read(ctx: &Ctx, input: &Input, store: &Path) -> Result<Outcome, String> {
    let now = crate::repo_cli::session_store::now();
    let timeout = Duration::from_millis(input.deadline_ms.saturating_sub(now).max(1000));
    let mut environment: BTreeMap<String, String> = std::env::vars().collect();
    environment.insert("SEMIO_FLEET_STORE_ROOT".into(), store.to_string_lossy().into_owned());
    let stop = Arc::new(AtomicBool::new(false));
    let base = Base { root: ctx.root.clone(), language: "en".into(), now, origin: None, worker_origin: None, environment: Arc::new(environment), cancelled: stop.clone() };
    let done = AtomicBool::new(false);
    let reading = std::thread::scope(|scope| {
        scope.spawn(|| while !done.load(Ordering::Relaxed) { if (ctx.cancelled)() { stop.store(true, Ordering::Relaxed); } std::thread::sleep(Duration::from_millis(20)); });
        let reading = readers::collect(&base, Some(&["backlog"]), false, timeout);
        done.store(true, Ordering::Relaxed);
        reading
    });
    if (ctx.cancelled)() { return Err("cancelled".into()); }
    let mut facts = facts_of(&reading)?;
    if let Some(status) = status_of(&machine_state::path(&ctx.root, [".cache", "f", "replica-status.json"], &|name| std::env::var(name).ok()), now) { facts.set("status", status); }
    Ok(Outcome::Sections(vec![("replica", facts)]))
}

#[cfg(test)]
#[path = "../../🧪️tests/🌊️replica/🦀️.rs"]
mod tests;
