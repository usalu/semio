use semio_plugin::ArtifactEditor;
use semio_plugin::Editor;
use crate::editor::*;

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_semio_graph_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, SEMIO_GRAPH_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<SemioGraphEditor as ArtifactEditor>::DIALECT, SEMIO_GRAPH_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_and_viewer_share_one_dialect() {
    semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect::<SemioGraphEditor, crate::viewer::SemioGraphViewer>().await;
}

semio_plugin::history_edit_acceptance_law!("stdio/SemioGraphEditor", SemioGraphEditor, || semio_plugin::App { definition: create_semio_graph_editor(), examples: Vec::new() }, "../..");

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<SemioGraphEditor>>(create_semio_graph_editor).await;
}

/// 🔁️ A graph composed into another document re-encodes an operation to the bytes its codec authored, so accepting an edited past operation verifies.
#[test]
fn a_composed_graph_writes_the_wire_it_receives() {
    use crate::schema::mutations::SemioGraphMutation;
    use protocol::OpBinary;
    use store::os_store::document_store_owners::funded_member_store_owners;
    let producer = semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::<crate::schema::snapshot::SemioGraphSnapshot, SemioGraphMutation>::new();
    let owners = funded_member_store_owners(&producer).expect("the composed graph owns its catalog");
    let id = || crate::schema::snapshot::GraphNodeId::new("n1");
    for operation in [
        SemioGraphMutation::DeleteNode(crate::schema::mutations::DeleteNode { id: id() }),
        SemioGraphMutation::ChangeNodeLabel(crate::schema::mutations::ChangeNodeLabel { id: id(), new_label: "Renamed".into() }),
    ] {
        let bytes = operation.encode_op().expect("authored operation");
        let Some(store::os_store::ArtifactPreparedOperationSource::Pack { tag, .. }) = owners.operation_wire.source(&operation) else {
            panic!("the composed graph must stream its authored tagged record");
        };
        assert_eq!(bytes[..2], [1, u8::try_from(tag).expect("a one-byte tag")]);
    }
}
