"""🔒️ Replaces a function another session also edits only while its text is the one the replacement was written against; anything else is refused with a short difference, and nothing is written."""
import difflib
import hashlib
import re

KNOWN = {
    "connect_or_start": ("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🛂️gateway/🦀️.rs", "^    pub fn connect_or_start\\(&self\\)[^\\n]*\\n.*?^    }\\n",
        "906593b9c9502cd3f8dfb71130bbb1498903011d9452127999543f3d80bdd9f3",
        "    pub fn connect_or_start(&self) -> Result<Connection, Failure> {\n        self.connect().or_else(|_| {\n            dashboard_daemon::lifecycle::spawn_daemon(&self.root, &self.executable)?;\n            self.connect()\n        }).map_err(|error| Failure::new(502, \"daemon_unavailable\", error.to_string()))\n    }\n"),
    "shutdown": ("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🛂️gateway/📋️tasks/🦀️.rs", "^(?:///[^\\n]*\\n)*fn shutdown\\(gateway: &Gateway\\).*?^}\\n",
        "c7e5520e646da81961cd1fb16389623cd9aa5fa17fda4a874ea57c4a3f87ec05",
        "/// 🌇️ Ends the daemon and answers only once none listens: one of another protocol hangs up at once and may miss the request.\nfn shutdown(gateway: &Gateway) -> Result<(), Failure> {\n    let deadline = Instant::now() + ACTION;\n    let mut outcome = Ok(());\n    while Instant::now() < deadline {\n        let Ok(mut connection) = gateway.connect() else { return Ok(()) };\n        outcome = compatible(&connection);\n        let _ = connection.send(&ClientMsg::Shutdown {});\n        while Instant::now() < deadline {\n            let Ok(messages) = connection.receive(TICK) else { break };\n            if messages.iter().any(|message| matches!(message, Message::Control(ServerMsg::Shutdown {}))) { return Ok(()); }\n            if messages.iter().any(|message| matches!(message, Message::Disconnected(_))) { break; }\n        }\n        std::thread::sleep(TICK);\n    }\n    outcome.and(Err(Failure::outcome_unknown(\"timeout\", \"the daemon did not stop in time / der Daemon hat nicht rechtzeitig beendet\")))\n}\n"),
    "a_daemon_of_another_protocol_is_named_and_stopped": ("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🛂️gateway/🧪️tests/🧊️behaviour/🦀️.rs", "^#\\[test\\]\\nfn a_daemon_of_another_protocol_is_named_and_stopped\\(\\) \\{\\n.*?^}\\n",
        "0294fc8c06784585a2512c9d66e772c8aae3d29bf732f6f0602f3c1ff76261e9",
        "#[test]\nfn a_daemon_of_another_protocol_is_named_and_stopped() {\n    use dashboard_wire::{ipc::{self, ClientMsg, ServerMsg}, transport::Listener};\n    let root = ipc::canonical_path(&workspace());\n    let mut listener = Listener::bind(&root).unwrap();\n    let daemon = std::thread::spawn(move || {\n        let deadline = Instant::now() + PATIENCE;\n        let mut requests = 0;\n        while requests < 2 {\n            assert!(Instant::now() < deadline, \"no second shutdown request arrived\");\n            let Some(mut stream) = listener.accept().unwrap() else { std::thread::sleep(Duration::from_millis(5)); continue };\n            let attached = ServerMsg::Attached { daemon_pid: std::process::id(), protocol: ipc::PROTOCOL - 1, build_id: \"previous\".into() };\n            stream.try_write(&ipc::control_frame(&attached).unwrap()).unwrap();\n            let (mut frames, mut bytes, end) = (ipc::FrameBuffer::default(), [0; 4096], Instant::now() + Duration::from_millis(300));\n            while Instant::now() < end {\n                match stream.try_read(&mut bytes) {\n                    Ok(Some(count)) if count > 0 => frames.extend(&bytes[..count]),\n                    Ok(None) => std::thread::sleep(Duration::from_millis(5)),\n                    _ => break,\n                }\n                while let Some((_, body)) = frames.next_frame().unwrap() {\n                    if matches!(ipc::decode_control::<ClientMsg>(body), Ok(ClientMsg::Shutdown {})) { requests += 1; }\n                }\n            }\n        }\n    });\n    let gateway = Arc::new(Gateway::new(&root, std::env::current_exe().unwrap(), Vec::new()));\n    let cancel = AtomicBool::new(false);\n    let named = |failure: Failure| assert_eq!((failure.status, failure.code.as_str()), (409, \"protocol\"));\n    named(gateway.get(\"tasks\", &Query::new(), &cancel).unwrap_err());\n    named(gateway.post(\"daemon\", &Query::new(), json!({\"action\": \"start\"}), &cancel).unwrap_err());\n    let watch = Stream::open(&gateway, \"tasks/watch\", Query::new());\n    named(watch.worker.join().unwrap().unwrap_err());\n    assert!(!daemon.is_finished());\n    gateway.post(\"daemon\", &Query::new(), json!({\"action\": \"shutdown\"}), &cancel).unwrap();\n    daemon.join().unwrap();\n    std::fs::remove_dir_all(&root).unwrap();\n}\n"),
}


def replace(patch, name, new):
    """🧷️ Puts `new` in place of the function `name`, if that is still the function it was written against."""
    path, pattern, digest, expected = KNOWN[name]
    text = patch.read(path)
    found = list(re.finditer(pattern, text, re.S | re.M))
    if len(found) != 1:
        raise SystemExit(f"{name}: found {len(found)} times in {path}; nothing written / nichts geschrieben")
    body = found[0].group()
    if hashlib.sha256(body.encode()).hexdigest() != digest:
        difference = list(difflib.unified_diff(expected.splitlines(), body.splitlines(), "expected / erwartet", "found / gefunden", n=1, lineterm=""))
        raise SystemExit("\n".join([f"{name}: changed in {path}; nothing written / geändert, nichts geschrieben", *difference[:24]]))
    patch.changed[path] = text[:found[0].start()] + new + text[found[0].end():]
