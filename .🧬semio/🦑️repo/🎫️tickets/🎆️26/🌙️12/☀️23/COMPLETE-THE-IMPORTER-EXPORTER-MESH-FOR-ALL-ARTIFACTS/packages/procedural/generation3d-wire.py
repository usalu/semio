import os, re, shutil
root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
S = root + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
def read(p): return open(p, encoding="utf-8").read()
def write(p, t): open(p, "w", encoding="utf-8").write(t)
def sub(p, old, new, count=1):
    t = read(p)
    assert t.count(old) >= 1, (p, old)
    write(p, t.replace(old, new) if count == 0 else t.replace(old, new, count))

schema = S + "/🧬️schema/🦀️.rs"
sub(schema, "//#region 🔖️ArtifactKind\n", '''//#region 🔖️ArtifactKind
/// 📥️ Every stdio format a generation3d document is imported from; `gltf` covers `.gltf` and `.glb`.
pub const GENERATION3D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.stl", "stdio.txt"];
/// 📤️ Every stdio format a generation3d document is exported to; `gltf` covers `.gltf` and `.glb`.
pub const GENERATION3D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.gltf", "stdio.json", "stdio.las", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt"];

''')
t = read(schema)
t = re.sub(r"export_stdio_kinds: vec!\[[^\n]*\],", "export_stdio_kinds: GENERATION3D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),", t)
t = re.sub(r"import_stdio_kinds: vec!\[[^\n]*\],", "import_stdio_kinds: GENERATION3D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),", t)
write(schema, t)

for side, sub_dir in (("📤️export", "🧵️serializers"), ("📥️import", "🧩️deserializers")):
    base = f"{S}/🚪️io/{side}/{sub_dir}/🗿️artifacts/🖊️dwg"
    if os.path.isdir(base + "/🔖️ac1018"): shutil.move(base + "/🔖️ac1018", base + "/🔖️ac1024")
    mount = f"{S}/🚪️io/{side}/🦀️.rs"
    t = read(mount).replace("pub mod v_ac1018", "pub mod v_ac1024").replace("🖊️dwg/🔖️ac1018", "🖊️dwg/🔖️ac1024")
    write(mount, t)
for dirpath, _, files in os.walk(root):
    if "target" in dirpath: continue
    for f in files:
        if f.endswith(".rs"):
            p = os.path.join(dirpath, f); t = read(p)
            n = t.replace("dwg::v_ac1018", "dwg::v_ac1024").replace("🖊️dwg/🔖️ac1018", "🖊️dwg/🔖️ac1024")
            if n != t: write(p, n)

io = S + "/🚪️io/🦀️.rs"
t = read(io)
a = t.index("pub fn import_stdio_kinds()"); b = t.index("//#region 🔺️MeshBridge")
t = t[:a] + '''pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_3d_model::GENERATION3D_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_3d_model::GENERATION3D_EXPORT_STDIO_KINDS
}
''' + t[b:]
def rep(old, new):
    global t
    assert old in t, old
    t = t.replace(old, new, 1)
a = t.index("    /// 📤️ Every format `exportDocument` offers"); b = t.index("    pub const EXPORT_FORMATS")
t = t[:a] + "    /// 📤️ Every format `exportDocument` offers, in menu order.\n" + t[b:]
rep("pub const EXPORT_FORMATS: [Generation3dFormatRow; 7]", "pub const EXPORT_FORMATS: [Generation3dFormatRow; 10]")
rep('descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "las"', 'descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "glb", label_en: "GLB Mesh (binary glTF)", label_de: "GLB-Netz (binäres glTF)", kind_id: "s.stdio.gltf.standard.2-0.representation.binary", descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "las"')
rep('        Generation3dFormatRow { id: "txt", label_en', '''        Generation3dFormatRow { id: "png", label_en: "PNG Image", label_de: "PNG-Bild", kind_id: "s.stdio.png.standard.1-2.representation.document", descriptors: semio_s_artifact_stdio_png::formats },
        Generation3dFormatRow { id: "json", label_en: "Generation JSON", label_de: "Generation-JSON", kind_id: "s.stdio.json.standard.rfc8259.representation.document", descriptors: semio_s_artifact_stdio_json::formats },
        Generation3dFormatRow { id: "txt", label_en''')
a = t.index("    /// 📥️ Every format `importDocument` accepts"); b = t.index("    pub const IMPORT_FORMATS")
t = t[:a] + "    /// 📥️ Every format `importDocument` accepts, in picker order.\n" + t[b:]
rep("pub const IMPORT_FORMATS: [Generation3dFormatRow; 7]", "pub const IMPORT_FORMATS: [Generation3dFormatRow; 8]")
rep('descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "dwg", label_en: "DWG Drawing", label_de: "DWG-Zeichnung", kind_id: "s.stdio.dwg.standard.ac1024.representation.document", descriptors: semio_s_artifact_stdio_dwg::formats },\n        Generation3dFormatRow { id: "json"', 'descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "glb", label_en: "GLB Mesh (binary glTF)", label_de: "GLB-Netz (binäres glTF)", kind_id: "s.stdio.gltf.standard.2-0.representation.binary", descriptors: semio_s_artifact_stdio_gltf::formats },\n        Generation3dFormatRow { id: "dwg", label_en: "DWG Drawing", label_de: "DWG-Zeichnung", kind_id: "s.stdio.dwg.standard.ac1024.representation.document", descriptors: semio_s_artifact_stdio_dwg::formats },\n        Generation3dFormatRow { id: "json"')
rep('''    /// 📄️ The one row that is the whole document, never geometry: every other export row writes the evaluated mesh.
    pub const DOCUMENT_FORMAT_ID: &str = "txt";
''', '''    /// 📄️ Whether a row is the whole editable document; every other export row writes the evaluated mesh.
    pub fn is_document_format(id: &str) -> bool {
        matches!(id, "json" | "txt")
    }
''')
rep("filter(|row| row.id != DOCUMENT_FORMAT_ID && descriptor_of", "filter(|row| !is_document_format(row.id) && descriptor_of")
rep('if format == "txt" { return Vec::new(); }', 'if is_document_format(format) { return Vec::new(); }')
rep('"gltf" => &["normal", "uv", "color", "material", "texture", "custom"],', '"gltf" | "glb" => &["normal", "uv", "color", "material", "texture", "custom"],\n            "png" => &["color", "material"],')
rep('if format != "gltf" && supported.contains', 'if !matches!(format, "gltf" | "glb") && supported.contains')
rep('''        let levels = match format {''', '''        if format == "png" && !meshes.is_empty() { add("picture","PNG holds one fixed isometric picture of the surfaces and cannot be imported back as geometry.".into(),"PNG enthält ein festes isometrisches Bild der Flächen und kann nicht wieder als Geometrie importiert werden.".into()); }
        let levels = match format {''')
rep('''            "las" => export_leaves::las::v1_0::any::serialize_mesh_bytes(mesh),''', '''            "glb" => export_leaves::gltf::v2_0::any::serialize_mesh_glb_bytes(mesh),
            "las" => export_leaves::las::v1_0::any::serialize_mesh_bytes(mesh),
            "png" => export_leaves::png::v1_2::any::serialize_mesh_bytes(mesh),''')
rep('''            "txt" => Err(io_error("generation3d export: `txt` is the whole document's own text, not a mesh — it has no mesh-only half")),''', '''            "json" | "txt" => Err(io_error(format!("generation3d export: `{format}` is the whole document, not a mesh — it has no mesh-only half"))),''')
rep('''        let bytes = if format == "gltf" { export_leaves::gltf::v2_0::any::serialize_prepared_meshes_bytes(meshes)? } else { export_mesh_bytes(&semio_s_artifact_procedural_3d_mesh_bridge::semio_mesh_from_meshes(meshes)?, format)? };''', '''        let bytes = match format {
            "gltf" => export_leaves::gltf::v2_0::any::serialize_prepared_meshes_bytes(meshes)?,
            "glb" => export_leaves::gltf::v2_0::any::serialize_prepared_meshes_glb_bytes(meshes)?,
            _ => export_mesh_bytes(&semio_s_artifact_procedural_3d_mesh_bridge::semio_mesh_from_meshes(meshes)?, format)?,
        };''')
a = t.index("    /// 📄️ Exports the reversible graph document as its own text."); b = t.index("    /// 📦️ Decodes what `Effect::RequestFileOpen")
t = t[:a] + '''    /// 📄️ Exports the reversible graph document as its own text or as JSON.
    pub fn export_document(snapshot: &Generation3dSnapshot, format: &str) -> Result<Generation3dDocumentExport, semio_framework_diagnostic::TextError> {
        let row = row_of(&EXPORT_FORMATS, format)?;
        let bytes = match format {
            "json" => export_leaves::json::v_rfc8259::any::serialize_bytes(snapshot)?,
            "txt" => export_document_bytes(snapshot)?,
            other => return Err(io_error(format!("generation3d export: `{other}` needs prepared geometry"))),
        };
        document_export_envelope(row, bytes)
    }

''' + t[b:]
rep('"gltf" => import_leaves::gltf::v2_0::any::deserialize_bytes(bytes),', '"gltf" | "glb" => import_leaves::gltf::v2_0::any::deserialize_bytes(bytes),')
rep('artifact_kind: "s.stdio.dwg", standard: StandardId("ac1018")', 'artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024")')
rep('''    //#endregion 🔖️ExportEntries

    pub fn entries()''', '''    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let encoded = semio_s_artifact_procedural_3d_io_export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot);
            snapshot.retire_cold();
            let bytes = encoded.map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Text(String::from_utf8(bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::High })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries()''')
rep("compose: compose_export_txt },", "compose: compose_export_txt },\n                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[GENERATION3D_DIALECT], compose: compose_export_json },")
write(io, t)

cargo = S + "/🚪️io/📦️packages/🦀️rust/Cargo.toml"
sub(cargo, "semio-s-artifact-stdio-ply = { workspace = true }", "semio-s-artifact-stdio-ply = { workspace = true }\nsemio-s-artifact-stdio-png = { workspace = true }")
cargo = S + "/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml"
sub(cargo, "semio-s-artifact-stdio-ply = { workspace = true }", "semio-s-artifact-stdio-ply = { workspace = true }\nsemio-s-artifact-stdio-png = { workspace = true }")

mount = S + "/🚪️io/📤️export/🦀️.rs"
sub(mount, '''        #[path = "."]
        pub mod las {''', '''        #[path = "."]
        pub mod png {
            #[path = "."]
            pub mod v1_2 {
                #[path = "."]
                pub mod any {
                    #[path = "🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }
            }
        }
        #[path = "."]
        pub mod las {''')
d = S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any"
os.makedirs(d, exist_ok=True)
write(d + "/🦀️.rs", '''//! 📷️ generation3d → `s.stdio.png`: the isometric picture of the evaluated surfaces, painted by the `s.stdio.semio` mesh bridge and written by the png codec.
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::png::v1_2::any::SemioMeshToPng;

pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let picture = ::semio_framework_async::poll::resolve_ready(SemioMeshToPng::serialize(mesh)).map_err(|error| io_error(format!("generation3d→png: {error}")))?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&picture).map_err(|error| io_error(format!("generation3d→png: {error}")))
}
''')

gltf = S + "/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"
sub(gltf, "/// 🎨️ Encodes retained prepared surfaces through the existing geometry and glTF owners.", '''/// 📦️ Writes the mesh as one binary `.glb` container.
pub fn serialize_mesh_glb_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    glb_bytes(&serialize_mesh(mesh)?)
}

/// 📦️ Writes enriched prepared surfaces as one binary `.glb` container.
pub fn serialize_prepared_meshes_glb_bytes(meshes: &[MeshData]) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    glb_bytes(&serialize_prepared_meshes(meshes)?)
}

fn glb_bytes(snapshot: &GltfSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(snapshot).map_err(|error| io_error(format!("generation3d→glb: {error}")))
}

/// 🎨️ Encodes retained prepared surfaces through the existing geometry and glTF owners.''')

for p in [S + "/✏️editor/🎮️commands/📤️export-document/🦀️.rs", S + "/👁️viewer/🎮️commands/📤️export-document/🦀️.rs"]:
    sub(p, 'if payload.format == "txt" {\n        document_io::export_document(doc.snapshot)', 'if document_io::is_document_format(&payload.format) {\n        document_io::export_document(doc.snapshot, &payload.format)')
p = S + "/✏️editor/🎮️commands/📤️export-document/🦀️.rs"
sub(p, 'let meshes = if payload.format == "txt" { None }', 'let meshes = if document_io::is_document_format(&payload.format) { None }')
p = S + "/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs"
sub(p, 'let meshes = if payload.format == "txt" { None }', 'let meshes = if semio_s_artifact_procedural_3d_io::document_io::is_document_format(&payload.format) { None }')
p = S + "/👁️viewer/🔀️flow-eval-and-document-io-routes/🦀️.rs"
sub(p, 'if payload.format == "txt" { export_document::emit', 'if semio_s_artifact_procedural_3d_io::document_io::is_document_format(&payload.format) { export_document::emit')

decl = root + "/🦀️.rs"
sub(decl, '''        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation3d.codec.document")?''', '''        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation3d.composer.json")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.json@rfc8259/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation3d@1/*22:s.stdio.json@rfc8259/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation3d.codec.document")?''')
