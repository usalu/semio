"""Wires the three sequence file commands into the editor (run once from the repo root)."""
import pathlib
art = pathlib.Path("✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence")
subset = art / "🏅️standards/🔖️1/🪆️subsets/✳️any"
editor = subset / "✏️editor"

def edit(path, old, new, count=1):
    source = path.read_text()
    assert old in source, f"{path}: {old[:70]!r}"
    path.write_text(source.replace(old, new, count))

mirror = subset / "🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
edit(mirror, '''            #[path = "../../../../../../../✏️editor/🎮️commands/🕸️node-graph/🦀️.rs"]''', '''            #[path = "../../../../../../../✏️editor/🎮️commands/📤️media/🦀️.rs"]
            pub mod media;
            #[path = "../../../../../../../✏️editor/🎮️commands/🕸️node-graph/🦀️.rs"]''')
for path, crate in ((art / "🦀️.rs", "semio_s_artifact_sequence_sequence_tests"), (art / "🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs", "semio_s_artifact_sequence_sequence_tests")):
    line = f"pub use {crate}::editor::sequence::commands::connection;"
    edit(path, line, line + f"\n            pub use {crate}::editor::sequence::commands::media;")

tests = subset / "🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml"
edit(tests, "semio-s-artifact-stdio-md = { workspace = true }\n", "semio-s-artifact-stdio-md = { workspace = true }\nbase64_codec = { workspace = true }\n")
edit(art / "Cargo.toml", "[workspace.dependencies.serde]", '[workspace.dependencies.base64_codec]\npath = "../../../../../🧰️framework/🔨️modules/🚪️io/🔤️base64/📦️packages/🦀️rust"\npackage = "semio-framework-io-base64"\n\n[workspace.dependencies.serde]')

vocabulary = editor / "🧱️editor-vocabulary/🦀️.rs"
edit(vocabulary, '                ("sequence.node-graph.malformed",', '''                ("sequence.exchange.unreadable", LocalizedLabel::native("The file cannot be read or written as a sequence.", "Die Datei kann nicht als Sequenz gelesen oder geschrieben werden.")),
                ("sequence.exchange.capacity", LocalizedLabel::native("The file is too large: at most 48 KiB, 256 steps and 256 edges.", "Die Datei ist zu groß: höchstens 48 KiB, 256 Schritte und 256 Kanten.")),
                ("sequence.node-graph.malformed",''')

retained = editor / "🧵️retained/🦀️.rs"
edit(retained, "use crate::editor::sequence::commands::example::set_active_example;", "use crate::editor::sequence::commands::example::set_active_example;\nuse crate::editor::sequence::commands::media::{export_effects, export_sequence, import_emit, import_sequence_file, load_sequence_request, opened_file_bytes, open_effect, SEQUENCE_FILE_BYTES};")
edit(retained, '''        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
''', '''        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "exportSequence" as "export-sequence" => export_sequence::ExportSequence,
        "loadSequenceRequest" as "load-sequence-request" => load_sequence_request::LoadSequenceRequest,
        "importSequenceFile" as "import-sequence-file" => import_sequence_file::ImportSequenceFile,
''')
edit(retained, '''        SequenceCommand::SetStepCollapsed(payload) => sequence_retained_id_admitted(&payload.id),
        _ => false,''', '''        SequenceCommand::SetStepCollapsed(payload) => sequence_retained_id_admitted(&payload.id),
        SequenceCommand::ImportSequenceFile(payload) => sequence_retained_id_admitted(&payload.name) && payload.payload.len() <= SEQUENCE_FILE_BYTES,
        _ => false,''')
# the step of the artifact work answers an import before the generic gesture rules
edit(retained, '''        let (emit, discarded_params) = sequence_retained_artifact_emit(command, snapshot, scene, interaction)?;''', '''        let german = context.view_state.as_deref().map(|view| view.locale == semio_ui_locale::Locale::De);
        let (emit, discarded_params) = match command {
            SequenceCommand::ImportSequenceFile(payload) => (import_emit(snapshot, scene, &payload.name, &opened_file_bytes(&payload.payload)?, german)?, None),
            _ => sequence_retained_artifact_emit(command, snapshot, scene, interaction)?,
        };''')

# import factory
source = retained.read_text()
start = source.index("//#region 🧵️RetainedConfigRoutes")
factory = '''//#region 🧵️RetainedImportRoutes
const SEQUENCE_RETAINED_IMPORT_PAYLOAD_SCHEMA: &str = "sequence.play/retained-import-command.v1";
pub const SEQUENCE_RETAINED_IMPORT_RAW_BYTES: usize = 131_072;
pub const SEQUENCE_RETAINED_IMPORT_TOOL_IDS: &[&str] = &["importSequenceFile"];
const SEQUENCE_RETAINED_IMPORT_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] =
    &[semio_plugin::ArtifactToolPublicationContract { tool_id: "importSequenceFile", lanes: &[semio_plugin::ArtifactToolPublicationLane::Child, semio_plugin::ArtifactToolPublicationLane::HostOnly] }];

pub struct SequenceRetainedImportJobFactory {
    pub keys: Vec<semio_framework::ToolFactoryKey>,
}
impl SequenceRetainedImportJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: SEQUENCE_RETAINED_IMPORT_TOOL_IDS.iter().map(|tool_id| semio_framework::ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl semio_framework::ToolJobFactory for SequenceRetainedImportJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<SequencePlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<SequencePlayApp>>;
    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        SEQUENCE_RETAINED_IMPORT_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(SEQUENCE_RETAINED_IMPORT_RAW_BYTES, SEQUENCE_RETAINED_MAXIMUM_UNITS, 1, SEQUENCE_STORE_MAXIMUM_BYTES, 7_500, 1, 1)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: SEQUENCE_RETAINED_IMPORT_RAW_BYTES, checkpoint_resume: true);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for SequenceRetainedImportJobFactory {
    type Owner = semio_plugin::EditorApp<SequencePlayApp>;
    const TOOL_IDS: &'static [&'static str] = SEQUENCE_RETAINED_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SEQUENCE_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = SEQUENCE_RETAINED_IMPORT_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedImportRoutes

'''
retained.write_text(source[:start] + factory + source[start:])

# the host-only route also answers the two file requests
edit(retained, 'pub const SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS: &[&str] = &["setActiveExample"];', 'pub const SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS: &[&str] = &["setActiveExample", "exportSequence", "loadSequenceRequest"];')
edit(retained, '''    &[semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }];''', '''    &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "exportSequence", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "loadSequenceRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    ];''')
edit(retained, '''        SequenceCommand::SetActiveExample(payload) => payload.example_id.len() <= SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_ID_BYTES,
''', '''        SequenceCommand::SetActiveExample(payload) => payload.example_id.len() <= SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_ID_BYTES,
        SequenceCommand::ExportSequence(payload) => payload.format.len() <= 8,
        SequenceCommand::LoadSequenceRequest(_) => true,
''')
edit(retained, '''        let semio_plugin::retained_command::ArtifactCommandInputs { command, .. } = *input;''', '''        let semio_plugin::retained_command::ArtifactCommandInputs { command, snapshot, context, .. } = *input;''')
edit(retained, '''            SequenceCommand::SetActiveExample(payload) => set_active_example::emit(&payload.example_id).map(ArtifactCommandWorkStep::Complete),''', '''            SequenceCommand::SetActiveExample(payload) => set_active_example::emit(&payload.example_id).map(ArtifactCommandWorkStep::Complete),
            SequenceCommand::LoadSequenceRequest(_) => Ok(ArtifactCommandWorkStep::Complete(Emit::effect(open_effect()))),
            SequenceCommand::ExportSequence(payload) => {
                let context = context.ok_or_else(|| sequence_fault("sequence.content.unavailable", "sequence-content-child-context-required"))?;
                let german = context.view_state.as_deref().map(|view| view.locale == semio_ui_locale::Locale::De);
                let host = sequence_host_snapshot_from_children(snapshot, context.children.as_ref())?;
                Ok(ArtifactCommandWorkStep::Complete(Emit { effects: export_effects(&host, &payload.format, german)?, ..Default::default() }))
            }''')
edit(retained, "sequence_fault, sequence_working_scene_from_children};", "sequence_fault, sequence_host_snapshot_from_children, sequence_working_scene_from_children};")
source = retained.read_text()
start = source.index("//#region 🧵️RetainedExampleRoutes")
head, tail = source[:start], source[start:]
tail = tail.replace("SEQUENCE_RETAINED_EXAMPLE_RAW_BYTES, SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_UNITS, 1, 65_536,", "SEQUENCE_RETAINED_EXAMPLE_RAW_BYTES, SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_UNITS, 1, 262_144,")
tail = tail.replace('''/// 🎬️ `setActiveExample`'s own retained route. It is a FOURTH factory rather than a row on any of''', '''/// 🎬️ The host-effect route (`setActiveExample`, `exportSequence`, `loadSequenceRequest`). It is its own factory rather than a row on any of''').replace('''/// their work impls, while this verb emits a host-applied effect and nothing else''', '''/// their work impls, while these verbs emit host-applied effects and nothing else''')
retained.write_text(head + tail)

app = editor / "🎹️app/🦀️.rs"
edit(app, "use crate::editor::sequence::commands::example::set_active_example;", "use crate::editor::sequence::commands::example::set_active_example;\nuse crate::editor::sequence::commands::media::{export_sequence, import_sequence_file, load_sequence_request, SEQUENCE_FILE_RAW_BYTES, SEQUENCE_IMPORT_EXTENSIONS};")
edit(app, "SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS, SEQUENCE_RETAINED_MAXIMUM_UNITS,", "SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS, SEQUENCE_RETAINED_IMPORT_RAW_BYTES, SEQUENCE_RETAINED_IMPORT_TOOL_IDS, SEQUENCE_RETAINED_MAXIMUM_UNITS,")
edit(app, "SequenceRetainedExampleJobFactory, SequenceRetainedExampleWork,", "SequenceRetainedExampleJobFactory, SequenceRetainedExampleWork, SequenceRetainedImportJobFactory,")
edit(app, '''            "setActiveExample" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 7_500, 1, 1),''', '''            "setActiveExample" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),
            "exportSequence" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),
            "loadSequenceRequest" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),''')
edit(app, "//#endregion 🧾️ProofCatalogs", '''struct SequenceImportProofs;
impl SequenceImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequenceRetainedImportJobFactory",
        factory_type: SequenceRetainedImportJobFactory,
        tools: {
            "importSequenceFile" => semio_framework::ToolExecutionContract::resumable(131_072, 2, 1, 65_536, 7_500, 1, 1),
        }
    }
}
//#endregion 🧾️ProofCatalogs''')
edit(app, "            .chain(SequenceExampleProofs::bounded_first_step_tool_proofs())\n", "            .chain(SequenceExampleProofs::bounded_first_step_tool_proofs())\n            .chain(SequenceImportProofs::bounded_first_step_tool_proofs())\n")
edit(app, "        registry.register(SequenceRetainedExampleJobFactory::new(&controller))\n", "        registry.register(SequenceRetainedExampleJobFactory::new(&controller))?;\n        registry.register(SequenceRetainedImportJobFactory::new(&controller))\n")
edit(app, "        if !artifact_route && !config_route && !persistent_route && !example_route {", "        let import_route = SEQUENCE_RETAINED_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str());\n        if !artifact_route && !config_route && !persistent_route && !example_route && !import_route {")
edit(app, "            || (artifact_route && !sequence_retained_artifact_command_admitted(&original.command))", "            || ((artifact_route || import_route) && !sequence_retained_artifact_command_admitted(&original.command))")
edit(app, "SequenceCommand::command_id, SEQUENCE_RETAINED_RAW_BYTES, if persistent_route {", "SequenceCommand::command_id, if import_route { SEQUENCE_RETAINED_IMPORT_RAW_BYTES } else { SEQUENCE_RETAINED_RAW_BYTES }, if persistent_route {")
edit(app, "            } else if artifact_route {\n                SEQUENCE_STORE_MAXIMUM_SCENE_ITEMS", "            } else if artifact_route || import_route {\n                SEQUENCE_STORE_MAXIMUM_SCENE_ITEMS")
edit(app, "        } else if artifact_route {\n            (Box::new(SequenceRetainedArtifactWork", "        } else if artifact_route || import_route {\n            (Box::new(SequenceRetainedArtifactWork")
edit(app, '''            "setActiveExample" => Ok(SequenceCommand::SetActiveExample''', '''            "exportSequence" => Ok(SequenceCommand::ExportSequence(export_sequence::ExportSequence { format: text_arg(&["format", "value"]).unwrap_or_else(|| "json".into()) })),
            "loadSequenceRequest" => Ok(SequenceCommand::LoadSequenceRequest(load_sequence_request::LoadSequenceRequest {})),
            "importSequenceFile" => Ok(SequenceCommand::ImportSequenceFile(import_sequence_file::ImportSequenceFile { name: text_arg(&["name"]).unwrap_or_default(), payload: text_arg(&["payload"]).unwrap_or_default() })),
            "setActiveExample" => Ok(SequenceCommand::SetActiveExample''')
edit(app, '''            .command_args("reorganize", vec![''', '''            .view_command("exportSequence", LocalizedLabel::native("Export Sequence…", "Sequenz exportieren…"), "download")
            .view_command("loadSequenceRequest", LocalizedLabel::native("Open File…", "Datei öffnen…"), "upload")
            .mutation("importSequenceFile", LocalizedLabel::native("Import Sequence File", "Sequenzdatei importieren"))
            .action_destructive("importSequenceFile")
            .command_args("exportSequence", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), crate::standards::v1::subsets::any::io::exchange::Format::ALL.iter().map(|format| { let (en, de) = format.labels(); ActionArgOption::new(format.extension(), LocalizedLabel::native(en, de)) }).collect()).default_value(&"csv")])
            .command_args("importSequenceFile", ActionArgDef::file_drop(&SEQUENCE_IMPORT_EXTENSIONS, SEQUENCE_FILE_RAW_BYTES))
            .command_args("reorganize", vec![''')
edit(app, '''            .action_interactive_job("addStep",''', '''            .action_interactive_job("exportSequence", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("loadSequenceRequest", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("importSequenceFile", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("exportSequence", LocalizedLabel::native("Writes the whole sequence to a downloaded file in the chosen format and names anything the format cannot hold.", "Schreibt die ganze Sequenz im gewählten Format in eine heruntergeladene Datei und nennt alles, was das Format nicht fassen kann."))
            .action_describe("loadSequenceRequest", LocalizedLabel::native("Opens the host's file picker for a sequence file, which then replaces the sequence.", "Öffnet die Dateiauswahl des Hosts für eine Sequenzdatei, die dann die Sequenz ersetzt."))
            .action_describe("importSequenceFile", LocalizedLabel::native("Replaces the sequence with the content of a csv, tsv, xlsx, Markdown, JSON or text file as one undoable edit.", "Ersetzt die Sequenz durch den Inhalt einer CSV-, TSV-, XLSX-, Markdown-, JSON- oder Textdatei als eine rückgängig machbare Änderung."))
            .action_interactive_job("addStep",''')
