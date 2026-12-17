//! 🛡️ Establishes the compiler admission wrapper and broker before managed Cargo can start.

use std::io;
use std::path::PathBuf;

pub(super) fn prepare<T>(
    managed: bool,
    broker: &mut Option<T>,
    wrapper: impl FnOnce() -> io::Result<PathBuf>,
    start: impl FnOnce() -> io::Result<T>,
) -> io::Result<Option<PathBuf>> {
    if !managed && broker.is_none() { return Ok(None); }
    let path = wrapper()?;
    if broker.is_none() { *broker = Some(start()?); }
    Ok(Some(path))
}

#[cfg(test)]
#[test]
fn broker_and_wrapper_must_be_ready_before_managed_cargo_can_start() {
    for row in include_str!("../🧪️tests/scheduler.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, managed, held, wrapper, start, expected, wrapper_calls, start_calls, broker_ready] = fields.as_slice() else { panic!("{row}") };
        let mut broker = (*held == "1").then_some(());
        let (mut wrappers, mut starts) = (0, 0);
        let result = prepare(*managed == "1", &mut broker, || {
            wrappers += 1;
            (*wrapper == "ok").then(|| PathBuf::from("repo")).ok_or_else(|| io::Error::other("wrapper"))
        }, || {
            starts += 1;
            (*start == "ok").then_some(()).ok_or_else(|| io::Error::other("broker"))
        });
        if let Ok(Some(path)) = &result { assert_eq!(path, &PathBuf::from("repo"), "{name}"); }
        let outcome = result.as_ref().map_or_else(|error| error.to_string(), |wrapper| if wrapper.is_some() { "managed".to_owned() } else { "unmanaged".to_owned() });
        assert_eq!((outcome.as_str(), wrappers, starts, broker.is_some()), (*expected, wrapper_calls.parse().unwrap(), start_calls.parse().unwrap(), *broker_ready == "1"), "{name}");
    }
}
