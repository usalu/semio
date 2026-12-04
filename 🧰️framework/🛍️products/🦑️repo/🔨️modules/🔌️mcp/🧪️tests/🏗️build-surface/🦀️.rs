//! 🧪️ Wire proofs for the repository build catalogue.

use super::*;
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
