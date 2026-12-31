//! 🔊️ Host registration for Acoustic simulation and the headphone studio.

use semio_framework::kernel::Effect;
use semio_plugin::kernel::ActivationEvent;
use semio_framework::manifest::CommandInvocationView;
use semio_plugin::{__semio_dispatch_PluginApp, ArtifactEditor, PluginApp};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{DslValue, ExecutionMode, LocalizedLabel, Plugin, PluginAssemblyError, PluginBuilder};

#[path = "🔣️wire.rs"]
mod wire;
#[path = "📦️room-codec.rs"]
mod room_codec;
#[path = "📦️room-exchange.rs"]
mod room_exchange;
#[path = "🗿️room-artifact.rs"]
mod room_artifact;
#[path = "🖥️room-editor.rs"]
mod room_editor;
#[path = "🧊️room-preview.rs"]
mod room_preview;
#[path = "📏️room-bounds.rs"]
mod room_bounds;
#[path = "🎧️room-playback.rs"]
mod room_playback;
#[path = "🎼️room-modes.rs"]
mod room_modes;

semio_framework_dispatch_macros::dyn_enum_close! {
    pub enum AcousticApps: PluginApp {
        Room(OriginalVcsApp<EditorApp<room_editor::AcousticEditor>, <room_editor::AcousticEditor as ArtifactEditor>::Members>),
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
        .native_editor::<room_editor::AcousticEditor, room_editor::AcousticNativeRegistration>(room_editor::definition())?
        .editor_mutation_roster::<room_editor::AcousticEditor>()
        .activation(ActivationEvent::OnArtifactKind { kind: "s.acoustic.room".into() })
        .requests(semio_plugin::kernel::CapabilityRequest { id: semio_plugin::kernel::CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "Persist acoustic room edits".into(), optional: false })
        .execution(ExecutionMode::Isolated)
        .activation(ActivationEvent::OnCommand { id: SIMULATE.into() })
        .activation(ActivationEvent::OnCommand { id: OPEN_STUDIO.into() })
        .activation(ActivationEvent::OnCommand { id: COVERAGE.into() })
        .activation(ActivationEvent::OnCommand { id: SPECULAR.into() })
        .activation(ActivationEvent::OnCommand { id: room_modes::COMMAND_ID.into() })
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
        .plugin_command(room_modes::command(), Box::new(analyze_room_modes))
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
    Ok(reply(room_modes::compute(invocation.arguments)?, Vec::new()))
}

fn project_room_edit(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let request = invocation.arguments.get("request").and_then(DslValue::as_str)
        .ok_or_else(|| wire::invalid_scene("The request argument must contain JSON text."))?;
    Ok(reply(wire::project_room_edit(request)?, Vec::new()))
}

fn import_scene(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let text = invocation.arguments.get("scene").and_then(DslValue::as_str).ok_or_else(|| wire::invalid_scene("Provide scene JSON."))?;
    Ok(reply(DslValue::String(room_exchange::import(text)?), Vec::new()))
}

fn export_scene(invocation: &CommandInvocationView<'_>, _: &ActionMeta) -> Result<InvocationResult, Fault> {
    let text = invocation.arguments.get("document").and_then(DslValue::as_str).ok_or_else(|| wire::invalid_scene("Provide a room document."))?;
    Ok(reply(DslValue::String(room_exchange::export(text)?), Vec::new()))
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

    #[test]
    fn portable_scene_converts_through_registered_plugin_commands() {
        let plugin = plugin().unwrap();
        let fixture: DslValue = from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"), JsonMemberPolicy::Reject).unwrap();
        let original = fixture.get("scene").unwrap();
        let meta = ActionMeta { actor: "acoustic-test".into(), instance_id: 1, view_state: None };
        let address = CommandAddress { owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() }, command_id: IMPORT_SCENE.into() };
        let args = DslValue::object([("scene".into(), DslValue::String(semio_framework_pack_json::to_json_string(original)))]);
        let imported = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        let address = CommandAddress { owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() }, command_id: EXPORT_SCENE.into() };
        let args = DslValue::object([("document".into(), imported.output)]);
        let exported = plugin.handle_plugin_command(&CommandInvocationView { address:&address, arguments:&args }, &meta).unwrap();
        let restored: DslValue = from_json_str(exported.output.as_str().unwrap(), JsonMemberPolicy::Reject).unwrap();
        let expected = room_codec::AcousticSnapshot { revision:0, scene:original.clone() };
        assert_eq!(room_codec::AcousticSnapshot { revision:0, scene:restored }, expected);
        assert!(exported.mutations.is_empty());
    }

    #[test]
    fn native_room_modes_command_runs_through_the_plugin_view_catalogue() {
        let plugin = plugin().expect("Acoustic plugin manifest should build");
        assert!(plugin.manifest.commands.iter().any(|command| command.id.as_str() == room_modes::COMMAND_ID));
        let address = CommandAddress {
            owner: CommandOwnerAddress::Plugin { plugin_id: "acoustic".into() },
            command_id: room_modes::COMMAND_ID.into(),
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
