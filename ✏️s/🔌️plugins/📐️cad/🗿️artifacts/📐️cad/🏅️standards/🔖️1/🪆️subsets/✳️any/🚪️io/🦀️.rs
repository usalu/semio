//! 🚪️ IO s.cad (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from ⚙️engine::register), not per-leaf register().

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_cad_cad_spatial_archive as spatial;

#[path = "📤️export/🧊️native-brep.rs"]
pub mod native_brep;
#[path = "📤️export/🎯️brep-selection.rs"]
pub mod brep_selection;

#[path = "🕸️hubs/🦀️.rs"]
pub mod hubs;

//#region 🧩️Modules
#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod ifc {
                #[path = "."]
                pub mod v4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🏗️ifc/🔖️4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod step {
                #[path = "."]
                pub mod v_ap214 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod gltf {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod obj {
                #[path = "."]
                pub mod v3_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🗿️obj/🔖️3.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod stl {
                #[path = "."]
                pub mod v_ascii {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod ply {
                #[path = "."]
                pub mod v1_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod ifc {
                #[path = "."]
                pub mod v4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🏗️ifc/🔖️4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod step {
                #[path = "."]
                pub mod v_ap214 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod gltf {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod obj {
                #[path = "."]
                pub mod v3_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🗿️obj/🔖️3.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod stl {
                #[path = "."]
                pub mod v_ascii {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod ply {
                #[path = "."]
                pub mod v1_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
//#endregion 🧩️Modules

pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_cad_cad_model::snapshot::CAD_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_cad_cad_model::snapshot::CAD_EXPORT_STDIO_KINDS
}
pub fn cad_to_wire(from: &semio_s_artifact_cad_cad_model::snapshot::CadSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(from)
}
pub fn cad_from_wire(bytes: &[u8]) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, store::PackError> {
    <semio_s_artifact_cad_cad_model::snapshot::CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::CadAnalyzer;
    use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    pub struct CadComposerComposition;

    impl ArtifactComposition for CadComposerComposition {
        type Snapshot = CadSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = CadAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let text: Option<String> = match &source.payload {
                        AnalyzeSource::Text(t) => Some(t.to_string()),
                        AnalyzeSource::Binary(b) => std::str::from_utf8(b).ok().map(|s| s.to_string()),
                    };
                    if let Some(text) = text {
                        if let Ok(snapshot) = crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text) {
                            return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                        }
                    }
                }
            }
            Err(ComposeError { message: "CadComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
// 🐛️ Relocated verbatim from the deleted `⚙️engine/🦀️.rs` (ticket
// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) -- io_registry/ComposerEntry wiring is
// io by definition (rule 5), not artifact-engine compute. The artifact root
// (`🗿️artifacts/📐️cad/🦀️.rs`)'s own shadowing `io_registry` wrapper module and
// `declaration()`'s `.composers(...)` call were repointed here.
pub mod io_registry {
    use crate::CadBuilder as CadAnyBuilder;
    use crate::CadComposer as CadAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::ArtifactBuilder,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// 🗄️ Ticket 26/08/10/STDIO-ARTIFACTS-AND-IO W15: the typed registry (W11-W14) only ever grew
    /// IMPORT-direction entries (each composer's own `reads()`) -- nothing registers the REVERSE
    /// ("this domain artifact can be exported AS format Y"), because `ArtifactComposer` only models
    /// "produce my own snapshot." These entries wrap the artifact's EXISTING `🚪️io/📤️export/🧵️serializers`
    /// leaves (which already convert this artifact's snapshot straight to target-format bytes/text) as
    /// their own `ComposerEntry` rows: `writes` = the target format's dialect, `reads` = just this
    /// artifact's own dialect. `register_composer_entries` already inserts BOTH an Import key (target
    /// reads from us) and an Export key (we export to target) per entry, so no framework change was
    /// needed, only populating the missing direction. Generated by generators/w15_add_export_entries.py
    /// -- hand-validated pattern on note/json first (see that file's own tests), pilot kept as reference.
    const CAD_DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };
    const CAD_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == CAD_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => CadAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => CadAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "CadComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == CAD_JSON_BRIDGE_DIALECT) {
            let text = match &source.payload {
                IoPayload::Text(t) => t.clone(),
                IoPayload::Binary(b) => String::from_utf8_lossy(b).into_owned(),
            };
            return crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "CadComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let text = crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_text(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Text(text), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<CadAnyComposer>(),
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[CAD_DIALECT], compose: compose_export_json },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

//#region 🌉️SolidExport
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` (ticket
// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) -- native-geometry solid export bridging
// to stdio's real semio/mesh + semio/brep codecs is io by definition (rule 5), not artifact-engine
// compute.
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::snapshot::{CadExportFidelity, CAD_TESSELLATION_TOLERANCE};
#[cfg(test)]
use semio_s_artifact_cad_cad_model::snapshot::cad_format_of_id;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, GeometryKind, AUTOMATIC_WELD};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
#[cfg(test)]
use export::serializers::artifacts::step::v_ap214::any::{semio_brep_snapshot_from_step_text, step_text_from_semio_brep_snapshot};
#[cfg(test)]
use semio_plugin::ArtifactSerializer;
#[cfg(test)]
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf as SemioMeshToGltfLaw;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_cad_cad_model::{geometry::CadStyling, snapshot::cad_color_channels, snapshot::cad_material};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMaterial;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;

/// 📤️ A native-geometry export ready to be wrapped into a `Effect::DownloadMediaExport`.
pub struct CadSolidExport {
    pub filename: String,
    pub data: DslValue,
    pub mime_type: String,
    pub encoding: Option<String>,
    pub fidelity: CadExportFidelity,
    /// 〰️ Curves the chosen format cannot hold and the file therefore lacks.
    pub omitted_curves: usize,
}

/// 🌉️ Tessellates one solid (via the live kernel) into one `SemioMesh` named `object-<n>` — real positions/normals carried,
/// `uvs`/`colors` left empty (the kernel's `MeshTransfer` carries neither). A solid that fails to tessellate or tessellates to
/// zero triangles appends nothing (never a fabricated triangle).
pub(crate) fn append_solid_mesh(kernel: &mut Brep, handle: &GeometryHandle, styling: Option<&CadStyling>, deflection: f64, meshes: &mut Vec<SemioMesh>, materials: &mut Vec<SemioMaterial>) {
    let Ok(transfer) = kernel.tessellate(handle, semio_s_artifact_cad_cad_model::geometry::shape_deflection(kernel, handle, deflection)) else { return };
    if transfer.index.is_empty() || transfer.position.is_empty() {
        return;
    }
    let positions: Vec<SemioPoint3> = transfer.position.as_chunks::<3>().0.iter().map(|c| SemioPoint3 { x: c[0] as f64, y: c[1] as f64, z: c[2] as f64 }).collect();
    let normals: Vec<SemioPoint3> = transfer.normal.as_chunks::<3>().0.iter().map(|c| SemioPoint3 { x: c[0] as f64, y: c[1] as f64, z: c[2] as f64 }).collect();
    let id = format!("object-{}", meshes.len() + 1);
    let material_id = styling.and_then(|styling| surface_material(materials, styling));
    meshes.push(SemioMesh { primitives: vec![SemioPrimitive { id: format!("{id}-prim-0"), topology: SemioTopology::Triangles, positions, normals, uvs: Vec::new(), colors: Vec::new(), indices: transfer.index.clone(), material_id }], id });
}

/// 🧵️ Every solid of `solids` as one unstyled `SemioMeshSnapshot`; `None` when not a single one produced geometry.
fn semio_mesh_snapshot_from_solids(kernel: &mut Brep, solids: &[GeometryHandle], deflection: f64) -> Option<SemioMeshSnapshot> {
    let (mut meshes, mut materials) = (Vec::new(), Vec::new());
    for handle in solids {
        append_solid_mesh(kernel, handle, None, deflection, &mut meshes, &mut materials);
    }
    (!meshes.is_empty()).then(|| SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, materials, textures: Vec::new() })
}

/// 🎨️ The linear channel of an sRGB channel (IEC 61966-2-1), the space glTF's `baseColorFactor` is in.
pub fn cad_linear_channel(channel: f64) -> f64 {
    if channel <= 0.040_45 { channel / 12.92 } else { ((channel + 0.055) / 1.055).powf(2.4) }
}

/// 🧱️ The id of the material `styling` renders with in `materials`, added on first use; `None` for an unstyled solid.
fn surface_material(materials: &mut Vec<SemioMaterial>, styling: &CadStyling) -> Option<String> {
    let preset = styling.material.as_deref().and_then(cad_material);
    let color = styling.color.as_deref().or(preset.map(|material| material.color))?;
    let [r, g, b] = cad_color_channels(color)?.map(|channel| cad_linear_channel(channel) as f32);
    let id = preset.map_or_else(|| color.to_string(), |material| format!("{} {color}", material.label_en));
    if materials.iter().all(|material| material.id != id) {
        materials.push(SemioMaterial { id: id.clone(), base_color: SemioRgba { r, g, b, a: 1.0 }, metallic: preset.map_or(0.0, |material| material.metallic), roughness: preset.map_or(1.0, |material| material.roughness), ..Default::default() });
    }
    Some(id)
}

/// 🎨️ `text`, an ISO 10303-21 file, with one presentation style per solid item that has a colour: `colors` follows the file's solid items in order. A file whose solid items do not match `colors` one to one is returned unchanged.
pub fn cad_step_with_colors(text: &str, colors: &[Option<[f64; 3]>]) -> String {
    let statements: Vec<(u64, &str)> = text
        .split(';')
        .filter_map(|statement| {
            let (id, body) = statement.trim_start().strip_prefix('#')?.split_once('=')?;
            Some((id.trim().parse().ok()?, body.trim_start()))
        })
        .collect();
    let solids: Vec<u64> = statements.iter().filter(|(_, body)| ["MANIFOLD_SOLID_BREP", "BREP_WITH_VOIDS", "SHELL_BASED_SURFACE_MODEL"].iter().any(|entity| body.split('(').next().is_some_and(|head| head.trim() == *entity))).map(|(id, _)| *id).collect();
    let Some(end) = text.rfind("ENDSEC;") else { return text.to_string() };
    if solids.len() != colors.len() || colors.iter().all(Option::is_none) {
        return text.to_string();
    }
    let mut next = statements.iter().map(|(id, _)| *id).max().unwrap_or(0);
    let mut styles = String::new();
    let mut styled = Vec::new();
    for (solid, color) in solids.iter().zip(colors) {
        let Some([r, g, b]) = color else { continue };
        let [colour, fill_colour, fill, fill_area, side, usage, assignment, item] = std::array::from_fn(|offset| next + 1 + offset as u64);
        next = item;
        styles.push_str(&format!("#{colour}=COLOUR_RGB('',{r:.6},{g:.6},{b:.6});\n#{fill_colour}=FILL_AREA_STYLE_COLOUR('',#{colour});\n#{fill}=FILL_AREA_STYLE('',(#{fill_colour}));\n#{fill_area}=SURFACE_STYLE_FILL_AREA(#{fill});\n#{side}=SURFACE_SIDE_STYLE('',(#{fill_area}));\n#{usage}=SURFACE_STYLE_USAGE(.BOTH.,#{side});\n#{assignment}=PRESENTATION_STYLE_ASSIGNMENT((#{usage}));\n#{item}=STYLED_ITEM('color',(#{assignment}),#{solid});\n"));
        styled.push(format!("#{item}"));
    }
    if let Some((context, _)) = statements.iter().find(|(_, body)| body.contains("GEOMETRIC_REPRESENTATION_CONTEXT")) {
        styles.push_str(&format!("#{}=MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('',({}),#{context});\n", next + 1, styled.join(",")));
    }
    format!("{}{styles}{}", &text[..end], &text[end..])
}

/// 🧭️ Turns every position and normal of `mesh`: the CAD model is Z-up, glTF is Y-up by specification.
pub(crate) fn turned(mut mesh: SemioMeshSnapshot, turn: fn(&SemioPoint3) -> SemioPoint3) -> SemioMeshSnapshot {
    for primitive in mesh.meshes.iter_mut().flat_map(|mesh| mesh.primitives.iter_mut()) {
        for point in primitive.positions.iter_mut().chain(primitive.normals.iter_mut()) {
            *point = turn(point);
        }
    }
    mesh
}

pub(crate) fn z_up_to_y_up(point: &SemioPoint3) -> SemioPoint3 {
    SemioPoint3 { x: point.x, y: point.z, z: -point.y }
}

/// 📤️ Encodes `solids` as the CAD format `format_id` of `CAD_FORMATS`. STEP keeps exact solids and curves: it is the STEP
/// owner's AP214 writer, declaring the model's metres. Every other format carries
/// triangles within [`CAD_TESSELLATION_TOLERANCE`], written by stdio's single mesh writers; curves cannot be held there and
/// are counted in [`CadSolidExport::omitted_curves`]. `None` for an id that is not a solid export (`json` is the model
/// space document) or when nothing is left to write.
pub fn export_solids_as(kernel: &mut Brep, solids: &[GeometryHandle], format_id: &str, stem: &str) -> Option<CadSolidExport> {
    export_styled_solids_as(kernel, solids, &[], format_id, stem)
}

/// 🎨️ [`export_solids_as`] with the colour and material of each solid, kept by the formats that carry them: glTF/GLB as
/// materials, STEP as styled items. `stylings` follows `solids`; a shorter list leaves the rest unstyled. The drain of
/// [`CadSolidExportRun`], which the editor steps one turn at a time.
pub fn export_styled_solids_as(kernel: &mut Brep, solids: &[GeometryHandle], stylings: &[CadStyling], format_id: &str, stem: &str) -> Option<CadSolidExport> {
    let mut run = CadSolidExportRun::new(kernel, solids, stylings, format_id, stem)?;
    loop {
        match run.step(kernel) {
            CadExportStep::Working { .. } => {}
            CadExportStep::Complete(export) => return Some(export),
            CadExportStep::Empty => return None,
        }
    }
}
//#endregion 🌉️SolidExport

//#region 📥️FilePayloadImport
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` -- decoding a `requestFileOpen`
// payload and routing it to the matching native-geometry importer by extension is deserialization
// (rule 5), not artifact-engine compute.
/// 📦️ Decodes a `requestFileOpen` payload (a `data:` URL when `readAs: "dataUrl"` was
/// requested, otherwise a raw string) into bytes.
pub fn cad_file_bytes_from_payload(payload: &DslValue) -> Option<std::borrow::Cow<'_, [u8]>> {
    if let Some(bytes) = payload.as_bytes() {
        return Some(std::borrow::Cow::Borrowed(bytes));
    }
    let raw = payload.as_str()?;
    if raw.starts_with("data:") {
        let (_, encoded) = raw.split_once(',')?;
        base64_codec::base64_standard_decode(encoded).ok().map(std::borrow::Cow::Owned)
    } else {
        Some(std::borrow::Cow::Borrowed(raw.as_bytes()))
    }
}

/// 📦️ Borrows intrinsic UTF-8 text or decodes an explicitly encoded file payload.
pub fn cad_file_text_from_payload(payload: &DslValue) -> Option<std::borrow::Cow<'_, str>> {
    match cad_file_bytes_from_payload(payload)? {
        std::borrow::Cow::Borrowed(bytes) => std::str::from_utf8(bytes).ok().map(std::borrow::Cow::Borrowed),
        std::borrow::Cow::Owned(bytes) => String::from_utf8(bytes).ok().map(std::borrow::Cow::Owned),
    }
}

/// 🔺️ One faceted solid from a triangle mesh: the same OBJ bridge into the kernel as the OBJ leaf. A mesh without
/// triangles, or one the kernel refuses, is `None`.
pub(crate) fn mesh_object(mesh: SemioMeshSnapshot, kind: &str) -> Option<CadImportedObject> {
    if mesh.meshes.iter().all(|mesh| mesh.primitives.iter().all(|primitive| primitive.positions.is_empty())) {
        return None;
    }
    let text = String::from_utf8(semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh, SemioMeshFormat::Obj).ok()?).ok()?;
    let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let handle = kernel.import_obj(&text, AUTOMATIC_WELD).ok()?;
    let open_mesh = BODY_MESH_KINDS.contains(&kind) && !encloses_volume(&kernel, &handle);
    Some(CadImportedObject { open_mesh, ..model_element_from_mesh_handle(&mut kernel, kind, handle) })
}

/// 🧊️ The object kinds of the body mesh formats: an open mesh of one of them is imported as a surface and the import says so.
/// A drawing's faces (DXF, DWG) and the tessellations of IFC are surfaces by nature.
pub(crate) const BODY_MESH_KINDS: [&str; 5] = ["object-obj", "object-stl", "object-ply", "object-glb", "object-gltf"];

/// 🕳️ Whether the triangles read into `handle` closed up into a solid rather than an open shell.
pub(crate) fn encloses_volume(kernel: &Brep, handle: &GeometryHandle) -> bool {
    matches!(kernel.kind(handle), Ok(GeometryKind::Solid))
}

/// 📏️ How far a facet corner may leave the plane of its neighbours and still belong to the same face.
const MESH_FACE_TOLERANCE: f64 = 1e-5;

/// 🧱️ [`model_element_from_solid_handle`] of a solid read from triangles, its coplanar triangles merged into one face each: a box
/// stays a box of six faces, and everything after the import works on the faces of the shape, not on its triangulation.
pub(crate) fn model_element_from_mesh_handle(kernel: &mut Brep, kind: &str, handle: GeometryHandle) -> CadImportedObject {
    let mut own = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
    let merged = kernel.merge_coplanar_faces_sync(&handle, MESH_FACE_TOLERANCE).ok().filter(|merged| *merged != handle);
    match merged.and_then(|merged| kernel.export_shape(&merged).ok()).and_then(|shape| own.import_shape(&shape).ok()) {
        Some(alone) => model_element_from_solid_handle(&own, kind, alone),
        None => model_element_from_solid_handle(kernel, kind, handle),
    }
}

/// 🌉️ Transfers actual topology out of the importer before its local kernel is dropped.
pub(crate) fn model_element_from_solid_handle(kernel: &Brep, kind: &str, handle: GeometryHandle) -> CadImportedObject {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{ElementClass, GeometryRef, SemioModelElement};
    let geometry = semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body(kernel.representation());
    let element = SemioModelElement { id: kind.into(), class: ElementClass::Other { name: "spatial.shape.imported".into() }, placement: SemioTransform::identity(), geometry: GeometryRef::Brep { brep_id: handle.0 }, spatial_id: None, psets: Vec::new() };
    CadImportedObject { element, geometry, layer: None, skipped: 0, assumed_unit: false, open_mesh: false }
}

/// 🧊️ Actual imported topology remains owned until its composed child publishes or cancels.
pub struct CadImportedObject {
    pub element: semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelElement,
    pub geometry: SemioBrepSnapshot,
    /// 🗂️ The layer the file puts the object on, created in the document when no layer has this name.
    pub layer: Option<CadImportedLayer>,
    /// 🕳️ Parts of the file this import could not read, recorded on the file's first object.
    pub skipped: usize,
    /// 📏️ Whether the file should state its length unit and does not, recorded on the file's first object.
    pub assumed_unit: bool,
    /// 🕳️ Whether the object's mesh is not closed, so it arrives as a surface instead of a solid.
    pub open_mesh: bool,
}

impl CadImportedObject {
    /// 🏷️ Applies a pane import profile using the same class representation as an authored CAD object.
    pub fn classify(&mut self, typology: &str) {
        use semio_s_artifact_stdio_semio_model::schema::snapshot::ElementClass;
        self.element.class = ElementClass::Other { name: typology.into() };
    }
}

/// 🗂️ One layer as a foreign file names it, with its `#rrggbb` colour when the file says one.
#[derive(Clone, Debug, PartialEq)]
pub struct CadImportedLayer {
    pub name: String,
    pub color: Option<String>,
}

/// 🗂️ Routes a `requestFileOpen` payload to the matching native-geometry import by the
/// picked file's extension; returns `None` for anything else so the caller can fall back to the
/// spatial-JSON document path.
pub fn import_cad_objects_by_extension(name: &str, payload: &DslValue) -> Option<Vec<CadImportedObject>> {
    import_admission::decode_cad_import_objects(import_admission::CadImportFormat::of_name(name)?, payload).ok()
}
//#endregion 📥️FilePayloadImport

//#region 🌉️GeometryBridges
// 🐛️ Relocated from the deleted `⚙️engine/🦀️.rs` -- foreign-format(bytes/struct)-to-
// cad-document conversions are deserialization (rule 5). Kept reachable at THIS exact path
// (`crate::standards::v1::subsets::any::io::{cad_document_from_dwg, cad_document_from_mesh,
// cad_mesh_from_document}`) because two OTHER plugins import them at the artifact-level (not
// through an app-internal engine): 🎪️demonstrator/🎪️panes/📐️koordinator and 💠️lowpoly's schema.
pub fn unwrap_spatial_load_payload(raw: &DslValue) -> Option<DslValue> {
    if raw.get("modelSpace").is_some() {
        return raw.get("modelSpace").cloned();
    }
    if raw.get("model").is_some() {
        return raw.get("model").cloned();
    }
    if raw.get("raw").is_some() {
        return raw.get("raw").cloned();
    }
    Some(raw.clone())
}

/// 🌉 Real per-pane object extraction from a `spatial.modelspace`/`spatial.model` payload — the
/// SAME fixture-import machinery (`geometry_import::parse_geometry` + `objects_from_host_snapshot_model`)
/// the Concrete Forest Left quad fixture is built from (`crate::editor::cad::forest_working_scene`),
/// since both are the identical `spatial.model`-shaped wire form. A `spatial.modelspace` payload
/// wraps zero or more `{id|modelDefinitionId, model}` entries in `models[]`; a bare `spatial.model`
/// payload IS one implicit entry. Each entry that resolves to a known `CadPaneId` and carries real
/// objects gets its own real `SemioModelSnapshot` minted (`geometry_import::semio_model_snapshot_from_objects`)
/// and composed as that pane's `CadModelChild` (`crate::cad_model_child_handle`) —
/// panes with no objects, or an id this document doesn't recognize, are left `None` rather than
/// fabricating an empty child. Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3.
pub fn scene_from_spatial_payload(payload: &DslValue) -> Option<semio_s_artifact_cad_cad_model::snapshot::CadSnapshot> {
    use semio_s_artifact_cad_cad_model::{geometry::objects_from_host_snapshot_model, geometry::parse_geometry, geometry::semio_model_snapshot_from_objects};
    use semio_s_artifact_cad_cad_inferences::{cad_brep_kernel, default_document, CAD_MODEL_DEFINITION_SHAPE};
    use semio_s_artifact_cad_cad_model::{snapshot::cad_model_child_handle, snapshot::cad_pane_from_model_definition_id, snapshot::CadPaneId};
    let schema = payload.get("schema").and_then(|value| value.as_str());
    if schema != Some("spatial.modelspace") && schema != Some("spatial.model") {
        return None;
    }
    let mut document = default_document();
    let owned_models: Vec<DslValue>;
    let models: Vec<&DslValue> = if schema == Some("spatial.modelspace") {
        payload.get("models").and_then(DslValue::as_array).map(|entries| entries.iter().collect()).unwrap_or_default()
    } else {
        owned_models = vec![payload.clone()];
        owned_models.iter().collect()
    };
    for entry in models {
        let model_definition_id = entry.get("id").and_then(DslValue::as_str).or_else(|| entry.get("modelDefinitionId").and_then(DslValue::as_str)).unwrap_or(CAD_MODEL_DEFINITION_SHAPE);
        let Some(pane) = cad_pane_from_model_definition_id(model_definition_id) else {
            continue;
        };
        let model_value = entry.get("model").unwrap_or(entry);
        let Some(objects_value) = model_value.get("objects").and_then(DslValue::as_array) else {
            continue;
        };
        if objects_value.is_empty() {
            continue;
        }
        let geometry = parse_geometry(model_value.get("geometry"));
        let mut kernel = cad_brep_kernel();
        let objects = objects_from_host_snapshot_model(&mut kernel, objects_value, &geometry);
        if objects.is_empty() {
            continue;
        }
        let model = semio_model_snapshot_from_objects(&objects);
        let content_json = semio_framework_pack_json::to_json_string(&model);
        let handle = Some(cad_model_child_handle(pane, &content_json));
        match pane {
            CadPaneId::Shape => document.shape_model = handle,
            CadPaneId::Building => document.building_model = handle,
            CadPaneId::Energy => document.energy_model = handle,
            CadPaneId::StructureClassic => document.structure_classic_model = handle,
        }
    }
    Some(document)
}

pub fn cad_mesh_from_document(doc: &DslValue) -> Result<semio_plugin::MeshData, String> {
    let scene: semio_s_artifact_cad_cad_model::snapshot::CadSnapshot = semio_framework_value::FromValue::from_value(doc.clone()).map_err(|err: semio_framework_value::ValueError| err.to_string())?;
    Ok(semio_s_artifact_cad_cad_inferences::export_mesh_from_scene(&scene))
}

/// 🌉 Imports each DWG layer with triangulated faces into the live CAD kernel.
pub fn cad_working_scene_from_dwg(drawing: &semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene, String> {
    use semio_s_artifact_cad_cad_play::cad_object_from_mesh;
    use semio_s_artifact_cad_cad_inferences::{cad_brep_kernel, next_cad_id};
    use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_entities_to_mesh;
    let mut kernel = cad_brep_kernel();
    let mut objects = Vec::new();
    let mut by_layer: Vec<Vec<_>> = drawing.layers.iter().map(|_| Vec::new()).collect();
    for entity in &drawing.entities {
        if let Some(entities) = by_layer.get_mut(entity.layer) {
            entities.push(entity);
        }
    }
    for (layer, entities) in drawing.layers.iter().zip(by_layer) {
        let mesh = dwg_entities_to_mesh(entities).map_err(|error| format!("DWG layer {}: {error}", layer.name))?;
        if !mesh.indices.is_empty() {
            objects.push(cad_object_from_mesh(&mut kernel, next_cad_id("object"), layer.name.clone(), "spatial.shape.imported", &mesh));
        }
    }
    Ok(semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene { objects, ..Default::default() })
}

/// 🌉 Real per-layer DWG import: every non-empty layer becomes a real `CadObject`
/// (`cad_working_scene_from_dwg`), wrapped into a `SemioModelSnapshot` and minted as a
/// deterministic, content-addressed `shape_model` CHILD HANDLE (`cad_model_child_handle`) — the
/// same "mint the child, dispatch create-<pane>-model against the result" two-step gesture
/// `scene_from_spatial_payload` documents, done here for the ONE piece (the child's own content) a
/// pure function CAN produce. An empty drawing retains the document's canonical empty-pane
/// child; it contributes no imported object. Ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3.
pub fn cad_document_from_dwg(drawing: &semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing) -> Result<DslValue, String> {
    use semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects;
    use semio_s_artifact_cad_cad_inferences::default_document;
    use semio_s_artifact_cad_cad_model::{snapshot::cad_model_child_handle, snapshot::CadPaneId};
    let working = cad_working_scene_from_dwg(drawing)?;
    let mut document = default_document();
    if !working.objects.is_empty() {
        let model = semio_model_snapshot_from_objects(&working.objects);
        let content_json = semio_framework_pack_json::to_json_string(&model);
        document.shape_model = Some(cad_model_child_handle(CadPaneId::Shape, &content_json));
    }
    Ok(semio_framework_value::ToValue::to_value(&document))
}

/// 🌉 Converts a triangle mesh into one real `CadObject` whose solid the CAD kernel owns: the mesh is
/// bridged through stdio's `semio/mesh` → OBJ codec into the kernel, exactly like each DWG layer in
/// [`cad_working_scene_from_dwg`]. Errors name why a mesh is refused (no complete triangle list, or
/// a mesh the kernel cannot close into a solid) instead of answering an empty document.
pub fn cad_working_scene_from_mesh(mesh: &semio_plugin::MeshData) -> Result<semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene, String> {
    use semio_s_artifact_cad_cad_play::cad_object_from_mesh;
    use semio_s_artifact_cad_cad_inferences::cad_brep_kernel;
    if mesh.positions.is_empty() || !mesh.positions.len().is_multiple_of(3) || mesh.indices.is_empty() || !mesh.indices.len().is_multiple_of(3) {
        return Err("cad.mesh.invalid: the mesh carries no complete triangle list".into());
    }
    if mesh.indices.iter().any(|index| *index as usize >= mesh.positions.len() / 3) {
        return Err("cad.mesh.invalid: a triangle index points past the mesh positions".into());
    }
    let mut kernel = cad_brep_kernel();
    let object = cad_object_from_mesh(&mut kernel, "object-mesh", "mesh", "spatial.shape.imported", mesh);
    if object.solid_handle.is_none() {
        return Err("cad.mesh.unsolid: the CAD kernel could not close the mesh into a solid".into());
    }
    Ok(semio_s_artifact_cad_cad_model::snapshot::CadWorkingScene { objects: vec![object], ..Default::default() })
}

/// 🌉 Mints the document a [`semio_framework::mesh_io::MeshImporter`] result becomes: the mesh's
/// real object (see [`cad_working_scene_from_mesh`]) wrapped into a `SemioModelSnapshot` and minted
/// as the deterministic, content-addressed `shape_model` child handle, the same single gesture
/// [`cad_document_from_dwg`] performs for a drawing.
// 🌉️ Return type is `semio_framework_pack_json::Value`, not `DslValue`: this function is registered as
// `MeshDocumentImporter = fn(&MeshData) -> Result<dsl::os_pack::json::Value, String>`
// (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`), a framework-owned boundary type.
pub fn cad_document_from_mesh(mesh: &semio_plugin::MeshData) -> Result<semio_framework_pack_json::Value, String> {
    use semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects;
    use semio_s_artifact_cad_cad_inferences::default_document;
    use semio_s_artifact_cad_cad_model::snapshot::{cad_model_child_handle, CadPaneId};
    let working = cad_working_scene_from_mesh(mesh)?;
    let model = semio_model_snapshot_from_objects(&working.objects);
    let content_json = semio_framework_pack_json::to_json_string(&model);
    let mut document = default_document();
    document.shape_model = Some(cad_model_child_handle(CadPaneId::Shape, &content_json));
    Ok(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&document)))
}
//#endregion 🌉️GeometryBridges

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/🔮️third-party-readers/🦀️.rs"]
mod third_party_reader_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️dwg-import/🦀️.rs"]
mod dwg_import_tests;

#[cfg(test)]
#[path = "🧪️tests/📥️sample-files/🦀️.rs"]
mod sample_file_tests;

#[path = "🛡️import-admission/🦀️.rs"]
pub mod import_admission;

#[path = "📥️import-objects/🦀️.rs"]
pub mod import_objects;

#[path = "📤️export-run/🦀️.rs"]
pub mod export_run;
pub use export_run::{CadExportJob, CadExportStep, CadSolidExportRun};

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;


pub mod derived_construction {
    use semio_s_artifact_cad_cad_model_diff::CadDiff;
    use semio_s_artifact_cad_cad_mutations::CadMutation;
    use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CAD_PLAY_DOCUMENT_SCHEMA};
    use semio_plugin::ArtifactBuilder;
    use semio_s_artifact_cad_cad_model::CadReferenceIndex;

    //#region Builder
    fn empty_snapshot() -> CadSnapshot {
        CadSnapshot {
            schema: CAD_PLAY_DOCUMENT_SCHEMA.into(),
            id: String::new(),
            shape_model: None,
            building_model: None,
            energy_model: None,
            structure_classic_model: None,
            drawings: Vec::new(),
            breps: Vec::new(),
            references_by_model_definition_id: CadReferenceIndex::new(),
            nodes: Vec::new(),
            layers: Vec::new(),
            annotations: Vec::new(),
            construction_planes: Vec::new(),
        }
    }

    /// ✏️ Builds a `cad` snapshot.
    #[derive(Clone, Debug)]
    pub struct CadBuilderConstruction {
        snapshot: CadSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for CadBuilderConstruction {
        type Snapshot = CadSnapshot;
        type Mutation = CadMutation;
        type Diff = CadDiff;

        fn empty() -> Self {
            Self { snapshot: empty_snapshot(), diagnostics: Vec::new() }
        }

        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }

        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }

        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }

        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <CadMutation as protocol::ColdMutation<CadSnapshot>>::diff(&mutation, &self.snapshot);
            match protocol::apply_diff_cold(outcome.diff(), &self.snapshot) {
                Ok(snapshot) => self.snapshot = snapshot,
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }

        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            let snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            self.snapshot = snapshot;
            Ok(self)
        }

        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
    //#endregion Builder
}
pub use derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    /// 🔍️ The semio binary envelope a payload declares, read from the header alone without copying the body.
    fn binary_envelope(bytes: &[u8]) -> Option<store::semio_format::SemioEnvelope> {
        let magic = store::semio_format::BINARY_MAGIC;
        let token_length = u32::from_le_bytes(bytes.get(magic.len()..magic.len() + 4)?.try_into().ok()?) as usize;
        let start = magic.len() + 4;
        if bytes.get(..magic.len())? != magic {
            return None;
        }
        let token = std::str::from_utf8(bytes.get(start..start.checked_add(token_length)?)?).ok()?;
        let (identity, version) = token.rsplit_once(" v")?;
        let (artifact, component) = identity.rsplit_once('.')?;
        store::semio_format::SemioEnvelope::from_envelope_id(artifact, store::semio_format::Component::parse(component)?, version.parse().ok()?).ok()
    }

    #[derive(Clone, Debug, Default)]
    pub struct CadParts {
        pub snapshot: Option<CadSnapshot>,
    }

    pub struct CadAnalyzerAnalysis;

    impl ArtifactAnalysis for CadAnalyzerAnalysis {
        type Parts = CadParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.cad.cad", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            use semio_plugin::io::Confidence;
            use store::semio_format::{Component, SemioEnvelope};
            let id = <CadSnapshot as pack::snapshot::ArtifactDsl>::envelope_id();
            let (component, declared) = match source {
                AnalyzeSource::Text(text) => (Component::Dsl, store::semio_format::split_text_preamble(text).ok().map(|(envelope, _)| envelope)),
                AnalyzeSource::Binary(bytes) => (Component::Pack, binary_envelope(bytes)),
            };
            match declared {
                Some(envelope) if envelope.matches_identity(id, component, 1) => Confidence::High,
                Some(envelope) if SemioEnvelope::from_envelope_id(id, component, envelope.version).is_ok_and(|expected| expected == envelope) => Confidence::Medium,
                Some(_) => Confidence::Low,
                None => match source {
                    AnalyzeSource::Text(text) if text.chars().take(256).collect::<String>().contains(&format!("schema={}", semio_s_artifact_cad_cad_model::snapshot::CAD_PLAY_DOCUMENT_SCHEMA)) => Confidence::Medium,
                    _ => Confidence::Low,
                },
            }
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = CadParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec CadBuilderFacets {
        construction: CadBuilderConstruction,
        analysis: CadAnalyzerAnalysis,
        composition: CadComposerComposition,
    }
    builder: CadBuilder,
    analyzer: CadAnalyzer,
    composer: CadComposer,
);
