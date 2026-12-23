"""One-shot wiring of the generation2d leaves: kinds constants, claims, pdf crate removal and editor reachability."""
import pathlib, shutil

ROOT = pathlib.Path("/Users/ueli/Documents/semio/✏️s")
ART = ROOT / "🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d"
SUB = ART / "🏅️standards/🔖️1/🪆️subsets/✳️any"
ED = SUB / "✏️editor"


def edit(path, *pairs):
    text = path.read_text()
    for old, new in pairs:
        assert old in text, f"{path}: {old[:90]}"
        text = text.replace(old, new, 1)
    path.write_text(text)


schema = SUB / "🧬️schema/🦀️.rs"
text = schema.read_text()
start = text.index("        export_stdio_kinds: vec![")
end = text.index("\n", text.index("        import_stdio_kinds: vec![")) + 1
text = text[:start] + """        export_stdio_kinds: GENERATION2D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: GENERATION2D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
""" + text[end:]
marker = "/// 🗂️ This artifact's `ArtifactKindSpec`"
assert marker in text
text = text.replace(marker, """/// 📥️ The stdio kinds the artifact imports: its own carriers, and drawing files that become graph sources.
pub const GENERATION2D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.svg", "stdio.txt"];
/// 📤️ The stdio kinds the artifact exports.
pub const GENERATION2D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"];

""" + marker, 1)
schema.write_text(text)


def capability(name, route):
    target = route.split("@")[0]
    return f"""        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.{name}")?, ArtifactCapabilityKind::composer())
                .descriptor(b"{route}")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*{len(route)}:{route}")?)?,
        )?
"""


marker = """        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.txt")?"""
edit(ART / "🦀️.rs",
     (marker, capability("dwg", "s.stdio.dwg@ac1018/*") + capability("pdf", "s.stdio.pdf@1.4/*") + marker),
     ("""/// artifact's own leaves (each row's capability must be in `definition`), e.g. the pdf route of
/// `semio-s-artifact-procedural-generation2d-pdf-export`.
""", """/// artifact's own leaves (each row's capability must be in `definition`).
"""))

pdf = SUB / "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf"
shutil.rmtree(pdf / "📦️packages")
shutil.rmtree(pdf / "🔖️1.4/✳️any/🧪️tests")
edit(ART / "Cargo.toml", ('    "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/📦️packages/🦀️rust",\n', ""))
composition = ROOT / "🧑‍💻dev/🧩️composition"
edit(composition / "Cargo.toml", ('[workspace.dependencies.semio-s-artifact-procedural-generation2d-pdf-export]\npath = "../../🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/📦️packages/🦀️rust"\n\n', ""))
edit(composition / "📦️packages/🦀️rust/Cargo.toml", ("semio-s-artifact-procedural-generation2d-pdf-export = { workspace = true }\n", ""))
edit(composition / "🧪️tests/🖼️generation2d-example-export/🦀️.rs",
     ("use semio_s_artifact_procedural_generation2d_pdf_export as pdf_out;\n", "use semio_s_artifact_procedural_2d_io::export::serializers::artifacts::pdf::v1_4::any as pdf_out;\n"))

edit(SUB / "🚪️io/📦️packages/🦀️rust/Cargo.toml", ('resvg = "0.45.1"\n', 'resvg = "0.45.1"\nlopdf = { version = "0.44", default-features = false }\ndxf = "0.6"\n'))

edit(ED / "📤️svg-file/👣️steps/🦀️.rs",
     ("use crate::formats::{DrawingWriter, ExportFormat, ExportedFile, Noticed, WriterStep};", "use crate::formats::{DrawingWriter, ExportFormat, ExportSource, ExportedFile, Noticed, WriterStep};"),
     ("        let writer = self.writer.get_or_insert_with(format.writer);\n", """        let ExportSource::Drawing(writer) = format.source else { return Err(NO_DRAWING.into()) };
        let writer = self.writer.get_or_insert_with(writer);
"""))

edit(ED / "📤️svg-file/🦀️.rs",
     ("formats::{bilingual_line, EXPORT_FORMATS, SVG_EXPORT};", "formats::{bilingual_line, ExportFormat, ExportSource, ExportedFile, Noticed, EXPORT_FORMATS, SVG_EXPORT};"),
     ("""        match self.export.advance(format, input, &self.instance_owner, cx)? {""", """        if let ExportSource::Document(write) = format.source {
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "export-write", preview: br#"{"en":"Writing the file","de":"Datei wird geschrieben"}"# });
            }
            let file = write(input.snapshot).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new(GENERATION2D_IO_EXPORT), error))?;
            self.consumed = true;
            return Ok(ArtifactCommandWorkStep::Complete(download(format, file)));
        }
        match self.export.advance(format, input, &self.instance_owner, cx)? {"""),
     ("""                let mut emit = Emit::<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation>::effect(Effect::DownloadMediaExport {
                    filename: format.filename.into(), mime_type: format.mime.into(), data: file.value.data, encoding: file.value.encoding.map(Into::into),
                });
                emit.effects.extend(bilingual_line(&file.notices).map(|message| Effect::Notify { message }));
""", """                let mut emit = download(format, file);
"""),
     ("""/// 📄️ The retained download of the committed drawing""", """/// 💾️ The download of one written file with its adjustments.
fn download(format: &ExportFormat, file: Noticed<ExportedFile>) -> Emit<Generation2dMutation, Generation2dConfigMutation, NoDraftMutation> {
    let mut emit = Emit::effect(Effect::DownloadMediaExport { filename: format.filename.into(), mime_type: format.mime.into(), data: file.value.data, encoding: file.value.encoding.map(Into::into) });
    emit.effects.extend(bilingual_line(&file.notices).map(|message| Effect::Notify { message }));
    emit
}

/// 📄️ The retained download of the committed drawing"""),
     ("use semio_s_artifact_procedural_2d_editor_commands::export_document::ExportDocument;\n", "use semio_s_artifact_procedural_2d_editor_commands::export_document::ExportDocument;\nuse semio_s_artifact_procedural_2d_model::GENERATION2D_IO_EXPORT;\n"),
     ("ArtifactInstanceOperationOwnerHandle, EditorApp, Effect, Emit, Fault};", "ArtifactInstanceOperationOwnerHandle, EditorApp, Effect, Emit, Fault, FaultCode, FaultOrigin};"))

request = ED / "🎮️commands/📂️import-drawing-request/🦀️.rs"
edit(request,
     ("opens the file picker for one drawing file.", "opens the file picker for one drawing or document file."),
     ('pub const GENERATION2D_IMPORT_ACCEPT: &str = ".svg,.dxf,.dwg,.pdf";', 'pub const GENERATION2D_IMPORT_ACCEPT: &str = ".svg,.dxf,.dwg,.pdf,.json,.txt";'))

work = ED / "📥️drawing-import/🦀️.rs"
edit(work,
     ("//! 📥️ The retained `importDrawing` route: one file is read in steps with progress, cancellation between steps, and lands as one\n//! source of the graph in one undoable edit.\n", "//! 📥️ The retained `importDrawing` route: one file is read in steps with progress and cancellation between steps. A drawing\n//! lands as one source of the graph in one undoable edit; a `.json` or `.txt` document replaces the whole generator.\n"),
     ("use semio_s_artifact_procedural_2d_io::import::drawing::{drawing_source_leaves, DrawingImport};\n", """use semio_s_artifact_procedural_2d_io::import::deserializers::artifacts::{json::v_rfc8259::any as json_in, txt::v_utf_8::any as txt_in};
use semio_s_artifact_procedural_2d_io::import::drawing::{bytes_of, drawing_source_leaves, DrawingImport};
"""),
     ("""pub(super) struct Generation2dDrawingImportWork {""", """/// 📄️ The reader of a whole document, where the file name states one.
fn document_reader(name: &str) -> Option<fn(&[u8]) -> Result<Generation2dSnapshot, semio_framework_diagnostic::TextError>> {
    match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "json" => Some(json_in::deserialize_bytes),
        "txt" => Some(txt_in::deserialize_bytes),
        _ => None,
    }
}

pub(super) struct Generation2dDrawingImportWork {"""),
     ("""            let import = self.import.get_or_insert_with(""", """            if let Some(read) = document_reader(&payload.name) {
                let refused = |message: String| Fault::new(FaultOrigin::App, FaultCode::new("generation2d.import.unreadable"), message);
                let bytes = bytes_of(&payload.payload).map_err(|refusal| refused(refusal.to_string()))?;
                let document = read(&bytes).map_err(|error| refused(format!("the document cannot be read: {error} | das Dokument kann nicht gelesen werden: {error}")))?;
                self.consumed = true;
                let effect = semio_s_artifact_procedural_2d_editor_commands::set_active_example::reset_generation2d_document_effect(&document);
                let selected = document.generation.selected_generation_id.clone();
                document.retire_cold();
                let config_mutations = if input.config.selected_generation_id == selected { Vec::new() } else { vec![Generation2dConfigMutation::SetSelectedGeneration(semio_s_artifact_procedural_2d_editor_config::SetSelectedGenerationSetting { selected_generation_id: selected })] };
                return Ok(ArtifactCommandWorkStep::Complete(Emit { effects: vec![effect], config_mutations, ..Default::default() }));
            }
            let import = self.import.get_or_insert_with("""),
     ('PUBLICATION_CONTRACTS: &\'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importDrawing", lanes: &[ArtifactToolPublicationLane::Artifact] }];',
      'PUBLICATION_CONTRACTS: &\'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importDrawing", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] }];'))

edit(ED / "🦀️.rs",
     ('LocalizedLabel::native("Import Drawing…", "Zeichnung importieren…")', 'LocalizedLabel::native("Import File…", "Datei importieren…")'),
     ('LocalizedLabel::native("Asks for an SVG, DXF, DWG or PDF file and adds its drawing to the generator graph.", "Fragt nach einer SVG-, DXF-, DWG- oder PDF-Datei und fügt deren Zeichnung in den Generatorgraphen ein.")',
      'LocalizedLabel::native("Asks for a file: an SVG, DXF, DWG or PDF drawing is added to the generator graph, a JSON or text document replaces the generator.", "Fragt nach einer Datei: eine SVG-, DXF-, DWG- oder PDF-Zeichnung wird in den Generatorgraphen eingefügt, ein JSON- oder Textdokument ersetzt den Generator.")'),
     ('LocalizedLabel::native("Add Imported Drawing", "Importierte Zeichnung einfügen")', 'LocalizedLabel::native("Import Picked File", "Gewählte Datei importieren")'),
     ('LocalizedLabel::native("Adds the drawing of the given SVG, DXF, DWG or PDF file to the generator graph as a new source.", "Fügt die Zeichnung der angegebenen SVG-, DXF-, DWG- oder PDF-Datei als neue Quelle in den Generatorgraphen ein.")',
      'LocalizedLabel::native("Adds the drawing of the given SVG, DXF, DWG or PDF file to the generator graph as a new source, or replaces the generator with the given JSON or text document.", "Fügt die Zeichnung der angegebenen SVG-, DXF-, DWG- oder PDF-Datei als neue Quelle in den Generatorgraphen ein oder ersetzt den Generator durch das angegebene JSON- oder Textdokument.")'))
