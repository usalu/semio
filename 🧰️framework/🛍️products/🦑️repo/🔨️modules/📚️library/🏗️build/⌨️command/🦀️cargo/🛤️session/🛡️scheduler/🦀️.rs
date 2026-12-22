//! 🛡️ Establishes the compiler admission wrapper and broker before managed Cargo can start.
//! A broker carries the memory grant of the Cargo child it was started for (allowance and growth parent), so it serves that booking only: a launch that runs Cargo again under another grant starts a new one.

use std::io;
use std::path::PathBuf;

pub(super) fn prepare<K: PartialEq, T>(
    managed: bool,
    booking: K,
    broker: &mut Option<(K, T)>,
    wrapper: impl FnOnce() -> io::Result<PathBuf>,
    start: impl FnOnce() -> io::Result<T>,
) -> io::Result<Option<PathBuf>> {
    if !managed && broker.is_none() { return Ok(None); }
    let path = wrapper()?;
    if broker.as_ref().is_none_or(|(held, _)| managed && *held != booking) {
        drop(broker.take());
        *broker = Some((booking, start()?));
    }
    Ok(Some(path))
}

#[cfg(test)]
#[test]
fn broker_and_wrapper_must_be_ready_before_managed_cargo_can_start() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/scheduler.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let (name, ok) = (row["name"].as_str().unwrap(), |key: &str| row[key] == "ok");
        let mut broker = row["held"].as_str().map(|booking| (booking, ()));
        let (mut wrappers, mut starts) = (0, 0);
        let result = prepare(row["managed"].as_bool().unwrap(), row["booking"].as_str().unwrap(), &mut broker, || {
            wrappers += 1;
            ok("wrapper").then(|| PathBuf::from("repo")).ok_or_else(|| io::Error::other("wrapper"))
        }, || {
            starts += 1;
            ok("start").then_some(()).ok_or_else(|| io::Error::other("broker"))
        });
        if let Ok(Some(path)) = &result { assert_eq!(path, &PathBuf::from("repo"), "{name}"); }
        let outcome = result.as_ref().map_or_else(|error| error.to_string(), |wrapper| if wrapper.is_some() { "managed".to_owned() } else { "unmanaged".to_owned() });
        assert_eq!(outcome, row["result"].as_str().unwrap(), "{name}");
        assert_eq!((wrappers, starts), (row["wrapperCalls"].as_u64().unwrap(), row["startCalls"].as_u64().unwrap()), "{name}");
        assert_eq!(broker.map(|(booking, ())| booking), row["serves"].as_str(), "{name}");
    }
}
