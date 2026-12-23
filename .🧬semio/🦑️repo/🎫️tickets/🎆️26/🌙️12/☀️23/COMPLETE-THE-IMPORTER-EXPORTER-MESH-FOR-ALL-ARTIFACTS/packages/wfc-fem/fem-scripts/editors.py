"""Wires exportMedia, loadMediaRequest and importMediaFile into both FEM editors."""
root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"

def patch(path, *edits):
    source = open(path).read()
    for anchor, replacement, count in edits:
        assert source.count(anchor) >= 1, (path, anchor)
        source = source.replace(anchor, replacement, count)
    open(path, "w").write(source)

for dim, D, name, upper, reducer_dir, app_dir, manifest_dir, formats in [
    ("◻️2d", "2d", "Fem2d", "FEM2D", "🧾️retained-command-contracts-and-work", "🎛️play-app-editor", "🚀️ui-helpers-and-app-assembly", ["csv", "xlsx", "results-csv", "results-xlsx", "svg", "pdf", "png", "dxf", "dwg", "stl", "obj", "json", "txt"]),
    ("🧊️3d", "3d", "Fem3d", "FEM3D", "🗃️retained-commands", "🖥️play-app", "📋️manifest", ["csv", "xlsx", "results-csv", "results-xlsx", "gltf", "obj", "stl", "ply", "png", "dxf", "dwg", "ifc", "json", "txt"]),
]:
    ed = f"{root}/{dim}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor"
    low = D
    # command enum
    editor = f"{ed}/🦀️.rs"
    patch(editor,
        (f"use semio_s_artifact_fem_{D}_editor_commands::editor::fem{D}::commands::set_active_example;", f"use semio_s_artifact_fem_{D}_editor_commands::editor::fem{D}::commands::set_active_example;\nuse semio_s_artifact_fem_{D}_editor_commands::editor::fem{D}::commands::media::{{export_media, import_media_file, load_media_request}};", 1),
        ('"setTransformGumballFlag" as "set-transform-gumball-flag" => set_transform_gumball_flag::SetTransformGumballFlag,\n', '"setTransformGumballFlag" as "set-transform-gumball-flag" => set_transform_gumball_flag::SetTransformGumballFlag,\n        "exportMedia" as "export-media" => export_media::ExportMedia,\n        "loadMediaRequest" as "load-media-request" => load_media_request::LoadMediaRequest,\n        "importMediaFile" as "import-media-file" => import_media_file::ImportMediaFile,\n', 1))
    # contracts
    contracts = f"{ed}/{reducer_dir}/🦀️.rs"
    source = open(contracts).read()
    if '"importMediaFile"' not in source:
        ids = f"{upper}_RETAINED_TOOL_IDS: &[&str] = &["
        at = source.index("\n];", source.index(ids))
        source = source[:at] + '\n    "exportMedia",\n    "loadMediaRequest",\n    "importMediaFile",' + source[at:]
        table = "PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &["
        at = source.index("\n];", source.index(table))
        source = source[:at] + "".join(f'\n    ArtifactToolPublicationContract {{ tool_id: "{tool}", lanes: &[ArtifactToolPublicationLane::HostOnly] }},' for tool in ["exportMedia", "loadMediaRequest", "importMediaFile"]) + source[at:]
        public = "pub(super) " if dim == "◻️2d" else "pub "
        constants = f'''/// 📥️ The largest `importMediaFile` command: the file as a data url beside its name.
{public}const {upper}_IMPORT_RAW_BYTES: usize = semio_s_artifact_fem_{D}_io::files::IMPORT_FILE_BYTES + 4_096;
/// 📤️ The largest answer of a media tool: a whole exported file or an imported document.
const {upper}_MEDIA_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

'''
        fn = f"fn fem{D}_tool_contract(tool_id: &str) -> ToolExecutionContract {{\n"
        start = source.rindex("\n/// ", 0, source.index(fn)) + 1
        source = source[:start] + constants + source[start:]
        items = f"{upper}_RETAINED_WORK_ITEMS" if dim == "◻️2d" else "FEM3D_RETAINED_DECODED_ITEMS"
        body = fn + f'''    if matches!(tool_id, "exportMedia" | "loadMediaRequest" | "importMediaFile") {{
        let raw = if tool_id == "importMediaFile" {{ {upper}_IMPORT_RAW_BYTES }} else {{ {upper}_RETAINED_RAW_BYTES }};
        return ToolExecutionContract::bounded_first_step(raw, {items}, 1, {upper}_MEDIA_OUTPUT_BYTES, 7_500);
    }}
'''
        source = source.replace(fn, body, 1)
        if dim == "◻️2d":
            source = source.replace("Fem2dCommand::SetCamera(payload) => set_camera::handle_window(", "Fem2dCommand::ExportMedia(payload) => export_media::handle_in_view(payload, &doc, view),\n        Fem2dCommand::ImportMediaFile(payload) => import_media_file::handle_in_view(payload, &doc, view),\n        Fem2dCommand::SetCamera(payload) => set_camera::handle_window(", 1)
        else:
            source = source.replace("Fem3dCommand::SetCamera(payload) => set_camera::handle_window(", "Fem3dCommand::ExportMedia(payload) => export_media::handle_in_view(payload, doc, view),\n        Fem3dCommand::ImportMediaFile(payload) => import_media_file::handle_in_view(payload, doc, view),\n        Fem3dCommand::SetCamera(payload) => set_camera::handle_window(", 1)
            source = source.replace("retained_command_factory_admission!(maximum_raw_bytes: FEM3D_RETAINED_RAW_BYTES,", "retained_command_factory_admission!(maximum_raw_bytes: FEM3D_IMPORT_RAW_BYTES,")
        open(contracts, "w").write(source)
    if dim == "◻️2d":
        factory = f"{ed}/🏭️retained-job-factories-and-preparation/🦀️.rs"
        patch(factory, ("retained_command_factory_admission!(maximum_raw_bytes: FEM2D_RETAINED_RAW_BYTES,", "retained_command_factory_admission!(maximum_raw_bytes: FEM2D_IMPORT_RAW_BYTES,", 1))
        patch(editor, ("FEM2D_PUBLICATION_CONTRACTS, FEM2D_RETAINED_PAYLOAD_SCHEMA, FEM2D_RETAINED_RAW_BYTES,", "FEM2D_PUBLICATION_CONTRACTS, FEM2D_RETAINED_PAYLOAD_SCHEMA, FEM2D_RETAINED_RAW_BYTES, FEM2D_IMPORT_RAW_BYTES,", 1))
    # play app
    app = f"{ed}/{app_dir}/🦀️.rs"
    bound = f'''impl ArtifactEditor for {name}PlayApp {{
    /// 📏️ An imported file arrives as one base64 payload, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {{
        if action == "importMediaFile" {{ semio_s_artifact_fem_{D}_io::files::IMPORT_FILE_BYTES }} else {{ semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }}
    }}
'''
    admit_old = f"{name}Command::command_id, {upper}_RETAINED_RAW_BYTES,"
    admit_new = f'{name}Command::command_id, if tool_id == "importMediaFile" {{ {upper}_IMPORT_RAW_BYTES }} else {{ {upper}_RETAINED_RAW_BYTES }},'
    proof = f'"setActiveExample" => fem{D}_tool_contract("setActiveExample"),'
    arm = f'"setActiveExample" => Ok({name}Command::SetActiveExample('
    patch(app,
        (f"impl ArtifactEditor for {name}PlayApp {{\n", bound, 1),
        (admit_old, admit_new, 1),
        (proof, proof + "".join(f'\n            "{tool}" => fem{D}_tool_contract("{tool}"),' for tool in ["exportMedia", "loadMediaRequest", "importMediaFile"]), 1),
        (arm, f'''"exportMedia" => Ok({name}Command::ExportMedia(export_media::ExportMedia {{ format: text("format").unwrap_or_default() }})),
            "loadMediaRequest" => Ok({name}Command::LoadMediaRequest(load_media_request::LoadMediaRequest {{}})),
            "importMediaFile" => Ok({name}Command::ImportMediaFile(import_media_file::ImportMediaFile {{ name: text("name").or_else(|| text("filename")).unwrap_or_default(), payload: text("payload").or_else(|| text("contents")).unwrap_or_default() }})),
            {arm}''', 1))
    if dim == "🧊️3d":
        patch(app, ("FEM3D_RETAINED_RAW_BYTES", "FEM3D_RETAINED_RAW_BYTES", 1))
        source = open(app).read()
        if "FEM3D_IMPORT_RAW_BYTES" not in source.split("impl ArtifactEditor")[0]:
            source = source.replace("FEM3D_RETAINED_RAW_BYTES, ", "FEM3D_RETAINED_RAW_BYTES, FEM3D_IMPORT_RAW_BYTES, ", 1)
            open(app, "w").write(source)
    # manifest
    manifest = f"{ed}/{manifest_dir}/🦀️.rs"
    labels = {"csv": ("Tables (CSV, zipped)", "Tabellen (CSV, gezippt)"), "xlsx": ("Tables (XLSX)", "Tabellen (XLSX)"), "results-csv": ("Results (CSV, zipped)", "Ergebnisse (CSV, gezippt)"), "results-xlsx": ("Results (XLSX)", "Ergebnisse (XLSX)"),
              "txt": ("Document text", "Dokumenttext")}
    options = ",\n                    ".join(f'ActionArgOption::new("{kind}", LocalizedLabel::native("{labels.get(kind, (kind.upper().replace("GLTF", "glTF"),) * 2)[0]}", "{labels.get(kind, (kind.upper().replace("GLTF", "glTF"),) * 2)[1]}"))' for kind in formats)
    anchor = f'            .command(semio_plugin::CommandDefinition::new("setActiveExample",'
    block = f'''            .command(semio_plugin::CommandDefinition::new("exportMedia", LocalizedLabel::native("Export File", "Datei exportieren"), "transfer", "download", semio_plugin::ActionKind::View))
            .command_args("exportMedia", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![
                    {options},
                ]).required().default_value(&"xlsx"),
            ])
            .command(semio_plugin::CommandDefinition::new("loadMediaRequest", LocalizedLabel::native("Import File", "Datei importieren"), "transfer", "upload", semio_plugin::ActionKind::Mutation))
            .command(semio_plugin::CommandDefinition::bounded_catalog("importMediaFile", LocalizedLabel::native("Import Model File", "Modelldatei importieren"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
            .command_args("importMediaFile", ActionArgDef::file_drop(&semio_s_artifact_fem_{D}_io::standards::v1::subsets::any::io::exchange::IMPORT_EXTENSIONS, semio_s_artifact_fem_{D}_io::files::IMPORT_FILE_RAW_BYTES))
            .action_destructive("importMediaFile")
            .action_interactive_job("exportMedia", InteractiveJobClassification::Migrated)
            .action_interactive_job("loadMediaRequest", InteractiveJobClassification::Migrated)
            .action_interactive_job("importMediaFile", InteractiveJobClassification::Migrated)
            .action_describe("exportMedia", LocalizedLabel::native("Downloads the model, its drawing, mesh, input tables or computed results in the chosen format.", "Lädt das Modell, seine Zeichnung, sein Netz, die Eingabetabellen oder die berechneten Ergebnisse im gewählten Format herunter."))
            .action_describe("loadMediaRequest", LocalizedLabel::native("Picks a file to import into the model.", "Wählt eine Datei, die in das Modell importiert wird."))
            .action_describe("importMediaFile", LocalizedLabel::native("Replaces the model, or the tables a file names, with the content of an imported file.", "Ersetzt das Modell oder die in einer Datei genannten Tabellen durch den Inhalt der importierten Datei."))
'''
    source = open(manifest).read()
    if '"exportMedia"' not in source:
        source = source.replace(anchor, block + anchor, 1)
        if "ActionArgOption" not in source.split("pub fn create_")[0]:
            source = source.replace("use super::*;\n", "use super::*;\nuse semio_plugin::ActionArgOption;\n", 1)
        open(manifest, "w").write(source)
