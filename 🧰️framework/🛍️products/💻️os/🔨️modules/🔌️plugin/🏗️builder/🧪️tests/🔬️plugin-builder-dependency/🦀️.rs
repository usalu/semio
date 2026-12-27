use semio_plugin_builder::PluginBuilder;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_registry::{FlowExtensionDeclaration, HostMediaHandlerDeclaration};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_decl_registry::artifact_registration::ArtifactContribution;
use semio_plugin_decl_registry::{FlowExtensionExecutableIdentity, FlowExtensionManifest};
use std::sync::atomic::{AtomicUsize, Ordering};

static MESH_IMPORT_EXECUTIONS: AtomicUsize = AtomicUsize::new(0);
/// 🔒️ `MESH_IMPORT_EXECUTIONS` is process-global, and BOTH tests that read it reset it to 0 first,
/// so running them concurrently makes each one observe the other's increments — a race that is
/// invisible whenever either test is run alone. Every test touching that counter takes this
/// guard, which is what actually makes the assertions about it meaningful.
static MESH_IMPORT_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

async fn host_media_kind() -> semio_framework::ArtifactKindSpec {
    semio_framework::ArtifactKindSpec {
        id: "3d.builder-test".into(),
        label: semio_ui_locale::LocalizedLabel::native("Builder Test 3D", "Builder-Test 3D"),
        source_format: "semio.builder-test.mesh/v1".into(),
        component_kind: "builder-test".into(),
        dimension: "3d".into(),
        media_capability: semio_framework::OsMediaCapability::MeshOnly,
        media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
        schema: "semio.builder-test.mesh/v1".into(),
        export_formats: Vec::new(),
        import_formats: Vec::new(),
        export_stdio_kinds: Vec::new(),
        import_stdio_kinds: Vec::new(),
    }
}

fn counting_mesh_importer(_mesh: &semio_framework::MeshData) -> Result<semio_framework_pack_json::Value, String> {
    MESH_IMPORT_EXECUTIONS.fetch_add(1, Ordering::SeqCst);
    Ok(semio_framework_pack_json::json!({ "bridge": "counting" }))
}

fn alternate_mesh_importer(_mesh: &semio_framework::MeshData) -> Result<semio_framework_pack_json::Value, String> {
    MESH_IMPORT_EXECUTIONS.fetch_add(100, Ordering::SeqCst);
    Ok(semio_framework_pack_json::json!({ "bridge": "alternate" }))
}

use crate::builder_test_hosts::builder_unit_1::dependency_fixture::mutations::add_value::AddValue;
use crate::builder_test_hosts::builder_unit_1::dependency_fixture::mutations::DependencyTestOp;
use crate::builder_test_hosts::builder_unit_1::dependency_fixture::DependencyTestSnapshot;

#[doc(hidden)]
pub async fn contribution(target_artifact_kind: &str) -> ArtifactContribution {
    ArtifactContribution::builder(target_artifact_kind).await.mutation::<DependencyTestSnapshot, DependencyTestOp, AddValue>("dep-target.document", 1, 1).await.build()
}

#[doc(hidden)]
#[semio_framework_async_macros::async_test]
pub async fn dependency_gating_rejects_a_contribution_onto_a_non_dependency() {
    let error = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-contributor-missing-dep")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Contributor Missing Dep", "Builder-Test Beitragender mit fehlender Abhängigkeit"))
        .version("0.1.0")
        .package_id("semio:builder-test-contributor-missing-dep")
        .contributes(contribution("s.builder-test-dep-target.thing").await)
        .try_build()
        .err()
        .expect("a contribution with no matching declared dependency must be rejected");
    assert_eq!(error.code, "plugin-assembly.contribution-gate");
    assert!(error.message.contains("not a direct dependency"), "unexpected message: {}", error.message);
}

#[semio_framework_async_macros::async_test]
async fn a_direct_dependency_permits_its_contribution_and_lands_on_the_manifest() {
    let plugin = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-contributor-ok")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Contributor Ok", "Builder-Test Beitragender in Ordnung"))
        .version("0.1.0")
        .package_id("semio:builder-test-contributor-ok")
        .depends_on("builder-test-dep-target-ok", semio_framework::tree_pin!())
        .contributes(contribution("s.builder-test-dep-target-ok.thing").await)
        .try_build()
        .expect("a contribution onto a direct dependency must be accepted");
    assert_eq!(plugin.manifest.dependencies.len(), 1);
    assert_eq!(plugin.manifest.dependencies[0].plugin_id, "builder-test-dep-target-ok");
    assert_eq!(plugin.manifest.contributions.len(), 1);
    assert_eq!(plugin.manifest.contributions[0].artifact_kind, "s.builder-test-dep-target-ok.thing");
    assert_eq!(plugin.manifest.contributions[0].mutations[0].mutation_id, "dep-target.document#builder-test-contributor-ok:add-value");
}

#[semio_framework_async_macros::async_test]
async fn host_media_contributions_are_idempotent_and_execute_only_at_runtime() {
    let _guard = MESH_IMPORT_GUARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    MESH_IMPORT_EXECUTIONS.store(0, Ordering::SeqCst);
    let kind = host_media_kind().await;
    let bridge = HostMediaHandlerDeclaration::mesh_import("builder-test.media.mesh-import", kind.clone(), kind.schema.clone(), counting_mesh_importer).expect("typed bridge declaration");
    let plugin = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-media")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Media", "Builder-Test Medien"))
        .version("0.1.0")
        .package_id("semio:builder-test-media")
        .artifact_kind(kind.clone())
        .host_media_handler(bridge.clone())
        .host_media_handler(bridge)
        .try_build()
        .expect("identical frozen host-media declarations are idempotent");
    assert_eq!(MESH_IMPORT_EXECUTIONS.load(Ordering::SeqCst), 0, "assembly must never execute a media converter");
    assert_eq!(plugin.host_media_handlers().len(), 1);
    let result = plugin.import_mesh(&semio_plugin_decl_registry::MeshImportRequest { artifact_kind: kind.id.clone(), artifact_schema: kind.schema.clone(), mesh: semio_framework::MeshData::default() }).expect("runtime bridge execution");
    assert_eq!(result.document, semio_framework_pack_json::json!({ "bridge": "counting" }));
    assert_eq!(MESH_IMPORT_EXECUTIONS.load(Ordering::SeqCst), 1);
}

#[semio_framework_async_macros::async_test]
async fn host_media_identity_is_the_explicit_id_never_a_function_address() {
    let kind = host_media_kind().await;
    let first = HostMediaHandlerDeclaration::mesh_import("builder-test.media.twin", kind.clone(), kind.schema.clone(), counting_mesh_importer).expect("first twin");
    let twin = HostMediaHandlerDeclaration::mesh_import("builder-test.media.twin", kind.clone(), kind.schema.clone(), alternate_mesh_importer).expect("second twin");
    let plugin = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-media-twin")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Media Twin", "Builder-Test Medienzwilling"))
        .version("0.1.0")
        .package_id("semio:builder-test-media-twin")
        .artifact_kind(kind)
        .host_media_handler(first)
        .host_media_handler(twin)
        .try_build()
        .expect("the same explicit id and kind with another function address is one registration in every profile");
    assert_eq!(plugin.host_media_handlers().len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn host_media_conflicts_reject_the_whole_candidate_before_execution() {
    let _guard = MESH_IMPORT_GUARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    MESH_IMPORT_EXECUTIONS.store(0, Ordering::SeqCst);
    let kind = host_media_kind().await;
    let first = HostMediaHandlerDeclaration::mesh_import("builder-test.media.first", kind.clone(), kind.schema.clone(), counting_mesh_importer).expect("first bridge");
    let second = HostMediaHandlerDeclaration::mesh_import("builder-test.media.second", kind.clone(), kind.schema.clone(), alternate_mesh_importer).expect("second bridge");
    let error = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-media-conflict")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Media Conflict", "Builder-Test Medienkonflikt"))
        .version("0.1.0")
        .package_id("semio:builder-test-media-conflict")
        .artifact_kind(kind)
        .host_media_handler(first)
        .host_media_handler(second)
        .try_build()
        .err()
        .expect("two executable identities may not own one host-media target");
    assert_eq!(error.code, "plugin-assembly.host-media-target");
    assert_eq!(MESH_IMPORT_EXECUTIONS.load(Ordering::SeqCst), 0, "a rejected aggregate must have no runtime side effect");
}

#[semio_framework_async_macros::async_test]
async fn flow_extension_descriptors_are_idempotent_and_conflict_rejecting() {
    let manifest = FlowExtensionManifest::new("builder-test-flow", "Builder Test Flow", "0.1.0").expect("typed manifest");
    let executable = FlowExtensionExecutableIdentity::native("semio.builder-test.flow", "semio.builder-test.flow.module", "activate").expect("typed executable identity");
    let declaration = FlowExtensionDeclaration::new("builder-test.flow.contribution", manifest.clone(), executable.clone()).expect("flow declaration");
    let plugin = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-flow")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Flow", "Builder-Test Flow"))
        .version("0.1.0")
        .package_id("semio:builder-test-flow")
        .flow_extension(declaration.clone())
        .flow_extension(declaration)
        .try_build()
        .expect("identical frozen flow declarations are idempotent");
    assert_eq!(plugin.flow_extensions().len(), 1);
    let conflict = FlowExtensionDeclaration::new("builder-test.flow.other", manifest, executable).expect("conflicting target descriptor");
    let error = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-flow-conflict")
        .label(semio_plugin_builder::LocalizedLabel::native("Builder Test Flow Conflict", "Builder-Test Flow-Konflikt"))
        .version("0.1.0")
        .package_id("semio:builder-test-flow-conflict")
        .flow_extension(
            plugin
                .flow_extensions()
                .into_iter()
                .next()
                .map(|descriptor| FlowExtensionDeclaration::new(descriptor.id, descriptor.manifest, descriptor.executable_identity))
                .expect("a flow extension to rebuild from")
                .expect("the rebuilt descriptor to be valid"),
        )
        .flow_extension(conflict)
        .try_build()
        .err()
        .expect("one flow extension id may have exactly one contribution owner");
    assert_eq!(error.code, "plugin-assembly.flow-extension-target");
}

#[test]
fn authored_group_tags_reach_the_manifest() {
    let program = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-group-tags")
        .label(semio_plugin_builder::LocalizedLabel::data("Group tags"))
        .version("0.1.0")
        .package_id("semio:builder-test-group-tags")
        .tags(["3d-artifacts", "semio-artifacts"])
        .try_build()
        .expect("valid authored group tags");
    assert_eq!(program.manifest.tags, ["3d-artifacts", "semio-artifacts"]);
}

#[test]
fn duplicate_group_tags_fail_assembly() {
    let error = PluginBuilder::<_, semio_plugin_reactor_app::NoPluginApp>::new("builder-test-duplicate-group-tags")
        .label(semio_plugin_builder::LocalizedLabel::data("Duplicate group tags"))
        .version("0.1.0")
        .package_id("semio:builder-test-duplicate-group-tags")
        .tags(["3d-artifacts", "3d-artifacts"])
        .try_build()
        .err()
        .expect("duplicate authored group tags must be refused");
    assert_eq!(error.code, "plugin-assembly.tags");
}
