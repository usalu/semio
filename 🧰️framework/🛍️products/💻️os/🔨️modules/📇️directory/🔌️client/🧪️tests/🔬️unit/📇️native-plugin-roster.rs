#[semio_framework_async_macros::async_test]
async fn native_roster_read_respects_session_scope_and_response_bound() {
    use crate::schema::native_plugin_roster::SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️native-plugin-roster.json")).unwrap();
    let identity = fixture["emptyIdentity"].as_str().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let test = row["name"].as_str().unwrap();
        let transport = FakeTransport::default();
        let ctx = root_ctx();
        let client = if row["unauthenticated"] == true {
            Arc::new(DirectoryClient::new(transport.clone(), "http://hub.local"))
        } else {
            authenticated_client(transport.clone(), "protected-session")
        };
        if row["cancelled"] == true { ctx.cancel.cancel_now(); }
        let status = row["status"].as_u64().unwrap() as u16;
        let reply_identity = if row["wrongDigest"] == true { "0".repeat(64) } else { identity.to_owned() };
        let body = if row["oversized"] == true {
            vec![b'x'; SPACE_NATIVE_PLUGIN_ROSTER_MAX_BYTES + 1]
        } else if status != 200 {
            b"hostile details".to_vec()
        } else {
            serde_json::to_vec(&serde_json::json!({
                "schema": "semio.hub.space-native-roster/v1",
                "spaceId": row["replySpace"],
                "roster": {"identity": reply_identity, "packages": []}
            })).unwrap()
        };
        transport.push_response(Ok(HttpResponse { status, body })).await;
        let result = client.space_native_plugin_roster(&ctx, row["space"].as_str().unwrap()).await;
        let outcome = match result {
            Ok(roster) => {
                assert_eq!(roster.space_id, row["space"].as_str().unwrap(), "{test}");
                "success"
            }
            Err(DirectoryClientError::Unauthorized) => "unauthorized",
            Err(DirectoryClientError::Cancelled) => "cancelled",
            Err(DirectoryClientError::Decode(_)) => "decode",
            Err(DirectoryClientError::Transport(TransportError::Io(_))) => "transport",
            Err(DirectoryClientError::Http { status: actual, body }) => {
                assert_eq!(actual, status, "{test}");
                assert!(body.is_empty(), "{test}");
                "http"
            }
            Err(other) => panic!("{test}: {other}"),
        };
        assert_eq!(outcome, row["outcome"].as_str().unwrap(), "{test}");
        let requests = transport.requests.lock().unwrap();
        assert_eq!(requests.len(), row["requests"].as_u64().unwrap() as usize, "{test}");
        if let Some(request) = requests.first() {
            assert_eq!(request.method, HttpMethod::Get, "{test}");
            assert_eq!(request.url, format!("http://hub.local{}", row["path"].as_str().unwrap()), "{test}");
            assert_eq!(request.bearer.as_deref(), Some("protected-session"), "{test}");
            assert!(request.body.is_empty(), "{test}");
        }
    }
}
