//! 📬️ Transfers one private launch to its positively observed detached supervisor.

use super::NAME;
use semio_framework_hash::sha256_hex;
use semio_framework_process_identity::{observe, observe_ancestor, process_tree_relation, OwnerObservation, ProcessTreeRelation};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{atomic::{AtomicU64, Ordering}, mpsc, LazyLock};
use std::time::{Duration, Instant};

#[path = "🚪️worker/🦀️.rs"]
pub(super) mod worker;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🔣️.json")).unwrap()
    ["definitions"]["Policy"]["const"].clone());
static SESSION: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Birth { pid: u64, start_ms: u64, boot_at_ms: u64 }

impl From<OwnerObservation> for Birth {
    fn from(value: OwnerObservation) -> Self {
        Self { pid: value.pid, start_ms: value.start_ms, boot_at_ms: value.boot_at_ms }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct Offer { version: u8, name: String, session: u64, parent: Birth, command_sha256: String }

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Proof { offer: Offer, supervisor: Birth }

fn policy(name: &str) -> u64 { POLICY[name].as_u64().unwrap() }

fn command_fields(command: &Command) -> io::Result<Value> {
    let utf8 = |part: &std::ffi::OsStr| part.to_str().map(str::to_owned).ok_or_else(|| io::ErrorKind::InvalidInput.into());
    let program = utf8(command.get_program())?;
    let args = command.get_args().map(utf8).collect::<io::Result<Vec<_>>>()?;
    let cwd = command.get_current_dir().map(|directory| utf8(directory.as_os_str())).transpose()?;
    let mut environment = command.get_envs().map(|(key, value)| Ok((utf8(key)?, value.map(utf8).transpose()?)))
        .collect::<io::Result<Vec<_>>>()?;
    environment.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    Ok(serde_json::json!([program, args, cwd, environment]))
}

fn command_digest(command: &Command) -> io::Result<String> {
    Ok(sha256_hex(&serde_json::to_vec(&command_fields(command)?)?))
}

fn matches_live(claim: &Birth, live: OwnerObservation) -> bool {
    claim.pid == live.pid && claim.start_ms == live.start_ms
        && claim.boot_at_ms.abs_diff(live.boot_at_ms) <= if cfg!(windows) { 1000 } else { 0 }
}

fn refused() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "Unproven native serve adoption")
}

fn sample(pid: u64) -> io::Result<OwnerObservation> { observe(pid).ok_or_else(refused) }

fn read_frame<T: DeserializeOwned>(input: &mut impl BufRead) -> io::Result<T> {
    let mut frame = Vec::new();
    let maximum = policy("maximumFrameBytes");
    let bytes = input.take(maximum + 1).read_until(b'\n', &mut frame)?;
    if bytes == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
    if bytes as u64 > maximum || frame.last() != Some(&b'\n') { return Err(io::ErrorKind::InvalidData.into()); }
    serde_json::from_slice(&frame).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn write_frame(output: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    if bytes.len() as u64 > policy("maximumFrameBytes") { return Err(io::ErrorKind::InvalidData.into()); }
    output.write_all(&bytes)?;
    output.flush()
}

#[cfg(unix)]
fn detached(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    unsafe extern "C" { fn setsid() -> i32; }
    unsafe { command.pre_exec(|| if setsid() >= 0 { Ok(()) } else { Err(io::Error::last_os_error()) }); }
}

#[cfg(windows)]
fn detached(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0000_0008 | 0x0000_0200);
}

fn time_left(deadline: Instant, cancelled: &impl Fn() -> bool) -> io::Result<Duration> {
    if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
    deadline.checked_duration_since(Instant::now()).ok_or_else(|| io::ErrorKind::TimedOut.into())
}

/// 🧷️ Validates the actual detached child handle before granting the exact launch.
pub(super) fn launch(name: &str, service: &Command, mut supervisor: Command, timeout: Duration, cancelled: &impl Fn() -> bool) -> io::Result<(Child, Proof)> {
    let deadline = Instant::now().checked_add(timeout).ok_or(io::ErrorKind::InvalidInput)?;
    time_left(deadline, cancelled)?;
    if !NAME.is_match(name) { return Err(io::ErrorKind::InvalidInput.into()); }
    let parent = sample(u64::from(std::process::id()))?;
    let offer = Offer { version: policy("version") as u8, name: name.into(),
        session: SESSION.fetch_add(1, Ordering::Relaxed), parent: parent.into(), command_sha256: command_digest(service)? };
    detached(&mut supervisor);
    let mut child = supervisor.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
    match handoff(&mut child, &offer, deadline, cancelled) {
        Ok(proof) => Ok((child, proof)),
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(error)
        }
    }
}

fn handoff(child: &mut Child, offer: &Offer, deadline: Instant, cancelled: &impl Fn() -> bool) -> io::Result<Proof> {
    let mut input = child.stdin.take().ok_or_else(refused)?;
    let output = child.stderr.take().ok_or_else(refused)?;
    write_frame(&mut input, offer)?;
    std::thread::scope(|scope| {
        let (send, receive) = mpsc::sync_channel(1);
        std::thread::Builder::new().spawn_scoped(scope, move || {
            let _ = send.send(read_frame::<Proof>(&mut BufReader::new(output)));
        })?;
        let result = (|| {
            let proof = loop {
                let left = time_left(deadline, cancelled)?;
                match receive.recv_timeout(left.min(Duration::from_millis(policy("pollMilliseconds")))) {
                    Ok(report) => break report?,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Err(refused()),
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
            };
            let supervisor = sample(u64::from(child.id()))?;
            let parent = sample(offer.parent.pid)?;
            if proof.offer != *offer || !matches_live(&proof.supervisor, supervisor) || !matches_live(&offer.parent, parent)
                || process_tree_relation(supervisor, parent) != Some(ProcessTreeRelation::Inside) {
                return Err(refused());
            }
            time_left(deadline, cancelled)?;
            write_frame(&mut input, &proof)?;
            Ok(proof)
        })();
        if result.is_err() { let _ = child.kill(); }
        result
    })
}

/// 📥️ Requires a grant for this exact boot, parent, launch name and supervisor before invoking the owner.
pub(super) fn adopt<T>(name: &str, service: Command, mut input: impl BufRead, mut output: impl Write, own: impl FnOnce(Command) -> io::Result<T>) -> io::Result<T> {
    let offer: Offer = read_frame(&mut input)?;
    let parent = observe_ancestor(offer.parent.pid).filter(|parent| parent.direct).ok_or_else(refused)?;
    if offer.version != policy("version") as u8 || offer.session == 0 || !NAME.is_match(name) ||
        offer.name != name || !matches_live(&offer.parent, parent.owner) || offer.command_sha256 != command_digest(&service)? {
        return Err(refused());
    }
    let supervisor = sample(u64::from(std::process::id()))?;
    let proof = Proof { offer, supervisor: supervisor.into() };
    write_frame(&mut output, &proof)?;
    let grant: Proof = read_frame(&mut input)?;
    if grant != proof { return Err(refused()); }
    drop(input);
    drop(output);
    own(service)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
