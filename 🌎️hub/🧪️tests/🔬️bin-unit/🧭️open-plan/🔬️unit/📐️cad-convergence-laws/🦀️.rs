/// 📐️ Two authors on one document converge by events across a short connection drop: the event path every hub-hosted CAD editor rides on.
/// [live CAD scenario](../../../../../🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts)

/// 📥️ Reads server frames until `done` accepts one and returns every frame read, the accepted one last.
async fn cad_frames_until<S>(socket: &mut S, phase: &str, done: impl Fn(&ServerFrame) -> bool) -> Vec<ServerFrame>
where
    S: StreamExt<Item = Result<WsMessage, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    let mut frames = Vec::new();
    loop {
        let frame = next_server_frame_at(socket, phase).await;
        let last = done(&frame);
        frames.push(frame);
        if last {
            return frames;
        }
    }
}

/// 🆔️ The mutation ids of the relayed or caught-up command frames among `frames`, in arrival order.
fn cad_mutation_ids(frames: &[ServerFrame]) -> Vec<String> {
    frames.iter().filter_map(|frame| if let ServerFrame::Commands { envelopes, .. } = frame { Some(envelopes.iter().map(|envelope| envelope.mutation_id.0.clone())) } else { None }).flatten().collect()
}

#[test]
fn two_authors_converge_by_events_after_a_short_connection_drop() {
    run_socket_test(|| async {
        let mut state = test_state().await;
        let token_a = seed_author_token(&state).await;
        let token_b = seed_author_token(&state).await;
        let document_id = artifact_document_id_for_test("cad-convergence");
        let document_id = document_id.as_str();
        seed_genesis_for_document_for_test(&state, &token_a, STUDIO, document_id, "cad-convergence").await;
        let scope = DocumentScope::new(STUDIO, document_id);
        let descriptor = state.directory.get_document_descriptor(&scope).await.expect("descriptor lookup").expect("descriptor");
        install_document_open_catalog_for_test(&mut state, &descriptor);
        let (plan, grant_a) = issue_and_exchange_document_open_plan_for_test(&state, &token_a, &scope, "client:cad-a").await;
        let (_, grant_b) = issue_and_exchange_document_open_plan_for_test(&state, &token_b, &scope, "client:cad-b").await;
        assert_ne!(grant_a.actor_id, grant_b.actor_id);
        let addr = spawn_server(state.clone()).await;
        let url = format!("ws://{addr}/scopes/{STUDIO}%2F{document_id}/document/ws?surface={}", plan.surface.surface_id);
        let wire_document = WireArtifactId(document_id.into());
        let accepted = |frame: &ServerFrame, batch: u64| matches!(frame, ServerFrame::Ack { batch_id, stages, .. } if *batch_id == batch && matches!(stages.last(), Some(AckStage::Applied { outcome }) if matches!(outcome.as_ref(), ApplyOutcome::Accepted)));
        let committed = |mutation: &'static str| move |frame: &ServerFrame| matches!(frame, ServerFrame::Commands { envelopes, .. } if envelopes.iter().any(|envelope| envelope.mutation_id.0 == mutation));

        let (mut socket_a, _) = connect_async(document_socket_request(&url, &token_a)).await.expect("author A socket");
        socket_a.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("A hello");
        assert!(matches!(next_server_frame(&mut socket_a).await, ServerFrame::Welcome { .. }));
        assert!(matches!(next_server_frame(&mut socket_a).await, ServerFrame::Session { actor, .. } if actor == grant_a.actor_id));
        let (mut socket_b, _) = connect_async(document_socket_request(&url, &token_b)).await.expect("author B socket");
        socket_b.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("B hello");
        assert!(matches!(next_server_frame(&mut socket_b).await, ServerFrame::Welcome { .. }));
        assert!(matches!(next_server_frame(&mut socket_b).await, ServerFrame::Session { actor, .. } if actor == grant_b.actor_id));

        let mut first = sample_envelope("cad-a-1", &wire_document).await;
        first.actor = ActorId(grant_a.actor_id.clone());
        socket_a.send(client_binary(&ClientFrame::Commands { batch_id: 1, envelopes: vec![first] }, Lane::Command).await).await.expect("A first commit");
        let acked = cad_frames_until(&mut socket_a, "A ack 1", |frame| matches!(frame, ServerFrame::Ack { batch_id: 1, .. })).await;
        assert!(accepted(acked.last().expect("ack"), 1), "{acked:?}");
        let seen_by_b = cad_frames_until(&mut socket_b, "B sees A first", committed("cad-a-1")).await;
        assert!(matches!(seen_by_b.last(), Some(ServerFrame::Commands { origin, .. }) if origin.0 == grant_a.actor_id), "B observes A's event under A's actor");

        socket_b.close(None).await.expect("B drops");
        for (batch, mutation) in [(2_u64, "cad-a-2"), (3, "cad-a-3")] {
            let mut envelope = sample_envelope(mutation, &wire_document).await;
            envelope.actor = ActorId(grant_a.actor_id.clone());
            socket_a.send(client_binary(&ClientFrame::Commands { batch_id: batch, envelopes: vec![envelope] }, Lane::Command).await).await.expect("A commit while B is away");
            let acked = cad_frames_until(&mut socket_a, "A ack while B is away", |frame| matches!(frame, ServerFrame::Ack { batch_id, .. } if *batch_id == batch)).await;
            assert!(accepted(acked.last().expect("ack"), batch), "A is never blocked by B's absence: {acked:?}");
        }

        let (_, reload_b) = issue_and_exchange_document_open_plan_for_test(&state, &token_b, &scope, "client:cad-b-reload").await;
        assert_eq!(reload_b.actor_id, grant_b.actor_id, "B keeps its actor across the drop");
        let (mut reopened, _) = connect_async(document_socket_request(&url, &token_b)).await.expect("B reconnect");
        reopened.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("B reconnect hello");
        let caught_up = cad_frames_until(&mut reopened, "B catch-up", |frame| matches!(frame, ServerFrame::Session { .. })).await;
        assert!(matches!(caught_up.first(), Some(ServerFrame::Welcome { .. })));
        let ids = cad_mutation_ids(&caught_up);
        let position = |id: &str| ids.iter().position(|row| row == id).unwrap_or_else(|| panic!("{id} missing from the catch-up {ids:?}"));
        assert!(position("cad-a-1") < position("cad-a-2") && position("cad-a-2") < position("cad-a-3"), "B replays A's events in commit order: {ids:?}");
        assert!(caught_up.iter().filter_map(|frame| if let ServerFrame::Commands { origin, .. } = frame { Some(origin.0.as_str()) } else { None }).all(|origin| origin == HUB_CATCH_UP_ORIGIN), "catch-up travels under the hub's declared origin");

        let mut reply = sample_envelope("cad-b-1", &wire_document).await;
        reply.actor = ActorId(grant_b.actor_id.clone());
        reopened.send(client_binary(&ClientFrame::Commands { batch_id: 4, envelopes: vec![reply] }, Lane::Command).await).await.expect("B commit after reconnect");
        let acked = cad_frames_until(&mut reopened, "B ack", |frame| matches!(frame, ServerFrame::Ack { batch_id: 4, .. })).await;
        assert!(accepted(acked.last().expect("ack"), 4), "{acked:?}");
        let seen_by_a = cad_frames_until(&mut socket_a, "A sees B", committed("cad-b-1")).await;
        assert!(matches!(seen_by_a.last(), Some(ServerFrame::Commands { origin, .. }) if origin.0 == grant_b.actor_id), "A observes B's event under B's actor");

        let frontier = state.db.document(&db_artifact_id(&scope)).await.expect("document handle").frontier().await.expect("frontier");
        assert_eq!(frontier.commit_seq, 4, "one commit per distinct event, none lost, none doubled");
        socket_a.close(None).await.expect("A close");
        reopened.close(None).await.expect("B close");
    });
}

/// 🔡️ Decodes standard padded base64 of the shared CAD envelope fixture.
fn cad_fixture_bytes(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bytes, mut word, mut bits) = (Vec::new(), 0_u32, 0_u32);
    for symbol in text.bytes().filter(|symbol| *symbol != b'=') {
        word = (word << 6) | ALPHABET.iter().position(|candidate| *candidate == symbol).expect("base64 symbol") as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((word >> bits) as u8);
            word &= (1 << bits) - 1;
        }
    }
    bytes
}

/// 📐️ Two authors send the exact CAD operation bytes of the shared fixture (forward `CreateShapeModel` and `MoveReference`, then their inverses) through the hub socket; the dropped author catches up on identical bytes in commit order, so a CAD replica folding them reaches the fixture's snapshot hashes (`🌎️hub/🧩️compositions/📐️cad` replays the same bytes).
/// [shared fixture](../../../../../🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json)
#[test]
fn two_authors_exchange_the_cad_fixture_envelopes_byte_exact_across_a_drop() {
    run_socket_test(|| async {
        let fixture: serde_json::Value = serde_json::from_str(&semio_hub_testing::hub_source("🧪️tests/🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json")).expect("shared CAD envelope fixture");
        let rows = fixture["envelopes"].as_array().expect("fixture envelopes").clone();
        assert_eq!(rows.len(), 4);
        let mut state = test_state().await;
        let token_a = seed_author_token(&state).await;
        let token_b = seed_author_token(&state).await;
        let document_id = artifact_document_id_for_test("cad-fixture");
        let document_id = document_id.as_str();
        seed_genesis_for_document_for_test(&state, &token_a, STUDIO, document_id, "cad-fixture").await;
        let scope = DocumentScope::new(STUDIO, document_id);
        let descriptor = state.directory.get_document_descriptor(&scope).await.expect("descriptor lookup").expect("descriptor");
        install_document_open_catalog_for_test(&mut state, &descriptor);
        let (plan, grant_a) = issue_and_exchange_document_open_plan_for_test(&state, &token_a, &scope, "client:cad-fixture-a").await;
        let (_, grant_b) = issue_and_exchange_document_open_plan_for_test(&state, &token_b, &scope, "client:cad-fixture-b").await;
        let addr = spawn_server(state.clone()).await;
        let url = format!("ws://{addr}/scopes/{STUDIO}%2F{document_id}/document/ws?surface={}", plan.surface.surface_id);
        let envelope = |row: &serde_json::Value, actor: &str| MutationEnvelope {
            mutation_id: protocol::MutationId(row["mutationId"].as_str().expect("id").to_string()),
            document_id: WireArtifactId(document_id.into()),
            actor: ActorId(actor.to_string()),
            dependencies: Vec::new(),
            observed: None,
            target: Vec::new(),
            diff: protocol::ArtifactDiff { schema: protocol::SchemaId(row["diffSchema"].as_str().expect("diff schema").to_string()), payload: cad_fixture_bytes(row["diffBase64"].as_str().expect("diff bytes")) },
            inverse: protocol::InverseMutation { schema: protocol::SchemaId(row["inverseSchema"].as_str().expect("inverse schema").to_string()), payload: cad_fixture_bytes(row["inverseBase64"].as_str().expect("inverse bytes")) },
            timestamp: protocol::HybridLogicalTimestamp::new(0, 0),
            transaction: None, verb: None, line: None,
            references: None,
        };
        let accepted = |frame: &ServerFrame, batch: u64| matches!(frame, ServerFrame::Ack { batch_id, stages, .. } if *batch_id == batch && matches!(stages.last(), Some(AckStage::Applied { outcome }) if matches!(outcome.as_ref(), ApplyOutcome::Accepted)));
        let (mut socket_a, _) = connect_async(document_socket_request(&url, &token_a)).await.expect("author A socket");
        socket_a.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("A hello");
        assert!(matches!(next_server_frame(&mut socket_a).await, ServerFrame::Welcome { .. }));
        assert!(matches!(next_server_frame(&mut socket_a).await, ServerFrame::Session { .. }));
        let (mut socket_b, _) = connect_async(document_socket_request(&url, &token_b)).await.expect("author B socket");
        socket_b.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("B hello");
        assert!(matches!(next_server_frame(&mut socket_b).await, ServerFrame::Welcome { .. }));
        assert!(matches!(next_server_frame(&mut socket_b).await, ServerFrame::Session { .. }));

        let send = |index: usize, batch: u64| ClientFrame::Commands { batch_id: batch, envelopes: vec![envelope(&rows[index], &grant_a.actor_id)] };
        socket_a.send(client_binary(&send(0, 1), Lane::Command).await).await.expect("A create-shape-model");
        let acked = cad_frames_until(&mut socket_a, "A ack create", |frame| matches!(frame, ServerFrame::Ack { batch_id: 1, .. })).await;
        assert!(accepted(acked.last().expect("ack"), 1), "the hub admits the CAD operation bytes: {acked:?}");
        let seen = cad_frames_until(&mut socket_b, "B sees create", |frame| matches!(frame, ServerFrame::Commands { .. })).await;
        assert!(matches!(seen.last(), Some(ServerFrame::Commands { envelopes, .. }) if envelopes[0].diff.payload == envelope(&rows[0], &grant_a.actor_id).diff.payload), "B receives the exact CAD operation bytes");

        socket_b.close(None).await.expect("B drops");
        for (index, batch) in [(1_usize, 2_u64), (2, 3), (3, 4)] {
            socket_a.send(client_binary(&send(index, batch), Lane::Command).await).await.expect("A commit while B is away");
            let acked = cad_frames_until(&mut socket_a, "A ack while B is away", |frame| matches!(frame, ServerFrame::Ack { batch_id, .. } if *batch_id == batch)).await;
            assert!(accepted(acked.last().expect("ack"), batch), "{acked:?}");
        }

        let (_, reload_b) = issue_and_exchange_document_open_plan_for_test(&state, &token_b, &scope, "client:cad-fixture-b-reload").await;
        assert_eq!(reload_b.actor_id, grant_b.actor_id);
        let (mut reopened, _) = connect_async(document_socket_request(&url, &token_b)).await.expect("B reconnect");
        reopened.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("B reconnect hello");
        let caught_up = cad_frames_until(&mut reopened, "B catch-up", |frame| matches!(frame, ServerFrame::Session { .. })).await;
        let received: Vec<(String, Vec<u8>, Vec<u8>)> = caught_up.iter().filter_map(|frame| if let ServerFrame::Commands { envelopes, .. } = frame { Some(envelopes.iter().map(|row| (row.mutation_id.0.clone(), row.diff.payload.clone(), row.inverse.payload.clone()))) } else { None }).flatten().collect();
        let expected: Vec<(String, Vec<u8>, Vec<u8>)> = rows.iter().map(|row| (row["mutationId"].as_str().expect("id").to_string(), cad_fixture_bytes(row["diffBase64"].as_str().expect("diff")), cad_fixture_bytes(row["inverseBase64"].as_str().expect("inverse")))).collect();
        assert_eq!(received, expected, "B replays every CAD envelope byte-exact in commit order");
        let frontier = state.db.document(&db_artifact_id(&scope)).await.expect("document handle").frontier().await.expect("frontier");
        assert_eq!(frontier.commit_seq, 4, "one commit per fixture envelope");
        socket_a.close(None).await.expect("A close");
        reopened.close(None).await.expect("B close");
    });
}
