/// 🛰️ A peer that was away reads what it missed in commit order, once; the author's resend after its own reconnect is
/// acknowledged without committing or relaying anything again.
#[test]
fn a_returning_peer_reads_missed_batches_in_order_and_a_resend_commits_nothing() {
    run_socket_test(|| async {
        let state = test_state().await;
        let token = seed_author_token(&state).await;
        announce_document_for_test(&state, STUDIO, "socket-a").await;
        let addr = spawn_server(state.clone()).await;
        let url = format!("ws://{addr}/scopes/{STUDIO}%2Fsocket-a/document/ws");
        let grant = || async { issue_document_socket_grant_fixture(Path((STUDIO.to_string(), "socket-a".to_string())), bearer_headers(&token), State(state.clone())).await.expect("document socket grant").0 };
        let receipt = grant().await;
        let (mut author, _) = connect_async(document_socket_request(&url, &token)).await.expect("author socket");
        author.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("author hello");
        assert!(matches!(next_server_frame(&mut author).await, ServerFrame::Welcome { .. }));
        assert!(matches!(next_server_frame(&mut author).await, ServerFrame::Session { .. }));
        let accepted = |frame: &ServerFrame, batch: u64| matches!(frame, ServerFrame::Ack { batch_id, stages, .. } if *batch_id == batch && matches!(stages.last(), Some(AckStage::Applied { outcome }) if matches!(outcome.as_ref(), ApplyOutcome::Accepted)));
        let mut queued = Vec::new();
        for (batch, id) in ["first", "second", "third"].into_iter().enumerate() {
            let mut envelope = sample_envelope(id, &WireArtifactId("socket-a".into())).await;
            envelope.actor = ActorId(receipt.actor_id.clone());
            author.send(client_binary(&ClientFrame::Commands { batch_id: batch as u64, envelopes: vec![envelope.clone()] }, Lane::Command).await).await.expect("queued batch");
            let ack = next_server_frame(&mut author).await;
            assert!(accepted(&ack, batch as u64), "{ack:?}");
            assert!(matches!(next_server_frame(&mut author).await, ServerFrame::Commands { .. }), "each commit is relayed");
            queued.push(envelope);
        }
        let _ = grant().await;
        let (mut peer, _) = connect_async(document_socket_request(&url, &token)).await.expect("returning peer socket");
        peer.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("peer hello");
        assert!(matches!(next_server_frame(&mut peer).await, ServerFrame::Welcome { .. }));
        let mut caught_up = Vec::new();
        loop {
            match next_server_frame(&mut peer).await {
                ServerFrame::Commands { envelopes, origin, .. } => {
                    assert_eq!(origin.0, HUB_CATCH_UP_ORIGIN);
                    caught_up.extend(envelopes.into_iter().map(|envelope| envelope.mutation_id.0));
                }
                ServerFrame::Session { .. } => break,
                other => panic!("unexpected frame during catch-up: {other:?}"),
            }
        }
        assert_eq!(caught_up, ["first", "second", "third"]);
        let _ = grant().await;
        let (mut again, _) = connect_async(document_socket_request(&url, &token)).await.expect("author reconnect");
        again.send(client_binary(&socket_hello(), Lane::Command).await).await.expect("reconnect hello");
        while !matches!(next_server_frame(&mut again).await, ServerFrame::Session { .. }) {}
        for (batch, envelope) in queued.into_iter().enumerate() {
            let batch = 10 + batch as u64;
            again.send(client_binary(&ClientFrame::Commands { batch_id: batch, envelopes: vec![envelope] }, Lane::Command).await).await.expect("resend");
            let ack = next_server_frame(&mut again).await;
            assert!(accepted(&ack, batch), "{ack:?}");
        }
        again.send(client_binary(&ClientFrame::PreviewPublish { key: "relay-fence".into(), seq: 1, payload: vec![] }, Lane::Preview).await).await.expect("relay fence");
        assert!(matches!(next_server_frame(&mut peer).await, ServerFrame::Preview { key, .. } if key == "relay-fence"), "a resend is never relayed as a new commit");
        let frontier = state.db.document(&db_artifact_id(&DocumentScope::new(STUDIO, "socket-a"))).await.expect("document handle").frontier().await.expect("frontier");
        assert_eq!(frontier.commit_seq, 3, "three commits, whatever was resent");
    });
}
