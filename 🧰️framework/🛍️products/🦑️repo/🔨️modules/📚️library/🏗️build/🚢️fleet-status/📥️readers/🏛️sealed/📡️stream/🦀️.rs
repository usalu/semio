//! 📡️ Observes one native drift batch and stops it when its caller stops listening.

use serde_json::{json, Value};
use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc};
use std::time::Duration;

struct Stop(Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) { self.0.store(true, Ordering::Release); }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome { Complete, Stopped }

/// 🛑️ Forwards available drift rows until the worker finishes, the deadline expires or the owner cancels.
pub(super) fn observe(
    remaining: impl Fn() -> Duration,
    cancelled: impl Fn() -> bool,
    run: impl FnOnce(mpsc::Sender<Value>, Arc<AtomicBool>) -> Result<(), String> + Send + 'static,
    mut accept: impl FnMut(Value),
) -> Result<Outcome, String> {
    let active = || !cancelled() && !remaining().is_zero();
    if !active() { return Ok(Outcome::Stopped); }
    let stop = Stop(Arc::new(AtomicBool::new(false)));
    let worker_stop = Arc::clone(&stop.0);
    let (send, receive) = mpsc::channel();
    std::thread::Builder::new().name("fleet-sealed-drift".into()).spawn(move || {
        let error = run(send.clone(), worker_stop).err();
        let _ = send.send(json!({"type": "finished", "error": error}));
    }).map_err(|error| error.to_string())?;
    while active() {
        let message = match receive.recv_timeout(remaining().min(Duration::from_millis(25))) {
            Ok(message) => message,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) if !active() => break,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("sealed drift worker disconnected".into()),
        };
        if !active() { break; }
        match message["type"].as_str() {
            Some("finished") => return match message["error"].as_str() {
                Some(error) => Err(error.into()),
                None => Ok(Outcome::Complete),
            },
            Some("drift") => accept(message),
            _ => {}
        }
    }
    Ok(Outcome::Stopped)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
