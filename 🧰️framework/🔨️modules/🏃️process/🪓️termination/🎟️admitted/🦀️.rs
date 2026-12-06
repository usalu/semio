//! 🎟️ Holds the admitted tree through ordinary completion or cancellation.

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "🐧️unix/🦀️.rs"]
mod unix;
#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod windows;

use std::io;
use std::process::Command;

use std::time::Duration;

/// ⏲️ Reads the two fixed physical wait bounds from the owning termination schema.
pub(super) fn termination_waits() -> (Duration, Duration) {
    const POLICY: &str = include_str!("../🧬️schema/🔣️.json");
    let millis = |key| {
        let (_, value) = POLICY.split_once(key).expect("authored termination key");
        let (_, value) = value.split_once(':').expect("authored termination member");
        let digits = value.trim_start().split(|character: char| !character.is_ascii_digit()).next().unwrap();
        Duration::from_millis(digits.parse().expect("authored termination timeout"))
    };
    (millis(r#""pollMilliseconds""#), millis(r#""graceMilliseconds""#))
}

/// 🛑️ The originating stop, independent of the child's exit status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stop { Interrupt, Terminate, Preempted }

fn latest_stop(previous: Option<Stop>, current: Option<Stop>) -> Option<Stop> {
    if current == Some(Stop::Preempted) { current } else { previous.or(current) }
}

/// 🚦 The outcome after the physical owner has settled the child.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Settlement { Exited(i32), Signaled(i32), Stopped(Stop) }

/// 📊️ Carries an observation collected after the complete admitted tree settles.
pub enum Observed<T> {
    BeforeStart(Stop),
    Reaped { reason: Option<Stop>, observation: T },
}

/// 🧮️ Opens the child for observation and runs its reaper only after the tree settles.
pub fn run_observed<T>(command: Command, stop: &impl Fn() -> Option<Stop>,
    started: impl FnOnce(&mut std::process::Child),
    reaped: impl FnOnce(&mut std::process::Child) -> io::Result<T>) -> io::Result<Observed<T>>
{
    if let Some(reason) = stop() { return Ok(Observed::BeforeStart(reason)); }
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return unix::run(command, stop, started, reaped);
    #[cfg(windows)]
    return windows::run(command, stop, started, reaped);
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Err(io::Error::new(io::ErrorKind::Unsupported, "admitted child owner unavailable"))
}

/// 🛫️ Runs a prepared child with its declared streams and waits for owned descendants.
pub fn run_admitted(command: Command, stop: &impl Fn() -> Option<Stop>) -> io::Result<Settlement> {
    let outcome = run_observed(command, stop, |_| {}, std::process::Child::wait)?;
    Ok(match outcome {
        Observed::BeforeStart(reason) | Observed::Reaped { reason: Some(reason), .. } => Settlement::Stopped(reason),
        Observed::Reaped { reason: None, observation } => {
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                observation.code().map_or_else(|| Settlement::Signaled(observation.signal().unwrap_or(0)), Settlement::Exited)
            }
            #[cfg(windows)]
            return Ok(Settlement::Exited(crate::windows_child::exit_code(observation)));
            #[cfg(not(any(unix, windows)))]
            Settlement::Exited(observation.code().unwrap_or(1))
        }
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
