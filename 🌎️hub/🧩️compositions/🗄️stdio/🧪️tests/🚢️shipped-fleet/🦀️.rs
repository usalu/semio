//! 🛡️ Every stdio package ships a bounded, declared app fleet, and together the stdio packages ship every stdio app
//! and open every stdio artifact kind exactly once.

use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_framework::{AppRole, PackageDescriptor};
use semio_plugin::kernel::ActivationEvent;
use semio_plugin::plugin_runtime::{install_plugin_bundle_result, PluginRuntime};
use semio_plugin::{ArtifactRuntimeCapabilityRequirement, Plugin, PluginApp, PluginAssemblyError};
use semio_s_artifact_stdio_contract::editing::SNAPSHOT_EDIT_ACTION_IDS;
use semio_s_artifact_stdio_contract::ArtifactAssembly;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// 📏️ Apps one stdio component may assemble. Every registered app monomorphises the whole app runtime
/// (`VcsArtifactApp<EditorApp<E>/ViewerApp<V>, Members>`, its retained tool-job factories and snapshot-edit factory) and
/// is live code inside its component: all 176 stdio apps as ONE component drove an unoptimized rustc to 85 GB in one codegen
/// unit and `wasm-component-ld` refused it ("functions count exceeds limit of 1000000", chain b3 run 2, 2026-09-27). A
/// package ships whole artifact kinds, because the host resolves who opens a kind per kind (`on-artifact-kind:`), never per
/// subset — so the largest kind, `s.stdio.semio` (19 subsets, 38 apps), sets the bound; ST1's wasm32 measurement of
/// `stdio-semio` is recorded in ticket 26/09/23/END-TO-END-OS-HUB-COLLABORATION-MCP `📓️wp-st1.md`.
const SHIPPED_APP_CEILING: usize = 40;

/// 🧾️ One stdio package as it ships: the Cargo manifest whose playground rows declare its shipped editors, and the
/// descriptor its own component describes.
struct ShippedPackage {
    id: &'static str,
    manifest: &'static str,
    descriptor: PackageDescriptor,
}

/// 🛂️ Describes one assembled bundle through the runtime path its component's `describe` export takes.

/// 🔖️ Independent coordinate text of one dialect: `kind@standard/subset`.
fn coordinate(dialect: &semio_framework::ArtifactDialect) -> String {
    format!("{}@{}/{}", dialect.artifact_kind, dialect.standard, dialect.subset)
}

fn describe<PA: PluginApp>(bundle: Result<Plugin<PA>, PluginAssemblyError>) -> PackageDescriptor {
    let runtime = PluginRuntime::<PA>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).expect("explicit test mounted owner policy");
    let bundle = bundle.unwrap_or_else(|error| panic!("outward component assembly rejected: {error:?}"));
    install_plugin_bundle_result(&runtime, Ok(bundle));
    let bytes = ::semio_framework_async::poll::resolve_ready(semio_plugin::describe::describe_plugin(&runtime));
    semio_framework_value_intrinsic::FromValue::from_value(semio_os_kernel::pack_rt::decode_wire_value(&bytes).expect("descriptor bytes")).expect("strict descriptor")
}

/// 📦️ The stdio component and its twelve family components.
const PACKAGE_IDS: &[&str] = &["stdio", "stdio-text", "stdio-image", "stdio-media", "stdio-video", "stdio-cad", "stdio-bim", "stdio-mesh", "stdio-pdf", "stdio-office", "stdio-documents", "stdio-semio", "stdio-binary"];

/// 🎁️ Assembles and describes one stdio package by id.
fn shipped(id: &'static str) -> ShippedPackage {
    let (manifest, descriptor) = match id {
        "stdio" => (include_str!("../../🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_router::plugin())),
        "stdio-text" => (include_str!("../../🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_text::plugin())),
        "stdio-image" => (include_str!("../../🧩️extensions/🖼️image/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_image::plugin())),
        "stdio-media" => (include_str!("../../🧩️extensions/🎵️media/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_media::plugin())),
        "stdio-video" => (include_str!("../../🧩️extensions/🎬️video/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_video::plugin())),
        "stdio-cad" => (include_str!("../../🧩️extensions/🛠️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_cad::plugin())),
        "stdio-bim" => (include_str!("../../🧩️extensions/🏠️bim/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_bim::plugin())),
        "stdio-mesh" => (include_str!("../../🧩️extensions/🔺️mesh/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_mesh::plugin())),
        "stdio-pdf" => (include_str!("../../🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_pdf::plugin())),
        "stdio-office" => (include_str!("../../🧩️extensions/💼️office/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_office::plugin())),
        "stdio-documents" => (include_str!("../../🧩️extensions/📄️documents/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_documents::plugin())),
        "stdio-semio" => (include_str!("../../🧩️extensions/🧿️semio/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_semio::plugin())),
        "stdio-binary" => (include_str!("../../🧩️extensions/🔢️binary/🧩️component/📦️packages/🦀️rust/Cargo.toml"), describe(semio_hub_stdio_binary::plugin())),
        other => panic!("{other} is not a stdio package"),
    };
    ShippedPackage { id, manifest, descriptor }
}

/// 🌀️ Every stdio package, each assembled and described once per process.
fn packages() -> &'static [ShippedPackage] {
    static PACKAGES: OnceLock<Vec<ShippedPackage>> = OnceLock::new();
    PACKAGES.get_or_init(|| PACKAGE_IDS.iter().copied().map(shipped).collect())
}

#[test]
fn video_native_commitment_belongs_to_video_guest() {
    let video = shipped("stdio-video");
    let stdio = shipped("stdio");
    semio_hub_stdio_catalog::validate_native_codec_artifact_kinds_for_owner("stdio-video", &video.descriptor.manifest.artifact_kinds).unwrap();
    semio_hub_stdio_catalog::validate_native_artifact_catalog_contributions_for_owner("stdio-video", &video.descriptor.manifest.topic_contributions).unwrap();
    let video_ids = video.descriptor.manifest.artifact_kinds.iter().map(|kind| kind.id.as_str()).collect::<BTreeSet<_>>();
    assert_eq!(video_ids, ["s.stdio.avi", "s.stdio.mp4"].into_iter().collect());
    assert!(stdio.descriptor.manifest.artifact_kinds.iter().all(|kind| !video_ids.contains(kind.id.as_str())));
}

/// 📋️ The `app` of every `[[package.metadata.semio.playground]]` row of one manifest — one row per shipped editor.
fn declared_editors(manifest: &str) -> BTreeSet<String> {
    manifest
        .split("[[package.metadata.semio.playground]]")
        .skip(1)
        .filter_map(|row| row.lines().find_map(|line| line.strip_prefix("app = \"").and_then(|rest| rest.strip_suffix('"')).map(str::to_string)))
        .collect()
}

/// 🧫️ The neutral editor catalogue: every stdio editor app and the number of stdio formats.
fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/✏️editor-catalog/🔣️.json")).expect("neutral editor catalogue fixture")
}

/// 🗂️ The app ids one descriptor ships in one role.
fn app_ids(descriptor: &PackageDescriptor, role: AppRole) -> BTreeSet<String> {
    descriptor.manifest.apps.iter().filter(|app| app.role == role).map(|app| app.id.clone()).collect()
}

/// 🎬️ The artifact kinds one descriptor activates on.
fn activated_kinds(descriptor: &PackageDescriptor) -> BTreeSet<String> {
    descriptor
        .activation_events
        .iter()
        .map(|event| match event {
            ActivationEvent::OnArtifactKind { kind } => kind.clone(),
            other => panic!("{} activates on {other:?}, a stdio package activates on artifact kinds only", descriptor.manifest.plugin_id),
        })
        .collect()
}

/// ⚖️ LAW: each package registers exactly its playground-declared editors plus one viewer per shipped dialect, stays
/// under [`SHIPPED_APP_CEILING`], and every family depends on exactly `stdio` — so widening a component is a declared,
/// reviewed change of its playground rows, never a feature edit that silently ships another package's fleet.
#[test]
fn every_stdio_package_ships_exactly_its_declared_bounded_fleet() {
    let fixture = fixture();
    for package in packages() {
        let owner = fixture["deployedComponents"].as_array().expect("authored owners").iter().find(|row| row["id"].as_str() == Some(package.id)).expect("component has authored owner");
        assert!(package.manifest.contains(&format!("name = \"{}\"", owner["package"].as_str().expect("Cargo package"))));
        assert!(package.manifest.contains("role = \"hub\""));
        assert!(package.manifest.contains("component-kind = \"plugin\""));
        let descriptor = &package.descriptor;
        assert_eq!(descriptor.package_id, format!("semio:{}", package.id), "{} package identity", package.id);
        assert_eq!(descriptor.manifest.plugin_id, package.id, "{} plugin identity", package.id);
        let declared = declared_editors(package.manifest);
        assert_eq!(app_ids(descriptor, AppRole::Editor), declared, "{} ships exactly its playground-declared editors", package.id);
        let viewers = app_ids(descriptor, AppRole::Viewer).iter().map(|id| id.trim_end_matches("#viewer").to_string()).collect::<BTreeSet<_>>();
        assert_eq!(viewers, declared.iter().map(|id| id.trim_end_matches("#editor").to_string()).collect::<BTreeSet<_>>(), "{} ships the viewer of every shipped dialect, and only those", package.id);
        assert!(descriptor.manifest.apps.len() <= SHIPPED_APP_CEILING, "{} ships {} apps over the per-component ceiling of {SHIPPED_APP_CEILING}", package.id, descriptor.manifest.apps.len());
        let dependencies = descriptor.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.as_str()).collect::<Vec<_>>();
        assert_eq!(dependencies, if package.id == "stdio" { Vec::<&str>::new() } else { vec!["stdio"] }, "{} runtime dependencies", package.id);
    }
}

/// 🧮️ LAW: the stdio packages together ship every editor of the neutral catalogue and its viewer, each in exactly one
/// package, and every shipped editor exposes the complete details window and every snapshot edit action.
#[test]
fn the_stdio_packages_ship_every_stdio_app_exactly_once() {
    let fixture = fixture();
    let mut owners: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for package in packages() {
        for app in &package.descriptor.manifest.apps {
            owners.entry(app.id.as_str()).or_default().push(package.id);
        }
    }
    let repeated = owners.iter().filter(|(_, packages)| packages.len() > 1).collect::<Vec<_>>();
    assert!(repeated.is_empty(), "apps shipped by more than one package: {repeated:?}");
    let expected = fixture["editorApps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().to_string()).collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), fixture["editorCount"].as_u64().unwrap() as usize);
    assert_eq!(owners.keys().filter(|id| id.ends_with("#editor")).map(|id| id.to_string()).collect::<BTreeSet<_>>(), expected, "every catalogue editor ships");
    assert_eq!(owners.keys().filter(|id| id.ends_with("#viewer")).map(|id| id.trim_end_matches("#viewer").to_string()).collect::<BTreeSet<_>>(), expected.iter().map(|id| id.trim_end_matches("#editor").to_string()).collect::<BTreeSet<_>>(), "every catalogue dialect ships its viewer");
    for package in packages() {
        for app in package.descriptor.manifest.apps.iter().filter(|app| app.role == AppRole::Editor) {
            let details = app.window_kinds.iter().find(|window| window.id == fixture["detailsWindow"].as_str().unwrap()).unwrap_or_else(|| panic!("{} has no complete details window", app.id));
            for id in SNAPSHOT_EDIT_ACTION_IDS {
                assert!(details.actions.iter().any(|action| action.id == *id), "{} details window does not expose {id}", app.id);
            }
        }
    }
}

/// 🏷️ LAW: every stdio artifact kind is opened by exactly one package — the one shipping its apps activates on it, and
/// no other package does — so the catalog's `on-artifact-kind:` rows resolve every stdio document to the package that
/// can open every one of its subsets.
#[test]
fn every_stdio_kind_is_opened_by_exactly_one_package() {
    let fixture = fixture();
    let mut openers: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for package in packages() {
        let activated = activated_kinds(&package.descriptor);
        let opened = package.descriptor.manifest.apps.iter().map(|app| app.dialect.artifact_kind.clone()).collect::<BTreeSet<_>>();
        assert_eq!(activated, opened, "{} activates on exactly the kinds its apps open", package.id);
        for kind in activated {
            openers.entry(kind).or_default().push(package.id);
        }
    }
    let repeated = openers.iter().filter(|(_, packages)| packages.len() > 1).collect::<Vec<_>>();
    assert!(repeated.is_empty(), "kinds opened by more than one package: {repeated:?}");
    let expected = fixture["editorApps"].as_array().unwrap().iter().map(|app| app.as_str().unwrap().split('@').next().unwrap().to_string()).collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), fixture["formatCount"].as_u64().unwrap() as usize);
    assert_eq!(openers.keys().cloned().collect::<BTreeSet<_>>(), expected, "every stdio kind is opened");
}

/// 🧬️ LAW: every stdio package's assembly publishes its editors' document schemas, so a shipped editor's snapshot-edit
/// route resolves its contract — `plugin()` alone, no test-side registration. Measured before (S18 served matrix, native
/// probe 2026-09-28): `.artifact(…)` declarations kept their schemas plugin-local, `s.stdio.json` stayed unregistered and
/// every json `set-node` was refused `stdio.snapshot-edit.schema-unregistered`. The JSON oracle is serde_json.
#[semio_framework_async_macros::async_test]
async fn the_shipped_assembly_publishes_every_editor_document_schema_and_a_json_node_edit_lands() {
    use semio_framework_value_intrinsic::DslValue;
    for package in packages() {
        for app in package.descriptor.manifest.apps.iter().filter(|app| app.role == AppRole::Editor) {
            let kind = app.id.split('@').next().expect("an app id names its artifact kind");
            assert!(semio_framework_schema_registry::artifact_schema_descriptor_registered(kind), "{} ({}) edits {kind}, whose document schema its package's assembly must publish", app.id, package.id);
        }
    }
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::new_registered_app::<semio_plugin::EditorApp<semio_s_artifact_stdio_json::editor::json_any::JsonAnyEditor>, _>(async {
        semio_plugin::App { definition: semio_s_artifact_stdio_json::editor::json_any::create_json_editor(), examples: Vec::new() }
    }, semio_os_kernel::ActorId(semio_os_kernel::os_spr::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity)
    .await);
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let revision = semio_s_artifact_stdio_contract::window_kit_canonical_revision(app.test_document_revision());
    let source = r#"{"edited":["node",1,true]}"#;
    let args = DslValue::Object(vec![("nodeId".into(), DslValue::String("$".into())), ("revision".into(), DslValue::String(revision)), ("value".into(), DslValue::String(source.into()))]);
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app, "set-node", Some(args), &meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).expect("the shipped json editor admits a revision-bound root node edit");
    semio_plugin::with_authoring_identity!(|identity| semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).expect("the node edit publishes");
    let edited = semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_text(&app.snapshot().expect("json snapshot").value);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&edited).expect("the edited document is JSON"), serde_json::from_str::<serde_json::Value>(source).expect("serde_json oracle"), "the published document is exactly the applied source");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}

/// 🧪️ The environment variable naming the one package [`package_runtime_probe`] assembles in its child process.
const PROBE_PACKAGE: &str = "SEMIO_STDIO_RUNTIME_PROBE_PACKAGE";

/// 🏠️ LAW (d): every stdio package, assembled ALONE in its own process as its wasm guest is, hosts the complete runtime of
/// every artifact kind it opens — each schema, inference descriptor, document codec, composer, format and subset validator
/// the kind's owner declares is live in that process. Measured before (LB2 native probe, 2026-09-29): `stdio-image`'s
/// `plugin()` alone registered none of png/jpg/bmp/svg's schemas, and the bmp, wav, epw, binary, ifc, gif and semio roots
/// declared no runtime at all — 28 shipped editors refused every snapshot edit `stdio.snapshot-edit.schema-unregistered`.
#[test]
fn every_package_hosts_the_runtime_of_every_kind_it_opens_in_its_own_process() {
    let binary = std::env::current_exe().expect("the test binary");
    let failures = PACKAGE_IDS
        .iter().copied()
        .filter_map(|id| {
            let run = std::process::Command::new(&binary).args(["package_runtime_probe", "--exact", "--ignored", "--nocapture", "--test-threads", "1"]).env(PROBE_PACKAGE, id).output().expect("the package probe runs");
            (!run.status.success()).then(|| format!("{id} alone does not host every kind it opens:\n{}\n{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)))
        })
        .collect::<Vec<_>>();
    assert!(failures.is_empty(), "{} of {} packages fail:\n{}", failures.len(), PACKAGE_IDS.len(), failures.join("\n"));
}

/// 🔬️ The child half of LAW (d): assembles only the package [`PROBE_PACKAGE`] names and checks every runtime requirement of
/// every kind it activates on, exactly as the kind's owner declares them, against this process's live registries.
#[test]
#[ignore = "the child process of every_package_hosts_the_runtime_of_every_kind_it_opens_in_its_own_process"]
fn package_runtime_probe() {
    let id = std::env::var(PROBE_PACKAGE).expect("the parent law names one package");
    let package = shipped(PACKAGE_IDS.iter().copied().find(|candidate| *candidate == id).expect("a stdio package id"));
    assert_eq!(package.descriptor.package_id, format!("semio:{id}"), "{id} assembles alone");
    let assemblies = semio_hub_stdio_catalog::runtime_artifact_assemblies().expect("the stdio artifact assemblies");
    let mut unmet = Vec::new();
    for kind in activated_kinds(&package.descriptor) {
        let declaration = assemblies.iter().find_map(|assembly| match assembly {
            ArtifactAssembly::Runtime(declaration) if declaration.definition().identity().as_str() == kind => Some(declaration),
            _ => None,
        });
        let Some(declaration) = declaration else {
            unmet.push(format!("{kind}: its owner declares no runtime"));
            continue;
        };
        for requirement in declaration.runtime_capability_requirements().expect("the declaration's runtime requirements") {
            if !requirement_is_live(&requirement) {
                unmet.push(format!("{kind}: {requirement:?}"));
            }
        }
    }
    assert!(unmet.is_empty(), "{id} alone leaves {} runtime requirements unmet: {unmet:#?}", unmet.len());
}

/// 🔎️ Whether one runtime requirement is live in this process: schemas and inference descriptors in the kernel catalogs,
/// shared schema documents (`schema-export` claims) in the schema export registry,
/// document codecs in the store, composers, formats and subset validators in the io registries. Grammar rows are captured by
/// the plugin runtime and never published (`PluginRuntimeRegistry::languages`), so no process state answers them.
fn requirement_is_live(requirement: &ArtifactRuntimeCapabilityRequirement) -> bool {
    
    let claims = ::semio_framework_async::poll::resolve_ready(requirement.claims());
    let values = |namespace: &str| claims.iter().filter(|claim| claim.namespace().as_str() == namespace).map(|claim| claim.value().to_string()).collect::<BTreeSet<_>>();
    let value = |namespace: &str| values(namespace).into_iter().next().unwrap_or_default();
    match ::semio_framework_async::poll::resolve_ready(requirement.kind()).as_str() {
        "schema" => match value("schema-export").split_once('#') {
            Some((scope, export)) => semio_framework_schema_registry::resolve_schema_export(scope, export, semio_framework_schema_registry::SchemaFormat::JsonSchema).is_ok(),
            None => semio_framework_schema_registry::artifact_schema_descriptor_registered(&value("schema")),
        },
        "inference" => semio_framework_schema_registry::artifact_inference_descriptor_registered(&value("schema")),
        "codec" => ::semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::codec_registry::document_codec(&value("codec"))).expect("the document codec registry").is_some(),
        "composer" => ::semio_framework_async::poll::resolve_ready(semio_os_kernel::io::list_composer_entries()).expect("the composer registry").iter().any(|(writes, _)| coordinate(writes) == value("dialect")),
        "subset-validator" => ::semio_framework_async::poll::resolve_ready(semio_os_kernel::io::list_registered_subset_validator_dialects()).expect("the subset validator registry").into_iter().any(|dialect| coordinate(&semio_framework::ArtifactDialect::from(dialect)) == value("validated-dialect")),
        "representation" => values("extension").iter().filter_map(|extension| semio_os_kernel::io::format_descriptor(extension.trim_start_matches('.')).expect("the format catalog")).any(|format| format.mimes.iter().cloned().collect::<BTreeSet<_>>() == values("mime") && format.extensions.iter().cloned().collect::<BTreeSet<_>>() == values("extension")),
        "grammar" => true,
        other => panic!("unknown runtime capability category {other}"),
    }
}

/// 🩺️ The environment variable naming the one package [`package_contract_probe`] assembles in its child process.
const CONTRACT_PROBE_PACKAGE: &str = "SEMIO_STDIO_CONTRACT_PROBE_PACKAGE";

/// 🔗️ LAW (e): in every stdio package's own process — assembled alone, as its wasm guest is — every registered artifact's
/// snapshot contract compiles: each `$ref` it makes resolves against a schema document registered in that process. Measured
/// before (LB2 scratch, 2026-09-29): las/dwg/ifc refs named absent `$defs`, and semio brep/object/kit `$ref` shared documents
/// (`base/geometry.json`, `base/child.json` → `framework/schema/artifact-reference/child/schema.json`, `brep/inference.json`) that no guest registered — every
/// snapshot edit on those kinds was refused `stdio.snapshot-edit.invalid-schema-contract`.
#[test]
fn every_registered_snapshot_contract_resolves_in_each_package_process() {
    let binary = std::env::current_exe().expect("the test binary");
    let failures = PACKAGE_IDS
        .iter().copied()
        .filter_map(|id| {
            let run = std::process::Command::new(&binary).args(["package_contract_probe", "--exact", "--ignored", "--nocapture", "--test-threads", "1"]).env(CONTRACT_PROBE_PACKAGE, id).output().expect("the contract probe runs");
            if run.status.success() { eprint!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)); }
            (!run.status.success()).then(|| format!("{id} alone registers an unresolvable snapshot contract:\n{}\n{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)))
        })
        .collect::<Vec<_>>();
    assert!(failures.is_empty(), "{} of {} packages fail:\n{}", failures.len(), PACKAGE_IDS.len(), failures.join("\n"));
}

/// 👶️ The child half of LAW (e): assembles only the package [`CONTRACT_PROBE_PACKAGE`] names and compiles the snapshot
/// contract of every artifact schema registered in this process — owned and hosted alike.
#[test]
#[ignore = "the child process of every_registered_snapshot_contract_resolves_in_each_package_process"]
fn package_contract_probe() {
    let id = std::env::var(CONTRACT_PROBE_PACKAGE).expect("the parent law names one package");
    let package = shipped(PACKAGE_IDS.iter().copied().find(|candidate| *candidate == id).expect("a stdio package id"));
    assert_eq!(package.descriptor.package_id, format!("semio:{id}"), "{id} assembles alone");
    let contracts = semio_framework_schema_registry::with_artifact_schema_catalog(|entries| entries.iter().map(|entry| entry.id).collect::<Vec<_>>());
    assert!(!contracts.is_empty(), "{id} registers the snapshot contracts of the kinds it opens");
    let unresolved = contracts.iter().filter_map(|contract| {
        let result = semio_framework_schema::structural_validator_for(contract, "snapshot");
        result.err().map(|error| format!("{contract}: {error}"))
    }).collect::<Vec<_>>();
    assert!(unresolved.is_empty(), "{id} alone registers {} unresolvable snapshot contracts: {unresolved:#?}", unresolved.len());
}

/// 🪪️ LAW: each package publishes exactly its native factory kinds. Family descriptors host exactly the
/// declared document codecs for the kinds they open; the document runtime owner is independent of native factory ownership.
#[test]
fn every_family_descriptor_hosts_exactly_its_owners_codecs_for_the_kinds_it_opens() {
    let owners = semio_hub_stdio_catalog::native_codec_owner_ids();
    let assemblies = semio_hub_stdio_catalog::runtime_artifact_assemblies().expect("the stdio artifact assemblies");
    let owner_codecs = assemblies
        .iter()
        .filter_map(|assembly| match assembly {
            ArtifactAssembly::Runtime(declaration) => Some(declaration),
            _ => None,
        })
        .flat_map(|declaration| declaration.hosted_kinds().expect("a runtime declaration names its canonical owner"))
        .map(|kind| (kind.id, kind.schema, kind.owner))
        .collect::<BTreeSet<_>>();
    let package_ids = PACKAGE_IDS.iter().copied().collect::<BTreeSet<_>>();
    assert!(owners.iter().all(|owner| package_ids.contains(owner)), "every native owner ships as a package");
    for package in packages() {
        let kinds = &package.descriptor.manifest.artifact_kinds;
        if owners.contains(&package.id) {
            semio_hub_stdio_catalog::validate_native_codec_artifact_kinds_for_owner(package.id, kinds)
                .unwrap_or_else(|error| panic!("{} native factory inventory: {error}", package.id));
        } else {
            assert!(kinds.is_empty(), "{} has no native factories but publishes kinds", package.id);
        }
        let hosted = package.descriptor.manifest.hosted_artifact_kinds.iter().map(|kind| (kind.id.clone(), kind.schema.clone(), kind.owner.clone())).collect::<BTreeSet<_>>();
        assert_eq!(hosted.len(), package.descriptor.manifest.hosted_artifact_kinds.len(), "{} repeats hosted codec rows", package.id);
        if package.id == "stdio" {
            assert!(hosted.is_empty(), "stdio assembles its document runtimes without hosting them: {hosted:?}");
            continue;
        }
        let opened = activated_kinds(&package.descriptor);
        let expected = owner_codecs.iter().filter(|(id, _, _)| opened.contains(id)).cloned().collect::<BTreeSet<_>>();
        let covered = expected.iter().map(|(id, _, _)| id.clone()).collect::<BTreeSet<_>>();
        assert_eq!(covered, opened, "{} opens a kind without a declared document runtime", package.id);
        assert_eq!(hosted, expected, "{} hosts exactly the declared document codecs for its opened kinds", package.id);
    }
}

/// 🏠️ LAW (runtime host catalogs): every package hosting the runtime of an artifact the catalog owner assembles as a definition only
/// commits exactly that runtime under its own `stdio.artifact-catalog.<plugin>` topic, and every other family package commits none.
#[test]
fn every_runtime_host_descriptor_commits_exactly_its_hosted_runtime_catalog() {
    let hosts = semio_hub_stdio_catalog::runtime_host_plugin_ids().expect("the runtime hosts");
    assert!(!hosts.is_empty());
    for package in packages() {
        let topics = &package.descriptor.manifest.topic_contributions;
        if hosts.contains(&package.id) {
            semio_hub_stdio_catalog::validate_hosted_artifact_catalog_contributions(package.id, topics).unwrap_or_else(|error| panic!("{} hosted runtime catalog: {error}", package.id));
        } else if package.id == "stdio" {
            semio_hub_stdio_catalog::validate_native_artifact_catalog_contributions(topics).expect("the owner's complete definition catalog");
        } else {
            assert!(topics.is_empty(), "{} hosts no catalog owner runtime and commits no catalog topic", package.id);
        }
    }
}

/// 🪶️ Every selected Runtime Snapshot schema requires its actual installed semantic SQLite owner.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_declared_owner_census() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🔣️.json")).expect("closed primary Snapshot census");
    let expected_rows = law["artifactKinds"].as_array().unwrap();
    let expected = expected_rows.iter().map(|kind| kind.as_str().unwrap().to_string()).collect::<BTreeSet<_>>();
    assert_eq!(expected_rows.len(), expected.len(), "no duplicate authored artifact kinds");
    let definitions = semio_hub_stdio_catalog::artifact_definitions().expect("actual selected definitions");
    let assemblies = semio_hub_stdio_catalog::runtime_artifact_assemblies().expect("actual selected assemblies");
    assert_eq!(definitions.iter().map(|definition| definition.identity().as_str().to_string()).collect::<BTreeSet<_>>(), expected);
    assert_eq!(assemblies.iter().map(|assembly| assembly.definition().identity().as_str().to_string()).collect::<BTreeSet<_>>(), expected);
    assert_eq!(definitions.len(), expected.len());
    assert_eq!(assemblies.len(), expected.len());
    packages();
    let mut failures = Vec::new();
    let mut rows = BTreeSet::new();
    let mut metadata_only = 0;
    for assembly in &assemblies {
        match assembly {
            ArtifactAssembly::Definition(_) => metadata_only += 1,
            ArtifactAssembly::Runtime(declaration) => {
                let hosted = declaration.hosted_kinds().expect("canonical Runtime owner");
                if hosted.is_empty() { failures.push(format!("{} declares no executable Snapshot schema", declaration.definition().identity().as_str())); }
                rows.extend(hosted.into_iter().map(|row| (row.id, row.schema, row.owner)));
            }
        }
    }
    for (kind, schema, owner) in &rows {
        let Some(codec) = semio_os_kernel::os_store::codec_registry::document_codec(schema).await.expect("actual document codec registry") else {
            failures.push(format!("{kind} schema={schema} owner={owner}: absent installed document codec"));
            continue;
        };
        assert_eq!(&codec.schema, schema, "registered codec schema identity");
        match codec.snapshot_sqlite.as_ref() {
            None => failures.push(format!("{kind} schema={schema} owner={owner}: absent semantic SQLite provider")),
            Some(provider) => {
                if provider.snapshot_type.is_none() { failures.push(format!("{kind} schema={schema}: absent concrete Snapshot TypeId")); }
                if provider.schema.trim().is_empty() { failures.push(format!("{kind} schema={schema}: empty handwritten SQL schema")); }
            }
        }
    }
    assert!(failures.is_empty(), "{} declared Snapshot owner refusals:\n{}", failures.len(), failures.join("\n"));
}

/// 🏃️ Every authored Runtime dialect retains its actual concrete owner in the installed codec and both SQLite routes.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_declared_binding_census() {
    use semio_os_kernel::io::io_mechanism::{io_route, native_snapshot_sqlite_schema, preflight_native_snapshots, NativeSnapshotRegistration};
    use semio_framework::io_schema::{IoFidelity, SQLITE_SNAPSHOT};
    use semio_framework::ArtifactDialect;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🔣️.json")).unwrap();
    let expected_rows = law["dialectBindings"].as_array().unwrap();
    let expected = expected_rows.iter().map(|row| (row["kind"].as_str().unwrap().to_string(), row["standard"].as_str().unwrap().to_string(), row["subset"].as_str().unwrap().to_string(), row["schema"].as_str().unwrap().to_string())).collect::<BTreeSet<_>>();
    assert_eq!(expected_rows.len(), expected.len(), "no duplicate authored dialect bindings");
    let assemblies = semio_hub_stdio_catalog::runtime_artifact_assemblies().expect("selected assemblies");
    let bindings = assemblies.iter().filter_map(|assembly| match assembly { ArtifactAssembly::Runtime(declaration) => Some(declaration.document_codec_bindings()), ArtifactAssembly::Definition(_) => None }).flatten().collect::<Vec<_>>();
    let actual = bindings.iter().map(|(dialect, codec)| (dialect.artifact_kind.to_string(), dialect.standard.0.to_string(), dialect.subset.0.to_string(), codec.schema.clone())).collect::<BTreeSet<_>>();
    assert_eq!(actual, expected, "authored dialect membership is independent of installed entries and editor membership");
    assert_eq!(bindings.len(), expected.len(), "no duplicate declared dialect bindings");
    packages();
    let sqlite = ArtifactDialect::from(SQLITE_SNAPSHOT);
    let mut failures = Vec::new();
    for (declared, codec) in bindings {
        let native = ArtifactDialect::from(declared);
        let label = coordinate(&native);
        let Some(expected_provider) = codec.snapshot_sqlite.clone() else { failures.push(format!("{label}: declared Snapshot has no semantic SQLite provider")); continue; };
        if expected_provider.snapshot_type.is_none() { failures.push(format!("{label}: declared provider erases concrete Snapshot TypeId")); }
        macro_rules! typed_snapshot_owner {
            ($snapshot:ty, $mutation:ty, $schema:literal) => {
                (std::any::TypeId::of::<$snapshot>(), <$snapshot as pack::snapshot::ArtifactSqliteSnapshot>::SQLITE_SCHEMA, semio_os_kernel::bare_artifact_codec::<$snapshot, $mutation>($schema))
            };
        }
        let (expected_type, expected_sql, typed_codec) = match (declared.artifact_kind, declared.standard.0, declared.subset.0, codec.schema.as_str()) {
            ("s.stdio.avi", "1.0", "*", "stdio.avi") => typed_snapshot_owner!(semio_s_artifact_stdio_avi::AviSnapshot, semio_s_artifact_stdio_avi::AviMutation, "stdio.avi"),
            ("s.stdio.bcf", "2.1", "*", "stdio.bcf") => typed_snapshot_owner!(semio_s_artifact_stdio_bcf::BcfSnapshot, semio_s_artifact_stdio_bcf::BcfMutation, "stdio.bcf"),
            ("s.stdio.binary", "raw", "*", "stdio.binary") => typed_snapshot_owner!(semio_s_artifact_stdio_binary::BinarySnapshot, semio_s_artifact_stdio_binary::BinaryMutation, "stdio.binary"),
            ("s.stdio.bmp", "v3", "*", "stdio.bmp") => typed_snapshot_owner!(semio_s_artifact_stdio_bmp::BmpSnapshot, semio_s_artifact_stdio_bmp::BmpMutation, "stdio.bmp"),
            ("s.stdio.csv", "rfc4180", "*", "stdio.csv") => typed_snapshot_owner!(semio_s_artifact_stdio_csv::CsvSnapshot, semio_s_artifact_stdio_csv::CsvMutation, "stdio.csv"),
            ("s.stdio.deflate", "rfc1950", "*", "stdio.deflate") => typed_snapshot_owner!(semio_s_artifact_stdio_deflate::DeflateSnapshot, semio_s_artifact_stdio_deflate::DeflateMutation, "stdio.deflate"),
            ("s.stdio.docx", "ecma-376", "*", "stdio.docx") |
            ("s.stdio.docx", "ecma-376", "strict", "stdio.docx") |
            ("s.stdio.docx", "ecma-376", "transitional", "stdio.docx") => typed_snapshot_owner!(semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot, semio_s_artifact_stdio_docx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::DocxMutation, "stdio.docx"),
            ("s.stdio.dwg", "ac1018", "*", "stdio.dwg") |
            ("s.stdio.dwg", "ac1024", "*", "stdio.dwg") => typed_snapshot_owner!(semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot, semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation, "stdio.dwg"),
            ("s.stdio.dxf", "r12", "*", "stdio.dxf") => typed_snapshot_owner!(semio_s_artifact_stdio_dxf::DxfSnapshot, semio_s_artifact_stdio_dxf::DxfMutation, "stdio.dxf"),
            ("s.stdio.epw", "energyplus", "*", "stdio.epw") => typed_snapshot_owner!(semio_s_artifact_stdio_epw::EpwSnapshot, semio_s_artifact_stdio_epw::EpwMutation, "stdio.epw"),
            ("s.stdio.gif", "87a", "*", "stdio.gif") => typed_snapshot_owner!(semio_s_artifact_stdio_gif::standards::v87a::subsets::any::schema::snapshot::GifSnapshot, semio_s_artifact_stdio_gif::standards::v87a::subsets::any::schema::mutations::GifMutation, "stdio.gif"),
            ("s.stdio.gif", "89a", "*", "stdio.gif.89a") => typed_snapshot_owner!(semio_s_artifact_stdio_gif::GifSnapshot, semio_s_artifact_stdio_gif::GifMutation, "stdio.gif.89a"),
            ("s.stdio.gltf", "2.0", "*", "stdio.gltf") => typed_snapshot_owner!(semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot, semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation, "stdio.gltf"),
            ("s.stdio.html", "5", "*", "stdio.html") => typed_snapshot_owner!(semio_s_artifact_stdio_html::HtmlSnapshot, semio_s_artifact_stdio_html::HtmlMutation, "stdio.html"),
            ("s.stdio.idml", "8.0", "*", "stdio.idml") => typed_snapshot_owner!(semio_s_artifact_stdio_idml::IdmlSnapshot, semio_s_artifact_stdio_idml::IdmlMutation, "stdio.idml"),
            ("s.stdio.ifc", "2x3", "*", "stdio.ifc.2x3") |
            ("s.stdio.ifc", "2x3", "cobie", "stdio.ifc.2x3") |
            ("s.stdio.ifc", "2x3", "cv20", "stdio.ifc.2x3") |
            ("s.stdio.ifc", "2x3", "sav", "stdio.ifc.2x3") => typed_snapshot_owner!(semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot, semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::Ifc2x3Mutation, "stdio.ifc.2x3"),
            ("s.stdio.ifc", "4", "*", "stdio.ifc") => typed_snapshot_owner!(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot, semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation, "stdio.ifc"),
            ("s.stdio.jpg", "jfif-1.01", "*", "stdio.jpg") |
            ("s.stdio.jpg", "jfif-1.01", "baseline", "stdio.jpg") => typed_snapshot_owner!(semio_s_artifact_stdio_jpg::JpgSnapshot, semio_s_artifact_stdio_jpg::JpgMutation, "stdio.jpg"),
            ("s.stdio.json", "rfc8259", "*", "stdio.json") |
            ("s.stdio.json", "rfc8259", "geojson", "stdio.json") |
            ("s.stdio.json", "rfc8259", "i-json", "stdio.json") => typed_snapshot_owner!(semio_s_artifact_stdio_json::JsonSnapshot, semio_s_artifact_stdio_json::JsonMutation, "stdio.json"),
            ("s.stdio.las", "1.0", "*", "stdio.las") => typed_snapshot_owner!(semio_s_artifact_stdio_las::LasSnapshot, semio_s_artifact_stdio_las::LasMutation, "stdio.las"),
            ("s.stdio.md", "commonmark", "*", "stdio.md") => typed_snapshot_owner!(semio_s_artifact_stdio_md::MdSnapshot, semio_s_artifact_stdio_md::MdMutation, "stdio.md"),
            ("s.stdio.mp3", "mpeg1-layer3", "*", "stdio.mp3") => typed_snapshot_owner!(semio_s_artifact_stdio_mp3::Mp3Snapshot, semio_s_artifact_stdio_mp3::Mp3Mutation, "stdio.mp3"),
            ("s.stdio.mp4", "isobmff", "*", "stdio.mp4") => typed_snapshot_owner!(semio_s_artifact_stdio_mp4::Mp4Snapshot, semio_s_artifact_stdio_mp4::Mp4Mutation, "stdio.mp4"),
            ("s.stdio.obj", "3.0", "*", "stdio.obj") => typed_snapshot_owner!(semio_s_artifact_stdio_obj::ObjSnapshot, semio_s_artifact_stdio_obj::ObjMutation, "stdio.obj"),
            ("s.stdio.pdf", "1.4", "*", "stdio.pdf") |
            ("s.stdio.pdf", "1.4", "a", "stdio.pdf") |
            ("s.stdio.pdf", "1.4", "x", "stdio.pdf") => typed_snapshot_owner!(semio_s_artifact_stdio_pdf::standards::v1_4::subsets::base::schema::snapshot::PdfSnapshot, semio_s_artifact_stdio_pdf::standards::v1_4::subsets::base::schema::mutations::PdfMutation, "stdio.pdf"),
            ("s.stdio.pdf", "1.7", "*", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "a", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "e", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "h", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "ua", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "vt", "stdio.pdf.1.7") |
            ("s.stdio.pdf", "1.7", "x", "stdio.pdf.1.7") => typed_snapshot_owner!(semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot, semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::mutations::PdfMutation, "stdio.pdf.1.7"),
            ("s.stdio.ply", "1.0", "*", "stdio.ply") => typed_snapshot_owner!(semio_s_artifact_stdio_ply::PlySnapshot, semio_s_artifact_stdio_ply::PlyMutation, "stdio.ply"),
            ("s.stdio.png", "1.2", "*", "stdio.png") => typed_snapshot_owner!(semio_s_artifact_stdio_png::PngSnapshot, semio_s_artifact_stdio_png::PngMutation, "stdio.png"),
            ("s.stdio.pptx", "ecma-376", "*", "stdio.pptx") |
            ("s.stdio.pptx", "ecma-376", "strict", "stdio.pptx") |
            ("s.stdio.pptx", "ecma-376", "transitional", "stdio.pptx") => typed_snapshot_owner!(semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PptxSnapshot, semio_s_artifact_stdio_pptx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::PptxMutation, "stdio.pptx"),
            ("s.stdio.semio", "v1", "*", "stdio.semio") => typed_snapshot_owner!(semio_s_artifact_stdio_semio::schema::snapshot::SemioSnapshot, semio_s_artifact_stdio_semio::schema::mutations::SemioMutation, "stdio.semio"),
            ("s.stdio.semio", "v1", "animation", "stdio.semio.animation") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_animation::schema::snapshot::SemioAnimationSnapshot, semio_s_artifact_stdio_semio_animation::schema::mutations::SemioAnimationMutation, "stdio.semio.animation"),
            ("s.stdio.semio", "v1", "audio", "stdio.semio.audio") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_audio_model::schema::snapshot::SemioAudioSnapshot, semio_s_artifact_stdio_semio_audio_mutations::schema::mutations::SemioAudioMutation, "stdio.semio.audio"),
            ("s.stdio.semio", "v1", "brep", "stdio.semio.brep") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot, semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation, "stdio.semio.brep"),
            ("s.stdio.semio", "v1", "cad", "stdio.semio.cad") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_cad::schema::snapshot::SemioCadSnapshot, semio_s_artifact_stdio_semio_cad::schema::mutations::SemioCadMutation, "stdio.semio.cad"),
            ("s.stdio.semio", "v1", "document", "stdio.semio.document") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot, semio_s_artifact_stdio_semio_document::schema::mutations::SemioDocumentMutation, "stdio.semio.document"),
            ("s.stdio.semio", "v1", "drawing", "stdio.semio.drawing") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot, semio_s_artifact_stdio_semio_drawing::schema::mutations::SemioDrawingMutation, "stdio.semio.drawing"),
            ("s.stdio.semio", "v1", "flow", "stdio.semio.flow") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot, semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation, "stdio.semio.flow"),
            ("s.stdio.semio", "v1", "graph", "stdio.semio.graph") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot, semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation, "stdio.semio.graph"),
            ("s.stdio.semio", "v1", "image", "stdio.semio.image") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot, semio_s_artifact_stdio_semio_image::schema::mutations::SemioImageMutation, "stdio.semio.image"),
            ("s.stdio.semio", "v1", "kit", "stdio.semio.kit") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot, semio_s_artifact_stdio_semio_kit::schema::mutations::SemioKitMutation, "stdio.semio.kit"),
            ("s.stdio.semio", "v1", "mesh", "stdio.semio.mesh") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot, semio_s_artifact_stdio_semio_mesh::schema::mutations::SemioMeshMutation, "stdio.semio.mesh"),
            ("s.stdio.semio", "v1", "model", "stdio.semio.model") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation, "stdio.semio.model"),
            ("s.stdio.semio", "v1", "object", "stdio.semio.object") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_object::schema::snapshot::SemioObjectSnapshot, semio_s_artifact_stdio_semio_object::schema::mutations::SemioObjectMutation, "stdio.semio.object"),
            ("s.stdio.semio", "v1", "presentation", "stdio.semio.presentation") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_presentation::schema::snapshot::SemioPresentationSnapshot, semio_s_artifact_stdio_semio_presentation::schema::mutations::SemioPresentationMutation, "stdio.semio.presentation"),
            ("s.stdio.semio", "v1", "table", "stdio.semio.table") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot, semio_s_artifact_stdio_semio_table_mutations::schema::mutations::SemioTableMutation, "stdio.semio.table"),
            ("s.stdio.semio", "v1", "text", "stdio.semio.text") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot, semio_s_artifact_stdio_semio_text_mutations::schema::mutations::SemioTextMutation, "stdio.semio.text"),
            ("s.stdio.semio", "v1", "value", "stdio.semio.value") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot, semio_s_artifact_stdio_semio_value_mutations::schema::mutations::SemioValueMutation, "stdio.semio.value"),
            ("s.stdio.semio", "v1", "video", "stdio.semio.video") => typed_snapshot_owner!(semio_s_artifact_stdio_semio_video_model::schema::snapshot::SemioVideoSnapshot, semio_s_artifact_stdio_semio_video_mutations::schema::mutations::SemioVideoMutation, "stdio.semio.video"),
            ("s.stdio.step", "ap214", "*", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_mutations::standards::v_ap214::subsets::base::schema::mutations::StepMutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc1", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc1::standards::v_ap214::subsets::cc1::schema::mutations::StepCc1Mutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc2", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc2::standards::v_ap214::subsets::cc2::schema::mutations::StepCc2Mutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc3", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc3::standards::v_ap214::subsets::cc3::schema::mutations::StepCc3Mutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc4", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc4::standards::v_ap214::subsets::cc4::schema::mutations::StepCc4Mutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc5", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc5::standards::v_ap214::subsets::cc5::schema::mutations::StepCc5Mutation, "stdio.step"),
            ("s.stdio.step", "ap214", "cc6", "stdio.step") => typed_snapshot_owner!(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot, semio_s_artifact_stdio_step_cc6::standards::v_ap214::subsets::cc6::schema::mutations::StepCc6Mutation, "stdio.step"),
            ("s.stdio.stl", "ascii", "*", "stdio.stl") => typed_snapshot_owner!(semio_s_artifact_stdio_stl::StlSnapshot, semio_s_artifact_stdio_stl::StlMutation, "stdio.stl"),
            ("s.stdio.svg", "1.1", "*", "stdio.svg") |
            ("s.stdio.svg", "1.1", "basic", "stdio.svg") |
            ("s.stdio.svg", "1.1", "tiny", "stdio.svg") => typed_snapshot_owner!(semio_s_artifact_stdio_svg::SvgSnapshot, semio_s_artifact_stdio_svg::SvgMutation, "stdio.svg"),
            ("s.stdio.tiff", "6.0", "*", "stdio.tiff") |
            ("s.stdio.tiff", "6.0", "baseline", "stdio.tiff") => typed_snapshot_owner!(semio_s_artifact_stdio_tiff::TiffSnapshot, semio_s_artifact_stdio_tiff::TiffMutation, "stdio.tiff"),
            ("s.stdio.tsv", "iana", "*", "stdio.tsv") => typed_snapshot_owner!(semio_s_artifact_stdio_tsv::TsvSnapshot, semio_s_artifact_stdio_tsv::TsvMutation, "stdio.tsv"),
            ("s.stdio.txt", "utf-8", "*", "stdio.txt") => typed_snapshot_owner!(semio_s_artifact_stdio_txt::TxtSnapshot, semio_s_artifact_stdio_txt::TxtMutation, "stdio.txt"),
            ("s.stdio.wav", "riff-pcm", "*", "stdio.wav") => typed_snapshot_owner!(semio_s_artifact_stdio_wav::WavSnapshot, semio_s_artifact_stdio_wav::WavMutation, "stdio.wav"),
            ("s.stdio.xlsx", "ecma-376", "*", "stdio.xlsx") |
            ("s.stdio.xlsx", "ecma-376", "strict", "stdio.xlsx") |
            ("s.stdio.xlsx", "ecma-376", "transitional", "stdio.xlsx") => typed_snapshot_owner!(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot, semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation, "stdio.xlsx"),
            ("s.stdio.xml", "1.0", "*", "stdio.xml") |
            ("s.stdio.xml", "1.0", "valid", "stdio.xml") => typed_snapshot_owner!(semio_s_artifact_stdio_xml::XmlSnapshot, semio_s_artifact_stdio_xml::XmlMutation, "stdio.xml"),
            ("s.stdio.zip", "2.0", "*", "stdio.zip") |
            ("s.stdio.zip", "2.0", "iso21320", "stdio.zip") => typed_snapshot_owner!(semio_s_artifact_stdio_zip::ZipSnapshot, semio_s_artifact_stdio_zip::ZipMutation, "stdio.zip"),
            _ => panic!("Runtime binding has no independently authored concrete owner"),
        };
        assert_eq!(expected_provider.snapshot_type, Some(expected_type), "declared provider uses independently authored concrete owner");
        assert_eq!(expected_provider.schema.as_ref(), expected_sql, "declared SQL schema belongs to independently authored concrete owner");
        assert!(expected_provider.identical_to(typed_codec.snapshot_sqlite.as_ref().expect("independent concrete owner semantic provider")), "declared SQL/hooks differ from independently authored concrete owner");
        match semio_os_kernel::os_store::codec_registry::document_codec(&codec.schema).await.unwrap() {
            Some(installed) if installed.snapshot_sqlite.as_ref().is_some_and(|provider| provider.identical_to(&expected_provider)) => {},
            _ => failures.push(format!("{label}: installed schema codec differs from declared Snapshot type/SQL/hooks")),
        }
        match native_snapshot_sqlite_schema(&native) {
            Ok(sql) if sql == expected_provider.schema.as_ref() => {},
            result => failures.push(format!("{label}: actual installed native SQL lookup differs or is absent: {result:?}")),
        }
        let registrations = NativeSnapshotRegistration::from_capability(native.clone(), codec).into_iter().collect::<Vec<_>>();
        if let Err(error) = preflight_native_snapshots(&registrations) { failures.push(format!("{label}: installed native provider identity conflicts: {error:?}")); }
        for (from, into) in [(&native, &sqlite), (&sqlite, &native)] {
            match io_route(from, into, 1).await {
                Ok(route) if route.value.fidelity == IoFidelity::Exact && route.value.hops.len() == 1 => {},
                result => failures.push(format!("{label}: absent exact bidirectional SQLite route: {result:?}")),
            }
        }
    }
    assert!(failures.is_empty(), "{} installed binding refusals:\n{}", failures.len(), failures.join("\n"));
}
/// ➖️ Independently reads every domain row of one actual exported SQLite file.
fn primary_snapshot_physical_rows(bytes: &[u8]) -> serde_json::Value {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let script = r#"import{Database}from'bun:sqlite';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));try{const tables=db.query("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT IN ('semio_snapshot','sqlite_sequence') ORDER BY name").all();const domainRows={};for(const {name}of tables){if(!/^[a-z_]+$/.test(name))throw Error('unexpected domain table');domainRows[name]=db.query('SELECT * FROM "'+name+'" ORDER BY id').all();}console.log(JSON.stringify({integrity:db.query('PRAGMA integrity_check').all(),foreignKeys:db.query('PRAGMA foreign_key_check').all(),metadata:db.query('SELECT artifact_kind,standard,subset,schema_version,native_encoding FROM semio_snapshot ORDER BY id').all(),domainRows}));}finally{db.close();}"#;
    let mut child = Command::new("bun").args(["-e", script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("real independent SQLite reader");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    serde_json::from_slice(&result.stdout).unwrap()
}

/// 📸️ Runs ordinary public Binary/Text I/O and preserves the full concrete Snapshot owner.
async fn assert_primary_snapshot_payload<S>(snapshot: S, row: &serde_json::Value)
where S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactDsl + PartialEq + std::fmt::Debug {
    use semio_os_kernel::io::io_mechanism::{io_identify, io_route};
    use semio_framework::io_schema::{Confidence, IoFidelity, IoPayload, SQLITE_SNAPSHOT};
    use semio_framework::ArtifactDialect;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🧠️owners/🔣️.json")).unwrap();
    packages();
    let native = ArtifactDialect { artifact_kind: row["kind"].as_str().unwrap().into(), standard: row["standard"].as_str().unwrap().into(), subset: row["subset"].as_str().unwrap().into() };
    let sqlite = ArtifactDialect::from(SQLITE_SNAPSHOT);
    let export = io_route(&native, &sqlite, 1).await.unwrap().value;
    let import = io_route(&sqlite, &native, 1).await.unwrap().value;
    assert_eq!(export.fidelity, IoFidelity::Exact);
    assert_eq!(import.fidelity, IoFidelity::Exact);
    for payload in [IoPayload::Binary(snapshot.encode_pack()), IoPayload::Text(snapshot.print_dsl())] {
        let file = semio_s_artifact_stdio_contract::testing::io_run(&export, payload.clone(), Default::default(), &mut |_| true).await.expect("actual public SQLite export").value;
        let IoPayload::Binary(bytes) = &file else { panic!("SQLite file must be binary") };
        assert!(bytes.starts_with(b"SQLite format 3\0"));
        let evidence = primary_snapshot_physical_rows(bytes);
        assert_eq!(evidence["integrity"], law["integrity"]);
        assert_eq!(evidence["foreignKeys"], law["foreignKeys"]);
        assert_eq!(evidence["domainRows"], row["domainRows"], "complete authored domain rows and values");
        let encoding = match &payload { IoPayload::Binary(_) => "binary", IoPayload::Text(_) => "text" };
        assert_eq!(evidence["metadata"], serde_json::json!([{"artifact_kind":native.artifact_kind,"standard":native.standard,"subset":native.subset,"schema_version":law["schemaVersion"],"native_encoding":encoding}]));
        assert_eq!(io_identify(&file).await, vec![(sqlite.clone(), Confidence::High)]);
        let restored = semio_s_artifact_stdio_contract::testing::io_run(&import, file, Default::default(), &mut |_| true).await.expect("actual public SQLite import").value;
        assert_eq!(restored, payload, "complete native wire");
        let decoded = match restored { IoPayload::Binary(bytes) => S::decode_pack(&bytes).unwrap(), IoPayload::Text(text) => S::parse_dsl(&text).unwrap() };
        assert_eq!(decoded, snapshot, "full concrete Snapshot equality");
    }
}

/// 🌳️ The actual public declaration trees agree with the Runtime owner installed by normal builders.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_new_declaration_trees() {
    async fn check<PA: PluginApp>(tree: semio_plugin::app::declarations::ArtifactDeclaration<PA>, expected: &serde_json::Value) {
        use semio_os_kernel::io::io_mechanism::native_snapshot_sqlite_schema;
        assert_eq!(tree.kind.as_str(), expected["kind"].as_str().unwrap());
        assert_eq!(tree.standards.len(), 1, "complete authored public tree standard roster");
        for standard in tree.standards {
            assert_eq!(standard.id.0, expected["standard"].as_str().unwrap());
            assert_eq!(standard.subsets.len(), 1, "complete authored public tree subset roster");
            for subset in standard.subsets {
                assert_eq!(subset.dialect.artifact_kind, expected["kind"].as_str().unwrap());
                assert_eq!(subset.dialect.standard.0, expected["standard"].as_str().unwrap());
                assert_eq!(subset.dialect.subset.0, expected["subset"].as_str().unwrap());
                let codec = subset.io.native.codec;
                assert_eq!(codec.schema, expected["schema"].as_str().unwrap());
                let declared = codec.snapshot_sqlite.as_ref().expect("public tree semantic SQLite owner");
                assert!(declared.snapshot_type.is_some());
                let installed = semio_os_kernel::os_store::codec_registry::document_codec(&codec.schema).await.unwrap().expect("installed public tree document codec");
                assert!(installed.snapshot_sqlite.as_ref().unwrap().identical_to(declared));
                assert_eq!(native_snapshot_sqlite_schema(&subset.dialect.into()).unwrap(), declared.schema.as_ref());
            }
        }
    }
    packages();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🧠️owners/🔣️.json")).unwrap();
    check(semio_s_artifact_stdio_binary::artifact(), &law["witnesses"][0]).await;
    check(semio_s_artifact_stdio_txt::artifact(), &law["witnesses"][1]).await;
}

/// 💾️ Binary's actual authored demo crosses both public native forms and all byte relations.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_binary_public_payload() {
    use pack::snapshot::ArtifactDsl;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🧠️owners/🔣️.json")).unwrap();
    let row = &law["witnesses"][0];
    let snapshot = semio_s_artifact_stdio_binary::BinarySnapshot::parse_dsl(row["naturalText"].as_str().unwrap()).unwrap();
    assert_eq!(semio_s_artifact_stdio_binary::examples::demo::source().document(), row["naturalText"].as_str().unwrap());
    assert_primary_snapshot_payload(snapshot, row).await;
}

/// 🔤️ Txt's authored demo crosses both public native forms and all line relations.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_txt_public_payload() {
    use pack::snapshot::ArtifactDsl;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🧠️owners/🔣️.json")).unwrap();
    let row = &law["witnesses"][1];
    let snapshot = semio_s_artifact_stdio_txt::TxtSnapshot::parse_dsl(row["naturalText"].as_str().unwrap()).unwrap();
    assert_eq!(semio_s_artifact_stdio_txt::examples::demo::source().document(), row["naturalText"].as_str().unwrap());
    assert_primary_snapshot_payload(snapshot, row).await;
}

/// 🌍️ The non-editor GeoJSON declaration retains its complete typed Feature owner and conformance.
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_primary_geojson_public_payload() {
    use semio_s_artifact_stdio_json::JsonSnapshot;
    use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚢️shipped-fleet/🪶️sqlite/🧠️owners/🔣️.json")).unwrap();
    let row = &law["witnesses"][2];
    let snapshot = JsonSnapshot::from_value(parse_json_text(row["naturalText"].as_str().unwrap()).unwrap());
    let independent: serde_json::Value = serde_json::from_str(row["naturalText"].as_str().unwrap()).unwrap();
    assert_eq!(independent, row["logicalValue"]);
    assert_eq!(snapshot.to_serde_value(), independent);
    assert!(semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::check_geojson_conformance(&snapshot).iter().all(|diagnostic| !matches!(diagnostic.severity, semio_framework::Severity::Error | semio_framework::Severity::Fatal)));
    assert_primary_snapshot_payload(snapshot, row).await;
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    let native = semio_framework::ArtifactDialect { artifact_kind: row["kind"].as_str().unwrap().into(), standard: row["standard"].as_str().unwrap().into(), subset: row["subset"].as_str().unwrap().into() };
    let export = semio_os_kernel::io::io_mechanism::io_route(&native, &semio_framework::io_schema::SQLITE_SNAPSHOT.into(), 1).await.unwrap().value;
    for invalid in row["invalidNaturalTexts"].as_array().unwrap() {
        let invalid = JsonSnapshot::from_value(parse_json_text(invalid.as_str().unwrap()).unwrap());
        for payload in [semio_framework::io_schema::IoPayload::Binary(invalid.encode_pack()), semio_framework::io_schema::IoPayload::Text(invalid.print_dsl())] {
            assert!(semio_s_artifact_stdio_contract::testing::io_run(&export, payload, Default::default(), &mut |_| true).await.is_err(), "valid JSON that violates GeoJSON must be refused by the actual public route");
        }
    }
}

/// 🏷️ Whether an object is a localized label: non-empty, every value a locale map with string `en` and `de`.
fn is_localized_label(value: &serde_json::Map<String, serde_json::Value>) -> bool {
    !value.is_empty() && value.values().all(|row| row.as_object().is_some_and(|row| row.get("en").is_some_and(|cell| cell.is_string()) && row.get("de").is_some_and(|cell| cell.is_string()) && row.values().all(|cell| cell.is_string())))
}

/// 🕳️ Paths of every localized label with a blank `en`/`de` cell.
fn blank_label_paths(value: &serde_json::Value, path: &str, found: &mut Vec<String>) {
    match value {
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, item)| blank_label_paths(item, &format!("{path}[{index}]"), found)),
        serde_json::Value::Object(map) if is_localized_label(map) => {
            let blank = map.values().any(|row| ["en", "de"].iter().any(|locale| row[*locale].as_str().is_some_and(|cell| cell.trim().is_empty())));
            if blank {
                found.push(path.to_string());
            }
        }
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| blank_label_paths(child, &format!("{path}/{key}"), found)),
        _ => {}
    }
}

/// ⚖️ LAW: the localized-label law answers the shared fixture exactly like its TypeScript twin, and no label any stdio
/// package ships (editors, window kits, actions, action arguments) has a blank English or German cell.
#[test]
fn every_shipped_localized_label_has_a_nonblank_en_and_de() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🏷️localized-labels/🔣️.json")).expect("localized label fixture");
    for case in fixture["cases"].as_array().unwrap() {
        let mut found = Vec::new();
        blank_label_paths(&case["value"], "", &mut found);
        let expected = case["blank"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(found, expected, "{}", case["case"]);
    }
    for package in packages() {
        let manifest = serde_json::to_value(&package.descriptor.manifest).expect("serializable manifest");
        let mut found = Vec::new();
        blank_label_paths(&manifest, "", &mut found);
        assert!(found.is_empty(), "{} ships labels with a blank en or de cell: {found:?}", package.id);
    }
}
