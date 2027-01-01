//! 🔊️ Host registration for Acoustic simulation and the headphone studio.

use semio_acoustic_room::{wire, room_codec, room_exchange, room_artifact};
use semio_acoustic_editor::{AcousticEditor, AcousticNativeRegistration, definition as editor_definition, ROOM_MODES_COMMAND_ID, room_modes_command, compute_room_modes};
use semio_framework::kernel::Effect;
use semio_plugin::kernel::ActivationEvent;
use semio_framework::manifest::CommandInvocationView;
use semio_plugin::{__semio_dispatch_PluginApp, ArtifactEditor, PluginApp};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{DslValue, ExecutionMode, LocalizedLabel, Plugin, PluginAssemblyError, PluginBuilder};

semio_framework_dispatch_macros::dyn_enum_close! {
    pub enum AcousticApps: PluginApp {
        Room(OriginalVcsApp<EditorApp<AcousticEditor>, <AcousticEditor as ArtifactEditor>::Members>),
    }
}

const SIMULATE: &str = "simulateRoom";
const COVERAGE: &str = "sampleAcousticCoverage";
const SPECULAR: &str = "analyze-specular";
const PROJECT_EDIT: &str = "projectAcousticRoomEdit";
const IMPORT_SCENE: &str = "importAcousticScene";
const EXPORT_SCENE: &str = "exportAcousticScene";
const OPEN_STUDIO: &str = "openAcousticStudio";
const STUDIO_URL: &str = "https://acoustic.semio-tech.com/";

/// 🧮️ Supplies read-only acoustic analysis and launches the browser's headphone studio.
fn plugin() -> Result<Plugin<AcousticApps>, PluginAssemblyError> {
    let artifact = room_artifact::declaration().map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, AcousticApps>::new("acoustic")
        .label(LocalizedLabel::native("Acoustic", "Akustik"))
        .version("0.1.0")
        .package_id("semio:acoustic")
        .artifact(artifact)
        .native_editor::<AcousticEditor, AcousticNativeRegistration>(editor_definition())?
        .editor_mutation_roster::<AcousticEditor>()
        .activation(ActivationEvent::OnArtifactKind { kind: "s.acoustic.room".into() })
        .requests(semio_plugin::kernel::CapabilityRequest { id: semio_plugin::kernel::CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "Persist acoustic room edits".into(), optional: false })
        .execution(ExecutionMode::Isolated)
        .activation(ActivationEvent::OnCommand { id: SIMULATE.into() })
        .activation(ActivationEvent::OnCommand { id: OPEN_STUDIO.into() })
        .activation(ActivationEvent::OnCommand { id: COVERAGE.into() })
        .activation(ActivationEvent::OnCommand { id: SPECULAR.into() })
        .activation(ActivationEvent::OnCommand { id: ROOM_MODES_COMMAND_ID.into() })
        .activation(ActivationEvent::OnCommand { id: PROJECT_EDIT.into() })
        .activation(ActivationEvent::OnCommand { id: IMPORT_SCENE.into() })
        .activation(ActivationEvent::OnCommand { id: EXPORT_SCENE.into() })
        .plugin_command(
            CommandDefinition::bounded_catalog(SIMULATE, LocalizedLabel::native("Simulate Room Acoustics", "Raumakustik simulieren"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("scene", LocalizedLabel::native("Acoustic Scene JSON", "Akustikszene als JSON"))])
                .describe(LocalizedLabel::native("Estimate frequency-band reverberation and propagation paths for a rectangular room.", "Schätzt frequenzabhängigen Nachhall und Ausbreitungswege in einem Quaderraum.")),
            Box::new(simulate_room),
        )
        .plugin_command(
            CommandDefinition::bounded_catalog(OPEN_STUDIO, LocalizedLabel::native("Open Acoustic Studio", "Akustikstudio öffnen"), "plugin", ActionKind::Shell)
                .describe(LocalizedLabel::native("Open the room editor and headphone preview in your browser.", "Öffnet den Raumeditor mit Kopfhörervorschau im Browser.")),
            Box::new(open_studio),
        )
        .plugin_command(
            CommandDefinition::bounded_catalog(COVERAGE, LocalizedLabel::native("Sample Acoustic Coverage", "Akustische Abdeckung berechnen"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("request", LocalizedLabel::native("Coverage Request JSON", "Abdeckungsanfrage als JSON"))])
                .describe(LocalizedLabel::native("Sample one horizontal grid row for direct level, DRR, and C50 from a selected source.", "Berechnet Direktschallpegel, DRR und C50 für eine Rasterzeile und die gewählte Quelle.")),
            Box::new(sample_coverage),
        )
        .plugin_command(
            CommandDefinition::bounded_catalog(SPECULAR, LocalizedLabel::native("Analyze Specular Reflections", "Spiegelnde Reflexionen analysieren"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("request", LocalizedLabel::native("Specular Analysis Request JSON", "Anfrage zur Reflexionsanalyse als JSON"))])
                .describe(LocalizedLabel::native("Estimate finite-order specular energy metrics for one interior source and listener.", "Schätzt Energiemaße spiegelnder Reflexionen begrenzter Ordnung für eine Quelle und einen Hörer im Raum.")),
            Box::new(analyze_specular),
        )
        .plugin_command(room_modes_command(), Box::new(analyze_room_modes))
        .plugin_command(
            CommandDefinition::bounded_catalog(IMPORT_SCENE, LocalizedLabel::native("Convert Acoustic Scene to Room", "Akustikszene in Raum umwandeln"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("scene", LocalizedLabel::native("Scene or Studio project JSON", "Szene oder Studio-Projekt als JSON")).required()])
                .describe(LocalizedLabel::native("Convert a portable scene or Studio project to a new Semio room document (up to 32 KiB).", "Wandelt eine portable Szene oder ein Studio-Projekt in ein neues Semio-Raumdokument um (bis 32 KiB).")),
            Box::new(import_scene),
        )
        .plugin_command(
            CommandDefinition::bounded_catalog(EXPORT_SCENE, LocalizedLabel::native("Convert Room to Acoustic Scene", "Raum in Akustikszene umwandeln"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("document", LocalizedLabel::native("Semio room document", "Semio-Raumdokument")).required()])
                .describe(LocalizedLabel::native("Convert a Semio room document to portable scene JSON (up to 32 KiB).", "Wandelt ein Semio-Raumdokument in portable Szenen-JSON um (bis 32 KiB).")),
            Box::new(export_scene),
        )
        .plugin_command(
            CommandDefinition::bounded_catalog(PROJECT_EDIT, LocalizedLabel::native("Preview Acoustic Room Edit", "Akustische Raumänderung prüfen"), "plugin", ActionKind::View)
                .with_args([ActionArgDef::text("request", LocalizedLabel::native("Room Edit Request JSON", "Raumänderung als JSON"))])
                .describe(LocalizedLabel::native("Validate a room edit against its expected revision and preview the next room and event.", "Prüft eine Raumänderung gegen die erwartete Revision und zeigt den Raum und das Ereignis danach.")),
            Box::new(project_room_edit),
        )
        .try_build()
}

fn simulate_room(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let source = invocation.arguments.get("scene").and_then(DslValue::as_str)
        .ok_or_else(|| wire::invalid_scene("The scene argument must contain JSON text."))?;
    Ok(reply(wire::compute(source)?, Vec::new()))
}

fn sample_coverage(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let request = invocation.arguments.get("request").and_then(DslValue::as_str)
        .ok_or_else(|| wire::invalid_scene("The request argument must contain JSON text."))?;
    Ok(reply(wire::compute_coverage(request)?, Vec::new()))
}

fn analyze_specular(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let request = invocation.arguments.get("request").and_then(DslValue::as_str)
        .ok_or_else(|| wire::invalid_scene("The request argument must contain JSON text."))?;
    Ok(reply(wire::compute_specular(request)?, Vec::new()))
}

fn analyze_room_modes(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    Ok(reply(compute_room_modes(invocation.arguments)?, Vec::new()))
}

fn project_room_edit(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let request = invocation.arguments.get("request").and_then(DslValue::as_str)
        .ok_or_else(|| wire::invalid_scene("The request argument must contain JSON text."))?;
    Ok(reply(wire::project_room_edit(request)?, Vec::new()))
}

fn import_scene(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let text = invocation.arguments.get("scene").and_then(DslValue::as_str).ok_or_else(|| wire::invalid_scene("Provide scene JSON."))?;
    let carried = room_exchange::import(text)?;
    let mut result = reply(DslValue::String(carried.value), Vec::new());
    result.diagnostics = carried.diagnostics;
    Ok(result)
}

fn export_scene(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let text = invocation.arguments.get("document").and_then(DslValue::as_str).ok_or_else(|| wire::invalid_scene("Provide a room document."))?;
    let carried = room_exchange::export(text)?;
    let mut result = reply(DslValue::String(carried.value), Vec::new());
    result.diagnostics = carried.diagnostics;
    Ok(result)
}

fn open_studio(_: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let url = STUDIO_URL.to_owned();
    Ok(reply(DslValue::String(url.clone()), vec![Effect::OpenExternalUrl { url }]))
}

fn reply(output: DslValue, requested_effects: Vec<Effect>) -> InvocationResult {
    InvocationResult {
        output,
        mutations: Vec::new(),
        inverse_group: UndoGroup {
            invocation_id: InvocationId(String::new()),
            mutations: Vec::new(),
            inverse_mutations: Vec::new(),
            member_edits: Vec::new(),
        },
        diagnostics: Vec::new(),
        requested_effects,
        events: Vec::new(),
        ui_scope: UiDirtyScope::None,
        history_patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};

    #[semio_framework_async_macros::async_test]
    async fn assembled_plugin_routes_packed_room_through_stl() {
        use semio_framework::io_schema::{IoFidelity, IoPayload, IoRoute};
        use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
        use semio_framework_pack::snapshot::ArtifactPack;
        use semio_s_artifact_stdio_stl::StlSnapshot;

        let runtime = semio_plugin::plugin_runtime::PluginRuntime::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
        semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin().expect("Acoustic plugin assembly"));
        let routes = semio_os_kernel::io::io_mechanism::io_entries();
        let route = |from: &str, into: &str| {
            let entry = routes.iter().find(|entry| entry.from.to_coordinate() == from && entry.into.to_coordinate() == into)
                .unwrap_or_else(|| panic!("missing registered route {from} -> {into}")).clone();
            assert_eq!(entry.fidelity, IoFidelity::Lossy);
            IoRoute { fidelity: entry.fidelity, hops: vec![entry] }
        };
        let room = "s.acoustic.room@1/*";
        let stl = "s.stdio.stl@ascii/*";
        let source = room_codec::AcousticSnapshot::default();
        let pack = source.encode_pack_with(&Default::default()).unwrap();
        let mut progress = |_| true;
        let exported = original_owners::io_run(&route(room, stl), IoPayload::Binary(pack), Default::default(), &mut progress).await.expect("registered Acoustic STL export");
        assert_eq!(exported.diagnostics.len(), 1);
        let IoPayload::Binary(stl_pack) = &exported.value else { panic!("expected packed STL") };
        let mesh = StlSnapshot::decode_pack(stl_pack).unwrap();
        assert_eq!(mesh.triangles.len(), 12);
        let imported = original_owners::io_run(&route(stl, room), exported.value, Default::default(), &mut progress).await.expect("registered Acoustic STL import");
        assert_eq!(imported.diagnostics.len(), 1);
        let IoPayload::Binary(room_pack) = imported.value else { panic!("expected packed Acoustic room") };
        let restored = room_codec::AcousticSnapshot::decode_pack(&room_pack).unwrap();
        let original_scene = wire::decode_scene(&source.scene).unwrap();
        let restored_scene = wire::decode_scene(&restored.scene).unwrap();
        assert_eq!(restored.revision, 0);
        assert_eq!([restored_scene.room.width, restored_scene.room.depth, restored_scene.room.height], [original_scene.room.width, original_scene.room.depth, original_scene.room.height]);
    }

    #[semio_framework_async_macros::async_test]
    async fn assembled_plugin_routes_room_through_semio_mesh_and_back() {
        use semio_framework::io_schema::{IoFidelity, IoPayload};
        use semio_framework_artifact_reference::{ArtifactDialect, Dialect, StandardId, SubsetId};
        use semio_framework_pack::snapshot::ArtifactPack;
        use semio_os_kernel::io::io_mechanism::{IoEntry, io_register, io_route};
        use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
        use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::SemioMeshToStl;
        use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::stl::v_ascii::any::SemioMeshFromStl;

        static STL_MESH_EXCHANGE: [IoEntry; 2] = [
            semio_plugin::deserializer_io_entry_of::<SemioMeshFromStl>(),
            semio_plugin::serializer_io_entry_of::<SemioMeshToStl>(),
        ];

        let runtime = semio_plugin::plugin_runtime::PluginRuntime::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
        semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin().expect("Acoustic plugin assembly"));
        io_register(&STL_MESH_EXCHANGE).unwrap();
        let dialect = |artifact_kind, standard, subset| -> ArtifactDialect {
            Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId(subset) }.into()
        };
        let room = dialect("s.acoustic.room", "1", "*");
        let mesh = dialect("s.stdio.semio", "v1", "mesh");
        let stl = dialect("s.stdio.stl", "ascii", "*");
        let forward = io_route(&room, &mesh, 2).await.expect("room to mesh route").value;
        let reverse = io_route(&mesh, &room, 2).await.expect("mesh to room route").value;
        for route in [&forward, &reverse] {
            assert_eq!(route.hops.len(), 2);
            assert_eq!(route.hops[0].into, stl);
            assert_eq!(route.fidelity, IoFidelity::Lossy);
        }
        let source = room_codec::AcousticSnapshot::default();
        let scene = wire::decode_scene(&source.scene).unwrap();
        let dimensions = [scene.room.width, scene.room.depth, scene.room.height];
        let pack = source.encode_pack_with(&Default::default()).unwrap();
        let mut progress = |_| true;
        let exported = original_owners::io_run(&forward, IoPayload::Binary(pack), Default::default(), &mut progress).await.expect("registered room to mesh conversion");
        assert_eq!(exported.diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), ["acoustic.stl.room-settings-dropped"]);
        let IoPayload::Binary(mesh_pack) = &exported.value else { panic!("expected packed mesh") };
        let mut converted = SemioMeshSnapshot::decode_pack(mesh_pack).unwrap();
        assert_eq!(converted.meshes.len(), 1);
        assert_eq!(converted.meshes[0].primitives.len(), 1);
        let primitive = &converted.meshes[0].primitives[0];
        assert_eq!(primitive.topology, SemioTopology::Triangles);
        assert_eq!(primitive.positions.len(), 36);
        assert_eq!(primitive.normals.len(), 36);
        assert!(primitive.indices.is_empty());
        for axis in 0..3 {
            let coordinates = primitive.positions.iter().map(|p| [p.x, p.y, p.z][axis]);
            assert_eq!(coordinates.clone().fold(f64::INFINITY, f64::min), 0.0);
            assert_eq!(coordinates.fold(f64::NEG_INFINITY, f64::max), dimensions[axis]);
        }
        let imported = original_owners::io_run(&reverse, exported.value, Default::default(), &mut progress).await.expect("registered mesh to room conversion");
        let notices: Vec<_> = imported.diagnostics.iter().map(|d| d.code.as_str()).collect();
        assert!(notices.contains(&"semio.mesh-stl.normals"));
        assert!(notices.contains(&"acoustic.stl.geometry-only"));
        let IoPayload::Binary(room_pack) = imported.value else { panic!("expected packed room") };
        let restored = room_codec::AcousticSnapshot::decode_pack(&room_pack).unwrap();
        let scene = wire::decode_scene(&restored.scene).unwrap();
        assert_eq!(restored.revision, 0);
        assert_eq!([scene.room.width, scene.room.depth, scene.room.height], dimensions);

        let open_envelope = &mut converted.meshes[0].primitives[0];
        open_envelope.positions.truncate(33);
        open_envelope.normals.truncate(33);
        let pack = converted.encode_pack_with(&Default::default()).unwrap();
        assert!(original_owners::io_run(&reverse, IoPayload::Binary(pack), Default::default(), &mut progress).await.is_err());
    }

    #[test]
    fn native_editor_downloads_bind_the_retained_exchange_formats() {
        let plugin = plugin().expect("Acoustic plugin manifest");
        let editor = plugin.manifest.apps.iter().find(|app| app.id == "s.acoustic.room@1/*#editor").unwrap();
        let fixtures = from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🚪️room/🧬️schema/🧪️export-files/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
        for row in fixtures.as_array().unwrap() {
            let field = |key| row.get(key).and_then(DslValue::as_str).unwrap();
            let downloads: Vec<_> = editor.commands.iter().filter(|command| command.id == field("command")).collect();
            assert_eq!(downloads.len(), 1);
            for name in ["outputPort", "filename", "formatKind", "mediaType"] {
                let value = downloads[0].args.iter().find(|arg| arg.id == name)
                    .and_then(|arg| arg.default.as_ref()).and_then(DslValue::as_str);
                assert_eq!(value, Some(field(name)));
            }
            assert_eq!(editor.io.ports.iter().filter(|port| port.id == field("outputPort")).count(), 1);
        }
    }

    #[test]
    fn native_editor_manifest_offers_the_room_examples() {
        let plugin = plugin().expect("Acoustic plugin manifest");
        let editor = plugin.manifest.apps.iter().find(|app| app.id == "s.acoustic.room@1/*#editor").unwrap();
        let examples = semio_plugin::manifest::examples_for_app(&plugin.manifest.examples, editor);
        let identifiers: Vec<_> = examples.iter().map(|example| example.id.as_str()).collect();
        assert_eq!(identifiers, ["studio", "classroom", "hall"]);
    }

    #[test]
    fn portable_scene_converts_through_registered_plugin_commands() {
        let plugin = plugin().unwrap();
        let fixture: DslValue = from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), JsonMemberPolicy::Reject).unwrap();
        let original = fixture.get("scene").unwrap();
        let meta = ActionMeta { actor: "acoustic-test".into(), instance_id: 1, view_state: None };
        let address = CommandAddress { owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() }, command_id: IMPORT_SCENE.into() };
        let args = DslValue::object([("scene".into(), DslValue::String(semio_framework_pack_json::to_json_string(original)))]);
        let imported = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        assert!(imported.diagnostics.is_empty());
        let address = CommandAddress { owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() }, command_id: EXPORT_SCENE.into() };
        let args = DslValue::object([("document".into(), imported.output)]);
        let exported = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        let restored: DslValue = from_json_str(exported.output.as_str().unwrap(), JsonMemberPolicy::Reject).unwrap();
        let expected = room_codec::AcousticSnapshot { revision:0, scene:original.clone() };
        assert_eq!(room_codec::AcousticSnapshot { revision:0, scene:restored }, expected);
        assert!(exported.mutations.is_empty());
        assert!(exported.diagnostics.is_empty());

        let mut snapshot = expected;
        snapshot.revision = 42;
        let document = semio_framework_pack::snapshot::ArtifactDsl::print_dsl(&snapshot);
        let args = DslValue::object([("document".into(), DslValue::String(document))]);
        let lossy = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        assert_eq!(lossy.output, exported.output);
        assert_eq!(lossy.diagnostics.len(), 1);
        assert_eq!(lossy.diagnostics[0].code.as_str(), "acoustic.scene.revision-dropped");

        let project = DslValue::object([
            ("format".into(), DslValue::String("semio-acoustic".into())),
            ("version".into(), DslValue::uint(1)),
            ("project".into(), DslValue::object([
                ("scene".into(), original.clone()),
                ("source".into(), DslValue::uint(0)), ("receiver".into(), DslValue::uint(0)),
                ("surface".into(), DslValue::String("left".into())), ("signal".into(), DslValue::String("pulse".into())),
                ("mode".into(), DslValue::String("room".into())), ("volume".into(), DslValue::json_number(0.35)),
                ("showPaths".into(), DslValue::Bool(true)),
            ])),
        ]);
        let address = CommandAddress { owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() }, command_id: IMPORT_SCENE.into() };
        let args = DslValue::object([("scene".into(), DslValue::String(semio_framework_pack_json::to_json_string(&project)))]);
        let lossy = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        snapshot.revision = 0;
        assert_eq!(lossy.output, DslValue::String(semio_framework_pack::snapshot::ArtifactDsl::print_dsl(&snapshot)));
        assert_eq!(lossy.diagnostics.len(), 1);
        assert_eq!(lossy.diagnostics[0].code.as_str(), "acoustic.project.view-dropped");
    }

    #[test]
    fn native_room_modes_command_runs_through_the_plugin_view_catalogue() {
        let plugin = plugin().expect("Acoustic plugin manifest should build");
        assert!(plugin.manifest.commands.iter().any(|command| command.id.as_str() == ROOM_MODES_COMMAND_ID));
        let address = CommandAddress {
            owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() },
            command_id: ROOM_MODES_COMMAND_ID.into(),
        };
        let request = from_json_str(
            r#"{"width":5,"depth":4,"height":2.6,"temperature":20,"ceilingHz":100}"#,
            JsonMemberPolicy::Reject,
        ).unwrap();
        let invocation = CommandInvocationView { address: &address, arguments: &request };
        let meta = ActionMeta { actor: "acoustic-test".into(), instance_id: 1, view_state: None };
        let reply = plugin.handle_plugin_command(&invocation, &meta).expect("Acoustic mode query should execute");
        assert_eq!(reply.output.get("ceilingHz").and_then(DslValue::as_f64), Some(100.0));
        let modes = reply.output.get("modes").and_then(DslValue::as_array).unwrap();
        assert_eq!(modes.len(), 12);
        assert!(reply.mutations.is_empty());
        assert!(reply.requested_effects.is_empty());
        assert!(reply.events.is_empty());
        assert!(reply.history_patch.is_none());
        assert!(matches!(reply.ui_scope, UiDirtyScope::None));
    }
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, AcousticApps);
