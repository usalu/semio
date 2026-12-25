use crate::FLOW_DIALECT;
use semio_plugin::ArtifactViewer;
use semio_plugin::Viewer;
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use crate::viewer::flow::modes::view;
#[allow(unused_imports)]
use crate::viewer::flow::modes::view::windows::main;
#[allow(unused_imports)]
use crate::{FlowMutation, FlowSnapshot, FLOW_DOCUMENT_SCHEMA};
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_plugin::ArtifactView;
#[allow(unused_imports)]
use semio_plugin::ConfigView;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::Fault;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_plugin::NoConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfigMutation;
#[allow(unused_imports)]
use semio_plugin::NoPresence;
#[allow(unused_imports)]
use semio_plugin::NoPresenceMutation;
#[allow(unused_imports)]
use semio_plugin::NoTransient;
#[allow(unused_imports)]
use semio_plugin::NoTransientMutation;
#[allow(unused_imports)]
use semio_plugin::ViewEmit;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::viewer::flow::*;
use semio_plugin::{plugin_app_close_prelude::*};
use semio_plugin_reactor_app::__semio_dispatch_PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    enum FlowViewerTestApps: semio_plugin::PluginApp {
        FlowViewer(VcsArtifactApp<ViewerApp<FlowViewer>, semio_s_artifact_stdio_semio_flow_member::SemioFlowMember>),
    }
}

#[semio_framework_async_macros::async_test]
async fn flow_viewer_member_factory_and_full_store_close_match_neutral_contract() {
    use semio_framework::kernel::{ArtifactKind, Rights, Scope};
    use semio_plugin::{Plugin, PluginApp, PluginLifecycleStep};
    use semio_plugin::PluginBuilder;
    let fixture: Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧹️owners/🔣️.json")).unwrap();
    let definition = create_flow_viewer();
    assert_eq!(definition.role, AppRole::Viewer);
    assert_eq!(fixture["role"].as_str().unwrap(), "viewer");
    let id = definition.id.clone();
    let plugin = PluginBuilder::<_, FlowViewerTestApps>::new("flow-viewer-lifecycle")
        .label(semio_plugin::LocalizedLabel::native("Flow Viewer Lifecycle", "Flow-Betrachter-Lebenszyklus"))
        .version("0.1.0")
        .package_id("semio:flow-viewer-lifecycle")
        .depends_on("flow", semio_framework::tree_pin!())
        .viewer::<FlowViewer>(definition)
        .try_build()
        .unwrap();
    let document_rights = plugin
        .manifest
        .capabilities
        .iter()
        .filter(|capability| matches!(capability.artifact, ArtifactKind::Document))
        .map(|capability| {
            assert!(matches!(capability.scope, Scope::App));
            if matches!(capability.rights, Rights::Read) {
                "read"
            } else {
                "unexpected"
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(document_rights, fixture["documentRights"].as_array().unwrap().iter().map(|right| right.as_str().unwrap()).collect::<Vec<_>>());
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = plugin.create_app(&id, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).expect("registered Flow viewer factory births its snapshot").expect("registered Flow viewer factory must retain its typed member fleet");
    assert!(matches!(&app, FlowViewerTestApps::FlowViewer(_)));
    let items = fixture["grant"]["items"].as_u64().unwrap() as usize;
    let body = fixture["grant"]["bytes"].as_u64().unwrap() as usize;
    let mut completed = false;
    for _ in 0..fixture["maximumSteps"].as_u64().unwrap() {
        let demand = app.close_retirement_demands(body).expect("actual viewer quotes its next close turn");
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes.max(body), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        match app.close_step(scope.cx(), grant).expect("actual viewer closes through its declared five-lane owners") {
            PluginLifecycleStep::Progress(progress) => assert!(progress.fits(grant)),
            PluginLifecycleStep::Blocked { .. } => panic!("fresh viewer has no outstanding reader that may block close"),
            PluginLifecycleStep::AwaitingInput { reason } => panic!("fixture has no active worker input to await: {reason}"),
            PluginLifecycleStep::Complete(progress) => {
                assert!(progress.fits(grant));
                completed = true;
                break;
            }
        }
    }
    assert_eq!(completed, fixture["expected"]["complete"].as_bool().unwrap());
    assert_eq!(app.close_terminal_is_empty(), fixture["expected"]["terminalEmpty"].as_bool().unwrap());
}

#[semio_framework_async_macros::async_test]
async fn create_flow_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_flow_viewer();
    assert_eq!(def.role, AppRole::Viewer);
    assert_eq!(def.dialect, FLOW_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<FlowViewer as ArtifactViewer>::DIALECT, FLOW_DIALECT);
}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<FlowViewer>>(create_flow_viewer).await;
}
