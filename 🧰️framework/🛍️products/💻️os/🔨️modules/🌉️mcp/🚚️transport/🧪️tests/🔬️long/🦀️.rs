//! 🧱️ Transport_long of the http-transport crate: The Streamable HTTP and bridge websocket transport.

use axum::body::Body;
use axum::extract::State;
use axum::http::Request;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Response;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::Mutex;
use crate::transport::{BRIDGE_OPENING_DEADLINE_MS, EventLog, HEADER_MISMATCH, HTTP_CONNECTION_CAPACITY, HTTP_RESPONSE_BYTES, BridgeAdmission, HttpEventPublisher, HttpState, HttpTerminalReason, HttpTransport, HttpTransportOptions, OwnedHeader, OwnedHttpResponse, ParsedHttpHead, decode_client_websocket_frame, dispatch_owned_bridge_handshake, dispatch_owned_http};
use semio_os_mcp_bridge_codec::bridge::{BRIDGE_VERSION, BridgeFlags, GatewayToShell, ShellKind, ShellToGateway};
use semio_os_kernel::os_directory::client::LocalHubCredential;
use semio_os_mcp_server::mcp_server::McpServer;
use semio_os_mcp_wire::protocol::{CallToolResult, META_PROTOCOL_VERSION_KEY, InMemoryPromptRegistry, InMemoryResourceRegistry, InMemoryToolRegistry, JsonRpcNotification, NullBackend, SUPPORTED_PROTOCOL_VERSIONS, Tool, UNSUPPORTED_PROTOCOL_VERSION};
use semio_os_mcp_workspace::gateway_backend::GatewayBackends;
#[cfg(test)]
use crate::transport::{handle_get, handle_post};
#[cfg(test)]
use crate::transport_quick::masked_client_frame;

#[derive(Clone)]
struct HttpTestDriver {
    state: HttpState,
}

impl HttpTestDriver {
    async fn request(&self, request: Request<Body>) -> Response {
        let (parts, body) = request.into_parts();
        match (parts.method, parts.uri.path()) {
            (axum::http::Method::POST, "/mcp") => match axum::body::to_bytes(body, usize::MAX).await {
                Ok(body) => handle_post(State(self.state.clone()), parts.headers, body).await,
                Err(error) => (StatusCode::BAD_REQUEST, error.to_string()).into_response(),
            },
            (axum::http::Method::GET, "/mcp") => handle_get(State(self.state.clone()), parts.headers).await,
            (_, "/mcp") => StatusCode::METHOD_NOT_ALLOWED.into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        }
    }
}

fn fresh_server() -> McpServer {
    McpServer::new(Box::new(InMemoryToolRegistry::new()), Box::new(InMemoryResourceRegistry::new()), Box::new(InMemoryPromptRegistry::new()), Box::new(GatewayBackends::Null(NullBackend)))
}

fn transport() -> HttpTransport {
    HttpTransport::new(HttpTransportOptions::fixture("test-token"))
}

fn test_driver(server: McpServer) -> (HttpTestDriver, HttpEventPublisher) {
    let transport = transport();
    let events = Arc::new(Mutex::new(EventLog::default()));
    let state = HttpState { server: Some(Arc::new(Mutex::new(server))), admission: transport.options.admission.clone(), bridge_admission: transport.options.bridge_admission.clone(), allowed_origins: Arc::new(transport.options.allowed_origins.clone()), events: events.clone(), requests: Default::default() };
    (HttpTestDriver { state }, HttpEventPublisher { events })
}

fn post_request(body: serde_json::Value, headers: &[(&str, &str)]) -> Request<Body> {
    let mut builder = Request::builder().method("POST").uri("/mcp").header("content-type", "application/json").header("authorization", "Bearer test-token");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    builder.body(Body::from(serde_json::to_vec(&body).unwrap())).unwrap()
}

async fn one_shot(driver: HttpTestDriver, request: Request<Body>) -> Response {
    driver.request(request).await
}

fn owned_head(method: &str, path: &str, headers: &[(&str, &str)], body_len: usize) -> ParsedHttpHead {
    let mut head = ParsedHttpHead::new();
    head.method = Some(method.to_string());
    head.path = Some(path.to_string());
    head.version = Some("HTTP/1.1".to_string());
    head.header_end = Some(0);
    head.content_length = body_len;
    for (name, value) in headers {
        head.headers[head.header_count] = Some(OwnedHeader { name: name.to_ascii_lowercase(), value: value.to_string() });
        head.header_count += 1;
    }
    head
}

fn owned_response_body(response: &OwnedHttpResponse) -> &[u8] {
    let split = response.bytes.windows(4).position(|window| window == b"\r\n\r\n").expect("owned response header terminator");
    &response.bytes[split + 4..]
}

#[tokio::test]
async fn owned_health_dispatch_matches_the_current_axum_adapter() {
    let body = serde_json::to_vec(&serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" })).unwrap();
    let (owned_state, _) = test_driver(fresh_server());
    let head = owned_head("POST", "/mcp", &[("authorization", "Bearer test-token")], body.len());
    let owned = dispatch_owned_http(&owned_state.state, &head, &body).unwrap();
    assert!(owned.bytes.starts_with(b"HTTP/1.1 200 OK\r\n"));

    let (axum_driver, _) = test_driver(fresh_server());
    let axum = one_shot(axum_driver, post_request(serde_json::from_slice(&body).unwrap(), &[])).await;
    assert_eq!(axum.status(), StatusCode::OK);
    let axum_body = axum::body::to_bytes(axum.into_body(), HTTP_RESPONSE_BYTES).await.unwrap();
    let owned_json: serde_json::Value = serde_json::from_slice(owned_response_body(&owned)).unwrap();
    let axum_json: serde_json::Value = serde_json::from_slice(&axum_body).unwrap();
    assert_eq!(owned_json, axum_json);
}

#[test]
fn owned_bridge_handshake_matches_current_rfc_message_close_and_error_contracts() {
    let head = owned_head("GET", "/bridge", &[("connection", "Upgrade"), ("upgrade", "websocket"), ("sec-websocket-version", "13"), ("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ=="), ("sec-websocket-protocol", "semio.mcp.bridge.v1, test-token")], 0);
    let admission = BridgeAdmission::fixture("test-token");
    let response = dispatch_owned_bridge_handshake(&admission, &head).unwrap();
    let text = String::from_utf8(response.bytes).unwrap();
    assert!(text.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));
    assert!(text.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo="));
    assert!(text.contains("Sec-WebSocket-Protocol: semio.mcp.bridge.v1"));

    let hello = masked_client_frame(
        0x2,
        &ShellToGateway::Hello {
            bridge_version: BRIDGE_VERSION,
            shell_kind: ShellKind::React,
            shell_session_id: "owned".into(),
            principal_actor: "agent:local".into(),
            flags: BridgeFlags::NONE,
        }
        .encode(),
        true,
    );
    assert!(matches!(decode_client_websocket_frame(&hello).unwrap().unwrap().opcode, 0x2));
    let close = masked_client_frame(0x8, &[], true);
    assert_eq!(decode_client_websocket_frame(&close).unwrap().unwrap().opcode, 0x8);
    let text_frame = masked_client_frame(0x1, b"unsupported", true);
    assert!(matches!(decode_client_websocket_frame(&text_frame), Err(HttpTerminalReason::Unsupported)));
}

//#region 🔖️PostModern

#[tokio::test]
async fn modern_tools_list_over_http_returns_200_with_the_json_rpc_result() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": { "_meta": { META_PROTOCOL_VERSION_KEY: "2026-07-28" } } });
    let request = post_request(body, &[("MCP-Protocol-Version", "2026-07-28")]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["result"]["resultType"], "complete");
}

#[tokio::test]
async fn legacy_initialize_over_http_returns_200_and_negotiates_legacy() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "t", "version": "0" } } });
    let request = post_request(body, &[]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["result"]["protocolVersion"], "2025-11-25");
}

#[tokio::test]
async fn a_notification_over_http_is_202_accepted_with_no_body() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/cancelled" });
    let request = post_request(body, &[]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(bytes.is_empty());
}

//#endregion 🔖️PostModern

//#region 🔖️ProtocolVersionHeader

#[tokio::test]
async fn missing_protocol_version_header_on_a_modern_request_is_400_header_mismatch() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": { "_meta": { META_PROTOCOL_VERSION_KEY: "2026-07-28" } } });
    let request = post_request(body, &[]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["error"]["code"], HEADER_MISMATCH);
}

#[tokio::test]
async fn mismatched_protocol_version_header_and_body_is_400_header_mismatch() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": { "_meta": { META_PROTOCOL_VERSION_KEY: "2026-07-28" } } });
    let request = post_request(body, &[("MCP-Protocol-Version", "2025-11-25")]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["error"]["code"], HEADER_MISMATCH);
}

#[tokio::test]
async fn unsupported_protocol_version_is_400_with_the_supported_list() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": { "_meta": { META_PROTOCOL_VERSION_KEY: "1999-01-01" } } });
    let request = post_request(body, &[("MCP-Protocol-Version", "1999-01-01")]);
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["error"]["code"], UNSUPPORTED_PROTOCOL_VERSION);
    assert_eq!(value["error"]["data"]["supported"], serde_json::json!(SUPPORTED_PROTOCOL_VERSIONS));
}

//#endregion 🔖️ProtocolVersionHeader

//#region 🔖️Security

#[tokio::test]
async fn an_evil_origin_is_rejected_with_403() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let request =
        Request::builder().method("POST").uri("/mcp").header("content-type", "application/json").header("authorization", "Bearer test-token").header("origin", "https://evil.example").body(Body::from(serde_json::to_vec(&body).unwrap())).unwrap();
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_loopback_origin_is_accepted() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let request =
        Request::builder().method("POST").uri("/mcp").header("content-type", "application/json").header("authorization", "Bearer test-token").header("origin", "http://127.0.0.1:6300").body(Body::from(serde_json::to_vec(&body).unwrap())).unwrap();
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn missing_bearer_token_is_401() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let request = Request::builder().method("POST").uri("/mcp").header("content-type", "application/json").body(Body::from(serde_json::to_vec(&body).unwrap())).unwrap();
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn incorrect_bearer_token_is_401() {
    let (router, _events) = test_driver(fresh_server());
    let body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let request = Request::builder().method("POST").uri("/mcp").header("content-type", "application/json").header("authorization", "Bearer wrong-token").body(Body::from(serde_json::to_vec(&body).unwrap())).unwrap();
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

//#endregion 🔖️Security

//#region 🔖️BothErasOverHttp

#[tokio::test]
async fn both_eras_are_served_over_the_same_http_endpoint_by_the_same_server() {
    let mut tools = InMemoryToolRegistry::new();
    tools.register(Tool::new("ping_tool", serde_json::json!({"type":"object"})), |_arguments| CallToolResult::ok(vec![], None)).unwrap();
    let server = McpServer::new(Box::new(tools), Box::new(InMemoryResourceRegistry::new()), Box::new(InMemoryPromptRegistry::new()), Box::new(GatewayBackends::Null(NullBackend)));
    let (router, _events) = test_driver(server);

    let modern_body = serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "ping_tool", "arguments": {}, "_meta": { META_PROTOCOL_VERSION_KEY: "2026-07-28" } } });
    let modern_request = post_request(modern_body, &[("MCP-Protocol-Version", "2026-07-28")]);
    let modern_response = one_shot(router.clone(), modern_request).await;
    assert_eq!(modern_response.status(), StatusCode::OK);

    let legacy_body = serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "ping_tool", "arguments": {} } });
    let legacy_request = post_request(legacy_body, &[]);
    let legacy_response = one_shot(router, legacy_request).await;
    assert_eq!(legacy_response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(legacy_response.into_body(), usize::MAX).await.unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["result"]["isError"], false);
}

//#endregion 🔖️BothErasOverHttp

//#region 🔖️GetSseResumption

#[tokio::test]
async fn get_with_no_last_event_id_replays_every_buffered_notification() {
    let (router, events) = test_driver(fresh_server());
    events.push(JsonRpcNotification::new("notifications/tools/list_changed", None));
    events.push(JsonRpcNotification::new("notifications/resources/list_changed", None));

    let request = Request::builder().method("GET").uri("/mcp").header("authorization", "Bearer test-token").body(Body::empty()).unwrap();
    let response = one_shot(router, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get(axum::http::header::CONTENT_TYPE).unwrap(), "text/event-stream");
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(text.contains("id: 1"));
    assert!(text.contains("id: 2"));
    assert!(text.contains("notifications/tools/list_changed"));
}

#[tokio::test]
async fn get_with_last_event_id_resumes_after_that_id_only() {
    let (router, events) = test_driver(fresh_server());
    events.push(JsonRpcNotification::new("notifications/tools/list_changed", None));
    let second_id = events.push(JsonRpcNotification::new("notifications/resources/list_changed", None));
    let _ = second_id;

    let request = Request::builder().method("GET").uri("/mcp").header("authorization", "Bearer test-token").header("Last-Event-ID", "1").body(Body::empty()).unwrap();
    let response = one_shot(router, request).await;
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(!text.contains("tools/list_changed"), "must not replay an event at-or-before Last-Event-ID");
    assert!(text.contains("resources/list_changed"), "must replay events after Last-Event-ID");
}

//#endregion 🔖️GetSseResumption

//#region 🔖️BridgeOnTheMergedApp

/// 🌉️ P1c acceptance: `/bridge` is mounted on the SAME app `/mcp` lives on — this test binds a
/// real ephemeral socket to the ACTUAL `HttpTransport::router()` output (not a bridge-only
/// router), connects a real `tokio-tungstenite` client, and drives the full scenario
/// `📓️sol-P1c-packet.md`'s acceptance list names: `Hello`→`Welcome`, a `ShellState` publish, a
/// pushed `ShellCommand` answered by a `ShellCommandResult`, a wrong-token rejection, and a bad-
/// `Origin` rejection — all in one foreground `#[tokio::test]`, no background process left running.
///
/// /mcp still answers on the SAME bound socket the bridge is about to connect to — proves
/// both endpoints really are one merged app, not two separate servers on the same port by
/// coincidence.
///
/// Hello -> Welcome.
///
/// ShellState publish becomes visible through BridgeHandle.
///
/// A pushed ShellCommand reaches the client, whose ShellCommandResult becomes visible.
///
/// Wrong token is rejected before the upgrade completes.
///
/// Bad Origin is rejected before the upgrade completes.
#[tokio::test]
async fn bridge_is_live_on_the_same_merged_app_run_http_builds() {
    use semio_os_mcp_bridge_codec::bridge::{BRIDGE_VERSION, BridgeFlags, ShellKind, ShellToGateway};
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message as TungsteniteMessage;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;

    let transport = HttpTransport::new(HttpTransportOptions::fixture("mcp-bearer"));
    let (router, _events, bridge_handle) = transport.router(fresh_server());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_task = tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    let mcp_client = reqwest_free_post(addr, "/mcp", "Bearer mcp-bearer", &serde_json::json!({"jsonrpc":"2.0","id":1,"method":"ping"})).await;
    assert_eq!(mcp_client, 200);

    let mut bridge_request = format!("ws://{addr}/bridge").into_client_request().unwrap();
    bridge_request.headers_mut().insert("sec-websocket-protocol", "semio.mcp.bridge.v1, mcp-bearer".parse().unwrap());
    assert!(tokio_tungstenite::connect_async(bridge_request).await.is_err(), "the MCP bearer token must never admit a bridge connection");
    assert_eq!(reqwest_free_post(addr, "/mcp", "Bearer bridge-mcp-bearer", &serde_json::json!({"jsonrpc":"2.0","id":2,"method":"ping"})).await, 401);

    let mut bridge_request = format!("ws://{addr}/bridge").into_client_request().unwrap();
    bridge_request.headers_mut().insert("sec-websocket-protocol", "semio.mcp.bridge.v1, bridge-mcp-bearer".parse().unwrap());
    let (mut socket, response) = tokio_tungstenite::connect_async(bridge_request).await.expect("client connects with protected bridge admission");
    assert_eq!(response.headers().get("sec-websocket-protocol").and_then(|value| value.to_str().ok()), Some("semio.mcp.bridge.v1"));
    let hello = ShellToGateway::Hello { bridge_version: BRIDGE_VERSION, shell_kind: ShellKind::React, shell_session_id: "shell-live".into(), principal_actor: "agent:local".into(), flags: BridgeFlags::NONE };
    socket.send(TungsteniteMessage::Binary(hello.encode().into())).await.unwrap();
    let welcome_bytes = match socket.next().await.unwrap().unwrap() {
        TungsteniteMessage::Binary(bytes) => bytes,
        other => panic!("expected a binary Welcome frame, got {other:?}"),
    };
    assert!(matches!(GatewayToShell::decode(&welcome_bytes).unwrap(), GatewayToShell::Welcome { .. }));

    let id = bridge_handle.connections().first().copied().expect("one live connection");
    let state_frame = ShellToGateway::ShellState { revision: 1, state: vec![7] };
    socket.send(TungsteniteMessage::Binary(state_frame.clone().encode().into())).await.unwrap();
    socket.send(TungsteniteMessage::Binary(ShellToGateway::Ping.encode().into())).await.unwrap();
    let _pong = socket.next().await.unwrap().unwrap();
    assert_eq!(bridge_handle.last_shell_state(id), Some(state_frame));

    let mut waiter = bridge_handle.register_shell_command_result(id, 1).expect("reply capacity");
    let pushed = GatewayToShell::ShellCommand { seq: 1, command: vec![9], approved: false };
    assert!(bridge_handle.send_to(id, pushed.clone()));
    let received_bytes = match socket.next().await.unwrap().unwrap() {
        TungsteniteMessage::Binary(bytes) => bytes,
        other => panic!("expected a binary ShellCommand frame, got {other:?}"),
    };
    assert_eq!(GatewayToShell::decode(&received_bytes).unwrap(), pushed);
    let result_frame = ShellToGateway::ShellCommandResult { in_reply_to: 1, ok: true, fault: None };
    socket.send(TungsteniteMessage::Binary(result_frame.encode().into())).await.unwrap();
    socket.send(TungsteniteMessage::Binary(ShellToGateway::Ping.encode().into())).await.unwrap();
    let _pong2 = socket.next().await.unwrap().unwrap();
    assert_eq!(waiter.take(), Some((true, None)));
    drop(socket);

    let mut wrong_request = format!("ws://{addr}/bridge").into_client_request().unwrap();
    wrong_request.headers_mut().insert("sec-websocket-protocol", "semio.mcp.bridge.v1, nope".parse().unwrap());
    let wrong_token = tokio_tungstenite::connect_async(wrong_request).await;
    assert!(wrong_token.is_err(), "a mismatched bridge token must never complete the websocket handshake");

    let mut bad_origin_request = format!("ws://{addr}/bridge").into_client_request().unwrap();
    bad_origin_request.headers_mut().insert("sec-websocket-protocol", "semio.mcp.bridge.v1, bridge-mcp-bearer".parse().unwrap());
    bad_origin_request.headers_mut().insert("origin", "https://evil.example".parse().unwrap());
    let bad_origin = tokio_tungstenite::connect_async(bad_origin_request).await;
    assert!(bad_origin.is_err(), "a non-loopback Origin must never complete the websocket handshake");

    server_task.abort();
}

/// 🧰️ The smallest possible real HTTP/1.1 POST over a bound TCP socket — used ONLY by the
/// merged-app test above, which already needs a real listener for the websocket half; avoids
/// adding a `reqwest` dependency for one confirming assertion by speaking just enough HTTP/1.1 by
/// hand (`Connection: close`, read to EOF, parse the status line) for a single fire-and-forget
/// request/response.
async fn reqwest_free_post(addr: SocketAddr, path: &str, bearer: &str, body: &serde_json::Value) -> u16 {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let body_bytes = serde_json::to_vec(body).unwrap();
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    let request = format!("POST {path} HTTP/1.1\r\nHost: {addr}\r\nAuthorization: {bearer}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", body_bytes.len());
    stream.write_all(request.as_bytes()).await.unwrap();
    stream.write_all(&body_bytes).await.unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.unwrap();
    let response_text = String::from_utf8_lossy(&response);
    let status_line = response_text.lines().next().unwrap_or("");
    status_line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0)
}

//#endregion 🔖️BridgeOnTheMergedApp

//#region 🔖️BridgeOnlyListenerAnswersEveryConnection

/// 🚪️ The listener a stdio gateway offers to live shells answers every connection it accepts, in
/// bounded time, with a typed frame: more shells than it has slots come and go and the next one is
/// still welcomed (the leak that parked an 8.6 h old gateway with 64 CLOSED sockets); an older and a
/// newer shell each get `Refused { reason: Version }` and a closed socket, never silence; a shell that
/// upgrades and never says `Hello` is closed within [`BRIDGE_OPENING_DEADLINE_MS`]; and the run's
/// completion releases once it is cancelled, which is what withdraws its rendezvous offer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bridge_only_listener_answers_every_connection_it_accepts() {
    use semio_os_mcp_bridge_codec::bridge::{BRIDGE_VERSION, BridgeFlags, BridgeRefusal, GatewayToShell, ShellKind, ShellToGateway};
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::tungstenite::Message as TungsteniteMessage;

    let mut transport = HttpTransport::new(HttpTransportOptions::bridge_only());
    let run = transport.start_bridge_only().expect("bridge-only listener binds");
    let addr = run.local_addr();
    let admission = run.bridge_admission();
    let open = || dial_when_admitted(addr, admission.clone());
    let hello = |bridge_version: u16| TungsteniteMessage::Binary(ShellToGateway::Hello { bridge_version, shell_kind: ShellKind::React, shell_session_id: "law".into(), principal_actor: "agent:local".into(), flags: BridgeFlags::NONE }.encode().into());
    let bounded = std::time::Duration::from_secs(10);

    for round in 0..(HTTP_CONNECTION_CAPACITY + 6) {
        let (mut socket, _) = tokio::time::timeout(bounded, open()).await.unwrap_or_else(|_| panic!("round {round}: the upgrade was never answered")).expect("upgrade");
        socket.send(hello(BRIDGE_VERSION)).await.expect("hello");
        let answer = tokio::time::timeout(bounded, socket.next()).await.unwrap_or_else(|_| panic!("round {round}: Hello was never answered"));
        let Some(Ok(TungsteniteMessage::Binary(bytes))) = answer else { panic!("round {round}: expected a binary Welcome, got {answer:?}") };
        assert!(matches!(GatewayToShell::decode(&bytes).expect("decodes"), GatewayToShell::Welcome { bridge_version: BRIDGE_VERSION, .. }), "round {round}");
        drop(socket);
    }

    for version in [0, BRIDGE_VERSION + 1] {
        let (mut socket, _) = tokio::time::timeout(bounded, open()).await.expect("upgrade answered").expect("upgrade");
        socket.send(hello(version)).await.expect("hello");
        let answer = tokio::time::timeout(bounded, socket.next()).await.unwrap_or_else(|_| panic!("a v{version} shell got no answer"));
        let Some(Ok(TungsteniteMessage::Binary(bytes))) = answer else { panic!("a v{version} shell: expected a binary Refused, got {answer:?}") };
        assert_eq!(GatewayToShell::decode(&bytes).expect("decodes"), GatewayToShell::Refused { reason: BridgeRefusal::Version, gateway_version: BRIDGE_VERSION });
        let closed = tokio::time::timeout(bounded, socket.next()).await.unwrap_or_else(|_| panic!("a refused v{version} socket stayed open"));
        assert!(!matches!(closed, Some(Ok(TungsteniteMessage::Binary(_)))), "nothing but the close follows a refusal: {closed:?}");
    }

    let (mut silent, _) = tokio::time::timeout(bounded, open()).await.expect("upgrade answered").expect("upgrade");
    let started = std::time::Instant::now();
    let ended = tokio::time::timeout(std::time::Duration::from_millis(BRIDGE_OPENING_DEADLINE_MS + 10_000), silent.next()).await.expect("a socket that never says Hello is closed by the gateway");
    assert!(!matches!(ended, Some(Ok(TungsteniteMessage::Binary(_)))), "{ended:?}");
    assert!(started.elapsed() >= std::time::Duration::from_millis(BRIDGE_OPENING_DEADLINE_MS / 2), "closed by the opening deadline, not at once");

    let completion = run.completion();
    run.cancel();
    tokio::task::spawn_blocking(move || completion.wait()).await.expect("the cancelled run completes");
}

//#endregion 🔖️BridgeOnlyListenerAnswersEveryConnection

//#region 🔖️BridgeCredential

type BridgeDial = Result<(tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>, tokio_tungstenite::tungstenite::handshake::client::Response), tokio_tungstenite::tungstenite::Error>;

/// 📞️ One dial of `/bridge` presenting `proof`.
async fn dial(addr: SocketAddr, proof: &str) -> BridgeDial {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let mut request = format!("ws://{addr}/bridge").into_client_request().expect("bridge url");
    request.headers_mut().insert("sec-websocket-protocol", format!("semio.mcp.bridge.v1, {proof}").parse().expect("protocol header"));
    tokio_tungstenite::connect_async(request).await
}

/// 🔁️ Dials with the standing proof, renewing a used one, until the previous connection has been let go.
async fn dial_when_admitted(addr: SocketAddr, admission: BridgeAdmission) -> BridgeDial {
    for _ in 0..500 {
        let _ = admission.renew_if_due(std::time::Duration::MAX);
        if let Ok(admitted) = dial(addr, &admission.proof()).await {
            return Ok(admitted);
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    dial(addr, &admission.proof()).await
}

/// 🔐️ The production admissions: the MCP bearer token opens `/mcp` and never `/bridge`; the bridge proof opens `/bridge`
/// once and never `/mcp`; a second dialer is refused while the first is connected, and a spent proof stays spent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_mcp_token_and_the_bridge_proof_never_admit_each_other() {
    let token = format!("session.v1.{}.{}", "a".repeat(32), "b".repeat(64));
    let credential = Arc::new(LocalHubCredential::adopt_session_capability("http://127.0.0.1:1", &token).expect("credential"));
    let mut transport = HttpTransport::new(HttpTransportOptions::new(credential).bind_addr("127.0.0.1:0".parse().unwrap()));
    let run = transport.start(fresh_server()).expect("listener binds");
    let addr = run.local_addr();
    let admission = run.bridge_admission();
    let proof = admission.proof();
    let ping = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"ping"});

    assert_ne!(proof, token);
    assert_eq!(reqwest_free_post(addr, "/mcp", &format!("Bearer {token}"), &ping).await, 200);
    assert_eq!(reqwest_free_post(addr, "/mcp", &format!("Bearer {proof}"), &ping).await, 401);
    assert!(dial(addr, &token).await.is_err(), "the MCP token must never admit a bridge connection");

    let (socket, _) = dial(addr, &proof).await.expect("the bridge proof admits the shell");
    assert!(dial(addr, &proof).await.is_err(), "a second dialer must not join beside the attached shell");
    assert_eq!(admission.renew_if_due(std::time::Duration::ZERO), None, "the proof of a connected shell is not rotated");
    drop(socket);
    let mut renewed = None;
    for _ in 0..500 {
        renewed = admission.renew_if_due(std::time::Duration::MAX);
        if renewed.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let renewed = renewed.expect("a closed connection lets the proof be replaced");
    assert_ne!(renewed, proof);
    assert!(dial(addr, &proof).await.is_err(), "a used proof never admits again");
    assert!(dial(addr, &renewed).await.is_ok());
    run.cancel();
}

/// ⌛️ A proof that has outlived its lifetime unused is replaced, and the replaced one admits nobody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_aged_unused_proof_is_replaced_and_refused() {
    let mut transport = HttpTransport::new(HttpTransportOptions::bridge_only());
    let run = transport.start_bridge_only().expect("bridge-only listener binds");
    let admission = run.bridge_admission();
    let first = admission.proof();
    assert_eq!(admission.renew_if_due(std::time::Duration::MAX), None, "a young unused proof stands");
    let second = admission.renew_if_due(std::time::Duration::ZERO).expect("an aged proof is replaced");
    assert_ne!(first, second);
    assert!(dial(run.local_addr(), &first).await.is_err(), "the replaced proof admits nobody");
    assert!(dial(run.local_addr(), &second).await.is_ok());
    run.cancel();
}

/// 🚧️ `/mcp` is not served on an address other hosts can reach unless the plaintext opt-in names it.
#[test]
fn a_non_loopback_bind_needs_the_explicit_plaintext_opt_in() {
    let bind: SocketAddr = "0.0.0.0:0".parse().unwrap();
    let refused = HttpTransport::new(HttpTransportOptions::fixture("test-token").bind_addr(bind)).start(fresh_server()).err().expect("refused without the opt-in");
    assert_eq!(refused.code, semio_os_mcp_foundation::errors::GatewayErrorCode::InputInvalid);
    assert!(refused.details["remedy"]["de"].as_str().is_some_and(|remedy| remedy.contains("--allow-plaintext-remote")));
    let run = HttpTransport::new(HttpTransportOptions::fixture("test-token").bind_addr(bind).allow_plaintext_remote(true)).start(fresh_server()).expect("the opt-in serves");
    run.cancel();
}

//#endregion 🔖️BridgeCredential
