"""🛑 Test the real cancellation transitions with an in-memory wire and no Cargo dependencies."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

terminal = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal")
path = terminal / "📡️sessions/🦀️.rs"
root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
source = (root / path).read_text()
fixture = terminal / "🧪️tests/🔬️unit/🖼️window-focus-and-sessions/queued-cancellation.json"
compiler = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
cases = json.loads(fixture.read_text())["cases"]

def definition(name):
    for prefix in ("    fn ", "    pub fn "):
        lead = prefix + name + "("
        if lead in source:
            start = source.index(lead)
            return source[start:source.index("\n    }", start) + len("\n    }")]
    raise AssertionError(name)

mounted = "\n".join(definition(name) for name in [
    "cancel_pending_start", "flush_stops", "control_session", "flush_starts", "finish_unconfirmed_start",
])
arms = ",\n".join(f'''({json.dumps(row["name"])}, {str(row["initial"] == "running").lower()},
    &[{",".join(json.dumps(value) for value in row["actions"])}], {str(row["settled"]).lower()},
    &[{",".join(json.dumps(value) for value in row["wire"])}])''' for row in cases)
header = r"""
#![allow(dead_code)]
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SessionStatus { Pending, Running, Stopping, Exited }

#[derive(Clone)]
struct SessionInfo { session_id: String, incarnation: String, status: SessionStatus, started_ms: u64, ended_ms: Option<u64>, pid: Option<u32>, code: Option<i32> }
struct SpawnMember { session_id: String }
enum ClientMsg {
    SpawnGroup { members: Vec<SpawnMember>, requires: Vec<SpawnMember>, receipt: Option<()> },
    TaskAction { request_id: String, session_id: String, incarnation: String, action: TaskAction },
}
struct StopIntent { incarnation: String, request_id: String, confirmed: bool, sent: bool }
#[derive(Clone, Copy)]
enum TaskAction { Stop, Kill, Restart }
impl SessionInfo {
    fn task_action(&self, action: TaskAction) -> std::io::Result<ClientMsg> {
        Ok(ClientMsg::TaskAction { request_id: "action-fixture".into(), session_id: self.session_id.clone(), incarnation: self.incarnation.clone(), action })
    }
}
struct SentStart { message: ClientMsg, state: LaunchState }
#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchState { Awaiting, StopPending, Withdrawn }
#[derive(Default)]
struct Link { pending: VecDeque<ClientMsg>, sent_starts: BTreeMap<String, SentStart>, stops: BTreeMap<String, StopIntent>, restoring: bool }
#[derive(Default)]
struct Dashboard { link: Link, sessions: BTreeMap<String, SessionInfo>, windows: Vec<Window>, outgoing: Vec<&'static str>, notice: Option<String>, connected: bool }
struct Window;
struct Tui;
enum Operation { Start, Stop, Restart, Kill }
const PENDING_LIMIT: usize = 64;
struct Text { start_withdrawn: String, launch_stop_waiting: String, stop_queue_full: String, stop_waiting: String, stop_sent: String, stop_expired: String }
impl Window { fn session(&self) -> Option<&SessionInfo> { None } }
mod dashboard_wire {
    pub mod ipc {
        pub fn fresh_id(_: &str) -> String { "action-fixture".into() }
        pub fn now_ms() -> u64 {
            use std::sync::atomic::{AtomicU64, Ordering};
            static TIME: AtomicU64 = AtomicU64::new(1);
            TIME.fetch_add(1, Ordering::Relaxed)
        }
    }
}

impl Dashboard {
    fn selected_session_id(&self, _: usize) -> Option<&str> { Some("fixture") }
    fn update_session(&mut self, _: &mut Tui, session: SessionInfo) { self.sessions.insert(session.session_id.clone(), session); }
    fn feed(&mut self, _: &mut Tui, _: usize, _: &str) {}
    fn text(&self) -> Text {
        Text { start_withdrawn: String::new(), launch_stop_waiting: String::new(), stop_queue_full: String::new(),
               stop_waiting: String::new(), stop_sent: String::new(), stop_expired: String::new() }
    }
    fn online(&self) -> bool { self.connected }
    fn record_io(&mut self, _: Operation, error: std::io::Error) { panic!("unexpected wire error {error}") }
    fn send(&mut self, message: &ClientMsg) -> std::io::Result<()> {
        self.outgoing.push(match message {
            ClientMsg::SpawnGroup { .. } => "spawn_group",
            ClientMsg::TaskAction { request_id, session_id, incarnation, action } => {
                assert_eq!((request_id.as_str(), session_id.as_str(), incarnation.as_str()), ("action-fixture", "fixture", "instance-1-2-3"));
                match action { TaskAction::Stop => "guarded_stop", TaskAction::Kill => "kill", TaskAction::Restart => "restart" }
            },
        });
        Ok(())
    }
    fn send_start(&mut self, message: ClientMsg) -> Result<(), (ClientMsg, std::io::Error)> {
        self.send(&message).map_err(|error| (message, error))
    }
"""
law = r"""
}

#[test]
fn queued_cancellation_matches_the_neutral_wire_transitions() {
    for (name, running, actions, settles, expected_wire) in VECTORS {
        let mut dashboard = Dashboard { connected: running, ..Dashboard::default() };
        let mut tui = Tui;
        let session = SessionInfo {
            session_id: "fixture".into(), incarnation: if running { "instance-1-2-3".into() } else { String::new() }, status: if running { SessionStatus::Running } else { SessionStatus::Pending },
            started_ms: if running { 10 } else { 0 }, ended_ms: None, pid: running.then_some(42), code: None,
        };
        dashboard.update_session(&mut tui, session);
        if !running {
            dashboard.link.pending.push_back(ClientMsg::SpawnGroup {
                members: vec![SpawnMember { session_id: "fixture".into() }], requires: vec![], receipt: None,
            });
        }
        let mut ended_times = Vec::new();
        for action in actions {
            dashboard.control_session(&mut tui, 0, match *action { "stop" => "stop-task", "kill" => "kill-task", _ => unreachable!() });
            ended_times.push(dashboard.sessions["fixture"].ended_ms);
        }
        dashboard.connected = true;
        dashboard.flush_starts();
        assert_eq!(dashboard.outgoing, expected_wire, "{name}");
        let session = &dashboard.sessions["fixture"];
        if settles {
            assert_eq!(session.status, SessionStatus::Exited, "{name}");
            assert_eq!(session.code, Some(130), "{name}");
            assert!(session.ended_ms.is_some(), "{name}");
            assert!(ended_times.iter().all(|value| *value == session.ended_ms), "{name}");
        } else {
            assert_eq!(session.status, SessionStatus::Running, "{name}");
            assert!(session.ended_ms.is_none(), "{name}");
        }
    }
}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="queued-cancel-", dir=generated) as work:
        scratch = Path(work).resolve()
        src = scratch / "unit.rs"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        vectors = f"const VECTORS: [(&str, bool, &[&str], bool, &[&str]); {len(cases)}] = [{arms}];"
        src.write_text(header + mounted + law + vectors, encoding="utf-8")
        env = {**os.environ, "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        subprocess.run([compiler, "--test", "--edition=2021", str(src), "-o", str(exe)], check=True, env=env)
        raise SystemExit(subprocess.run([exe, "--nocapture"], check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
