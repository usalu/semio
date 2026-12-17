"""🧾 Check the exact terminal request and result branches with a bounded host Rust probe."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
terminal = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal")
source = (terminal / "📡️sessions/🦀️.rs").read_text()
cases = json.loads((terminal / "🧪️tests/🔬️unit/🖼️window-focus-and-sessions/🧾️task-action-outcome.json").read_text())["cases"]
limit = next(line for line in source.splitlines() if line.startswith("pub const PENDING_LIMIT:"))
send = source[source.index("        let (kind, operation) = match action") : source.index("\n    fn flush_launch_stops")]
ack = source[source.index("            Message::Control(ServerMsg::TaskActionResult"): source.index("            Message::Control(ServerMsg::SessionChanged")]
clear = next(line.strip() for line in source.splitlines() if "self.link.task_actions.clear();" in line)
vectors = []
with sqlite3.connect(":memory:") as oracle:
    for case in cases:
        args = [case[key] for key in ("outcome","request","session","disconnect")]
        result = oracle.execute("select ?='refused' and ?='same' and ?='same' and not ?", args).fetchone()[0]
        assert bool(result) == case["visible"]
        vectors.append("("+",".join(json.dumps(case[key]) for key in (
            "operation","outcome","request","session","duplicate","disconnect","visible",
        ))+")")
types = """
use std::collections::BTreeMap;
use std::io;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Operation { Restart, Stop, Kill }
enum TaskAction { Restart, Stop, Kill }
#[derive(Clone, Copy, PartialEq, Eq)]
enum ErrorCode { StaleTask }
mod dashboard_wire { pub(crate) mod ipc { pub(crate) use super::super::ErrorCode; } }
enum ClientMsg { TaskAction { request_id: String }, Other }
enum TaskActionOutcome { Refused { code: ErrorCode, message: String }, Accepted { session: () } }
enum ServerMsg { TaskActionResult { request_id: String, session_id: String, outcome: TaskActionOutcome } }
enum Message { Control(ServerMsg) }
struct Session;
impl Session {
    fn task_action(&self, _: TaskAction) -> io::Result<ClientMsg> {
        Ok(ClientMsg::TaskAction { request_id: "request".into() })
    }
}
struct Label(&'static str);
impl Label { fn as_str(&self) -> &'static str { self.0 } }
struct Labels { task_action_expired: Label, task_action_queue_full: Label }
impl Labels { fn error(&self, _: Option<ErrorCode>, message: &str) -> String { message.into() } }
static LABELS: Labels = Labels { task_action_expired: Label("expired"), task_action_queue_full: Label("full") };
#[derive(Debug)]
struct Failure(Operation, String);
impl Failure { fn text(op: Operation, detail: String) -> Self { Self(op, detail) } }
#[derive(Default)]
struct Link { task_actions: BTreeMap<String, (String, Operation)> }
#[derive(Default)]
struct Dashboard {
    link: Link,
    sessions: BTreeMap<String, Session>,
    notice: Option<String>,
    failures: Vec<Failure>,
    fail_send: bool,
}
impl Dashboard {
    fn text(&self) -> &'static Labels { &LABELS }
    fn send(&mut self, _: &ClientMsg) -> io::Result<()> {
        if self.fail_send { Err(io::Error::other("fixture disconnected")) } else { Ok(()) }
    }
    fn record_io(&mut self, operation: Operation, error: io::Error) { self.record_failure(Failure(operation,error.to_string())); }
    fn record_failure(&mut self, failure: Failure) { self.failures.push(failure); }
"""
methods = f"""
    fn issue(&mut self, session_id: String, action: &str) {{
        {send}
    fn apply(&mut self, message: Message) {{
        match message {{ {ack} }}
    }}
    fn disconnect(&mut self) {{ {clear} }}
}}
"""
tests = f"""
#[test]
fn routed_action_result_vectors() {{
    let vectors = [{','.join(vectors)}];
    for (action, outcome, request, session, duplicate, disconnect, expected) in vectors {{
        let mut dashboard = Dashboard::default();
        dashboard.sessions.insert("selected".into(), Session);
        dashboard.issue("selected".into(), action);
        if disconnect {{ dashboard.disconnect(); }}
        let reply = || {{
            let outcome = if outcome=="refused" {{ TaskActionOutcome::Refused {{ code: ErrorCode::StaleTask, message: "old".into() }} }}
                else {{ TaskActionOutcome::Accepted {{ session: () }} }};
            Message::Control(ServerMsg::TaskActionResult {{
                request_id: if request=="same" {{ "request" }} else {{ "foreign" }}.into(),
                session_id: if session=="same" {{ "selected" }} else {{ "foreign" }}.into(),
                outcome,
            }})
        }};
        dashboard.apply(reply());
        if duplicate {{ dashboard.apply(reply()); }}
        assert_eq!(dashboard.failures.len(), usize::from(expected));
        if expected {{
            let Failure(kind, detail) = &dashboard.failures[0];
            assert_eq!(kind, &if action=="kill-task" {{ Operation::Kill }} else {{ Operation::Restart }});
            assert_eq!(detail, "expired");
        }}
        let remains = !disconnect && (request!="same" || session!="same");
        assert_eq!(!dashboard.link.task_actions.is_empty(), remains);
    }}
}}

#[test]
fn failed_send_and_full_queue_do_not_create_expected_replies() {{
    let mut dashboard = Dashboard::default();
    dashboard.sessions.insert("selected".into(), Session);
    dashboard.fail_send = true;
    dashboard.issue("selected".into(),"restart-task");
    assert!(dashboard.link.task_actions.is_empty());
    assert_eq!(dashboard.failures.len(), 1);
    dashboard.fail_send = false;
    for id in 0..PENDING_LIMIT {{
        dashboard.link.task_actions.insert(id.to_string(), ("old".into(), Operation::Stop));
    }}
    dashboard.issue("selected".into(),"kill-task");
    assert_eq!(dashboard.link.task_actions.len(), PENDING_LIMIT);
    assert!(!dashboard.link.task_actions.contains_key("request"));
    assert_eq!(dashboard.notice.as_deref(), Some("full"));
}}
"""
harness = "\n".join((limit, types, methods, tests))
with tempfile.TemporaryDirectory(prefix="task-ack-",dir=ticket/"🗑️generated") as work:
    private = Path(work)
    exe = private/("probe.exe" if os.name == "nt" else "probe")
    environment = {**os.environ,"TMPDIR":work,"TMP":work,"TEMP":work}
    compiler = Path(sys.argv[1]).resolve(strict=True)
    subprocess.run([compiler,"--test","--edition=2021","-o",exe,"-"],input=harness,text=True,env=environment,check=True)
    subprocess.run([exe],env=environment,check=True)
