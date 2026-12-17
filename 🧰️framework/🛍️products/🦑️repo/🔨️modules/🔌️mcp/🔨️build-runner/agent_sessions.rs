//! 🪪️ Shares one MCP agent session opener per rooted invocation.

use super::Agent;
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex}, time::Duration};

type Key = (PathBuf, Vec<String>);
const CANCELLED: &str = "request cancelled";

#[derive(Clone)]
enum Completion {
    Opened(Result<Agent, String>),
    Abandoned,
}

#[derive(Default)]
struct Flight {
    result: Mutex<Option<Completion>>,
    changed: Condvar,
}

#[derive(Default)]
pub(super) struct Sessions {
    flights: Mutex<BTreeMap<Key, Arc<Flight>>>,
}

struct Opening<'a> {
    sessions: &'a Sessions,
    key: &'a Key,
    flight: Arc<Flight>,
    finished: bool,
}

impl Opening<'_> {
    fn finish(&mut self, completion: Completion) {
        if !matches!(&completion, Completion::Opened(Ok(_))) {
            self.sessions.flights.lock().unwrap_or_else(|e| e.into_inner()).remove(self.key);
        }
        *self.flight.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(completion);
        self.finished = true;
        self.flight.changed.notify_all();
    }
}

impl Drop for Opening<'_> {
    fn drop(&mut self) {
        if !self.finished { self.finish(Completion::Abandoned); }
    }
}

impl Sessions {
    pub(super) fn open(&self, root: &Path, args: &[String], cancelled: impl Fn() -> bool,
        start: impl FnOnce() -> Result<Agent, String>) -> Result<Agent, String> {
        let key = (root.to_owned(), args.to_vec());
        loop {
            if cancelled() { return Err(CANCELLED.into()); }
            let (flight, leader) = {
                let mut entries = self.flights.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(flight) = entries.get(&key) { (Arc::clone(flight), false) }
                else {
                    let flight = Arc::new(Flight::default());
                    entries.insert(key.clone(), Arc::clone(&flight));
                    (flight, true)
                }
            };
            if leader {
                let mut opening = Opening { sessions: self, key: &key, flight, finished: false };
                let result = start();
                let completion = if result.is_err() && cancelled() { Completion::Abandoned }
                    else { Completion::Opened(result.clone()) };
                opening.finish(completion);
                return result;
            }
            let mut result = flight.result.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if cancelled() { return Err(CANCELLED.into()); }
                match &*result {
                    Some(Completion::Opened(result)) => return result.clone(),
                    Some(Completion::Abandoned) => break,
                    None => result = flight.changed.wait_timeout(result, Duration::from_millis(100))
                        .unwrap_or_else(|e| e.into_inner()).0,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "agent_sessions_tests.rs"]
mod tests;
