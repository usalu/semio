//! 📮 Couples the native Tectonic probe to the live Print storage issuer.

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Component, Path};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime};

use semio_framework_process_owned_child::{capture_text, drive_tool};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("Print toolchain schema"));
static NEXT: AtomicU64 = AtomicU64::new(0);
const TEMPORARY: &[&str] = &["TMPDIR", "TMP", "TEMP", "SEMIO_DIAGNOSTIC_DIRECTORY"];

fn policy() -> &'static Value { &SCHEMA["$defs"]["VerificationCustody"]["const"] }

fn field(name: &str) -> &'static str { policy()[name].as_str().expect("authored Print custody field") }

fn refusal(message: &'static str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }

fn nonce() -> String {
    let count = NEXT.fetch_add(1, Ordering::Relaxed);
    let at = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let mut hash = semio_framework_hash::Sha256::new();
    hash.update(format!("{}:{at}:{count}", std::process::id()).as_bytes());
    semio_framework_hash::hex_lower(&hash.finalize())[..policy()["tokenCharacters"].as_u64().unwrap() as usize].to_owned()
}

fn frame(reader: &mut impl BufRead, token: &str, kind: &str) -> io::Result<Value> {
    let ceiling = policy()["maximumLineBytes"].as_u64().expect("authored Print custody line limit");
    for _ in 0..1024 {
        let mut line = Vec::new();
        (&mut *reader).take(ceiling + 1).read_until(b'\n', &mut line)?;
        if line.len() as u64 > ceiling || line.last() != Some(&b'\n') { return Err(refusal("Bounded Print custody frame required")); }
        let Some(payload) = line.strip_prefix(field("prefix").as_bytes()) else { continue; };
        let row: Value = serde_json::from_slice(payload).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if row["version"] == policy()["version"] && row["token"] == token && row["kind"] == kind { return Ok(row); }
        return Err(refusal("Matching Print custody frame required"));
    }
    Err(refusal("Print custody frame not received"))
}

fn closed(row: &Value, fields: &[&str]) -> bool {
    row.as_object().is_some_and(|object| object.len() == fields.len() && fields.iter().all(|field| object.contains_key(*field)))
}

fn path<'a>(row: &'a Value, key: &str) -> io::Result<&'a Path> {
    let value = row[key].as_str().ok_or_else(|| refusal("Print custody path required"))?;
    let path = Path::new(value);
    if value.encode_utf16().count() > 256 || !path.is_absolute() ||
        path.components().any(|part| matches!(part, Component::ParentDir)) {
        return Err(refusal("Canonical absolute Print custody path required"));
    }
    Ok(path)
}

fn ready(row: &Value) -> io::Result<(&Path, &Path)> {
    if !closed(row, &["version", "kind", "token", "program", "directory", "temporary"]) {
        return Err(refusal("Closed Print custody descriptor required"));
    }
    let program = path(row, "program")?;
    let directory = path(row, "directory")?;
    if !closed(&row["temporary"], TEMPORARY) || TEMPORARY.iter().any(|name| row["temporary"][*name] != row["directory"]) {
        return Err(refusal("Print scratch environment does not match the retained directory"));
    }
    let name = format!("tectonic{}", std::env::consts::EXE_SUFFIX);
    if program.file_name().and_then(|value| value.to_str()) != Some(name.as_str()) ||
        !program.symlink_metadata().is_ok_and(|facts| facts.is_file()) ||
        !directory.symlink_metadata().is_ok_and(|facts| facts.is_dir()) {
        return Err(refusal("Actual prepared Tectonic executable and scratch directory required"));
    }
    Ok((program, directory))
}

fn command(program: &Path, directory: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(directory).arg(field("probeArgument")).env_remove("SEMIO_SCRIPT_PROCESS_INVOCATION");
    for name in TEMPORARY { command.env(name, directory); }
    command.env("BUN_RUNTIME_TRANSPILER_CACHE_PATH", "0").env("NODE_DISABLE_COMPILE_CACHE", "1");
    command
}

/// 🔍 Returns the author-selected missing-material message for the localized report.
pub fn failure(language: &str) -> &'static str {
    policy()["failure"][language].as_str().expect("authored Print failure")
}

/// 🧷 Runs the native probe while the Print issuer retains live storage and settles only after its physical recheck.
pub fn verify(mut broker: Command, version: &str, cancelled: &(dyn Fn() -> bool + Sync),
    attach: impl Fn(&mut Command) -> io::Result<()>) -> io::Result<bool> {
    let token = nonce();
    broker.env(field("environment"), &token).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
    attach(&mut broker)?;
    let deadline = Instant::now() + Duration::from_millis(policy()["maximumElapsedMilliseconds"].as_u64().unwrap());
    let probing = AtomicBool::new(false);
    let stop_broker = || !probing.load(Ordering::Acquire) && (cancelled() || Instant::now() >= deadline);
    let stop_probe = || cancelled() || Instant::now() >= deadline;
    let mut report = Ok(false);
    let completion = drive_tool(&mut broker, Some(deadline + Duration::from_secs(30)), Some(&stop_broker), || {}, |mut child, _| {
        let output = child.stdout.take().ok_or_else(|| refusal("Owned Print custody output required"))?;
        let mut reader = BufReader::new(output);
        let mut input = child.stdin.take().ok_or_else(|| refusal("Owned Print custody input required"))?;
        report = (|| {
            let frame_ready = frame(&mut reader, &token, field("ready"))?;
            let (program, directory) = ready(&frame_ready)?;
            probing.store(true, Ordering::Release);
            let result = (|| {
                let mut probe = command(program, directory);
                attach(&mut probe)?;
                let capture = capture_text::capture(probe, capture_text::Limits { bytes: 65536, lines: 256 }, &stop_probe)?;
                if let Some(message) = capture.refusal { return Err(io::Error::other(message)); }
                if capture.exit != Some(0) || capture.child_signal.is_some() {
                    return Err(io::Error::other(format!("Tectonic version child exited with status {:?} and signal {:?}",capture.exit,capture.child_signal)));
                }
                if capture.output.trim() != format!("{}{version}", field("versionPrefix")) {
                    return Err(refusal("Prepared Tectonic version mismatch"));
                }
                Ok(true)
            })();
            let request = json!({"version":policy()["version"],"kind":field("release"),"token":token});
            write!(input, "{}{}\n", field("prefix"), request)?;
            drop(input);
            let settled = frame(&mut reader, &token, field("settled"))?;
            if !closed(&settled, &["version", "kind", "token"]) { return Err(refusal("Closed Print custody settlement required")); }
            result
        })();
        probing.store(false, Ordering::Release);
        child.wait()
    })?;
    if completion.exit != Some(0) || completion.child_signal.is_some() || completion.interruption.is_some() || completion.timed_out {
        return Err(refusal("Print custody issuer did not settle"));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn print_custody_frames_are_bounded_and_correlated() {
        let token = "11".repeat(16);
        let encoded = format!("startup\n{}{}\n", field("prefix"),
            json!({"version":1,"kind":field("settled"),"token":token}));
        assert!(closed(&frame(&mut Cursor::new(encoded.clone()), &token, field("settled")).unwrap(), &["version","kind","token"]));
        assert!(frame(&mut Cursor::new(encoded.clone()), "another", field("settled")).is_err());
        assert!(frame(&mut Cursor::new(encoded), &token, field("ready")).is_err());
        let oversized = format!("{}\n", "x".repeat(policy()["maximumLineBytes"].as_u64().unwrap() as usize + 1));
        assert!(frame(&mut Cursor::new(oversized), &token, field("ready")).is_err());
    }
}
