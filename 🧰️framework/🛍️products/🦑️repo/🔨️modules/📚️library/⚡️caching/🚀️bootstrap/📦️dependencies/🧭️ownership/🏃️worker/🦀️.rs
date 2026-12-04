use super::{bound, checkpoint, project, SCHEMA};
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;

#[path = "../🧾️frontier/🦀️.rs"]
mod frontier;

fn port(key: &str) -> &'static str {
    SCHEMA["definitions"]["Port"]["const"][key].as_str().expect("dependency owner port")
}

/// 📨 Binds the dependency planner to the executable selected by the native launcher.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(port("environment"), executable);
    #[cfg(unix)]
    command.env(frontier::environment(), executable);
}

/// 🔑 Recognizes only the internal read-only ownership protocol.
pub fn matches(args: &[OsString]) -> bool {
    args.first().is_some_and(|argument| argument.as_encoded_bytes().starts_with(b"--")
        && (argument == port("argument") || argument == frontier::argument()))
}

fn read_request(mut input: impl Read, stop: &impl Fn() -> bool) -> Result<Vec<u8>, &'static str> {
    let maximum = bound("Port", "maximumInputBytes");
    let mut buffer = vec![0_u8; bound("Port", "frameBytes")];
    let mut bytes = Vec::new();
    while bytes.len() <= maximum {
        checkpoint(stop)?;
        let count = input.read(&mut buffer).map_err(|_| "Cannot read Source owner request")?;
        if count == 0 { break; }
        bytes.extend_from_slice(&buffer[..count]);
    }
    if bytes.len() > maximum { return Err("Source owner request byte capacity exceeded"); }
    Ok(bytes)
}

fn run(input: impl Read, mut output: impl Write, stop: &impl Fn() -> bool) -> Result<(), &'static str> {
    let request = read_request(input, stop)?;
    let input = serde_json::from_slice(&request).map_err(|_| "Closed current Source owner input required")?;
    let reply = project(input, stop)?;
    let bytes = serde_json::to_vec(&reply).map_err(|_| "Cannot write canonical Source owner reply")?;
    if bytes.len() + 1 > bound("Port", "maximumOutputBytes") { return Err("Source owner reply byte capacity exceeded"); }
    for frame in bytes.chunks(bound("Port", "frameBytes")) {
        checkpoint(stop)?;
        output.write_all(frame).map_err(|_| "Cannot write Source owner reply")?;
    }
    output.write_all(b"\n").map_err(|_| "Cannot finish Source owner reply")
}

/// 📦 Projects admitted ownership or filters one sealed dependency membership frontier.
pub fn try_run(args: &[OsString], stop: &impl Fn() -> bool) -> Option<i32> {
    if !matches(args) { return None; }
    if args.len() != 1 { return Some(2); }
    if args[0] == frontier::argument() {
        return Some(frontier::run(&stop));
    }
    match run(io::stdin().lock(), io::stdout().lock(), stop) {
        Ok(()) => Some(0),
        Err(_) if stop() => Some(130),
        Err(error) => {
            eprintln!("{error}");
            Some(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn refuses_cancellation_before_publishing_a_frame() {
        let request = br#"{"version":1,"scopes":[{"manifest":"package.json","packages":["p"]}]}"#;
        let mut output = Vec::new();
        let checks = Cell::new(0);
        let stop = || {
            checks.set(checks.get() + 1);
            checks.get() >= 4
        };
        assert_eq!(run(&request[..], &mut output, &stop), Err("dependency ownership planning cancelled"));
        assert!(output.is_empty());
    }

    #[test]
    fn rejects_a_body_beyond_the_closed_transport_bound() {
        let bytes = bound("Port", "maximumInputBytes");
        let mut input = io::repeat(b' ').take((bytes + 1) as u64);
        let mut output = Vec::new();
        assert_eq!(run(&mut input, &mut output, &|| false), Err("Source owner request byte capacity exceeded"));
        assert!(output.is_empty());
    }
}
