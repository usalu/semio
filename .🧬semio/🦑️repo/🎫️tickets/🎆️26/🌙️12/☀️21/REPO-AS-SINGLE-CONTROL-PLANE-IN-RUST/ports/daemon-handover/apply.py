"""🤝️ Turn 11: an idle daemon of an older protocol makes way by itself; a busy one says how many tasks it runs and ends after the last one.

Usage / Aufruf: python3 -B apply.py [--check | --apply | --overlay DIR] [--base DIR]"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "go-removal"))
from patch import MODULES, Patch
from guard import replace

patch = Patch()
D = MODULES + "🎛️dashboard/"
here = Path(__file__).resolve().parent
for source in sorted((here / "files").rglob("*")):
    if source.is_file():
        patch.changed[source.relative_to(here / "files").as_posix()] = source.read_text(encoding="utf-8")


def after(name, anchor, addition):
    patch.edit(name, anchor, anchor + addition)


def before(name, anchor, addition):
    patch.edit(name, anchor, addition + anchor)


after(D + "🌀️daemon/🧵️wire/🦀️.rs", '#[path = "../✉️ipc/🦀️.rs"]\npub mod ipc;\n', '\n#[path = "../🤝️handover/🦀️.rs"]\npub mod handover;\n')

ipc = D + "🌀️daemon/✉️ipc/🦀️.rs"
after(ipc, "pub const KIND_INPUT: u8 = 3;\n", "pub const KIND_HANDOVER: u8 = 4;\n")

connection = D + "📎️connection/🦀️.rs"
after(connection, "use super::ipc::{self, ClientMsg, ServerMsg};\n", "use super::handover::Handover;\n")
after(connection, "    daemon_protocol: u32,\n    daemon_build: String,\n    build_tool: Option<String>,\n", "    handover: Option<Handover>,\n")
patch.edit(connection, "daemon_build: build_id, build_tool, root: root.to_path_buf() })", "daemon_build: build_id, build_tool, handover: None, root: root.to_path_buf() })")
before(connection, "    /// 🩺️ How the daemon differs from this client, when it does.\n", """    /// 🔁️ What became of an older daemon on the way to this connection.
    pub fn handover(&self) -> Option<Handover> { self.handover }

    /// 📝️ Records what became of an older daemon.
    pub fn set_handover(&mut self, handover: Handover) { self.handover = Some(handover); }

""")

clients = D + "🌀️daemon/👥️clients/🦀️.rs"
after(clients, "use super::ipc::{self, code, ClientMsg, ErrorCode, ServerMsg, SessionInfo};\n", "use super::handover::{Answer, Question};\n")
after(clients, "    Input(String, Vec<u8>),\n", "    Handover(u32),\n")
before(clients, '            other => Inbound::Rejected(code::PROTOCOL, format!("unknown frame kind {other}")),\n', """            ipc::KIND_HANDOVER => match ipc::decode_control::<Question>(payload) {
                Ok(question) => Inbound::Handover(question.protocol),
                Err(error) => Inbound::Rejected(code::DECODE, error.to_string()),
            },
""")
before(clients, "    /// 📮️ Queues one encoded control frame.\n", """    /// 🤝️ Queues the answer to a client that asked the daemon to make way.
    pub fn tell_handover(&mut self, answer: &Answer) {
        if let Ok(frame) = serde_json::to_vec(answer).map_err(std::io::Error::other).and_then(|payload| ipc::frame(ipc::KIND_HANDOVER, &payload)) { self.push(frame); }
    }

""")

supervisor = D + "🌀️daemon/🧠️supervisor/🦀️.rs"
after(supervisor, "use dashboard_wire::agent_jobs::{self, Job, Observed, Status};\n", "use dashboard_wire::handover;\n")
after(supervisor, "    behind: bool,\n", "    successor: bool,\n")
patch.edit(supervisor, "next_client: 1,", "next_client: 1, successor: false,")
after(supervisor, "        self.advance_groups();\n", "        self.make_way();\n")
after(supervisor, "                    Inbound::Input(session_id, data) => self.deliver(id, ClientMsg::Input { session_id, data }),\n", "                    Inbound::Handover(protocol) => self.hand_over(id, protocol),\n")
patch.edit(supervisor, "if self.workspace_retired && matches!(message, ClientMsg::Spawn", "if (self.workspace_retired || self.shutdown_at.is_some()) && matches!(message, ClientMsg::Spawn")
patch.edit(supervisor, "TaskAction::Restart if self.workspace_retired =>", "TaskAction::Restart if self.workspace_retired || self.shutdown_at.is_some() =>")
before(supervisor, "    fn begin_shutdown(&mut self) {\n", """    fn running_tasks(&self) -> u32 {
        let live = self.sessions.values().filter(|live| live.info.status.live()).count();
        if live == 0 { self.groups.len() as u32 } else { live as u32 }
    }

    fn attached_views(&self, besides: Option<u64>) -> u32 { self.clients.values().filter(|client| Some(client.id) != besides && client.attached && !client.closing).count() as u32 }

    fn hand_over(&mut self, id: u64, protocol: u32) {
        let answer = handover::answer(ipc::PROTOCOL, protocol, self.running_tasks(), self.attached_views(Some(id)));
        self.successor |= protocol > ipc::PROTOCOL;
        if let Some(client) = self.clients.get_mut(&id) { client.tell_handover(&answer); }
        if answer.yielding { self.begin_shutdown(); }
    }

    fn make_way(&mut self) {
        if self.successor && self.running_tasks() == 0 && self.attached_views(None) == 0 { self.begin_shutdown(); }
    }

""")

lifecycle = D + "🌀️daemon/🚦️lifecycle/🦀️.rs"
after(lifecycle, "use super::control;\n", "use super::handover::{self, Handover, Step};\n")
patch.edit(lifecycle, """/// 🔗 A connection to the workspace daemon, which is started first when none runs.
pub fn connect_or_start(root: &Path, executable: &Path) -> std::io::Result<Connection> {
    Connection::connect(root).or_else(|_| spawn_daemon(root, executable))
}
""", """const REPLACEMENT: Duration = Duration::from_secs(15);

/// 🔗 A connection to the workspace daemon, which is started first when none runs. An idle daemon of an older protocol makes way for a new one; a busy one stays, and the connection says what it holds.
pub fn connect_or_start(root: &Path, executable: &Path) -> std::io::Result<Connection> {
    let Ok(mut connection) = Connection::connect(root) else { return spawn_daemon(root, executable) };
    let older = connection.daemon_protocol();
    if older >= ipc::PROTOCOL { return Ok(connection); }
    let answer = handover::ask(root, ipc::PROTOCOL);
    match handover::step(answer, answer.is_some() || Connection::connect(root).is_ok()) {
        Step::Keep => Ok(connection),
        Step::Wait => {
            if let Some(answer) = answer { connection.set_handover(Handover::Waiting { tasks: answer.tasks, views: answer.views }); }
            Ok(connection)
        }
        Step::Replace => {
            drop(connection);
            replace(root, executable, older)
        }
    }
}

fn replace(root: &Path, executable: &Path, older: u32) -> std::io::Result<Connection> {
    let deadline = Instant::now() + REPLACEMENT;
    loop {
        match Connection::connect(root).or_else(|_| spawn_daemon(root, executable)) {
            Ok(mut connection) if connection.daemon_protocol() >= ipc::PROTOCOL => {
                connection.set_handover(Handover::Replaced { protocol: older });
                return Ok(connection);
            }
            last if Instant::now() >= deadline => return last,
            _ => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}
""")

replace(patch, "connect_or_start", """    pub fn connect_or_start(&self) -> Result<Connection, Failure> {
        match self.connect() {
            Ok(connection) if !connection.skew().is_some_and(|skew| skew.incompatible()) => Ok(connection),
            _ => dashboard_daemon::lifecycle::connect_or_start(&self.root, &self.executable).and_then(|_| self.connect()),
        }.map_err(|error| Failure::new(502, "daemon_unavailable", error.to_string()))
    }
""")

sessions = D + "🖥️terminal/📡️sessions/🦀️.rs"
patch.edit(sessions, """                let result = Connection::connect(&root).or_else(|_| {
                    let executable = std::env::current_exe()?;
                    spawn(&root, &executable).map_err(|error| std::io::Error::other(format!("{}: {error}", text.cli_daemon_startup_failed.as_str())))
                });
""", """                let result = match Connection::connect(&root) {
                    Ok(connection) if !connection.skew().is_some_and(|skew| skew.incompatible()) => Ok(connection),
                    _ => std::env::current_exe().and_then(|executable| spawn(&root, &executable).map_err(|error| std::io::Error::other(format!("{}: {error}", text.cli_daemon_startup_failed.as_str())))),
                };
""")
patch.edit(sessions, "self.state = LinkState::Failed(skew.map(|skew| self.text().skew(&skew)).unwrap_or_default());", "self.state = LinkState::Failed(skew.map(|skew| self.text().skew_with(&skew, connection.handover())).unwrap_or_default());")
after(sessions, "                    if let Some(skew) = skew { self.notice = Some(self.text().skew(&skew)); }\n", "                    if let Some(replaced) = connection.handover().and_then(|handover| self.text().replaced(handover)) { self.notice = Some(replaced); }\n")

labels = D + "🖥️terminal/🌐️labels/🦀️.rs"
before(labels, "    replay_truncated: ", """    skew_waiting: "daemon speaks protocol {daemon} but this client speaks {client}; running tasks: {tasks}, other views: {views}; it is replaced by itself when the tasks have ended and the views are closed", "Der Dienst spricht Protokoll {daemon}, dieser Client {client}; laufende Aufgaben: {tasks}, andere Ansichten: {views}; er wird von selbst ersetzt, sobald die Aufgaben beendet und die Ansichten geschlossen sind";
    daemon_replaced: "replaced the idle daemon of protocol {protocol} with a current one", "Der untätige Dienst mit Protokoll {protocol} wurde durch einen aktuellen ersetzt";
""")
before(labels, "    /// 🗣️ What an action does, by the id the keymap states;", """    /// ⏳️ The sentence for a daemon that cannot be served, naming what it still holds when it said so.
    pub fn skew_with(&self, skew: &dashboard_wire::client::Skew, handover: Option<dashboard_wire::handover::Handover>) -> String {
        let Some(dashboard_wire::handover::Handover::Waiting { tasks, views }) = handover else { return self.skew(skew) };
        self.skew_waiting.fill(&[("daemon", &skew.daemon_protocol.to_string()), ("client", &skew.client_protocol.to_string()), ("tasks", &tasks.to_string()), ("views", &views.to_string())]).into_string()
    }

    /// 🔁️ The line that says an older daemon made way.
    pub fn replaced(&self, handover: dashboard_wire::handover::Handover) -> Option<String> {
        let dashboard_wire::handover::Handover::Replaced { protocol } = handover else { return None };
        Some(self.daemon_replaced.fill(&[("protocol", &protocol.to_string())]).into_string())
    }

""")

cli = D + "🧭️cli/🦀️.rs"
patch.edit(cli, "    dashboard_daemon::lifecycle::connect_or_start(&ipc::canonical_path(root), &executable).map_err(|error| voice.say(|text| text.cli_daemon_unreachable.fill(&[(\"error\", &error.to_string())]).into_string()))\n", """    let connection = dashboard_daemon::lifecycle::connect_or_start(&ipc::canonical_path(root), &executable).map_err(|error| voice.say(|text| text.cli_daemon_unreachable.fill(&[("error", &error.to_string())]).into_string()))?;
    if let Some(skew) = connection.skew().filter(|skew| skew.incompatible()) { return Err(voice.say(|text| text.skew_with(&skew, connection.handover()))); }
    if let Some(handover) = connection.handover() { eprintln!("[semio] {}", voice.say(|text| text.replaced(handover).unwrap_or_default())); }
    Ok(connection)
""")

schema = D + "🧬️schema/🌀️daemon/🔣️.json"
patch.edit(schema, '            "input"\n          ],\n', '            "input",\n            "handover"\n          ],\n')
patch.edit(schema, '            "input": {\n              "const": 3\n            }\n', '            "input": {\n              "const": 3\n            },\n            "handover": {\n              "const": 4\n            }\n')
before(schema, '    "Identifier": {\n', """    "HandoverQuestion": {
      "description": "Payload of a `handover` frame from a client: its protocol. No protocol revision changes this shape; members a later revision adds are ignored.",
      "type": "object",
      "required": ["protocol"],
      "properties": { "protocol": { "type": "integer", "minimum": 0 } }
    },
    "HandoverAnswer": {
      "description": "Payload of a `handover` frame from the daemon: its running tasks, the other attached views and whether it ends now. It ends only for a newer client, with neither; asked while it holds some, it ends by itself once it holds none. A daemon that does not know the frame answers with an error.",
      "type": "object",
      "required": ["tasks", "views", "yielding"],
      "properties": { "tasks": { "type": "integer", "minimum": 0 }, "views": { "type": "integer", "minimum": 0 }, "yielding": { "type": "boolean" } }
    },
""")

feature = D + "🧪️tests/✉️ipc/🥒️.feature"
patch.changed[feature] = patch.read(feature).rstrip("\n") + """

  @id-handover-is-decided
  @level-fundamental
  @mode-differential
  Scenario: An older daemon makes way only when it is idle
    Given the daemon's decisions and the client's next steps shared://✉️ipc/daemon-handover.json
    When the native rules decide each of them
    Then an idle daemon yields to a newer client, and a busy, watched or newer one does not
    And the client replaces a daemon that yields or is gone, waits for a busy one and keeps one that does not answer
"""

adapter = D + "🧪️tests/✉️ipc/🦀️.rs"
after(adapter, '    const SKEW: &str = "shared://✉️ipc/skew.json";\n', '    const HANDOVER: &str = "shared://✉️ipc/daemon-handover.json";\n')
after(adapter, "    use semio_framework_repo_dashboard_wire::client::Skew;\n", "    use semio_framework_repo_dashboard_wire::handover::{self, Answer, Step};\n")
before(adapter, "    fn revision(row: &Json, field: &str) -> u32 {", """    /// 🤝️ What the native rules decide for the daemon and then for the client.
    pub fn handover(ctx: &Context<'_>) -> Result<Outcome, String> {
        let rows = ctx.input_json(HANDOVER)?;
        let decisions = items(rows.get("decisions")).iter().map(|row| {
            let answer = handover::answer(revision(row, "own"), revision(row, "asker"), revision(row, "tasks"), revision(row, "views"));
            object(vec![("name", text(&row.str("name"))), ("yielding", flag(answer.yielding))])
        }).collect();
        let steps = items(rows.get("steps")).iter().map(|row| {
            let answer: Option<Answer> = row.get("answer").and_then(|answer| serde_json::from_str(&answer.to_string()).ok());
            let step = match handover::step(answer, matches!(row.get("serving"), Some(Json::Bool(true)))) { Step::Keep => "keep", Step::Wait => "wait", Step::Replace => "replace" };
            object(vec![("name", text(&row.str("name"))), ("step", text(step))])
        }).collect();
        Ok(Outcome::projection(object(vec![("decisions", list(decisions)), ("steps", list(steps))])))
    }

""")
patch.edit(adapter, '        .subject("skew-is-described", subject::skew);', '        .subject("skew-is-described", subject::skew)\n        .subject("handover-is-decided", subject::handover);')

oracle = D + "🧪️tests/✉️ipc/🟦️.ts"
after(oracle, 'const SKEW = "shared://✉️ipc/skew.json";\n', 'const HANDOVER = "shared://✉️ipc/daemon-handover.json";\n')
before(oracle, '    "skew-is-described": {\n', """    "handover-is-decided": {
      oracle: (ctx) => {
        type Answer = { tasks: number; views: number; yielding: boolean };
        const rows = committed<{ decisions: { name: string; own: number; asker: number; tasks: number; views: number }[]; steps: { name: string; answer: Answer | null; serving: boolean }[] }>(ctx, HANDOVER);
        const { definitions } = schemaOf(ctx) as unknown as { definitions: object };
        const conforms = new Ajv({ strict: false }).compile({ definitions, $ref: "#/definitions/HandoverAnswer" });
        for (const { answer } of rows.steps) if (answer !== null && !conforms(answer)) throw new Error(`answer outside the schema: ${JSON.stringify(answer)}`);
        const decisions = rows.decisions.map((row) => ({ name: row.name, yielding: row.asker > row.own && row.tasks + row.views === 0 }));
        const steps = rows.steps.map((row) => ({ name: row.name, step: row.answer ? (row.answer.yielding ? "replace" : "wait") : row.serving ? "keep" : "replace" }));
        return { projection: { decisions, steps } };
      },
    },
""")

integration = D + "🌀️daemon/🧪️tests/🧊️integration/🦀️.rs"
before(integration, "fn spawn(view: &mut View, session_id: &str, mode: &str, root: &Path) {", """fn ends(daemon: &Daemon) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if daemon.thread.as_ref().is_some_and(std::thread::JoinHandle::is_finished) { return true; }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn an_idle_daemon_makes_way_only_for_a_newer_client_even_for_two_at_once() {
    let daemon = Daemon::start("handover-idle");
    assert_eq!(handover::ask(&daemon.root, ipc::PROTOCOL).map(|answer| answer.yielding), Some(false));
    let askers: Vec<_> = (0..2).map(|_| { let root = daemon.root.clone(); std::thread::spawn(move || handover::ask(&root, ipc::PROTOCOL + 1)) }).collect();
    let answers: Vec<_> = askers.into_iter().map(|asker| asker.join().unwrap()).collect();
    assert!(answers.iter().flatten().all(|answer| answer.yielding) && answers.iter().any(Option::is_some), "{answers:?}");
    assert!(ends(&daemon));
}

#[test]
fn a_busy_or_watched_daemon_stays_and_makes_way_once_it_holds_nothing() {
    let daemon = Daemon::start("handover-busy");
    let mut operator = daemon.view();
    operator.send(&ClientMsg::Attach { client_id: "handover-operator".into(), resume: Some(vec![]) });
    spawn(&mut operator, "held", "sleep", &daemon.root);
    assert!(operator.until(Duration::from_secs(5), |view| view.sessions.get("held").is_some_and(|session| session.status == SessionStatus::Running)));
    assert_eq!(handover::ask(&daemon.root, ipc::PROTOCOL + 1), Some(handover::Answer { tasks: 1, views: 1, yielding: false }));
    operator.send(&ClientMsg::TaskAction { request_id: "end".into(), session_id: "held".into(), incarnation: operator.session("held").incarnation, action: ipc::TaskAction::Kill });
    assert!(operator.until(Duration::from_secs(10), |view| view.sessions.get("held").is_some_and(|session| !session.status.live())));
    assert_eq!(handover::ask(&daemon.root, ipc::PROTOCOL + 1).map(|answer| (answer.tasks, answer.yielding)), Some((0, false)));
    drop(operator);
    assert!(ends(&daemon));
}

""")
after(integration, "use client::{Connection, Message};\n", "use dashboard_wire::handover;\n")

patch.finish()
