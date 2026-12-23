/// ♻️ Rebootstrap, supersession refusal and presence corpus laws: the rebootstrap that waits for the host reseed, the refused supersession retracted as a typed refusal and the folder archive presence corpus.

/// 🛟️ A hub `RebootstrapRequired` never strands a native document again (LD item 3, WG10 item 6): the actor asks its host for
/// the pair and does not dial into a Welcome it would have to refuse; the host's reseed restarts it at the pair — unacked local
/// work handed back to the guest — and its next Hello names the pair's baseline, so the hub's None/Tail Welcome goes Live.
#[cfg(not(target_arch = "wasm32"))]
#[tokio::test]
async fn a_rebootstrap_waits_for_the_hosts_reseed_and_says_hello_at_its_baseline() {
    let (bootstrap, pair) = demo_artifact_bootstrap(true).await;
    let baseline = bootstrap.baseline_frontier.clone();
    let (_, remote) = ChannelBackbone::pair("native-rebootstrap-test").await;
    let (_, receiver) = artifact_mailbox_pair();
    let (events, mut event_rx) = broadcast::channel(32);
    let mut actor = native_actor::ArtifactActor::new(
        test_pool(),
        ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: "demo".into(), schema: "demo/v1".into(), bindings: vec![PersistenceBinding::Hub { base_url: "http://hub.local".into(), space_id: "space-reseed".into(), surface: None }], watch_external: false, actor: "rebootstrap-test".into() },
        remote,
        receiver,
        events,
        Arc::new(std::sync::RwLock::new(None)),
        Arc::new(std::sync::RwLock::new(None)),
        None,
        semio_framework_async::CancelToken::root_now(),
    )
    .await;
    let local = sample_operation_envelope("unacked-local", 5).await;
    actor.queue_test_outbox(vec![local.clone()]);
    let control = semio_os_spr::RebootstrapRequired { space_id: "space-reseed".into(), document_id: "demo".into(), checkpoint_id: [0x22; 32], descriptor_hash: [0x11; 32], baseline_frontier: baseline.clone() };
    actor.inject_hub_frame(ServerFrame::RebootstrapRequired { control }).await;
    let mut asked = None;
    while let Ok(event) = event_rx.try_recv() {
        if let ArtifactEvent::RebootstrapRequired { control } = event {
            asked = Some(control);
        }
    }
    let asked = asked.expect("the actor asks its host for the pair instead of waiting for it inside a Welcome");
    assert_eq!((asked.scope.document_id.as_str(), asked.checkpoint_id.0, asked.baseline_frontier.head_edit_ordinal), ("demo", [0x22; 32], baseline.head_edit_ordinal));
    assert!(actor.bootstrap_test_state().8, "the actor waits for its host's reseed");
    let baseline_frontier = semio_os_directory::ArtifactFrontier { document_id: "demo".into(), head_edit_ordinal: baseline.head_edit_ordinal, head_edit_id: baseline.head_edit_id.clone(), last_commit_seq: baseline.last_commit_seq, chain_hash: semio_os_directory::ArtifactHash(baseline.chain_hash) };
    let _ = actor.handle_test_cmd(ArtifactActorMsg::Reseed { pack: pair.pack.clone(), spr: pair.spr.clone(), baseline: baseline_frontier }).await;
    let mut replayed = Vec::new();
    while let Ok(event) = event_rx.try_recv() {
        if let ArtifactEvent::RemoteMutations { envelopes } = event {
            replayed.extend(envelopes.into_iter().map(|envelope| envelope.mutation_id.0));
        }
    }
    assert_eq!(replayed, vec![local.mutation_id.0.clone()], "the unacked local operation goes back to the re-seeded guest");
    let (pack, spr, frontier, _, resume, _, _, outbox, rebootstrap) = actor.bootstrap_test_state();
    assert_eq!((pack.as_deref(), spr.as_deref(), frontier, resume, rebootstrap), (Some(pair.pack.as_slice()), Some(pair.spr.as_slice()), Some(baseline.clone()), None, false));
    assert_eq!(outbox, vec![local.mutation_id.0.clone()], "and stays queued for the hub");
    let mut socket = connect(&mut actor, "hub.v1.eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee").await;
    let ClientFrame::SocketHelloV1 { frontier, .. } = receive_frame(&mut socket).await else { panic!("the first frame is the hello") };
    assert_eq!(frontier, Some(baseline.clone()), "the rebuilt socket says Hello at the pair's baseline");
    actor.inject_hub_frame(ServerFrame::Welcome { session_id: "session-reseed".into(), resume_token: "resume-reseed".into(), server_frontier: baseline.clone(), bootstrap: Bootstrap::None }).await;
    assert!(matches!(actor.bootstrap_test_state().6, RemoteState::Live { .. }), "the hub's None Welcome is accepted like a first open");
}

/// 🛟️ A hub-refused batch holding a `Supersede` (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING): the whole batch is
/// withdrawn by its ids — the store receives `BackboneMessage::Retract` naming them, on its channel and through the document backbone alike — and the actor raises the typed
/// [`HISTORY_TRANSITION_REFUSED_CODE`] refusal naming it. No rebuild follows — the hub forces none after a refusal — and
/// the refused batch is never requeued or resent: the socket stays live and the author converges by the retraction.
#[cfg(not(target_arch = "wasm32"))]
#[tokio::test]
async fn a_refused_supersession_is_retracted_as_a_typed_refusal() {
    use semio_os_store_backbone::Backbone;
    let (bootstrap, _) = demo_artifact_bootstrap(true).await;
    let baseline = bootstrap.baseline_frontier.clone();
    let (mut backbone, remote) = ChannelBackbone::pair("native-refused-supersede-test").await;
    let (_, receiver) = artifact_mailbox_pair();
    let (events, mut event_rx) = broadcast::channel(32);
    let mut actor = native_actor::ArtifactActor::new(
        test_pool(),
        ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: "demo".into(), schema: "demo/v1".into(), bindings: vec![PersistenceBinding::Hub { base_url: "http://hub.local".into(), space_id: "space-supersede".into(), surface: None }], watch_external: false, actor: "supersede-test".into() },
        remote,
        receiver,
        events,
        Arc::new(std::sync::RwLock::new(None)),
        Arc::new(std::sync::RwLock::new(None)),
        None,
        semio_framework_async::CancelToken::root_now(),
    )
    .await;
    let operation = sample_operation_envelope("supersede-edit", 5).await;
    let supersede = semio_os_spr::TransitionSupersede { scope: None, inputs: vec![semio_os_spr::SupersededInput { target: MutationId("ghost".into()), replacement: semio_os_spr::InputReplacement::Withdrawn }] };
    let dependencies = supersede.targets();
    let transition = semio_os_spr::history_transition_envelope(&semio_os_spr::HistoryTransition::Supersede(supersede), &ArtifactId("demo".into()), &ActorId("supersede-test".into()), dependencies, semio_os_spr::HybridLogicalTimestamp::new(1, 9));
    actor.queue_test_outbox(vec![operation.clone(), transition.clone()]);
    let receipt = "hub.v1.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
    let mut socket = connect(&mut actor, receipt).await;
    assert!(matches!(receive_frame(&mut socket).await, ClientFrame::SocketHelloV1 { .. }));
    actor.inject_hub_frame(ServerFrame::Session { actor: receipt.into(), color: 2 }).await;
    let ClientFrame::Commands { batch_id, envelopes } = receive_frame(&mut socket).await else { panic!("the Session flushes the queued batch") };
    assert_eq!(envelopes.iter().map(|envelope| envelope.mutation_id.clone()).collect::<Vec<_>>(), vec![operation.mutation_id.clone(), transition.mutation_id.clone()]);
    while event_rx.try_recv().is_ok() {}

    actor.inject_hub_frame(ServerFrame::Ack { batch_id, stages: vec![AckStage::Applied { outcome: Box::new(ApplyOutcome::Rejected { reason: "history.unknown-target".into(), messages: Vec::new() }) }], frontier: baseline.clone() }).await;
    let (mut rolled_back, mut retracted, mut outcome, mut refusal) = (Vec::new(), Vec::new(), None, None);
    while let Ok(event) = event_rx.try_recv() {
        match event {
            ArtifactEvent::DocumentBackbone { message } => match semio_os_store_backbone::decode_hot_backbone_message_exact(&message).expect("canonical backbone message") {
                BackboneMessage::Mutations { envelopes } => rolled_back.extend(decode_envelopes(&envelopes).expect("rollback batch").into_iter().map(|envelope| envelope.mutation_id.0)),
                BackboneMessage::Retract { mutation_ids } => retracted.extend(mutation_ids),
                other => panic!("unexpected document backbone message {other:?}"),
            },
            ArtifactEvent::CommandOutcome { outcome: ack, .. } => outcome = Some(ack),
            ArtifactEvent::Conflict(message) => refusal = Some(message),
            _ => {}
        }
    }
    let refused = vec![operation.mutation_id.0.clone(), transition.mutation_id.0.clone()];
    assert!(rolled_back.is_empty(), "no inverse is replayed: {rolled_back:?}");
    assert_eq!(retracted, refused, "the operation and the transition are withdrawn by id");
    let store_bound: Vec<BackboneMessage> = backbone.receive().await.expect("the store end receives");
    assert!(store_bound.contains(&BackboneMessage::Retract { mutation_ids: refused }), "the store's own channel carries the retraction: {store_bound:?}");
    assert!(matches!(outcome, Some(CommandAckOutcome::Rejected { .. })), "the batch's own outcome is still reported: {outcome:?}");
    let refusal = refusal.expect("a refused transition is a typed refusal the runtime can show");
    assert_eq!((refusal.code.0.as_str(), refusal.level, refusal.target.clone()), (HISTORY_TRANSITION_REFUSED_CODE, semio_framework_diagnostic::Severity::Error, vec![transition.mutation_id.0.clone()]));

    assert!(!std::iter::from_fn(|| event_rx.try_recv().ok()).any(|event| matches!(event, ArtifactEvent::RebootstrapRequired { .. })), "a refusal asks for no rebuild");
    let (_, _, _, _, _, _, _, outbox, rebootstrap) = actor.bootstrap_test_state();
    assert_eq!((outbox, rebootstrap), (Vec::<String>::new(), false), "the refused batch is never requeued and nothing rebuilds");
}

/// 🫙️ Every case of the folder-archive-presence corpus an append-only folder log can stage (its folder never returns to
/// absent after holding an archive), through the native actor over a real folder: the bootstrap read of an empty folder
/// announces `DocumentArchiveAbsent` exactly once, no later read does, and an archive whose bytes the folder is known to hold
/// is not written again. The TypeScript worker runs the whole corpus (`💻️os/🧪️tests/🧪️folder-archive-restore`).
#[cfg(not(target_arch = "wasm32"))]
#[semio_framework_async_macros::async_test]
async fn the_folder_archive_presence_corpus_matches_the_native_actor() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️folder-archive-presence/🔣️.json")).expect("the corpus parses");
    let (document, schema) = ("presence-1", "s.test.root/1/*");
    let mut archives: std::collections::HashMap<&str, Vec<u8>> = std::collections::HashMap::new();
    for name in ["a", "b"] {
        let archive = semio_os_spr::DocumentArchivePack { parent_pack: name.as_bytes().to_vec(), parent_spr: semio_os_store_text_io::text_format::empty_document_spr(document, schema).await, members: Vec::new() };
        archives.insert(name, semio_os_spr::encode_document_archive_bytes(&archive).expect("encode the archive"));
    }
    let content = |value: &serde_json::Value| value.as_str().filter(|content| *content != "absent").map(|content| archives[content].clone());
    let mut staged = 0;
    for case in corpus["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("a case name");
        let steps = case["steps"].as_array().expect("steps");
        let mut holds = content(&case["bootstrap"]).is_some();
        let mut stageable = true;
        for step in steps {
            match step.get("read") {
                Some(read) if content(read).is_none() && holds => stageable = false,
                Some(read) => holds = content(read).is_some(),
                None => holds = true,
            }
        }
        if !stageable {
            continue;
        }
        let dir = semio_os_store_test_support::tempdir().expect("tempdir");
        let other_writer = FolderEventLogStorage::new(dir.path().to_path_buf());
        if let Some(archive) = content(&case["bootstrap"]) {
            other_writer.write_archive(document, schema, &archive).await.expect("the folder holds an archive at the open");
        }
        let (_, remote) = ChannelBackbone::pair(name).await;
        let (_, receiver) = artifact_mailbox_pair();
        let (events, mut observed) = broadcast::channel(64);
        let mut actor = native_actor::ArtifactActor::new(
            test_pool(),
            ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: document.into(), schema: schema.into(), bindings: vec![PersistenceBinding::Folder { path: dir.path().to_path_buf() }], watch_external: false, actor: "local".into() },
            remote,
            receiver,
            events,
            Arc::new(std::sync::RwLock::new(None)),
            Arc::new(std::sync::RwLock::new(None)),
            None,
            semio_framework_async::CancelToken::root_now(),
        )
        .await;
        actor.setup_test().await;
        for step in steps {
            match (step.get("read"), step.get("write")) {
                (Some(read), _) => {
                    if let Some(wanted) = content(read) {
                        if other_writer.read_archive(document).await.expect("the folder reads").as_ref() != Some(&wanted) {
                            other_writer.write_archive(document, schema, &wanted).await.expect("another writer's archive");
                        }
                    }
                    actor.handle_test_cmd(ArtifactActorMsg::ExternalChanged).await;
                }
                (None, Some(write)) => actor.handle_test_document_archive(content(write).expect("a write names an archive")).await,
                (None, None) => panic!("{name}: a step reads or writes"),
            }
        }
        let mut absent = 0;
        while let Ok(event) = observed.try_recv() {
            if matches!(event, ArtifactEvent::DocumentArchiveAbsent) {
                absent += 1;
            }
        }
        assert_eq!((absent, actor.folder_writes_test() as u64), (case["expected"]["absent"].as_u64().expect("absent"), case["expected"]["puts"].as_u64().expect("puts")), "{name}");
        staged += 1;
    }
    assert_eq!(staged, 7, "every case that never empties a held folder is staged");
}

/// 💾️ The folder write acknowledgment corpus (`native` section) through the native actor: an acknowledged write reports persisted; a refused
/// write, an unreadable or corrupt folder and a folder that changed under unsaved edits keep the document unsaved with a typed failure,
/// are retried or reported, never overwrite the folder and never roll the edits back. The TypeScript worker runs the `worker` section.
#[cfg(not(target_arch = "wasm32"))]
#[semio_framework_async_macros::async_test]
async fn the_folder_write_acknowledgment_corpus_matches_the_native_actor() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/💾️folder-write-acknowledgment/🔣️.json")).expect("the corpus parses");
    let (document, schema) = ("acknowledgment-1", "s.test.root/1/*");
    let archive_of = |pack: &[u8], spr: Vec<u8>| semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: spr, members: Vec::new() }).expect("encode the archive");
    let spr = semio_os_store_text_io::text_format::empty_document_spr(document, schema).await;
    let bytes = archive_of(b"a", spr.clone());
    let external = archive_of(b"external", spr);
    for case in corpus["native"].as_array().expect("native cases") {
        let name = case["name"].as_str().expect("a case name");
        let dir = semio_os_store_test_support::tempdir().expect("tempdir");
        let path = match case["binding"].as_str().expect("a binding") {
            "eventLog" => dir.path().to_path_buf(),
            "unregisteredPackCodec" => dir.path().join(format!("{document}.unregistered")),
            "corruptPackArchive" => { std::fs::write(dir.path().join(format!("{document}.unregistered.archive.semio")), b"not an archive").expect("a corrupt archive"); dir.path().join(format!("{document}.unregistered")) }
            "unreadableFolder" => { let blocker = dir.path().join("blocker"); std::fs::write(&blocker, b"not a folder").expect("a file where the folder should be"); blocker }
            other => panic!("{name}: unknown binding {other}"),
        };
        let (_, remote) = ChannelBackbone::pair(name).await;
        let (_, receiver) = artifact_mailbox_pair();
        let (events, mut observed) = broadcast::channel(64);
        let mut actor = native_actor::ArtifactActor::new(test_pool(), ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: document.into(), schema: schema.into(), bindings: vec![PersistenceBinding::Folder { path }], watch_external: false, actor: "local".into() }, remote, receiver, events, Arc::new(std::sync::RwLock::new(None)), Arc::new(std::sync::RwLock::new(None)), None, semio_framework_async::CancelToken::root_now(),).await;
        actor.setup_test().await;
        actor.handle_test_document_archive(bytes.clone()).await;
        for step in case["steps"].as_array().expect("steps") {
            match step.as_str().expect("a step") {
                "retry" => actor.retry_folder_write_test().await,
                "externalChanged" => { actor.handle_test_cmd(ArtifactActorMsg::ExternalChanged).await; }
                "externalArchive" => FolderTextStorage::new(dir.path().to_path_buf()).await.write_archive(document, "unregistered", &external, &ArtifactPackFiles { pack: b"external".to_vec(), spr: Vec::new(), ops: String::new() }, "dsl").await.expect("another writer's archive"),
                other => panic!("{name}: unknown step {other}"),
            }
        }
        let expected = &case["expected"];
        assert_eq!(actor.folder_write_acknowledgment_test(), (expected["persisted"].as_bool().expect("persisted"), expected["failures"].as_u64().expect("failures") as u32, expected["retryScheduled"].as_bool().expect("retry")), "{name}");
        let (mut statuses, mut conflicts, mut replaced) = (Vec::new(), Vec::new(), false);
        while let Ok(event) = observed.try_recv() {
            match event { ArtifactEvent::Status(status) => statuses.push(status.persisted), ArtifactEvent::Conflict(message) => conflicts.push(message.code.0), ArtifactEvent::DocumentArchiveReplaced { .. } => replaced = true, _ => {} }
        }
        assert_eq!(statuses.last().copied().unwrap_or(false), expected["persisted"].as_bool().expect("persisted"), "{name}: the last status event carries the acknowledgment");
        if let Some(code) = expected["conflict"].as_str() {
            assert!(conflicts.iter().any(|conflict| conflict == code), "{name}: the typed conflict {code} is reported: {conflicts:?}");
        }
        if expected["replaced"].as_bool() == Some(false) {
            assert!(!replaced, "{name}: unsaved edits are never rolled back by the folder");
        }
    }
}

/// 🗄️ The document archive authority corpus: the codec and the hub lane at their limit and one byte over, every saved case reopened byte
/// for byte from the folder, and an edit no archive can frame leaving the folder unsaved, reported and unchanged until a fitting archive arrives.
#[cfg(not(target_arch = "wasm32"))]
#[semio_framework_async_macros::async_test]
async fn the_document_archive_authority_corpus_saves_reopens_and_refuses() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🗄️document-archive-authority/🔣️.json")).expect("the corpus parses");
    let size = |value: &serde_json::Value| value.as_u64().expect("a byte count") as usize;
    let (document, schema) = ("authority-1", "s.test.root/1/*");
    let envelope = |id: String, forward: usize, inverse: usize| MutationEnvelope {
        mutation_id: MutationId(id),
        document_id: semio_os_spr::ArtifactId(document.into()),
        actor: ActorId("actor-a".into()),
        dependencies: Vec::new(),
        observed: None,
        target: Vec::new(),
        diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId(schema.into()), payload: semio_framework_value::paged::PagedBytes::try_from_slice(&vec![5; forward]).expect("forward") },
        inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId(schema.into()), payload: semio_framework_value::paged::PagedBytes::try_from_slice(&vec![9; inverse]).expect("inverse") },
        timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 3, physical_ms: 1, logical: 0 },
        transaction: None,
        verb: None,
        line: None,
        references: None,
    };

    for row in corpus["codec"].as_array().expect("codec cases") {
        let archive = semio_os_spr::DocumentArchivePack { parent_pack: vec![7], parent_spr: vec![3; size(&row["historyBytes"])], members: Vec::new() };
        match semio_os_spr::encode_document_archive_bytes(&archive) {
            Ok(bytes) => {
                assert_eq!((true, bytes.len()), (row["accepted"].as_bool().expect("accepted"), size(&row["archiveBytes"])), "{}", row["name"]);
                assert!(semio_os_spr::decode_document_archive_bytes(&bytes).await.expect("reopens") == archive, "{}", row["name"]);
            }
            Err(_) => assert_eq!(row["accepted"].as_bool(), Some(false), "{}", row["name"]),
        }
    }

    let message_of = |forwards: &[usize]| BackboneMessage::from_envelopes(&forwards.iter().enumerate().map(|(index, forward)| envelope(format!("hub-{index}"), *forward, 1)).collect::<Vec<_>>()).encode_op().expect("a backbone message");
    for row in corpus["backbone"].as_array().expect("backbone cases") {
        let (target, operations) = (size(&row["messageBytes"]), size(&row["operations"]));
        let share = target / operations - 1_024;
        let mut forwards = vec![share; operations];
        forwards[operations - 1] = share + target - message_of(&forwards).len();
        let message = message_of(&forwards);
        assert_eq!(message.len(), target, "{}", row["name"]);
        let accepted = row["accepted"].as_bool().expect("accepted");
        assert_eq!(decode_hot_backbone_message_exact(&message).is_ok(), accepted, "{}", row["name"]);
    }
    for row in corpus["operation"].as_array().expect("operation cases") {
        let batch = semio_os_spr::encode_envelopes(&[envelope("hub-1".into(), size(&row["payloadBytes"]) - 1, 1)]);
        assert_eq!(semio_os_spr::decode_document_backbone_envelopes_exact(&batch).is_ok(), row["accepted"].as_bool().expect("accepted"), "operation {}", row["name"]);
    }

    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let overflow = &corpus["overflow"];
    let mut cases: Vec<(String, usize, usize, usize)> = corpus["saved"].as_array().expect("saved cases").iter().map(|row| (row["name"].as_str().expect("a name").to_string(), size(&row["edits"]), size(&row["forwardBytes"]), size(&row["inverseBytes"]))).collect();
    cases.push(("overflow".to_string(), 0, 0, 0));
    for (name, edits, forward, inverse) in cases {
        let path = dir.path().join(&name);
        std::fs::create_dir_all(&path).expect("a case folder");
        let (_, remote) = ChannelBackbone::pair(&name).await;
        let (_, receiver) = artifact_mailbox_pair();
        let (events, mut observed) = broadcast::channel(64);
        let mut actor = native_actor::ArtifactActor::new(test_pool(), ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}, document_id: document.into(), schema: schema.into(), bindings: vec![PersistenceBinding::Folder { path: path.clone() }], watch_external: false, actor: "local".into() }, remote, receiver, events, Arc::new(std::sync::RwLock::new(None)), Arc::new(std::sync::RwLock::new(None)), None, semio_framework_async::CancelToken::root_now(),).await;
        actor.setup_test().await;
        let spr = semio_os_store_text_io::text_format::empty_document_spr(document, schema).await;
        let genesis = semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: b"a".to_vec(), parent_spr: spr, members: Vec::new() }).expect("genesis encodes");
        actor.handle_test_document_archive(genesis.clone()).await;
        let folder = FolderEventLogStorage::new(path.clone());
        if edits > 0 {
            let envelopes: Vec<MutationEnvelope> = (0..edits).map(|index| envelope(format!("{name}-{index}"), forward, inverse)).collect();
            actor.handle_test_cmd(ArtifactActorMsg::LocalMutations { envelopes }).await;
            assert!(actor.folder_write_acknowledgment_test().0, "{name}: saved");
            let bytes = folder.read_archive(document).await.expect("the folder reads").expect("an archive");
            let reopened = semio_os_spr::decode_document_archive_bytes(&bytes).await.expect("reopens");
            let log = semio_os_spr::decode_history(&reopened.parent_spr, &semio_os_spr::DecodeOptions::default()).await.expect("the log reopens");
            assert_eq!(log.edits.len(), edits, "{name}");
            for edit in &log.edits {
                assert!(edit.ops[0].binary.as_deref() == Some(vec![5; forward].as_slice()), "{name}: forward bytes");
                assert!(edit.inverse.is_empty(), "{name}: a derived inverse is never persisted");
            }
            continue;
        }
        for (id, bytes) in [("too-large", size(&overflow["editBytes"])), ("after", size(&overflow["laterEditBytes"]))] {
            actor.handle_test_cmd(ArtifactActorMsg::LocalMutations { envelopes: vec![envelope(id.into(), bytes, 1)] }).await;
            assert!(!actor.folder_write_acknowledgment_test().0, "{id}: unsaved");
            assert_eq!(folder.read_archive(document).await.expect("the folder reads"), Some(genesis.clone()), "{id}: the folder is unchanged");
        }
        let (mut failure, mut refusals) = (None, 0);
        while let Ok(event) = observed.try_recv() {
            match event {
                ArtifactEvent::Status(status) => failure = status.write_failure.map(|failure| failure.code),
                ArtifactEvent::Conflict(message) if message.code.0 == "folderArchiveRefused" => refusals += 1,
                _ => {}
            }
        }
        assert_eq!((failure.as_deref(), refusals), (Some("folder-write-failed"), 1), "the refusal is reported once");
        actor.handle_test_document_archive(genesis).await;
        assert!(actor.folder_write_acknowledgment_test().0, "a complete archive that fits saves again");
    }
}

/// 🧹️ The folder event log compaction corpus: the log holds exactly the bytes the law names after every save and each document reads back.
#[cfg(not(target_arch = "wasm32"))]
#[semio_framework_async_macros::async_test]
async fn the_folder_event_log_compaction_corpus_keeps_the_log_proportional_to_its_live_archives() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧹️folder-event-log-compaction/🔣️.json")).expect("the corpus parses");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let storage = FolderEventLogStorage::new(dir.path().to_path_buf());
    let schema = corpus["schemaName"].as_str().expect("a schema");
    let mut latest = std::collections::BTreeMap::<String, Vec<u8>>::new();
    for (index, step) in corpus["steps"].as_array().expect("steps").iter().enumerate() {
        let document = step["document"].as_str().expect("a document");
        let bytes = step["archiveBytes"].as_u64().expect("archive bytes") as usize;
        let history = bytes - if bytes < 133 { 5 } else { 7 };
        let archive = semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: vec![1], parent_spr: vec![index as u8 + 1; history], members: Vec::new() }).expect("the archive encodes");
        assert_eq!(archive.len(), bytes, "step {index}");
        storage.write_archive(document, schema, &archive).await.expect("the folder takes it");
        latest.insert(document.to_string(), archive);
        assert_eq!(std::fs::metadata(storage.event_path()).expect("the log").len(), step["logBytes"].as_u64().expect("log bytes"), "step {index}");
        for (document, held) in &latest {
            assert!(storage.read_archive(document).await.expect("the folder reads").as_ref() == Some(held), "{document} after step {index}");
        }
    }
}

/// 🕸️ Corpus `restartedOutbox` of `🔙️refused-withdrawal`: a refusal takes the queued steps that depend on the refused
/// operation with it and leaves the independent edits queued, like the TS outbox.
#[semio_framework_async_macros::async_test]
async fn a_refusal_takes_its_queued_dependents_with_it() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🔙️refused-withdrawal/🔣️.json")).expect("the corpus parses");
    let row = &corpus["restartedOutbox"];
    let names = |value: &serde_json::Value| value.as_array().expect("an id list").iter().map(|id| id.as_str().expect("an id").to_string()).collect::<Vec<_>>();
    let queued: Vec<MutationEnvelope> = row["queued"].as_array().expect("the queue").iter().map(|entry| {
        let mut envelope = document_backbone_envelope(entry["id"].as_str().expect("an id"), "doc-restarted-outbox");
        envelope.dependencies = names(&entry["dependencies"]).into_iter().map(MutationId).collect();
        envelope
    }).collect();
    let refused: Vec<MutationEnvelope> = queued.iter().filter(|envelope| names(&row["refused"]).contains(&envelope.mutation_id.0)).cloned().collect();
    let withdrawn: Vec<String> = withdrawal_closure(&refused, &queued).into_iter().map(|envelope| envelope.mutation_id.0).collect();
    assert_eq!(withdrawn, names(&row["withdrawn"]));
}
