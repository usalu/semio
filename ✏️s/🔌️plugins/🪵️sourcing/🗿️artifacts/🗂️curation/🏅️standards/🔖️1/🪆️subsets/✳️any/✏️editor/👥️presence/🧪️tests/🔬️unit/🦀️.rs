//! 👥️ The presence laws of the sourcing curation editor: the rows domain broadcasts and binds every window, and a peer's selected row reaches the roster without touching a document and leaves with the peer.

use crate::editor::sourcing::editor_vocabulary::{SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN};
use crate::editor::sourcing::modes::edit::windows::{curated, grid, pool, preview};
use crate::editor::sourcing::create_sourcing_curation_app;
use crate::editor_unit_tests::context::new_app;
use semio_plugin::PluginApp;
use semio_plugin::artifact_app_laws::{fixture_mounted_policy, publish_fixture_presence_roster};

fn objects_with_id<'a>(value: &'a serde_json::Value, id: &str, found: &mut Vec<&'a serde_json::Value>) {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("id").and_then(serde_json::Value::as_str) == Some(id) {
                found.push(value);
            }
            map.values().for_each(|child| objects_with_id(child, id, found));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|child| objects_with_id(child, id, found)),
        _ => {}
    }
}

#[test]
fn the_rows_domain_broadcasts_and_every_window_binds_it() {
    let definition = serde_json::to_value(create_sourcing_curation_app()).expect("app definition json");
    let mut rows = Vec::new();
    objects_with_id(&definition, SOURCING_ROWS_DOMAIN, &mut rows);
    let declared = rows.iter().find(|row| row.get("selection").is_some()).expect("the rows interaction is declared");
    assert_eq!(declared["selection"]["broadcast"], true, "other users see this user's selected rows");
    assert_eq!(declared["granularities"][0]["id"], SOURCING_OBJECT_GRANULARITY);
    for window in [pool::SOURCING_CURATION_WINDOW_POOL, curated::SOURCING_CURATION_WINDOW_CURATED, grid::SOURCING_CURATION_WINDOW_GRID, preview::SOURCING_CURATION_WINDOW_PREVIEW] {
        let mut kinds = Vec::new();
        objects_with_id(&definition, window, &mut kinds);
        let bound = kinds.iter().any(|kind| kind.get("interactions").is_some_and(|refs| refs.to_string().contains(&format!("\"{SOURCING_ROWS_DOMAIN}\""))));
        assert!(bound, "window kind {window} binds the {SOURCING_ROWS_DOMAIN} domain");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_peers_selected_row_reaches_the_roster_without_touching_the_document() {
    let object_id = "beam-steel-ipe200";
    let mut peer = new_app().await;
    let interaction = protocol::PresenceInteraction { app_id: "sourcing-curation".into(), domains: vec![protocol::PresenceDomain { domain: SOURCING_ROWS_DOMAIN.into(), granularity: SOURCING_OBJECT_GRANULARITY.into(), selected: vec![object_id.into()], hovered: Vec::new() }] };
    let remote = protocol::PresencePeer { actor: "user:ada#s1".into(), connected_at_ms: 1, label: None, user_id: None, role: None, drag_ghost_json: None, presence_pack: None, interaction: Some(interaction.clone()), color: Some(3), surface: None, views: Vec::new(), ui: None, tool_run: None, principal_kind: None, active_tool: None, history_edit: None, typing: Vec::new() };
    let arrived = protocol::decode_presence_peer(&protocol::encode_presence_peer(&remote).await).await.expect("the peer record survives the wire");
    assert_eq!(arrived.interaction, Some(interaction.clone()));
    let document = peer.0.document_pack().await.expect("peer document before the roster");
    let grant = fixture_mounted_policy().maintenance;
    assert!(publish_fixture_presence_roster(&mut peer.0, 1, Some(9), std::slice::from_ref(&arrived), 1_000, peer.1.cx(), grant).await.is_none(), "the roster is admitted");
    {
        let roster = peer.0.roster.peer_presence_root();
        let (actor, presence) = roster.iter().next().expect("the peer reached the roster");
        assert_eq!(actor, "user:ada#s1");
        assert_eq!(presence.color, Some(3));
        assert_eq!(presence.interaction, Some(interaction));
    }
    assert_eq!(peer.0.document_pack().await.expect("peer document after the roster"), document, "presence changes no document");
    assert!(publish_fixture_presence_roster(&mut peer.0, 2, Some(9), &[], 2_000, peer.1.cx(), grant).await.is_none(), "the departure roster is admitted");
    assert_eq!(peer.0.roster.peer_presence_root().len, 0, "the departed peer's selection is retired");
    peer.close_fixture();
}
