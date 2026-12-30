"""🛎️ Turn 11: `daemon stop` reaches a daemon of any protocol, and the command, the gateway and the terminal view call it stopped by one rule: no daemon accepts a connection and the workspace lease is free.

Independent of apply.py; either order. / Unabhängig von apply.py; beliebige Reihenfolge.

Usage / Aufruf: python3 -B stop.py [--check | --apply | --overlay DIR] [--base DIR]"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "go-removal"))
from patch import MODULES, Patch
from guard import replace

patch = Patch()
D = MODULES + "🎛️dashboard/"

lifecycle = D + "🌀️daemon/🚦️lifecycle/🦀️.rs"
patch.edit(lifecycle, "use super::client::{Connection, Message};\n", "use super::client::Connection;\n")
patch.edit(lifecycle, "use super::ipc::{self, ClientMsg, ServerMsg};\n", "use super::ipc::{self, ClientMsg};\n")
patch.edit(lifecycle, "use super::transport::Listener;\n", "use super::transport::{Listener, Stream};\n")
patch.cut(lifecycle, r"^/// 🌇️ Asks the daemon to end its tasks.*?\n}\n(?=\Z)", """const STOP_PATIENCE: Duration = Duration::from_secs(10);

/// 🛎️ Asks the daemon of `root` to end its tasks and itself, again after every hang-up, and returns once it is released. The request goes without a hello, which a daemon of another protocol would answer by no longer reading.
pub fn end_daemon(root: &Path, within: Duration) -> std::io::Result<()> {
    let request = ipc::control_frame(&ClientMsg::Shutdown {})?;
    let mut page = [0u8; 4096];
    let mut view = Stream::connect(root).ok().map(|stream| (stream, 0));
    let deadline = Instant::now() + within;
    while Instant::now() < deadline {
        let open = view.as_mut().is_some_and(|(stream, sent)| {
            if *sent < request.len() {
                match stream.try_write(&request[*sent..]) {
                    Ok(count) => *sent += count,
                    Err(_) => return false,
                }
            }
            !matches!(stream.try_read(&mut page), Ok(Some(0)) | Err(_))
        });
        if !open {
            if super::lease::released(root) { return Ok(()); }
            view = Stream::connect(root).ok().map(|stream| (stream, 0));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Err(std::io::ErrorKind::TimedOut.into())
}

/// 🌇️ Ends the daemon of the workspace and reports what became of it.
pub fn stop(root: &Path, text: &DashboardLabels) -> i32 {
    match Stream::connect(root).and_then(|_| end_daemon(root, STOP_PATIENCE)) {
        Ok(()) => { println!("{}", text.cli_daemon_stopped.as_str()); 0 }
        Err(error) => {
            let detail = if error.kind() == std::io::ErrorKind::TimedOut { text.cli_daemon_stop_timed_out.as_str().to_string() } else { error.to_string() };
            eprintln!("{}", text.cli_daemon_stop_failed.fill(&[("error", &detail)]).into_string());
            1
        }
    }
}
""")

replace(patch, "shutdown", """/// 🌇️ Ends the daemon and answers only once it is released, by the rule the command and the terminal view share; one of another protocol that stays is reported as such.
fn shutdown(gateway: &Gateway) -> Result<(), Failure> {
    let Ok(connection) = gateway.connect() else { return Ok(()) };
    let outcome = compatible(&connection);
    drop(connection);
    dashboard_daemon::lifecycle::end_daemon(&gateway.root, ACTION).or_else(|_| outcome.and(Err(Failure::outcome_unknown("timeout", "the daemon did not stop in time / der Daemon hat nicht rechtzeitig beendet"))))
}
""")

lease = D + "🌀️daemon/🔐️lease/🦀️.rs"
patch.edit(lease, "/// 🔒 Holds the workspace directory and lock until the daemon exits.\n", """/// 🏁️ Whether the daemon of `root` is really gone: it accepts no connection and its lease is free.
pub fn released(root: &Path) -> bool { super::transport::Stream::connect(root).is_err() && WorkspaceLease::acquire(root).is_ok() }

/// 🔒 Holds the workspace directory and lock until the daemon exits.
""")

sessions = D + "🖥️terminal/📡️sessions/🦀️.rs"
patch.edit(sessions, "self.state = LinkState::Stopped; return self.shutdown_since.is_some(); }", "self.state = LinkState::Stopped; return self.shutdown_since.is_some() && dashboard_wire::lease::released(&self.root); }")
patch.edit(sessions, "        if !self.link.enabled { return polled; }\n", """        if !self.link.enabled { return polled; }
        if self.shutdown_since.is_some() && self.link.connection.is_none() {
            polled.quit = dashboard_wire::lease::released(&self.root);
            if polled.quit { (self.state, polled.changed) = (LinkState::Stopped, true); }
            return polled;
        }
""")

fixtures = D + "🧪️tests/🧫️fixtures/✉️ipc/foreign-protocol-refusal"
patch.changed[fixtures + ".json"] = """{
  "refusal": { "status": 409, "code": "protocol" },
  "requests": [
    { "method": "GET", "route": "tasks" },
    { "method": "STREAM", "route": "tasks/watch" },
    { "method": "POST", "route": "daemon", "body": { "action": "start" } }
  ],
  "shutdown": { "method": "POST", "route": "daemon", "body": { "action": "shutdown" } },
  "daemons": [
    { "name": "older", "protocolOffset": -1, "endsAtShutdownRequest": 2 },
    { "name": "newer-and-deaf", "protocolOffset": 1, "endsAtShutdownRequest": null }
  ]
}
"""
patch.changed[fixtures + ".schema.json"] = """{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "required": ["refusal", "requests", "shutdown", "daemons"],
  "additionalProperties": false,
  "definitions": {
    "request": {
      "type": "object",
      "required": ["method", "route"],
      "additionalProperties": false,
      "properties": { "method": { "enum": ["GET", "STREAM", "POST"] }, "route": { "type": "string" }, "body": { "type": "object" } }
    }
  },
  "properties": {
    "refusal": {
      "type": "object",
      "required": ["status", "code"],
      "additionalProperties": false,
      "properties": { "status": { "const": 409 }, "code": { "const": "protocol" } }
    },
    "requests": { "type": "array", "minItems": 1, "items": { "$ref": "#/definitions/request" } },
    "shutdown": { "$ref": "#/definitions/request" },
    "daemons": {
      "type": "array",
      "minItems": 2,
      "items": {
        "type": "object",
        "required": ["name", "protocolOffset", "endsAtShutdownRequest"],
        "additionalProperties": false,
        "properties": { "name": { "type": "string", "minLength": 1 }, "protocolOffset": { "enum": [-1, 1] }, "endsAtShutdownRequest": { "type": ["integer", "null"], "minimum": 1 } }
      }
    }
  }
}
"""

replace(patch, "a_daemon_of_another_protocol_is_named_and_stopped", """#[test]
fn a_daemon_of_another_protocol_is_named_and_stopped() {
    use dashboard_wire::{ipc::{self, ClientMsg, ServerMsg}, transport::Listener};
    let shared: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/✉️ipc/foreign-protocol-refusal.json")).unwrap();
    let cancel = AtomicBool::new(false);
    let named = |failure: Failure, request: &Value| assert_eq!((u64::from(failure.status), failure.code.as_str()), (shared["refusal"]["status"].as_u64().unwrap(), shared["refusal"]["code"].as_str().unwrap()), "{request}");
    for daemon in shared["daemons"].as_array().unwrap() {
        let root = ipc::canonical_path(&workspace());
        let mut listener = Listener::bind(&root).unwrap();
        let protocol = ipc::PROTOCOL.checked_add_signed(daemon["protocolOffset"].as_i64().unwrap() as i32).unwrap();
        let ends_at = daemon["endsAtShutdownRequest"].as_u64();
        let done = Arc::new(AtomicBool::new(false));
        let finished = done.clone();
        let stand_in = std::thread::spawn(move || {
            let greeting = ipc::control_frame(&ServerMsg::Attached { daemon_pid: std::process::id(), protocol, build_id: "other".into() }).unwrap();
            let unknown = ipc::control_frame(&ServerMsg::error(ipc::code::PROTOCOL, "unknown frame kind", None)).unwrap();
            let (mut views, mut requests, mut bytes) = (Vec::new(), 0, [0; 4096]);
            while !finished.load(Ordering::Acquire) && ends_at != Some(requests) {
                while let Ok(Some(mut stream)) = listener.accept() {
                    let _ = stream.try_write(&greeting);
                    views.push((stream, ipc::FrameBuffer::default()));
                }
                views.retain_mut(|(stream, frames)| {
                    match stream.try_read(&mut bytes) {
                        Ok(Some(count)) if count > 0 => frames.extend(&bytes[..count]),
                        Ok(None) => {}
                        _ => return false,
                    }
                    while let Ok(Some((kind, body))) = frames.next_frame() {
                        if kind != ipc::KIND_CONTROL {
                            let _ = stream.try_write(&unknown);
                        } else if matches!(ipc::decode_control::<ClientMsg>(body), Ok(ClientMsg::Shutdown {})) {
                            requests += 1;
                            return false;
                        }
                    }
                    true
                });
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let gateway = Arc::new(Gateway::new(&root, std::env::current_exe().unwrap(), Vec::new()));
        for request in shared["requests"].as_array().unwrap() {
            let route = request["route"].as_str().unwrap();
            let failure = match request["method"].as_str().unwrap() {
                "GET" => gateway.get(route, &Query::new(), &cancel).unwrap_err(),
                "POST" => gateway.post(route, &Query::new(), request["body"].clone(), &cancel).unwrap_err(),
                _ => {
                    assert_eq!(route, "tasks/watch");
                    Stream::open(&gateway, "tasks/watch", Query::new()).worker.join().unwrap().unwrap_err()
                }
            };
            named(failure, request);
        }
        assert!(!stand_in.is_finished(), "{daemon}");
        let shutdown = &shared["shutdown"];
        let outcome = gateway.post(shutdown["route"].as_str().unwrap(), &Query::new(), shutdown["body"].clone(), &cancel);
        match ends_at {
            Some(_) => {
                outcome.unwrap();
                assert!(dashboard_wire::lease::released(&root), "{daemon}");
            }
            None => named(outcome.unwrap_err(), shutdown),
        }
        done.store(true, Ordering::Release);
        stand_in.join().unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
""")

oracle = D + "🎛️console/🛂️gateway/🧪️tests/🟦️.ts"
patch.edit(oracle, ' test("structurally invalid requests",()=>{\n', """ test("a daemon of another protocol",()=>{
  const shared=read(join(here,"..","..","..","🧪️tests","🧫️fixtures","✉️ipc","foreign-protocol-refusal.json")),known=read(join(here,"..","..","..","📱️mobile","tests","failures.json"));
  expect(known.failures).toContainEqual({...shared.refusal,kind:"Outdated"});
  for(const {method,route,body} of [...shared.requests,shared.shutdown]){
   expect(contract["x-routes"][method==="POST"?"POST":"GET"]).toContain(route);
   if(method==="POST")expect(violations(contract["x-requests"][route],body)).toEqual([]);
  }
 });
 test("structurally invalid requests",()=>{
""")

manifest = D + "🌀️daemon/🧪️tests/🏛️laws/📦️packages/🦀️rust/Cargo.toml"
patch.edit(manifest, 'dashboard_fleet = { path = "../../../../../📊️fleet/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-fleet" }\n', 'dashboard_fleet = { path = "../../../../../📊️fleet/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-fleet" }\ndashboard_labels = { path = "../../../../../🖥️terminal/🌐️labels/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-labels" }\n')
patch.edit(manifest, "serde_json = { workspace = true }\n", 'serde_json = { workspace = true }\nui_locale = { path = "../../../../../../../../../🔨️modules/🖱️ui/🌐️locale/📦️packages/🦀️rust", package = "semio-ui-locale" }\n')

lock = patch.read("Cargo.lock")
start = lock.index('name = "semio-framework-repo-dashboard-daemon-laws"')
end = lock.index("]\n", start)
block = lock[start:end]
for added, following in (("semio-framework-repo-dashboard-labels", ' "semio-framework-repo-dashboard-launch",\n'), ("semio-ui-locale", ' "serde_json",\n')):
    if f' "{added}",\n' not in block:
        if block.count(following) != 1:
            raise SystemExit(f"Cargo.lock: the laws entry has no {following!r}")
        block = block.replace(following, f' "{added}",\n' + following)
patch.changed["Cargo.lock"] = lock[:start] + block + lock[end:]

integration = D + "🌀️daemon/🧪️tests/🧊️integration/🦀️.rs"
patch.edit(integration, "fn spawn(view: &mut View, session_id: &str, mode: &str, root: &Path) {", """#[derive(Debug, Clone, Copy, PartialEq)]
enum Older { Listening, Deaf }

/// 🦖️ A daemon of the protocol before this one, as those treat a request: after a hello of another protocol it reads nothing more from that view. A deaf one ignores every request.
fn older_daemon(root: &Path, older: Older, abandon: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
    let lease = lease::WorkspaceLease::acquire(root).unwrap();
    let mut listener = transport::Listener::bind_leased(&lease).unwrap();
    std::thread::spawn(move || {
        let _lease = lease;
        let greeting = ipc::control_frame(&ServerMsg::Attached { daemon_pid: std::process::id(), protocol: ipc::PROTOCOL - 1, build_id: "older".into() }).unwrap();
        let mut views: Vec<(transport::Stream, ipc::FrameBuffer)> = Vec::new();
        let mut page = [0u8; 4096];
        let mut ended = false;
        while !ended && !abandon.load(Ordering::SeqCst) {
            while let Ok(Some(mut view)) = listener.accept() {
                let mut sent = 0;
                while sent < greeting.len() { match view.try_write(&greeting[sent..]) { Ok(count) => sent += count, Err(_) => break } }
                views.push((view, ipc::FrameBuffer::default()));
            }
            views.retain_mut(|(view, buffer)| {
                let open = match view.try_read(&mut page) {
                    Ok(Some(0)) | Err(_) => false,
                    Ok(Some(count)) => { buffer.extend(&page[..count]); true }
                    Ok(None) => true,
                };
                while let Ok(Some((_, payload))) = buffer.next_frame() {
                    match ipc::decode_control::<ClientMsg>(payload) {
                        Ok(ClientMsg::Hello { protocol, .. }) if protocol != ipc::PROTOCOL - 1 => return false,
                        Ok(ClientMsg::Shutdown {}) if older == Older::Listening => ended = true,
                        _ => {}
                    }
                }
                open
            });
            std::thread::sleep(Duration::from_millis(5));
        }
    })
}

#[test]
fn stop_ends_a_daemon_of_another_protocol_and_says_stopped_only_when_it_is_gone() {
    for (older, exit) in [(Older::Listening, 0), (Older::Deaf, 1)] {
        let root = control_root("older-daemon");
        let abandon = Arc::new(AtomicBool::new(false));
        let daemon = older_daemon(&root, older, abandon.clone());
        assert_eq!(lifecycle::stop(&root, dashboard_labels::labels(ui_locale::Locale::En)), exit, "{older:?}");
        assert_eq!(lease::WorkspaceLease::acquire(&root).is_ok(), exit == 0, "{older:?}");
        abandon.store(true, Ordering::SeqCst);
        daemon.join().unwrap();
        remove_root(&root);
    }
}

#[test]
fn a_running_daemon_hears_a_stop_without_a_greeting_and_is_gone_when_stop_returns() {
    let daemon = Daemon::start("stop-unannounced");
    assert_eq!(lifecycle::stop(&daemon.root, dashboard_labels::labels(ui_locale::Locale::De)), 0);
    assert!(lease::WorkspaceLease::acquire(&daemon.root).is_ok());
}

fn spawn(view: &mut View, session_id: &str, mode: &str, root: &Path) {""")

patch.finish()
