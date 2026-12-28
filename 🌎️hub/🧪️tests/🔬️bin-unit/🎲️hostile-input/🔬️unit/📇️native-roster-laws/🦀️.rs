//! 📇️ HTTP laws for space-scoped native roster discovery.

use directory::os_directory::{DirectorySpaceKind, DirectorySpaceRole, DirectorySpaceVisibility};
use semio_hub_route_testkit::{create_space_for_test, issue_test_session, raw_http_request, spawn_restartable_server, test_state, upsert_member_for_test};
use semio_hub_trusted_catalog_fixtures as fixtures;
use std::sync::Arc;

#[tokio::test]
async fn native_roster_requires_current_space_membership_and_returns_the_verified_projection() {
    let profile = fixtures::verified_gis_map_integration_profile(&fixtures::unique_profile_root("native-roster-http")).await.expect("verified profile");
    let mut state = test_state().await;
    state.update_fixture_catalog(|generation, _| generation.verified_catalog = Some(profile.catalog().clone()));
    let (current, publisher) = semio_hub_state::HubCatalogCurrentV1::bind(state.catalog_generation().clone());
    state.catalog_current = current;
    let owner = issue_test_session(&state, "native-roster-owner@example.test").await;
    let spectator = issue_test_session(&state, "native-roster-reader@example.test").await;
    let outsider = issue_test_session(&state, "native-roster-outsider@example.test").await;
    let space = create_space_for_test(&state, &owner.user_id, "Native Roster", DirectorySpaceKind::Studio, DirectorySpaceVisibility::Private).await;
    upsert_member_for_test(&state, &space, "native-roster-reader@example.test", DirectorySpaceRole::Spectator).await;
    let (addr, shutdown, server) = spawn_restartable_server(state.clone()).await;
    let route = format!("/spaces/{space}/native-roster");
    let reader = format!("Bearer {}", spectator.token);
    let stranger = format!("Bearer {}", outsider.token);
    assert_eq!(raw_http_request(addr, "GET", &route, &[], &[]).await.status, 401);
    assert_eq!(raw_http_request(addr, "GET", &route, &[("Authorization", "Bearer invalid")], &[]).await.status, 401);
    assert_eq!(raw_http_request(addr, "GET", &route, &[("Authorization", stranger.as_str())], &[]).await.status, 403);
    assert_eq!(raw_http_request(addr, "GET", &format!("{route}?other=1"), &[("Authorization", reader.as_str())], &[]).await.status, 400);
    let response = raw_http_request(addr, "GET", &route, &[("Authorization", reader.as_str())], &[]).await;
    assert_eq!(response.status, 200);
    let body: serde_json::Value = serde_json::from_slice(&response.body).expect("roster JSON");
    let expected: serde_json::Value = serde_json::from_slice(&profile.catalog().native_roster_json()).expect("verified projection");
    assert_eq!(body["schema"], "semio.hub.space-native-roster/v1");
    assert_eq!(body["spaceId"], space);
    assert_eq!(body["roster"], expected);
    assert!(!String::from_utf8_lossy(&response.body).contains(&spectator.token));
    let roster = &body["roster"];
    let identity = roster["identity"].as_str().expect("roster identity");
    let package = &roster["packages"][0];
    let plugin = package["pluginId"].as_str().expect("package id");
    let base = format!("{route}/{identity}/packages/{plugin}");
    assert_eq!(raw_http_request(addr, "GET", &format!("{base}/component"), &[], &[]).await.status, 401);
    assert_eq!(raw_http_request(addr, "GET", &format!("{base}/component"), &[("Authorization", stranger.as_str())], &[]).await.status, 403);
    assert_eq!(raw_http_request(addr, "GET", &format!("{route}/{}/packages/{plugin}/receipt", "0".repeat(64)), &[("Authorization", reader.as_str())], &[]).await.status, 409);
    assert_eq!(raw_http_request(addr, "GET", &format!("{route}/{identity}/packages/no-such-plugin/receipt"), &[("Authorization", reader.as_str())], &[]).await.status, 404);
    for (asset, field) in [("component", "componentSha256"), ("descriptor", "descriptorSha256"), ("receipt", "receiptSha256")] {
        let response = raw_http_request(addr, "GET", &format!("{base}/{asset}"), &[("Authorization", reader.as_str())], &[]).await;
        assert_eq!(response.status, 200, "{asset}");
        let digest = directory::os_directory::io::binary::artifact_hash::hex_lower(&semio_framework_hash::Sha256::digest(&response.body));
        assert_eq!(digest, package[field].as_str().expect("advertised digest"));
    }
    let previous = state.catalog_generation().clone();
    let mut next = (*previous).clone();
    next.verified_catalog = None;
    publisher.claim(&previous).await.expect("current publication").publish(Arc::new(next), &state.document_open_plans, &state.socket_grants);
    assert_eq!(raw_http_request(addr, "GET", &route, &[("Authorization", reader.as_str())], &[]).await.status, 503);
    let _ = shutdown.send(());
    server.await.expect("HTTP server stopped");
}
