//! 🧪️ Portable task protocol vectors driven through Rust MCP sessions.

use super::*;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn vectors() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/⏳️tasks.json")).unwrap() }

fn request(session: &Session, id: u64, method: &str, params: Value) -> Value {
    let response = session.dispatch(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}).to_string().as_bytes()).unwrap().unwrap();
    serde_json::from_str(&response).unwrap()
}

fn ready(server: Arc<Server>, peer: &str, sink: Option<Sink>) -> (Arc<Session>, Value) {
    let session = server.connect(peer, sink).unwrap();
    let capabilities = request(&session, 0, "initialize", json!({"protocolVersion":PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"task","version":"1"}}));
    session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#).unwrap();
    (session, capabilities["result"]["capabilities"].clone())
}

fn server(maximum: usize, page: usize) -> Server {
    let limits = Limits { max_tasks: maximum, max_page_items: page, ..Limits::default() };
    let mut server = repository_server(RecordingRepository::new(), Profile::Generic, limits).unwrap();
    server.register_tool(Tool {
        name: "work".into(), task_support: "optional".into(), input_schema: Schema::object(Vec::new(), &[]), ..Default::default()
    }, Box::new(|context, params, progress| {
        let mode = params.arguments.get("mode").and_then(Value::as_str);
        progress.report(context, 0.0, Some(1.0), "working").map_err(|_| HandlerError::tool("progress failed"))?;
        if mode == Some("wait") {
            let deadline = Instant::now() + Duration::from_secs(3);
            while !context.is_cancelled() {
                if Instant::now() >= deadline { return Err(HandlerError::tool("fixture did not cancel task")); }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        Ok(CallToolResult { content: vec![Content::text("answer")], is_error: mode == Some("fail"), ..Default::default() })
    })).unwrap();
    server
}

#[test]
fn task_augmented_calls_emit_progress_and_keep_the_original_result() {
    let vectors = vectors();
    let (sender, received) = std::sync::mpsc::channel();
    let sink: Sink = Arc::new(move |bytes| {
        let _ = sender.send(serde_json::from_slice::<Value>(bytes).unwrap());
        Ok(())
    });
    let (session, capabilities) = ready(Arc::new(server(8, 2)), "results", Some(sink));
    assert_eq!(capabilities["tasks"], vectors["requests"]);
    for (index, row) in vectors["retention"].as_array().unwrap().iter().enumerate() {
        let created = request(&session, index as u64 + 1, "tools/call", json!({"name":"work","task":row["request"]}));
        let task = &created["result"]["task"];
        assert_eq!(task["status"], vectors["task"]["status"]);
        assert_eq!(task["pollInterval"], vectors["task"]["pollInterval"]);
        assert_eq!(task["ttl"], row["ttl"]);
        assert_eq!(task["taskId"].as_str().unwrap().len(), 32);
    }
    let created = request(&session, 5, "tools/call", json!({"name":"work","task":{},"_meta":{"progressToken":"fixture"}}));
    let id = &created["result"]["task"]["taskId"];
    let result = request(&session, 6, "tasks/result", json!({"taskId":id}));
    assert_eq!(result["result"]["content"][0]["text"], "answer");
    assert_eq!(result["result"]["_meta"][vectors["relatedTaskMeta"].as_str().unwrap()]["taskId"], *id);
    assert_eq!(request(&session, 7, "tasks/get", json!({"taskId":id}))["result"]["status"], vectors["outcomes"]["complete"]);
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut progress = false;
    let mut completed = false;
    while !(progress && completed) {
        let message = received.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
        progress |= message["method"] == "notifications/progress" && message["params"]["progressToken"] == "fixture";
        completed |= message["method"] == "notifications/tasks/status" && message["params"]["taskId"] == *id && message["params"]["status"] == vectors["outcomes"]["complete"];
    }
    let first = request(&session, 8, "tasks/list", json!({}));
    let next = request(&session, 9, "tasks/list", json!({"cursor":first["result"]["nextCursor"]}));
    assert_eq!(first["result"]["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(next["result"]["tasks"].as_array().unwrap().len(), 2);
    let synchronous = request(&session, 10, "tools/call", json!({"name":"work"}));
    assert_eq!(synchronous["result"]["content"][0]["text"], "answer");
    session.close().unwrap();
}

#[test]
fn running_tasks_are_bounded_cancellable_and_owned_by_their_session() {
    let vectors = vectors();
    let server = Arc::new(server(2, 8));
    let (first, _) = ready(Arc::clone(&server), "first", None);
    let (second, _) = ready(server, "second", None);
    let create = |session: &Session, id| request(session, id, "tools/call", json!({"name":"work","task":{},"arguments":{"mode":"wait"}}));
    let first_task = create(&first, 1)["result"]["task"]["taskId"].clone();
    let second_task = create(&second, 1)["result"]["task"]["taskId"].clone();
    assert_eq!(create(&first, 2)["error"]["code"], vectors["errors"]["busy"]);
    first.close().unwrap();
    for (index, method) in vectors["ownerOnlyMethods"].as_array().unwrap().iter().enumerate() {
        let reply = request(&second, index as u64 + 20, method.as_str().unwrap(), json!({"taskId":first_task}));
        assert_eq!(reply["error"]["message"], "task not found");
    }
    let listing = request(&second, 2, "tasks/list", json!({}));
    assert_eq!(listing["result"]["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(listing["result"]["tasks"][0]["taskId"], second_task);
    assert_eq!(request(&second, 3, "tasks/get", json!({"taskId":second_task}))["result"]["status"], "working");
    assert_eq!(request(&second, 4, "tasks/cancel", json!({"taskId":second_task}))["result"]["status"], vectors["outcomes"]["cancel"]);
    assert_eq!(request(&second, 5, "tasks/result", json!({"taskId":second_task}))["error"]["code"], vectors["errors"]["cancelled"]);
    assert_eq!(request(&second, 6, "tasks/cancel", json!({"taskId":second_task}))["error"]["code"], vectors["errors"]["invalid"]);
    assert_eq!(request(&second, 7, "tools/call", json!({"name":"ticket_open","task":{}}))["error"]["code"], vectors["errors"]["invalid"]);
    let failed = request(&second, 8, "tools/call", json!({"name":"work","task":{},"arguments":{"mode":"fail"}}));
    let id = &failed["result"]["task"]["taskId"];
    assert_eq!(request(&second, 9, "tasks/result", json!({"taskId":id}))["result"]["isError"], true);
    assert_eq!(request(&second, 10, "tasks/get", json!({"taskId":id}))["result"]["status"], vectors["outcomes"]["fail"]);
}

#[test]
fn task_worker_admission_is_shared_and_releases_after_actual_exit() {
    use std::sync::mpsc::channel;

    let vectors = vectors();
    let fixture = &vectors["workerAdmission"];
    let (started, running) = channel();
    let (release, permit) = channel();
    let permit = Mutex::new(permit);
    let limits = Limits {
        max_handlers: fixture["limits"]["maxHandlers"].as_u64().unwrap() as usize,
        max_tasks: fixture["limits"]["maxTasks"].as_u64().unwrap() as usize,
        ..Limits::default()
    };
    let mut server = repository_server(RecordingRepository::new(), Profile::Generic, limits).unwrap();
    server.register_tool(Tool {
        name: "work".into(), task_support: "optional".into(), input_schema: Schema::object(Vec::new(), &[]), ..Default::default()
    }, Box::new(move |_, params, _| {
        if params.arguments["hold"] == true {
            started.send(()).unwrap();
            permit.lock().unwrap().recv_timeout(Duration::from_secs(3)).unwrap();
        }
        Ok(CallToolResult { content: vec![Content::text("answer")], ..Default::default() })
    })).unwrap();
    let server = Arc::new(server);
    let (first, _) = ready(Arc::clone(&server), "first-worker", None);
    let (second, _) = ready(server, "second-worker", None);
    let create = |session: &Session, id, hold| request(session, id, "tools/call", json!({"name":"work","task":{},"arguments":{"hold":hold}}));

    let initial = create(&first, 1, true);
    let id = &initial["result"]["task"]["taskId"];
    running.recv_timeout(Duration::from_secs(2)).unwrap();
    let overflow = create(&second, 1, false);
    let ping = request(&second, 2, "ping", json!({}));
    let cancelled = request(&first, 2, "tasks/cancel", json!({"taskId":id}));
    let during_cleanup = create(&second, 3, false);
    release.send(()).unwrap();
    first.close().unwrap();
    let recovered = create(&second, 4, false);
    let result = request(&second, 5, "tasks/result", json!({"taskId":recovered["result"]["task"]["taskId"]}));
    let listed = request(&second, 6, "tasks/list", json!({}));
    second.close().unwrap();

    assert_eq!(json!(id.is_string()), fixture["firstAccepted"]);
    assert_eq!(json!(overflow["result"]["task"]["taskId"].is_string()), fixture["overflowAccepted"]);
    assert_eq!(ping["result"], json!({}));
    assert_eq!(cancelled["result"]["status"], vectors["outcomes"]["cancel"]);
    assert_eq!(json!(during_cleanup["error"]["code"] == vectors["errors"]["busy"]), fixture["cancelledWorkerOccupiesSlot"]);
    assert_eq!(overflow["error"]["code"], vectors["errors"]["busy"]);
    assert_eq!(overflow["error"]["message"], fixture["busyMessage"]);
    assert_eq!(during_cleanup["error"], overflow["error"]);
    assert_eq!(json!(recovered["result"]["task"]["taskId"].is_string()), fixture["afterExitAccepted"]);
    assert_eq!(result["result"]["content"][0]["text"], "answer");
    assert_eq!(listed["result"]["tasks"].as_array().unwrap().len(), 1);
}

#[test]
fn task_cancellation_can_reach_stdio_while_its_only_worker_waits_for_the_result() {
    use std::io::{self, Cursor, Read, Write};
    use std::sync::mpsc::{channel, Receiver, Sender};
    struct Input(Receiver<Vec<u8>>, Cursor<Vec<u8>>);
    impl Read for Input {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.1.position() as usize == self.1.get_ref().len() {
                let Ok(bytes) = self.0.recv() else { return Ok(0); };
                self.1 = Cursor::new(bytes);
            }
            self.1.read(buf)
        }
    }
    struct Output(Sender<Value>, Vec<u8>);
    impl Write for Output {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.1.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            let frame = serde_json::from_slice(&self.1).map_err(io::Error::other)?;
            self.1.clear();
            self.0.send(frame).map_err(io::Error::other)
        }
    }
    let vectors = vectors();
    let mut server = server(2, 8);
    server.config.limits.max_handlers = 1;
    let (to_server, input) = channel();
    let (output, from_server) = channel();
    let server = Arc::new(server);
    let worker = {
        let server = Arc::clone(&server);
        std::thread::spawn(move || serve(&server, "task-stdio", Input(input, Cursor::new(Vec::new())), Output(output, Vec::new())))
    };
    let send = |payload: Value| to_server.send(format!("{payload}\n").into_bytes()).unwrap();
    let receive = |id: u64| {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let frame = from_server.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
            if frame["id"] == id { return frame; }
        }
    };
    send(json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"task","version":"1"}}}));
    assert_eq!(receive(0)["result"]["capabilities"]["tasks"], vectors["requests"]);
    send(json!({"jsonrpc":"2.0","method":"notifications/initialized","params":{}}));
    send(json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"work","task":{},"arguments":{"mode":"wait"}}}));
    let id = receive(1)["result"]["task"]["taskId"].clone();
    let deadline = Instant::now() + Duration::from_secs(2);
    while server.handler_stats().1 != 0 {
        assert!(Instant::now() < deadline, "creation request did not settle");
        std::thread::yield_now();
    }
    send(json!({"jsonrpc":"2.0","id":2,"method":"tasks/result","params":{"taskId":id}}));
    let deadline = Instant::now() + Duration::from_secs(2);
    while server.handler_stats().1 == 0 {
        assert!(Instant::now() < deadline, "result waiter did not start");
        std::thread::yield_now();
    }
    send(json!({"jsonrpc":"2.0","id":3,"method":"tasks/cancel","params":{"taskId":id}}));
    let mut responses = BTreeMap::new();
    let deadline = Instant::now() + Duration::from_secs(2);
    while responses.len() < 2 {
        let frame = from_server.recv_timeout(deadline.saturating_duration_since(Instant::now())).unwrap();
        if let Some(id) = frame["id"].as_u64() { responses.insert(id, frame); }
    }
    assert_eq!(responses[&2]["error"]["code"], vectors["errors"]["cancelled"]);
    assert_eq!(responses[&3]["result"]["status"], vectors["outcomes"]["cancel"]);
    drop(to_server);
    worker.join().unwrap().unwrap();
}
