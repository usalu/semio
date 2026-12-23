"""One-shot wiring of the process3d import/export leaves (kept as the record of the edit)."""
import pathlib, re, json

repo = pathlib.Path("/Users/ueli/Documents/semio")
art = repo / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"
sub = art / "🏅️standards/🔖️1/🪆️subsets/✳️any"
io = sub / "🚪️io"

def edit(path, old, new, count=1):
    text = path.read_text()
    assert text.count(old) >= 1, (str(path), old[:80])
    path.write_text(text.replace(old, new) if count == 0 else text.replace(old, new, count))

# constants
snap = sub / "🧬️schema/📸️snapshot/🦀️.rs"
edit(snap, "//#region 🔖️ArtifactKind\n", """//#region 🔖️ArtifactKind
/// 📥️ The stdio kinds a process document is imported from: the one list every declaration reads.
pub const PROCESS3D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.step", "stdio.gltf", "stdio.obj", "stdio.stl", "stdio.ply", "stdio.dwg", "stdio.dxf", "stdio.json", "stdio.txt"];
/// 📤️ The stdio kinds a process document is exported as: the one list every declaration reads.
pub const PROCESS3D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.step", "stdio.gltf", "stdio.obj", "stdio.stl", "stdio.ply", "stdio.dwg", "stdio.dxf", "stdio.png", "stdio.json", "stdio.txt"];
""")
edit(snap, 'export_stdio_kinds: vec!["stdio.json".into()],', 'export_stdio_kinds: PROCESS3D_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),')
edit(snap, 'import_stdio_kinds: vec!["stdio.json".into()],', 'import_stdio_kinds: PROCESS3D_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),')

# editor kind spec and export choices
editor = sub / "✏️editor/🦀️.rs"
edit(editor, 'export_stdio_kinds: vec!["stdio.step".into(), "stdio.obj".into(), "stdio.stl".into(), "stdio.gltf".into()],', 'export_stdio_kinds: semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),')
edit(editor, 'import_stdio_kinds: semio_s_artifact_process_process3d_io::process3d_model_import_stdio_kinds(),', 'import_stdio_kinds: semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),')
text = editor.read_text()
start = text.index('.command_args("exportModel", vec![')
end = text.index('.utility(', start)
text = text[:start] + '''.command_args("exportModel", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().map(|choice| ActionArgOption::new(choice.format, LocalizedLabel::native(choice.en, choice.de))).collect()).required().default_value(&"step"),
            ])
            ''' + text[end:]
editor.write_text(text)

# both editor impls
for impl in [sub / "✏️editor/🪟️editor-impl/🦀️.rs", sub / "✏️editor/🕹️play/🪟️editor-impl/🦀️.rs", sub / "✏️editor/🕹️play/🪟️editor-impl/🧭️action-bridge/🦀️.rs"]:
    if not impl.exists():
        continue
    text = impl.read_text()
    text = re.sub(r"/// 📤️ The export formats the manifest's `exportModel` select declares and the exporter implements\.\npub const PROCESS3D_EXPORT_FORMATS: &\[&str\] = &\[[^\]]*\];\n\n", "", text)
    text = text.replace('if !PROCESS3D_EXPORT_FORMATS.contains(&format.as_str()) {', 'if !semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().any(|choice| choice.format == format) {')
    text = text.replace('''expected one of {}", PROCESS3D_EXPORT_FORMATS.join(", "))''', '''expected one of {}", semio_s_artifact_process_process3d_io::PROCESS3D_EXPORT_CHOICES.iter().map(|choice| choice.format).collect::<Vec<_>>().join(", "))''')
    text = text.replace('export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(doc.snapshot), None, "step")', 'export_process3d_model(doc.snapshot, None, "step")')
    text = text.replace('Ok(snapshot) => Ok(Emit { effects: vec![reset_process3d_document_effect(&snapshot)], ..Default::default() }),\n                    Err(error) => Err(MediaError', 'Ok(import) => Ok(Emit { effects: vec![reset_process3d_document_effect(&import.snapshot)], ..Default::default() }),\n                    Err(error) => Err(MediaError')
    impl.write_text(text)

# commands
cmd = sub / "✏️editor/🎮️commands/📤️media/🦀️.rs"
text = cmd.read_text()
start = text.index("        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,\n    ) -> Result")
a = text.index("        let scene = semio_s_artifact_process_process3d_model", start)
b = text.index("//#endregion 🔖️ExportModel")
text = text[:start] + text[start:a].replace("_ctx:", "ctx:") + '''        match export_process3d_model(doc.snapshot, cfg.snapshot.resolved_up_to, &payload.format).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("process3d.media.export"), error))? {
            Some(export) => {
                let mut effects = vec![Effect::DownloadMediaExport {
                    filename: export.filename,
                    mime_type: export.mime_type,
                    data: match export.data {
                        DslValue::String(text) => text,
                        other => semio_framework_pack_json::to_json_string(&other),
                    },
                    encoding: export.encoding,
                }];
                effects.extend(loss_notices(&export.losses, ctx.locale()));
                Ok(Emit { effects, ..Default::default() })
            }
            None => Ok(Emit::default()),
        }
    }
}
''' + text[b:]
start = text.index("//#region 🔖️ImportModelFile")
head, tail = text[:start], text[start:]
tail = tail.replace("_ctx:", "ctx:")
tail = tail.replace('Ok(snapshot) => Ok(Emit { effects: vec![semio_s_artifact_process_process3d_kit::reset_process3d_document_effect(&snapshot)], ..Default::default() }),', '''Ok(import) => {
                let mut effects = vec![semio_s_artifact_process_process3d_kit::reset_process3d_document_effect(&import.snapshot)];
                effects.extend(loss_notices(&import.losses, ctx.locale()));
                Ok(Emit { effects, ..Default::default() })
            }''')
text = head + tail
text = text.replace("use semio_s_artifact_process_process3d_io::{export_process3d_model, import_process3d_model};", "use semio_s_artifact_process_process3d_io::{export_process3d_model, import_process3d_model, Process3dLoss};")
text = text.replace("//#region 🔖️ExportModel\n", '''/// 📣️ One notice per loss, in the language of the view that asked.
fn loss_notices(losses: &[Process3dLoss], locale: semio_ui_locale::Locale) -> impl Iterator<Item = Effect> + '_ {
    losses.iter().map(move |loss| Effect::Notify { message: semio_s_artifact_process_process3d_kit::process3d_notice_text(loss.code, &loss.params, locale) })
}

//#region 🔖️ExportModel
''', 1)
cmd.write_text(text)

# kit notices
kit = sub / "✏️editor/🧰️kit/🦀️.rs"
rows = [
 ("unsupported-format-old", None, None),
 ("loss.history", "{format} keeps only the finished shape: the workshop and the process steps are not saved.", "{format} enthält nur die fertige Form: Werkstatt und Bearbeitungsschritte werden nicht gespeichert."),
 ("loss.material", "{format} does not keep the stock material \\\"{material}\\\".", "{format} speichert das Rohteilmaterial „{material}“ nicht."),
 ("loss.tessellated", "{format} stores triangles: curved surfaces are approximated.", "{format} speichert Dreiecke: Gekrümmte Flächen werden angenähert."),
 ("loss.pieces", "{format} writes the {count} pieces as one mesh.", "{format} schreibt die {count} Teile als ein Netz."),
 ("loss.picture", "A PNG shows the workpiece from one fixed view; it holds no geometry.", "Ein PNG zeigt das Werkstück aus einer festen Ansicht; es enthält keine Geometrie."),
 ("loss.display-only", "The mesh is not a closed solid: it is shown but cannot be machined.", "Das Netz ist kein geschlossener Körper: Es wird angezeigt, kann aber nicht bearbeitet werden."),
 ("loss.attributes", "Colours, texture coordinates and materials of the file were not imported.", "Farben, Texturkoordinaten und Materialien der Datei wurden nicht importiert."),
 ("loss.non-surface", "{count} points or lines without a surface were not imported.", "{count} Punkte oder Linien ohne Fläche wurden nicht importiert."),
 ("loss.entities", "{count} drawing entities without a surface were not imported: {kinds}.", "{count} Zeichnungselemente ohne Fläche wurden nicht importiert: {kinds}."),
 ("loss.placements", "The node placements of the glTF scene were not applied.", "Die Platzierungen der glTF-Szenenknoten wurden nicht angewendet."),
 ("loss.presentation", "Names, colours and layers of the STEP file were not imported.", "Namen, Farben und Ebenen der STEP-Datei wurden nicht importiert."),
]
lines = "".join(f'            ("process3d.media.{code}", LocalizedLabel::native("{en}", "{de}")),\n' for code, en, de in rows if en)
edit(kit, '            ("process3d.media.too-large",', lines + '            ("process3d.media.too-large",')
edit(kit, '"Select a STEP, OBJ, STL, GLB, JSON, or TXT file.", "Eine STEP-, OBJ-, STL-, GLB-, JSON- oder TXT-Datei wählen."', '"Select a STEP, glTF, GLB, OBJ, STL, PLY, DWG, DXF, JSON, or TXT file.", "Eine STEP-, glTF-, GLB-, OBJ-, STL-, PLY-, DWG-, DXF-, JSON- oder TXT-Datei wählen."')
edit(kit, "/// 🧯️ A fault of one declared notice:", """/// 🗣️ The text of one declared notice in `locale` with its `{name}` placeholders filled; the code itself when no notice declares it.
pub fn process3d_notice_text(code: &str, params: &[(&str, String)], locale: semio_ui_locale::Locale) -> String {
    let template = process3d_fault_notices().iter().find(|(known, _)| *known == code).map_or_else(|| code.to_owned(), |(_, label)| label.resolve(semio_ui_locale::Terminology::Native, locale).to_string());
    params.iter().fold(template, |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}
/// 🧯️ A fault of one declared notice:""")

# unit test of the kind surface
unit = art / "🧪️tests/🔬️unit/🦀️.rs"
text = unit.read_text()
text = text.replace('''    assert_eq!(kind.export_stdio_kinds, kind.import_stdio_kinds);
    assert_eq!(kind.export_stdio_kinds, vec!["stdio.json".to_string()], "the machined solid is a child artifact the kernel host resolves; no serializer can write it");''', '''    assert_eq!(kind.export_stdio_kinds, semio_s_artifact_process_process3d_io::export_stdio_kinds());
    assert_eq!(kind.import_stdio_kinds, semio_s_artifact_process_process3d_io::import_stdio_kinds());''')
unit.write_text(text)

# target matrix: txt has a working leaf
matrix = repo / "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🧫️fixtures/🔣️.json"
text = matrix.read_text()
key = '"🏭️process/🗿️artifacts/🧊️process3d": {'
a = text.index(key); b = text.index("\n    }", a)
row = text[a:b]
if '"txt"' not in row:
    row = row.replace('"stl"\n      ]', '"stl",\n        "txt"\n      ]')
text = text[:a] + row + text[b:]
matrix.write_text(text)

# workspace manifests
ws = art / "Cargo.toml"
base = "../../../🗄️stdio/🗿️artifacts/"
mesh = "🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/"
dwg = "🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/"
deps = {
 "semio-mesh": mesh + "📦️packages/🦀️rust",
 "semio-mesh-import": mesh + "🚪️io/📥️import/📦️packages/🦀️rust",
 "semio-mesh-export": mesh + "🚪️io/📤️export/📦️packages/🦀️rust",
 "dxf": "🖋️dxf/📦️packages/🦀️rust",
 "gltf-model": "🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📦️packages/🦀️rust",
 "dwg-geometry": dwg + "🧬️schema/🧮️geometry/📦️packages/🦀️rust",
 "dwg-read": dwg + "🚪️io/📥️import/📦️packages/🦀️rust",
}
text = ws.read_text()
block = "".join(f'[workspace.dependencies.semio-s-artifact-stdio-{name}]\npath = "{base}{path}"\n\n' for name, path in deps.items() if f"dependencies.semio-s-artifact-stdio-{name}]" not in text)
text = text.replace("[workspace.dependencies.serde_json]", block + "[workspace.dependencies.serde_json]", 1)
ws.write_text(text)

pkg = io / "📦️packages/🦀️rust/Cargo.toml"
text = pkg.read_text()
if "stdio-semio-mesh" not in text:
    text = text.replace("semio-s-artifact-stdio-gltf-formats = ", "".join(f"semio-s-artifact-stdio-{n} = {{ workspace = true }}\n" for n in ["dwg-geometry", "dwg-read", "dxf", "gltf-model", "semio-mesh", "semio-mesh-export", "semio-mesh-import"]) + "semio-s-artifact-stdio-gltf-formats = ")
    text = text.replace("[dev-dependencies]\n", '[dev-dependencies]\ndxf = "0.6"\ngltf = { version = "1.4.1", default-features = false, features = ["import", "utils"] }\njson = "0.12"\nply-rs = "0.1"\npng = "0.18"\nruststep = "0.4"\nstl_io = "0.8"\ntobj = "4"\n')
pkg.write_text(text)

# artifact identity claims
root = art / "🦀️.rs"
text = root.read_text()
claim = lambda short, dialect: f'''        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.process.process3d.composer.{short}")?, ArtifactCapabilityKind::composer())
                .descriptor(b"{dialect}")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "23:s.process.process3d@1/*{len(dialect)}:{dialect}")?)?,
        )?
'''
claims = "".join(claim(s, f"s.stdio.{s}@{v}/*") for s, v in [("step", "ap214"), ("gltf", "2.0"), ("obj", "3.0"), ("stl", "ascii"), ("ply", "1.0"), ("dwg", "ac1024"), ("dxf", "r12"), ("png", "1.2"), ("txt", "utf-8")])
marker = '''        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.process.process3d.codec.document")?'''
if "composer.step" not in text:
    text = text.replace(marker, claims + marker, 1)
root.write_text(text)
