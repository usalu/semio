//! 👁️✏️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.5 — the real
//! `semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect` (closed by w0-f, gap 2), used directly
//! rather than a local stand-in.
use semio_plugin::artifact_app_laws::assert_editor_and_viewer_share_dialect;
use semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp;
use semio_s_artifact_gis_gismap::viewer::gismap::GisMapViewer;
use semio_s_artifact_gis_gisterrain::editor::gis3d::Gis3dPlayApp;
use semio_s_artifact_gis_gisterrain::viewer::gisterrain::GisTerrainViewer;

#[test]
fn gis_component_assembly_declares_exact_package_identity_before_descriptor_emission() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️artifact-identity/🔣️.json")).unwrap();
    let plugin = super::plugin().expect("GIS component must assemble with its exact semio:gis package identity");
    assert_eq!(plugin.manifest.plugin_id, fixture["pluginId"].as_str().unwrap());
    assert_eq!(plugin.artifact_definitions().len(), fixture["artifacts"].as_array().unwrap().len());
    for row in fixture["artifacts"].as_array().unwrap() {
        let kind = row["kind"].as_str().unwrap();
        let identity = semio_plugin::ArtifactIdentity::parse(kind).unwrap();
        let definition = plugin.artifact_definitions().get(&identity).expect("literal canonical identity is registered");
        assert!(definition.capabilities().all(|capability| capability.identity().as_str().starts_with(&format!("{kind}."))));
        assert!(definition.capabilities().any(|capability| capability.claims().iter().any(|claim| claim.value() == row["nativeDialect"].as_str().unwrap())));
        assert!(definition.capabilities().any(|capability| capability.claims().iter().any(|claim| claim.value() == row["documentSchema"].as_str().unwrap())));
        assert!(definition.capabilities().any(|capability| capability.claims().iter().any(|claim| claim.namespace().as_str() == "codec-extension" && claim.value() == row["codecExtension"].as_str().unwrap())));
        assert!(!definition.capabilities().any(|capability| capability.claims().iter().any(|claim| claim.namespace().as_str() == "extension")), "GIS native codec extensions are schema-scoped, not global format authority");
        for role in row["roles"].as_array().unwrap() {
            let expected = format!("{}#{}", row["nativeDialect"].as_str().unwrap(), role.as_str().unwrap());
            assert_eq!(plugin.manifest.apps.iter().filter(|app| app.id == expected).count(), 1, "each literal role has exactly one actual app");
        }
    }
    for kind in fixture["hostileKinds"].as_array().unwrap() {
        let identity = semio_plugin::ArtifactIdentity::parse(kind.as_str().unwrap()).unwrap();
        assert!(plugin.artifact_definitions().get(&identity).is_none());
    }
    assert_eq!(plugin.manifest.apps.len(), 4, "both GIS artifacts retain their editor and viewer");
    assert_eq!(semio_s_artifact_gis_gismap::artifact_kind().id, fixture["artifacts"][0]["kind"].as_str().unwrap());
}

/// 🛂️ Each requested capability names exactly what it does: every artifact writes to its own open document.
#[test]
fn gis_component_assembly_requests_exactly_the_declared_capabilities() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️artifact-identity/🔣️.json")).unwrap();
    let plugin = super::plugin().expect("GIS component must assemble");
    let requested: Vec<_> = plugin.descriptor_extras().capability_requests.iter().map(|request| serde_json::json!({ "id": request.id.0, "scope": request.scope, "reason": request.reason, "optional": request.optional })).collect();
    assert_eq!(serde_json::Value::from(requested), fixture["capabilityRequests"]);
}

/// 🔀️ The navbar role switch renders only when ONE plugin manifest holds an editor and a viewer whose dialect coordinates are equal (`surfaceRoleAppsV1`), so each GIS artifact must publish exactly that pair.
/// 💡️ The gateway resolves original inference through the process-global registry, so assembling the gis plugin must publish its executable whole-map inference service there.
#[test]
fn gis_component_assembly_registers_the_executable_gismap_inference_service_for_the_gateway() {
    super::plugin().expect("GIS component must assemble");
    let services = semio_plugin::list_artifact_inference_services().expect("the process-global inference registry is readable");
    assert!(services.iter().any(|service| service.artifact_kind == "s.gis.gismap" && service.inference_schema == "s.gis.gismap.inference"), "assembly must register s.gis.gismap.inference, found {services:?}");
}

#[test]
fn gis_manifest_publishes_one_editor_viewer_pair_per_artifact_dialect() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️artifact-identity/🔣️.json")).unwrap();
    let plugin = super::plugin().expect("GIS component must assemble");
    for row in fixture["artifacts"].as_array().unwrap() {
        let native = row["nativeDialect"].as_str().unwrap();
        let pick = |role: semio_framework::AppRole| plugin.manifest.apps.iter().filter(|app| app.role == role && app.id.starts_with(native)).collect::<Vec<_>>();
        let (editors, viewers) = (pick(semio_framework::AppRole::Editor), pick(semio_framework::AppRole::Viewer));
        assert_eq!((editors.len(), viewers.len()), (1, 1), "{native} publishes exactly one editor and one viewer");
        assert_eq!(editors[0].dialect, viewers[0].dialect, "{native} editor and viewer share one dialect coordinate");
    }
}

/// 🧪️ Contract §2.5 — the read-only guarantee of a viewer whose verbs are window-config writes, which the stateless
/// `ViewEmit` seam cannot carry: `ViewerApp::handle` refuses them, so every declared verb must travel the retained route.
/// The artifact crates' own viewer tests prove that each emission writes window config and nothing else.
fn assert_viewer_verbs_travel_the_retained_route(definition: &semio_plugin::AppDefinition) {
    let actions: Vec<_> = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(definition, window)).collect();
    assert!(!actions.is_empty(), "the viewer declares at least one verb");
    for action in &actions {
        assert_eq!(action.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated, "viewer action '{}' must travel the retained route", action.id);
    }
}

#[test]
fn gismap_viewer_never_mutates() {
    assert_viewer_verbs_travel_the_retained_route(&semio_s_artifact_gis_gismap::viewer::gismap::create_gismap_viewer());
}

#[semio_framework_async_macros::async_test]
async fn gismap_editor_and_viewer_share_dialect() {
    assert_editor_and_viewer_share_dialect::<Gis2dPlayApp, GisMapViewer>().await;
}

#[test]
fn gisterrain_viewer_never_mutates() {
    assert_viewer_verbs_travel_the_retained_route(&semio_s_artifact_gis_gisterrain::viewer::gisterrain::create_gisterrain_viewer());
}

#[semio_framework_async_macros::async_test]
async fn gisterrain_editor_and_viewer_share_dialect() {
    assert_editor_and_viewer_share_dialect::<Gis3dPlayApp, GisTerrainViewer>().await;
}
