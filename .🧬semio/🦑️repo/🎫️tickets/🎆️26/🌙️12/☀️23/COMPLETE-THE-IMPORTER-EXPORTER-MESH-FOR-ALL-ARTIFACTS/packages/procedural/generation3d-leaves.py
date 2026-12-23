import os
G = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
IO = G + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"
EX = IO + "/📤️export/🧵️serializers/🗿️artifacts"
IM = IO + "/📥️import/🧩️deserializers/🗿️artifacts"

def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(text)

def sub(path, old, new, count=1):
    text = open(path, encoding="utf-8").read()
    assert text.count(old) >= 1, (path, old)
    open(path, "w", encoding="utf-8").write(text.replace(old, new, count))

write(EX + "/🖋️dxf/🔖️r12/✳️any/🦀️.rs", '''//! 🖋️ generation3d → `s.stdio.dxf@r12`: one `3DFACE` per triangle on one layer per surface part, converted by the `s.stdio.semio` mesh bridge and printed by the dxf codec.
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::dxf::v_r12::any::SemioMeshToDxf;

pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioMeshToDxf::serialize(mesh)).map_err(|error| io_error(format!("generation3d→dxf: {error}")))?;
    Ok(print_dxf_document(&drawing).into_bytes())
}
''')

write(IM + "/🖋️dxf/🔖️r12/✳️any/🦀️.rs", '''//! 🖋️ generation3d ← `s.stdio.dxf@r12`: the surface entities of a drawing become editable polygon inputs, one per layer; every other entity is counted for the caller to report.
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_procedural_3d_mesh_bridge::{import_semio_mesh, io_error};
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use semio_s_artifact_stdio_dxf::DxfSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::{dxf_skipped_entities, SemioMeshFromDxf};

fn decode(bytes: &[u8]) -> Result<DxfSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| io_error(format!("generation3d←dxf: dxf is not valid utf-8: {error}")))?;
    parse_dxf_document(text).map_err(|error| io_error(format!("generation3d←dxf: {error}")))
}

/// 🕳️ The entity kinds of a drawing that carry no surface, with how often each occurs.
pub fn skipped_entities(bytes: &[u8]) -> Result<Vec<(String, usize)>, semio_framework_diagnostic::TextError> {
    Ok(dxf_skipped_entities(&decode(bytes)?))
}

pub fn mesh_from_bytes(bytes: &[u8]) -> Result<SemioMeshSnapshot, semio_framework_diagnostic::TextError> {
    let drawing = decode(bytes)?;
    let mesh = ::semio_framework_async::poll::resolve_ready(SemioMeshFromDxf::deserialize(&drawing)).map_err(|error| io_error(format!("generation3d←dxf: {error}")))?;
    if mesh.meshes.is_empty() {
        let skipped = dxf_skipped_entities(&drawing).into_iter().map(|(kind, count)| format!("{count} {kind}")).collect::<Vec<_>>().join(", ");
        return Err(io_error(format!("generation3d←dxf: the drawing holds no surface entity (skipped: {skipped})")));
    }
    Ok(mesh)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Generation3dSnapshot, semio_framework_diagnostic::TextError> {
    import_semio_mesh(&mesh_from_bytes(bytes)?)
}
''')

write(EX + "/📐️step/🔖️ap214/✳️any/🦀️.rs", '''//! 📐️ generation3d → `s.stdio.step@ap214`: every closed connected surface becomes its own faceted solid, written in metres by the stdio STEP geometry codec; an open surface is refused by name.
use crate::serializers::artifacts::obj::v3_0::any::serialize_mesh_bytes as serialize_obj_bytes;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_solid_exchange::SolidExporter;
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_s_artifact_stdio_step::geometry::StepMetresSolidExporter;
use std::collections::{BTreeMap, HashMap};

/// 🕳️ Distance below which two surface points are one corner of the written solid.
pub const STEP_WELD_TOLERANCE: f64 = 1.0e-6;

/// 🧩️ One connected surface of the export, ready to become a solid.
pub struct SurfaceComponent {
    pub part: String,
    pub positions: Vec<SemioPoint3>,
    pub triangles: Vec<[u32; 3]>,
}

impl SurfaceComponent {
    /// 🔒️ Whether every edge borders exactly two triangles.
    pub fn is_closed(&self) -> bool {
        let mut uses = HashMap::<(u32, u32), usize>::new();
        for [a, b, c] in &self.triangles {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                *uses.entry((*from.min(to), *from.max(to))).or_default() += 1;
            }
        }
        uses.values().all(|count| *count == 2)
    }
}

fn corners(primitive: &SemioPrimitive) -> Result<Vec<[usize; 3]>, semio_framework_diagnostic::TextError> {
    let order: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|index| *index as usize).collect() };
    if order.iter().any(|index| *index >= primitive.positions.len()) {
        return Err(io_error(format!("generation3d→step: surface `{}` points outside its corners", primitive.id)));
    }
    Ok(match primitive.topology {
        SemioTopology::Triangles => order.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        SemioTopology::TriangleStrip => order.windows(3).enumerate().map(|(i, t)| if i % 2 == 0 { [t[0], t[1], t[2]] } else { [t[1], t[0], t[2]] }).collect(),
        SemioTopology::TriangleFan => order.windows(2).skip(1).map(|t| [order[0], t[0], t[1]]).collect(),
        SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => return Err(io_error(format!("generation3d→step: `{}` holds points or lines, which cannot form a solid", primitive.id))),
    })
}

fn root(parents: &mut [usize], mut node: usize) -> usize {
    while parents[node] != node {
        parents[node] = parents[parents[node]];
        node = parents[node];
    }
    node
}

/// ✂️ The connected surfaces of every part, with coincident corners welded and collapsed triangles removed.
pub fn surface_components(snapshot: &SemioMeshSnapshot) -> Result<Vec<SurfaceComponent>, semio_framework_diagnostic::TextError> {
    let mut components = Vec::new();
    for mesh in &snapshot.meshes {
        let mut welded = HashMap::<[i64; 3], usize>::new();
        let mut positions = Vec::<SemioPoint3>::new();
        let mut triangles = Vec::<[usize; 3]>::new();
        for primitive in &mesh.primitives {
            for triangle in corners(primitive)? {
                let triangle = triangle.map(|corner| {
                    let point = primitive.positions[corner];
                    let key = [point.x, point.y, point.z].map(|value| (value / STEP_WELD_TOLERANCE).round() as i64);
                    *welded.entry(key).or_insert_with(|| {
                        positions.push(point);
                        positions.len() - 1
                    })
                });
                if triangle[0] != triangle[1] && triangle[1] != triangle[2] && triangle[2] != triangle[0] {
                    triangles.push(triangle);
                }
            }
        }
        let mut parents: Vec<usize> = (0..positions.len()).collect();
        for [a, b, c] in &triangles {
            for other in [*b, *c] {
                let (left, right) = (root(&mut parents, *a), root(&mut parents, other));
                parents[right] = left;
            }
        }
        let mut grouped = BTreeMap::<usize, Vec<[usize; 3]>>::new();
        for triangle in triangles {
            grouped.entry(root(&mut parents, triangle[0])).or_default().push(triangle);
        }
        for triangles in grouped.into_values() {
            let mut local = HashMap::<usize, u32>::new();
            let mut component = SurfaceComponent { part: mesh.id.clone(), positions: Vec::new(), triangles: Vec::new() };
            for triangle in triangles {
                let triangle = triangle.map(|index| {
                    *local.entry(index).or_insert_with(|| {
                        component.positions.push(positions[index]);
                        component.positions.len() as u32 - 1
                    })
                });
                component.triangles.push(triangle);
            }
            components.push(component);
        }
    }
    Ok(components)
}

pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let components = surface_components(mesh)?;
    if components.is_empty() {
        return Err(io_error("generation3d→step: there is no surface to write"));
    }
    if let Some(open) = components.iter().find(|component| !component.is_closed()) {
        return Err(io_error(format!("generation3d→step: surface part `{}` is open and cannot form a solid; OBJ, STL or PLY keep open surfaces", open.part)));
    }
    let mut kernel = Brep::new();
    let mut solids = Vec::with_capacity(components.len());
    for component in components {
        let part = component.part.clone();
        let surface = SemioMeshSnapshot {
            meshes: vec![SemioMesh { id: part.clone(), primitives: vec![SemioPrimitive { id: part.clone(), topology: SemioTopology::Triangles, positions: component.positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: component.triangles.into_iter().flatten().collect(), material_id: None }] }],
            ..SemioMeshSnapshot::default()
        };
        let text = String::from_utf8(serialize_obj_bytes(&surface)?).map_err(|error| io_error(format!("generation3d→step: {error}")))?;
        let handle = kernel.import_obj_sync(&text, STEP_WELD_TOLERANCE).map_err(|error| io_error(format!("generation3d→step: surface part `{part}`: {error}")))?;
        kernel.geometry_solid(&handle).map_err(|error| io_error(format!("generation3d→step: surface part `{part}` does not form a solid: {error}")))?;
        solids.push(handle);
    }
    ::semio_framework_async::poll::resolve_ready(StepMetresSolidExporter.export(&kernel, &solids, STEP_WELD_TOLERANCE)).map_err(|error| io_error(format!("generation3d→step: {error}")))
}
''')

write(IM + "/📐️step/🔖️ap214/✳️any/🦀️.rs", '''//! 📐️ generation3d ← `s.stdio.step@ap214`: every solid of the file is tessellated at its declared metric unit and becomes an editable polygon input in metres.
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_solid_exchange::SolidImporter;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_procedural_3d_mesh_bridge::{import_semio_mesh, io_error};
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::obj::v3_0::any::SemioMeshFromObj;
use semio_s_artifact_stdio_step::geometry::StepSolidImporter;

/// 📏️ Largest distance in metres between a curved face and its triangles.
pub const STEP_TESSELLATION_METRES: f64 = 1.0e-3;

pub fn mesh_from_bytes(bytes: &[u8]) -> Result<SemioMeshSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| io_error(format!("generation3d←step: step is not valid utf-8: {error}")))?;
    let scale = semio_s_artifact_stdio_step::step_length_in_metres(text).map_err(|error| io_error(format!("generation3d←step: {error}")))?.ok_or_else(|| io_error("generation3d←step: the file must declare one supported metric length unit"))?;
    let deflection = STEP_TESSELLATION_METRES / scale;
    let mut kernel = Brep::new();
    let shapes = ::semio_framework_async::poll::resolve_ready(StepSolidImporter.import(&mut kernel, bytes, deflection)).map_err(|error| io_error(format!("generation3d←step: {error}")))?;
    if shapes.is_empty() {
        return Err(io_error("generation3d←step: the file holds no solid"));
    }
    let mut snapshot = SemioMeshSnapshot::default();
    for (index, shape) in shapes.iter().enumerate() {
        let part = |error: String| io_error(format!("generation3d←step: shape {index}: {error}"));
        let obj = kernel.export_obj_sync(std::slice::from_ref(shape), deflection).map_err(|error| part(error.to_string()))?;
        let decoded = semio_s_artifact_stdio_obj::engine::decode_obj(&obj).map_err(|error| part(error.to_string()))?;
        let surface = ::semio_framework_async::poll::resolve_ready(SemioMeshFromObj::deserialize(&decoded)).map_err(|error| part(error.to_string()))?;
        for mut mesh in surface.meshes {
            mesh.id = format!("solid-{index}-{}", mesh.id);
            for primitive in &mut mesh.primitives {
                primitive.id = format!("solid-{index}-{}", primitive.id);
                for point in &mut primitive.positions {
                    point.x *= scale;
                    point.y *= scale;
                    point.z *= scale;
                }
            }
            snapshot.schema = surface.schema.clone();
            snapshot.meshes.push(mesh);
        }
    }
    Ok(snapshot)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Generation3dSnapshot, semio_framework_diagnostic::TextError> {
    import_semio_mesh(&mesh_from_bytes(bytes)?)
}
''')

def mount(name, version, folder, side):
    root = "🧵️serializers" if side == "📤️export" else "🧩️deserializers"
    return f'''        #[path = "."]
        pub mod {name} {{
            #[path = "."]
            pub mod {version} {{
                #[path = "."]
                pub mod any {{
                    #[path = "{root}/🗿️artifacts/{folder}/✳️any/🦀️.rs"]
                    mod component;
                    pub use component::*;
                }}
            }}
        }}
'''
for side in ["📤️export", "📥️import"]:
    path = IO + "/" + side + "/🦀️.rs"
    sub(path, "    pub mod artifacts {\n", "    pub mod artifacts {\n" + mount("dxf", "v_r12", "🖋️dxf/🔖️r12", side) + mount("step", "v_ap214", "📐️step/🔖️ap214", side))

deps = {
    "📤️export": "semio-framework-3d-brep-engine = { workspace = true }\nsemio-framework-3d-brep-engine-solid-exchange = { workspace = true }\nsemio-s-artifact-stdio-dxf = { workspace = true }\nsemio-s-artifact-stdio-semio-base = { workspace = true }\nsemio-s-artifact-stdio-step = { workspace = true }\n",
    "📥️import": "semio-framework-3d-brep-engine = { workspace = true }\nsemio-framework-3d-brep-engine-solid-exchange = { workspace = true }\nsemio-s-artifact-stdio-dxf = { workspace = true }\nsemio-s-artifact-stdio-step = { workspace = true }\n",
}
for side, text in deps.items():
    path = IO + "/" + side + "/📦️packages/🦀️rust/Cargo.toml"
    have = open(path, encoding="utf-8").read()
    add = "".join(line + "\n" for line in text.splitlines() if line.split(" ")[0] + " " not in have)
    sub(path, "[dependencies]\n", "[dependencies]\n" + add)
sub(IO + "/📦️packages/🦀️rust/Cargo.toml", "[dependencies]\n", "[dependencies]\nsemio-s-artifact-stdio-dxf = { workspace = true }\nsemio-s-artifact-stdio-step = { workspace = true }\n")

workspace = G + "/Cargo.toml"
for name, path in [("semio-framework-3d-brep-engine-solid-exchange", "../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/💾️solid-exchange-codecs/📦️packages/🦀️rust"), ("semio-s-artifact-stdio-dxf", "../../../🗄️stdio/🗿️artifacts/🖋️dxf/📦️packages/🦀️rust"), ("semio-s-artifact-stdio-step", "../../../🗄️stdio/🗿️artifacts/📐️step/📦️packages/🦀️rust"), ("semio-s-artifact-stdio-semio-base", "")]:
    text = open(workspace, encoding="utf-8").read()
    if f"[workspace.dependencies.{name}]" in text or f"\n{name} = " in text:
        continue
    assert path, name
    open(workspace, "a", encoding="utf-8").write(f"\n[workspace.dependencies.{name}]\npath = \"{path}\"\n")

model = G + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"
text = open(model, encoding="utf-8").read()
for const in ["GENERATION3D_IMPORT_STDIO_KINDS", "GENERATION3D_EXPORT_STDIO_KINDS"]:
    start = text.index(const + ":")
    end = text.index("];", start)
    line = text[start:end]
    line = line.replace('"stdio.dwg", ', '"stdio.dwg", "stdio.dxf", ').replace('"stdio.ply", ', '"stdio.ply", "stdio.step", ')
    text = text[:start] + line + text[end:]
open(model, "w", encoding="utf-8").write(text)

io = IO + "/🦀️.rs"
def row(id, en, de, kind, crate):
    return f'        Generation3dFormatRow {{ id: "{id}", label_en: "{en}", label_de: "{de}", kind_id: "{kind}", descriptors: semio_s_artifact_stdio_{crate}::formats }},\n'
dxf = row("dxf", "DXF Drawing", "DXF-Zeichnung", "s.stdio.dxf.standard.r12.representation.document", "dxf")
step = row("step", "STEP Solids", "STEP-Volumenkörper", "s.stdio.step.standard.ap214.representation.document", "step")
text = open(io, encoding="utf-8").read()
text = text.replace("EXPORT_FORMATS: [Generation3dFormatRow; 10]", "EXPORT_FORMATS: [Generation3dFormatRow; 12]").replace("IMPORT_FORMATS: [Generation3dFormatRow; 8]", "IMPORT_FORMATS: [Generation3dFormatRow; 10]")
marker = '        Generation3dFormatRow { id: "json"'
text = text.replace(marker, dxf + step + marker)
open(io, "w", encoding="utf-8").write(text)
sub(io, '"dwg" => export_leaves::dwg::v_ac1024::any::serialize_mesh_bytes(mesh),', '"dwg" => export_leaves::dwg::v_ac1024::any::serialize_mesh_bytes(mesh),\n            "dxf" => export_leaves::dxf::v_r12::any::serialize_mesh_bytes(mesh),\n            "step" => export_leaves::step::v_ap214::any::serialize_mesh_bytes(mesh),')
sub(io, '"dwg" => import_leaves::dwg::v_ac1024::any::deserialize_bytes(bytes),', '"dwg" => import_leaves::dwg::v_ac1024::any::deserialize_bytes(bytes),\n            "dxf" => import_leaves::dxf::v_r12::any::deserialize_bytes(bytes),\n            "step" => import_leaves::step::v_ap214::any::deserialize_bytes(bytes),')
sub(io, 'if matches!(format,"stl"|"ply"|"las"|"dwg") && meshes.len() > 1', 'if matches!(format,"stl"|"ply"|"las"|"dwg") && meshes.len() > 1')
sub(io, '        let levels = match format {', '''        if format == "dxf" && meshes.len() > 1 { add("part-identity","DXF keeps each surface part as its own layer under a shortened name.".into(),"DXF erhält jedes Oberflächenteil als eigene Ebene mit gekürztem Namen.".into()); }
        if format == "step" && !meshes.is_empty() {
            add("facets","STEP holds one flat face per triangle and no part names.".into(),"STEP enthält eine ebene Fläche je Dreieck und keine Teilenamen.".into());
            let open = semio_s_artifact_procedural_3d_mesh_bridge::semio_mesh_from_meshes(meshes).and_then(|mesh| export_leaves::step::v_ap214::any::surface_components(&mesh)).is_ok_and(|components| components.iter().any(|component| !component.is_closed()));
            if open { add("open-surface","STEP needs closed surfaces. An open part stops the export; OBJ, STL and PLY keep it.".into(),"STEP braucht geschlossene Oberflächen. Ein offenes Teil verhindert den Export; OBJ, STL und PLY erhalten es.".into()); }
        }
        let levels = match format {''')
sub(io, '    /// 📥️ The whole import, from a picked file to a document.\n', '''    /// 🗣️ What importing these bytes leaves behind, for the importing surface to report.
    pub fn import_diagnostics(format: &str, bytes: &[u8]) -> Result<Vec<Generation3dIoDiagnostic>, semio_framework_diagnostic::TextError> {
        let diagnostic = |code, en: String, de: String| Generation3dIoDiagnostic { code, label: semio_ui_locale::LocalizedLabel::native(&en, &de) };
        Ok(match format {
            "dxf" => {
                let skipped = import_leaves::dxf::v_r12::any::skipped_entities(bytes)?;
                if skipped.is_empty() { Vec::new() } else {
                    let list = skipped.into_iter().map(|(kind, count)| format!("{count}× {kind}")).collect::<Vec<_>>().join(", ");
                    vec![diagnostic("skipped-entities", format!("DXF entities without a surface were not imported: {list}."), format!("DXF-Objekte ohne Fläche wurden nicht importiert: {list}."))]
                }
            }
            "step" => vec![diagnostic("tessellated", "STEP solids were imported as triangles. The exact surfaces stay in the source file.".into(), "STEP-Volumenkörper wurden als Dreiecke importiert. Die exakten Flächen bleiben in der Quelldatei.".into())],
            _ => Vec::new(),
        })
    }

    /// 📥️ The whole import, from a picked file to a document.
''')
sub(io, '    const DEP_DWG: Dialect', '    const DEP_DXF: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };\n    const DEP_STEP: Dialect = Dialect { artifact_kind: "s.stdio.step", standard: StandardId("ap214"), subset: SubsetId("*") };\n    const DEP_DWG: Dialect')
sub(io, "DEP_DWG, DEP_GLTF, DEP_JSON, DEP_OBJ, DEP_PLY, DEP_STL, DEP_TXT]", "DEP_DWG, DEP_DXF, DEP_GLTF, DEP_JSON, DEP_OBJ, DEP_PLY, DEP_STEP, DEP_STL, DEP_TXT]")
def arm(dep, leaf):
    return f'''                if source.dialect == {dep} {{
                    let bytes: Vec<u8> = match &source.payload {{
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    }};
                    if let Ok(snapshot) = semio_s_artifact_procedural_3d_io_import::deserializers::artifacts::{leaf}::any::deserialize_bytes(&bytes) {{
                        return Ok(Composition {{ snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() }});
                    }}
                }}
'''
sub(io, "                if source.dialect == DEP_GLTF {", arm("DEP_DXF", "dxf::v_r12") + arm("DEP_STEP", "step::v_ap214") + "                if source.dialect == DEP_GLTF {")

command = G + "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-document/🦀️.rs"
sub(command, "//#region 🧪️Tests", '''/// 📣️ Says in the viewer's language what the picked file held that the document did not take over.
pub fn notices(payload: &ImportDocument, view: Option<&ViewModel>) -> Vec<Effect> {
    let Some(view) = view.filter(|_| payload.widget_id.is_none()) else { return Vec::new() };
    let diagnostics = document_io::import_row_for_name(&payload.name).and_then(|row| document_io::import_diagnostics(row.id, &document_io::import_payload_bytes(&payload.payload)?));
    diagnostics.unwrap_or_default().into_iter().map(|diagnostic| Effect::Notify { message: diagnostic.label.resolve(view.terminology, view.locale).to_string() }).collect()
}

//#region 🧪️Tests''')
sub(command, "use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};", "use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, ViewModel};")
route = G + "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌊️flow-eval-and-document-io-routes/🦀️.rs"
sub(route, "                    Ok(emit)\n                })?", "                    emit.effects.extend(import_document::notices(payload, input.context.and_then(|context| context.view_state.as_deref())));\n                    Ok(emit)\n                })?")
