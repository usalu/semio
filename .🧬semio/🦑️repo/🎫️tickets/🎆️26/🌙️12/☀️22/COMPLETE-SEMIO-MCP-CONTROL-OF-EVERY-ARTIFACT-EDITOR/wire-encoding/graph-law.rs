
/// 🔌️ A graph member's wire encodes what it receives: a superseded edit is replayed, read before a later edit and opened again.
#[semio_framework_async_macros::async_test]
async fn a_graph_member_edit_is_superseded_replayed_and_opened_again() {
    use semio_s_artifact_stdio_semio_graph::schema::mutations::{change_node_label::ChangeNodeLabel, move_node::MoveNode, SemioGraphMutation};
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/graph-member-supersede/🔣️.json")).expect("graph member law");
    let point = |value: &serde_json::Value| semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: value[0].as_f64().unwrap(), y: value[1].as_f64().unwrap() };
    let document = law["document"].as_str().unwrap();
    let node = GraphNodeId::new(law["node"].as_str().unwrap().to_string());
    let seed = SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes: vec![SemioGraphNode { id: node.clone(), kind: String::new(), label: String::new(), position: point(&law["replacement"]), width: 0.0, height: 0.0, ports: Vec::new(), properties: Vec::new() }], edges: Vec::new() };
    let mut envelope = dsl::os_store::document_materialize::create_document_envelope::<SemioGraphSnapshot, SemioGraphMutation>(STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA, document, seed, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    envelope.dialect = Some(subset_dialect("graph"));
    let runtime = dsl::ArtifactStoreInitializationRuntime::new(document, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA, envelope.vcs.genesis.facts().share_snapshot(), envelope.vcs.genesis.facts().digest(), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()));
    let mut store = dsl::ArtifactStore::from_initialized_runtime_with_owners(envelope, runtime, 0, semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::<SemioGraphSnapshot, SemioGraphMutation>::new().member_store_owners(semio_s_artifact_stdio_contract::testing::unbounded_grant()).map(|(owners, _)| owners).unwrap_or_else(|_| panic!("graph store owners admit")));
    for mutation in [SemioGraphMutation::MoveNode(MoveNode { id: node.clone(), new_position: point(&law["moved"]) }), SemioGraphMutation::ChangeNodeLabel(ChangeNodeLabel { id: node.clone(), new_label: law["later"].as_str().unwrap().into() })] {
        semio_plugin::with_authoring_identity!(|identity| store.apply_one(store.generation(), mutation, dsl::os_store::store_schema::HistoryLane::Document, &mut identity).await).expect("registered graph operation");
    }
    let ids: Vec<_> = store.mutation_ops().expect("authored operation identities").into_iter().map(|operation| operation.mutation_id).collect();
    let replacement = SemioGraphMutation::MoveNode(MoveNode { id: node.clone(), new_position: point(&law["replacement"]) });
    semio_plugin::with_authoring_identity!(|identity| store.dispatch(dsl::os_store::store_schema::ArtifactCommand::Supersede { scope: None, inputs: vec![dsl::os_store::store_schema::SupersedeInput { target: ids[0].clone(), replacement: Some(replacement) }] }, &mut identity).await).expect("the move is superseded");
    assert_eq!(store.supersessions().len(), 1);
    let before = store.state_before(&ids[1], &dsl::HistoryInputDrafts::default()).expect("the state before the later edit");
    assert_eq!(before.nodes[0].position, point(&law["replacement"]), "the replay uses the replacement");
    drop(before);
    let saved = store.document_pack_bytes().await.expect("head pack");
    let expected = semio_framework_artifact_reference::ArtifactRef { artifact_id: document.into(), dialect: subset_dialect("graph") };
    let mut reopened = open_semio_member(&expected, None, &store.envelope_pack_bytes().await.expect("envelope pack"), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap_or_else(|error| panic!("the superseded member opens again: {error}"));
    assert_eq!(reopened.document_pack_bytes().await.expect("head pack"), saved, "the reopened member holds the superseded state");
    close_member(&mut reopened);
    for _ in 0..100_000 {
        let grant = quoted(store.close_owned_demands(4096).expect("quoted graph store close demand"));
        if matches!(store.close_owned_step_cold(grant).expect("bounded graph store close"), RetainedCloneStep::Complete(_)) {
            return;
        }
    }
    panic!("graph store close must converge");
}
