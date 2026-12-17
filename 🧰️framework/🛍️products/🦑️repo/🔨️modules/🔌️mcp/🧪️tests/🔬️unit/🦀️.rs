use super::*;

fn session(profile: Profile) -> Arc<Session> {
    let server = Arc::new(repository_server(RecordingRepository::new(), profile, Limits::default()).expect("server"));
    server.connect("test", None).expect("session")
}

fn ready(profile: Profile) -> Arc<Session> {
    let session = session(profile);
    let _ = session.dispatch(br#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#).expect("initialize");
    let _ = session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#).expect("initialized");
    session
}

#[test]
fn sha256_matches_the_published_vectors() {
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
}

#[test]
fn sha256_matches_independent_padding_boundary_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/sha256.json")).unwrap();
    let scale = fixture["pattern"][0].as_u64().unwrap() as usize;
    let offset = fixture["pattern"][1].as_u64().unwrap() as usize;
    for row in fixture["vectors"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let data: Vec<u8> = (0..length).map(|index| (index * scale + offset) as u8).collect();
        let expected = row["sha256"].as_str().unwrap();
        assert_eq!(sha256_hex(&data), expected, "{length} bytes (hex)");
        let actual: String = sha256(&data).iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(actual, expected, "{length} bytes (raw)");
    }
}

#[test]
fn the_authored_event_chain_is_byte_identical() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔗️event-chain.json")).unwrap();
    let inputs: Vec<EventInput> = fixture["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| EventInput {
            kind: row["kind"].as_str().unwrap().into(),
            peer: row["peer"].as_str().unwrap().into(),
            generation: row["generation"].as_u64().unwrap(),
            request_id: row["requestId"].as_str().unwrap_or("").into(),
            payload: row["payload"].as_str().unwrap().into(),
        })
        .collect();
    let log = EventLog::new(0, 0);
    log.commit(&inputs).unwrap();
    assert_eq!(log.snapshot(), fixture["jsonl"].as_str().unwrap());
    let routed = EventLog::new(0, 0);
    let mut normalized = inputs;
    for input in &mut normalized {
        input.payload = compact(input.payload.as_bytes());
    }
    routed.commit_compacted(normalized.clone()).unwrap();
    assert_eq!(routed.snapshot(), log.snapshot());
    normalized.last_mut().unwrap().payload = "{".to_owned();
    assert!(routed.commit_compacted(normalized).is_err());
    assert_eq!(routed.snapshot(), log.snapshot());
    assert!(replay_events(&log.snapshot(), 0, 0).is_ok());
}

#[test]
fn initialize_ignores_unknown_members() {
    let session = session(Profile::Claude);
    let response = session
        .dispatch(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{"roots":{"listChanged":true},"elicitation":{},"tasks":{"requests":{}}},"clientInfo":{"name":"claude-code","title":"Claude Code","version":"2.0.0"}}}"#)
        .expect("dispatch")
        .expect("response");
    assert!(response.contains(r#""protocolVersion":"2025-06-18""#), "{response}");
    assert!(response.contains(r#""name":"repo""#), "{response}");
    assert!(!response.contains("error"), "{response}");
}

#[test]
fn tool_arguments_stay_closed() {
    assert!(decode_arguments(&serde_json::json!({"emoji": "x"}), &["emoji"]).is_ok());
    assert!(decode_arguments(&serde_json::json!({"emoji": "x", "surprise": 1}), &["emoji"]).is_err());
}

#[test]
fn every_profile_advertises_its_own_surface() {
    for (profile, name) in [(Profile::Generic, "repo"), (Profile::Cursor, "repo"), (Profile::Kiro, "repo"), (Profile::Copilot, "repo"), (Profile::Claude, "repo"), (Profile::Codex, "repo")] {
        assert_eq!(profile.server_name(), name);
        let open = &tool_schemas(profile).into_iter().find(|tool| tool.name == "ticket_open").expect("ticket_open").input_schema;
        assert_eq!(open.properties.contains_key("plan_id"), matches!(profile, Profile::Copilot | Profile::Claude | Profile::Codex));
        assert_eq!(open.properties.contains_key("spec_id"), profile == Profile::Kiro);
    }
}

#[test]
fn listings_are_sorted_and_complete() {
    let session = ready(Profile::Generic);
    for (method, field, expected) in [("tools/list", "tools", TOOL_NAMES.len()), ("prompts/list", "prompts", PROMPT_NAMES.len()), ("resources/list", "resources", RESOURCE_URIS.len())] {
        let response = session.dispatch(format!(r#"{{"jsonrpc":"2.0","id":"{method}","method":"{method}","params":{{}}}}"#).as_bytes()).expect("dispatch").expect("response");
        let parsed: serde_json::Value = serde_json::from_str(&response).expect("json");
        assert_eq!(parsed["result"][field].as_array().expect("array").len(), expected, "{method}");
    }
}

#[test]
fn unknown_envelope_members_are_rejected() {
    let session = ready(Profile::Generic);
    let response = session.dispatch(br#"{"jsonrpc":"2.0","id":4,"method":"ping","unexpected":true}"#).expect("dispatch").expect("response");
    assert_eq!(response, r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"invalid request"}}"#);
}

#[test]
fn the_event_chain_is_verifiable() {
    let session = ready(Profile::Generic);
    let _ = session.dispatch(br#"{"jsonrpc":"2.0","id":9,"method":"ping","params":{}}"#).expect("dispatch");
    let snapshot = session.server.events().snapshot();
    let replayed = replay_events(&snapshot, 0, 0).expect("replay");
    assert!(replayed.len() >= 4);
    assert_eq!(replayed[0].kind, "session.opened");
    assert!(replayed[0].previous.is_empty());
    for pair in replayed.windows(2) {
        assert_eq!(pair[1].previous, pair[0].hash);
        assert_eq!(pair[1].sequence, pair[0].sequence + 1);
    }
}

#[test]
fn a_broken_chain_is_refused() {
    let session = ready(Profile::Generic);
    let snapshot = session.server.events().snapshot();
    let tampered = snapshot.replacen("session.opened", "session.tampered", 1);
    assert!(replay_events(&tampered, 0, 0).is_err());
}

#[test]
fn the_g2_golden_vectors_match_byte_for_byte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/2️⃣g2-contract.json")).expect("fixture");
    assert_eq!(fixture["schema"], "semio.mcp.contract/1");
    assert_eq!(fixture["protocolVersion"], PROTOCOL_VERSION);
    for vector in fixture["vectors"].as_array().expect("vectors") {
        let name = vector["name"].as_str().expect("name");
        let server = Arc::new(contract_server(Limits::default()).expect("server"));
        let session = server.connect("fixture", None).expect("session");
        if vector["ready"].as_bool().unwrap_or(false) {
            let request = format!(r#"{{"jsonrpc":"2.0","id":"init","method":"initialize","params":{{"protocolVersion":"{PROTOCOL_VERSION}","capabilities":{{}},"clientInfo":{{"name":"test","version":"1"}}}}}}"#);
            let _ = session.dispatch(request.as_bytes()).expect("initialize");
            let _ = session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#).expect("initialized");
        }
        let response = session.dispatch(vector["request"].as_str().expect("request").as_bytes()).expect("dispatch").unwrap_or_default();
        assert_eq!(response, vector["response"].as_str().expect("response"), "vector {name}");
    }
}

#[test]
fn the_entrypoint_contract_holds() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚪️entrypoint-contract.json")).expect("fixture");
    assert_eq!(fixture["schema"], "semio.repo.mcp.entrypoint/1");
    assert_eq!(fixture["profileEnvironment"], PROFILE_ENVIRONMENT);
    let versions: Vec<&str> = fixture["protocolVersions"].as_array().expect("versions").iter().map(|value| value.as_str().expect("version")).collect();
    assert_eq!(versions, SUPPORTED_PROTOCOL_VERSIONS.to_vec());
    for profile in fixture["profiles"].as_array().expect("profiles") {
        let parsed = Profile::parse(profile["slug"].as_str().expect("slug")).expect("profile");
        assert_eq!(parsed.kind(), profile["kind"].as_str().expect("kind"));
        assert_eq!(parsed.server_name(), profile["serverName"].as_str().expect("serverName"));
    }
}

#[test]
fn reopen_prompt_schema_matches_shared_contract() {
    let shared: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).expect("schema");
    let expected = &shared["$defs"]["TicketReopenArguments"];
    for profile in [Profile::Generic, Profile::Cursor, Profile::Kiro, Profile::Copilot, Profile::Claude, Profile::Codex] {
        let tool = tool_schemas(profile).into_iter().find(|tool| tool.name == "ticket_reopen").expect("tool");
        let advertised: serde_json::Value = serde_json::from_str(&tool.input_schema.json().text()).expect("advertised schema");
        assert_eq!(advertised["required"], expected["required"]);
        for key in ["type", "minLength", "pattern"] {
            assert_eq!(advertised["properties"]["prompt"][key], expected["properties"]["prompt"][key]);
        }
    }
}

#[test]
fn go_json_escaping_is_reproduced() {
    assert_eq!(J::Str("a<b>c&d".to_string()).text(), r#""a\u003cb\u003ec\u0026d""#);
    assert_eq!(compact(b"{ \"a\" : [ 1 , 2 ] }"), r#"{"a":[1,2]}"#);
}

#[test]
fn resource_content_matches_shared_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚪️entrypoint-contract.json")).expect("fixture");
    for expected in fixture["resourceContents"].as_array().expect("contents") {
        let content = ResourceContent {
            uri: expected["uri"].as_str().expect("uri").to_string(),
            mime_type: expected["mimeType"].as_str().unwrap_or_default().to_string(),
            text: expected["text"].as_str().unwrap_or_default().to_string(),
            blob: expected["blob"].as_str().unwrap_or_default().to_string(),
        };
        let sources = [("uri", &content.uri), ("mimeType", &content.mime_type), ("text", &content.text), ("blob", &content.blob)]
            .map(|(key, value)| (key, value.as_ptr()));
        let wire = content.into_json();
        if let J::Obj(fields) = &wire {
            for (key, pointer) in sources {
                if let Some((_, J::Str(value))) = fields.iter().find(|(name, _)| name == key) {
                    if !value.is_empty() { assert_eq!(value.as_ptr(), pointer, "resource handler allocation: {key}"); }
                }
            }
        }
        let actual: serde_json::Value = serde_json::from_str(&wire.text()).expect("serialized content");
        assert_eq!(&actual, expected);
    }
}

#[test]
fn tool_response_reuses_owned_payloads() {
    let payload = "x".repeat(4096);
    let structured = format!("{{\"result\":\"{payload}\"}}");
    let text_ptr = payload.as_ptr();
    let structured_ptr = structured.as_ptr();
    let result = CallToolResult {
        content: vec![Content { text: payload, ..Content::text("") }],
        structured_content: Some(structured),
        ..Default::default()
    };
    let J::Obj(fields) = result.into_json() else { panic!("tool result") };
    let (_, J::Arr(content)) = &fields[0] else { panic!("content") };
    let J::Obj(item) = &content[0] else { panic!("content item") };
    let (_, J::Str(text)) = &item[1] else { panic!("text") };
    let (_, J::Raw(raw)) = &fields[1] else { panic!("structured content") };
    assert_eq!(text.as_ptr(), text_ptr);
    assert_eq!(raw.as_ptr(), structured_ptr);
}

#[test]
fn tool_result_shape_matches_shared_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧱️tool-result-shape.json")).expect("fixture");
    for vector in fixture["vectors"].as_array().expect("vectors") {
        let result = CallToolResult {
            content: vector["content"].as_array().map(|items| items.iter().map(|item| Content::text(item["text"].as_str().expect("text"))).collect()).unwrap_or_default(),
            structured_content: vector["structured"].as_str().map(str::to_string),
            is_error: vector["isError"].as_bool().unwrap_or(false),
            output_schema_declared: vector["outputSchema"].as_bool().unwrap_or(false),
        };
        let actual: serde_json::Value = serde_json::from_str(&result.into_json().text()).expect("serialized result");
        assert_eq!(actual, vector["expected"], "{}", vector["name"]);
    }
    let declared: serde_json::Value = serde_json::from_str(&Tool::result_output_schema().json().text()).expect("serialized output schema");
    assert_eq!(declared, fixture["outputSchema"]);
}

#[test]
fn stdio_frames_match_the_byte_limit_across_read_boundaries() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stdio-frames.json")).unwrap();
    for case in cases.as_array().unwrap() {
        for capacity in 1..=4 {
            let wire = case["wire"].as_str().unwrap();
            let mut reader = BufReader::with_capacity(capacity, wire.as_bytes());
            let mut frames = Vec::new();
            let mut payload = Vec::new();
            loop {
                match entrypoint::read_frame(&mut reader, case["limit"].as_u64().unwrap() as usize, &mut payload) {
                    Ok(true) => frames.push(String::from_utf8(payload.clone()).unwrap()),
                    Ok(false) => { assert_eq!(serde_json::json!(frames), case["frames"]); break; }
                    Err(Error::PayloadTooLarge) => { assert_eq!(case["error"], "oversize"); break; }
                    Err(error) => panic!("{error}"),
                }
            }
        }
    }
}

#[test]
fn committing_an_event_batch_matches_the_independent_hash_and_byte_limit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/event-batch.json")).unwrap();
    let rows = fixture["events"].as_array().unwrap();
    let inputs: Vec<_> = rows.iter().map(|row| {
        let mut event = EventInput::new(row["kind"].as_str().unwrap(), fixture["peer"].as_str().unwrap(),
            fixture["generation"].as_u64().unwrap(), row["payload"].as_str().unwrap().to_owned());
        event.request_id = row["requestId"].as_str().unwrap().to_owned();
        event
    }).collect();
    let bytes = fixture["jsonlBytes"].as_u64().unwrap() as usize;
    let log = EventLog::new(bytes, rows.len());
    log.commit(&inputs).unwrap();
    assert_eq!(log.snapshot().len(), bytes);
    let events = replay_events(&log.snapshot(), bytes, rows.len()).unwrap();
    for (event, row) in events.iter().zip(rows) {
        assert_eq!(event.hash, row["hash"].as_str().unwrap());
    }
    let short = EventLog::new(bytes - 1, rows.len());
    assert!(matches!(short.commit(&inputs), Err(Error::Limit)));
    assert!(short.snapshot().is_empty());
    assert!(short.events().is_empty());
}

#[test]
fn queued_request_keeps_its_id_and_commits_one_exchange() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/handler-queue.json")).unwrap();
    let session = ready(Profile::Generic);
    let payload = serde_json::to_vec(&vector["request"]).unwrap();
    let before = session.server.events().events().len();
    let reply = session.reject(&payload, session.decode_request(&payload), RpcError::new(CODE_SERVER_BUSY, "handler queue full")).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&reply).unwrap(), vector["response"]);
    assert_eq!(session.server.events().events().len(), before + 2);
}

#[test]
fn shared_handler_queue_reserves_each_available_slot_once() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/handler-queue.json")).unwrap();
    for row in vector["admission"].as_array().unwrap() {
        let limits = Limits { max_handlers: row["limit"].as_u64().unwrap() as usize, ..Limits::default() };
        let server = repository_server(RecordingRepository::new(), Profile::Generic, limits).unwrap();
        let requests = row["requests"].as_u64().unwrap() as usize;
        let admitted = row["admitted"].as_i64().unwrap();
        let barrier = std::sync::Barrier::new(requests);
        for _ in 0..2 {
            let count = std::thread::scope(|scope| {
                let peers: Vec<_> = (0..requests).map(|_| scope.spawn(|| {
                    barrier.wait();
                    server.reserve_handler_queue_slot()
                })).collect();
                peers.into_iter().map(|peer| i64::from(peer.join().unwrap())).sum::<i64>()
            });
            assert_eq!(count, admitted);
            assert_eq!(server.handler_stats().2, admitted);
            server.handler_queued.fetch_sub(admitted, Ordering::SeqCst);
        }
    }
}

mod build_surface {
    use crate::*;
    use serde_json::{json, Value};

    #[test]
    fn published_surface_lists_exactly_the_shared_tools_through_mcp() {
        let vectors: Value = serde_json::from_str(include_str!("../🧫️fixtures/🏗️build-surface.json")).unwrap();
        let mut server = repository_server(RecordingRepository::new(), Profile::Generic, Limits::default()).unwrap();
        let surface = BuildSurface::embedded().unwrap();
        assert_eq!(json!(surface.tools.iter().map(|tool| &tool.schema.name).collect::<Vec<_>>()), vectors["tools"]);
        surface.register(&mut server, |tool, _, _, _, _| {
            Err(HandlerError::tool(&format!("registered {}", tool.schema.name)))
        }).unwrap();
        let session = Arc::new(server).connect("catalogue", None).unwrap();
        assert!(session.server.tools.values().all(|tool| tool.discovery.get().is_none()));
        let send = |payload: Value| -> Value {
            let response = session.dispatch(payload.to_string().as_bytes()).unwrap();
            response.map_or(Value::Null, |frame| serde_json::from_str(&frame).unwrap())
        };
        send(json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion": PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"catalogue","version":"1"}}}));
        send(json!({"jsonrpc":"2.0","method":"notifications/initialized","params":{}}));
        let mut tools = Vec::new();
        let mut cursor = Value::Null;
        for id in 1..=3 {
            let params = if cursor.is_null() { json!({}) } else { json!({"cursor": cursor}) };
            let result = send(json!({"jsonrpc":"2.0","id":id,"method":"tools/list","params":params}));
            tools.extend(result["result"]["tools"].as_array().unwrap().iter().cloned());
            assert_eq!(session.server.tools.values().filter(|tool| tool.discovery.get().is_some()).count(), tools.len());
            cursor = result["result"]["nextCursor"].clone();
            if cursor.is_null() { break; }
        }
        let published: Vec<&str> = tools.iter().filter(|tool| tool["annotations"].is_object()).map(|tool| tool["name"].as_str().unwrap()).collect();
        assert_eq!(json!(published), vectors["tools"]);
        let run = tools.iter().find(|row| row["name"] == "run").unwrap();
        assert_eq!(run["inputSchema"]["properties"]["tool"]["enum"], json!(["nx", "bazel", "semio"]));
        assert_eq!(run["inputSchema"]["required"], json!(["target"]));
        assert_eq!(run["inputSchema"]["additionalProperties"], false);
        assert_eq!(run["annotations"]["readOnlyHint"], false);
        assert_eq!(run["execution"]["taskSupport"], "optional");
        let graph = tools.iter().find(|row| row["name"] == "graph").unwrap();
        assert_eq!(graph["inputSchema"]["properties"]["graph_policy"]["default"], "current");
        assert!(graph["inputSchema"]["properties"]["json"].is_null());

        let result = send(json!({"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"repo://build-surface"}}));
        let listing: Value = serde_json::from_str(result["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(listing["version"], 1);
        assert_eq!(json!(listing["tools"].as_array().unwrap().iter().map(|row| row["tool"].as_str().unwrap()).collect::<Vec<_>>()), vectors["tools"]);
        assert!(listing["excluded"].as_array().unwrap().iter().all(|row| row["reason"]["en"].is_string() && row["reason"]["de"].is_string()));
        let registered = send(json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"run","arguments":{}}}));
        assert_eq!(registered["error"]["message"], "registered run");
        let unknown = send(json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nonexistent_operation","arguments":{}}}));
        assert_eq!(unknown["error"]["code"], CODE_INVALID_PARAMS);
        let pagination: Value = serde_json::from_str(include_str!("../🧫️fixtures/pagination.json")).unwrap();
        let mut id = 6;
        for method in ["tools/list", "resources/list", "resources/templates/list", "prompts/list", "tasks/list"] {
            for row in pagination["cursorTypes"].as_array().unwrap() {
                id += 1;
                let frame = send(json!({"jsonrpc":"2.0","id":id,"method":method,"params":row["params"]}));
                if row["accepted"] == true {
                    assert!(frame.get("result").is_some(), "{method} {frame}");
                } else {
                    assert_eq!(frame["error"]["code"], -32602, "{method} {frame}");
                }
            }
        }
    }

    #[test]
    fn list_renders_only_items_visible_in_the_requested_page() {
        let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/pagination.json")).unwrap();
        let mut limits = Limits::default();
        limits.max_page_items = fixture["pageSize"].as_u64().unwrap() as usize;
        let server = repository_server(RecordingRepository::new(), Profile::Generic, limits).unwrap();
        let session = Arc::new(server).connect("pagination", None).unwrap();
        for row in fixture["cursorTypes"].as_array().unwrap() {
            let mut accessed = false;
            let result = session.list(&row["params"], "items", || {
                accessed = true;
                std::iter::empty::<J>()
            }, std::convert::identity);
            assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
            assert_eq!(accessed, result.is_ok(), "{row}");
        }
        let items = fixture["items"].as_array().unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let mut rendered = Vec::new();
            let result = session.list(&json!({"cursor": row["cursor"]}), "items", || items.iter(), |item| {
                rendered.push(item.clone());
                J::Str(item.as_str().unwrap().to_string())
            });
            if row["invalid"] == true {
                assert!(result.is_err());
                assert!(rendered.is_empty());
                continue;
            }
            let mut wire = String::new();
            result.unwrap().write(&mut wire);
            let page: Value = serde_json::from_str(&wire).unwrap();
            assert_eq!(json!(rendered), row["items"]);
            assert_eq!(page["items"], row["items"]);
            assert_eq!(page["nextCursor"], row["next"]);
        }
    }

    #[test]
    fn every_native_owned_operation_is_dispatched_through_the_installed_native_entry() {
        let vectors: Value = serde_json::from_str(include_str!("../🧫️fixtures/build-native-owner.json")).unwrap();
        let catalogue: Value = serde_json::from_str(&semio_framework_repo_build_catalogue::JSON.replace("{backends}", "nx|bazel|semio")).unwrap();
        let owned = |name: &str| catalogue["operations"].as_array().unwrap().iter().find(|row| row["name"] == name)
            .is_some_and(|row| row["nativeHandlers"].as_array().is_some_and(|handlers| !handlers.is_empty()));
        let (own, native) = (std::path::Path::new(vectors["own"].as_str().unwrap()), std::path::Path::new(vectors["native"].as_str().unwrap()));
        for name in vectors["nativeOperations"].as_array().unwrap() { assert!(owned(name.as_str().unwrap()), "{name}"); }
        for name in vectors["ownOperations"].as_array().unwrap() { assert!(!owned(name.as_str().unwrap()), "{name}"); }
        let surface = BuildSurface::embedded().unwrap();
        assert!(surface.tools.iter().any(|tool| tool.native) && surface.tools.iter().any(|tool| !tool.native));
        for tool in &surface.tools {
            let expected = if owned(&tool.operation) { native } else { own };
            assert_eq!(build_runner::executable(tool, own, native), expected, "{}", tool.schema.name);
            assert_eq!(tool.native, owned(&tool.operation), "{}", tool.schema.name);
        }
        let cargo = surface.tools.iter().find(|tool| tool.schema.name == "cargo").unwrap();
        assert_eq!(build_runner::executable(cargo, own, native), native);
    }
}

#[test]
fn the_build_runner_prefers_the_installed_launcher_over_its_own_replaceable_executable() {
    let home = std::env::temp_dir().join(format!("semio-launcher-{}", std::process::id()));
    let bin = home.join(".local").join("bin");
    std::fs::create_dir_all(&bin).expect("launcher directory");
    let own = home.join("generation").join("repo");
    assert_eq!(launcher_binary(Some(&home), &own), own, "an absent launcher falls back to the running executable");
    assert_eq!(launcher_binary(None, &own), own, "an unknown home falls back to the running executable");
    let launcher = bin.join(if cfg!(windows) { "repo.exe" } else { "repo" });
    std::fs::write(&launcher, b"launcher").expect("launcher file");
    assert_eq!(launcher_binary(Some(&home), &own), launcher, "an installed launcher outlives every generation");
    let _ = std::fs::remove_dir_all(&home);
}
