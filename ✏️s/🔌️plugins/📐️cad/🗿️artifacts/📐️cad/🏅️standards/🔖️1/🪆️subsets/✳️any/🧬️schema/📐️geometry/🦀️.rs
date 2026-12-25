//! 📐️ Fixture geometry import — builds kernel handles from authored spatial.model geometry.
//!
//! 🧱️ Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3: `CadGeometry`/`CadObject` and
//! their topology substructs used to be PUBLIC, PERSISTED fields on `CadSnapshot` — a hand-rolled
//! B-Rep model duplicating `SemioBrepSnapshot`'s canonical topology (four independent B-Rep models
//! existed in the repo before this wave). They are now PRIVATE to this module, an EPHEMERAL
//! authoring/import intermediate — parsed fresh from `spatial.model`-shaped JSON fixture data
//! (`parse_geometry`), fed straight into the live `BrepKernel` to mint real geometry handles, and
//! never persisted or re-exposed as document state (`CadSnapshot` now composes real
//! `s.stdio.semio.model` children instead; see that schema file's own doc comment). This mirrors
//! the design corrigendum's "ephemeral working representation... dropped when the call returns"
//! rule for `EngineRep`-class types — the same class of transient bridge this module's sibling
//! (`step_text` ↔ `SemioBrepSnapshot`, in `🚪️io/🦀️.rs`) already uses for STEP.

use semio_framework_value::DslValue;
use semio_plugin::MeshData;
use semio_framework_3d_brep_engine::mesh_data_from_mesh_transfer;
use {semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle}, semio_framework_3d_brep_representation::contract::Vec3};
use std::collections::HashMap;
// 🌉️ Ticket 26/08/11/SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT W5a: the
// hand-rolled `v`/`f`-only OBJ writer this file used to feed the kernel's own `import_obj` reader
// is now stdio's real `semio/mesh` → `obj` codec (`SemioMeshToObj` + `obj::engine::encode_obj`) —
// same real mesh→OBJ encoder `⚙️engine/🦀️.rs`'s `export_solids_as` now uses, no
// reimplementation.
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioQuaternion;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{ElementClass, GeometryRef, SemioModelElement, SemioModelSnapshot, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};

//#region 🔖️EphemeralImportTypes
/// 🧱️ EPHEMERAL — never persisted, never part of `ArtifactSchema`. See module doc comment.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct CadGeometry {
    #[value(skip)]
    pub owned_meshes: HashMap<String, semio_framework_value::retirement::arc_custody::ArcLease<MeshData>>,
    #[value(skip)]
    pub owned_breps: HashMap<String, semio_framework_value::retirement::arc_custody::ArcLease<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>>,
    #[value(default)]
    pub anchors: Vec<DslValue>,
    #[value(default)]
    pub vertices: Vec<CadVertex>,
    #[value(default)]
    pub edges: Vec<CadEdge>,
    #[value(default)]
    pub wires: Vec<CadWire>,
    #[value(default)]
    pub faces: Vec<CadFace>,
    #[value(default)]
    pub shells: Vec<CadShell>,
    #[value(default)]
    pub solids: Vec<CadSolid>,
}

/// ✂️ Appends the values of the segments not drawn yet: `values` holds the same number of entries for every segment.
fn extend_new_segments<T>(into: &mut Vec<T>, values: Vec<T>, fresh: &[bool]) {
    let width = if fresh.is_empty() { 0 } else { values.len() / fresh.len() };
    if width == 0 {
        into.extend(values);
        return;
    }
    into.extend(values.into_iter().enumerate().filter(|(at, _)| fresh.get(at / width).copied().unwrap_or(true)).map(|(_, value)| value));
}

/// 🧊️ Projects a current owned topology snapshot into triangles without retaining importer handles.
pub fn mesh_from_owned_brep(snapshot: &semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot) -> Result<MeshData, String> {
    let body = semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot(snapshot).map_err(|error| format!("{error:?}"))?;
    let mut result = MeshData::default();
    let deflection = owned_brep_bounds(snapshot).map_or(DRAWN_DEFLECTION, |(low, high)| drawn_deflection((0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt(), DRAWN_DEFLECTION));
    let bounding: std::collections::HashSet<_> = body.coedges.iter().map(|(_, coedge)| coedge.edge).collect();
    let free: Vec<_> = body.edges.ids().filter(|edge| !bounding.contains(edge)).map(|edge| (edge, true)).collect();
    if !free.is_empty() {
        let wire = semio_framework_3d_brep_representation::topology::Wire { members: free, vertices: Vec::new(), closed: false };
        let transfer = semio_framework_3d_brep_tessellation::tessellate_wire(&body, &wire, deflection * 0.1).map_err(|error| format!("{error:?}"))?;
        let mesh = mesh_data_from_mesh_transfer(&transfer).map_err(|error| format!("{error:?}"))?;
        result.edge_positions = mesh.edge_positions;
        result.edge_ids = mesh.edge_ids;
        result.edge_uvs = mesh.edge_uvs;
        result.edge_is_seam = mesh.edge_is_seam;
        result.component_references = mesh.component_references;
    }
    for face in body.faces.ids() {
        let transfer = semio_framework_3d_brep_tessellation::tessellate_face(&body, face, deflection).map_err(|error| format!("{error:?}"))?;
        let mut mesh = mesh_data_from_mesh_transfer(&transfer).map_err(|error| format!("{error:?}"))?;
        let offset = (result.positions.len() / 3) as u32;
        let mut entries = std::mem::take(&mut result.component_references).into_entries();
        let mut drawn_edges = Vec::new();
        for (kind, labels) in std::mem::take(&mut mesh.component_references).into_entries() {
            let at = entries.iter().position(|(existing, _)| *existing == kind).unwrap_or_else(|| {
                entries.push((kind.clone(), Vec::new()));
                entries.len() - 1
            });
            let rows = &mut entries[at].1;
            let mut merged = Vec::with_capacity(labels.len());
            let mut fresh = Vec::with_capacity(labels.len());
            for label in labels {
                let held = rows.iter().position(|row| *row == label);
                fresh.push(held.is_none());
                let index = held.unwrap_or_else(|| {
                    rows.push(label);
                    rows.len() - 1
                });
                merged.push(u32::try_from(index).map_err(|_| "topology component count exceeds the portable u32 domain")?);
            }
            let ids = match kind.as_str() {
                "face" => &mut mesh.face_ids,
                "edge" => {
                    drawn_edges = mesh.edge_ids.iter().map(|id| fresh.get(*id as usize).copied().unwrap_or(true)).collect();
                    &mut mesh.edge_ids
                }
                _ => &mut mesh.vertex_ids,
            };
            for id in ids.iter_mut().filter(|id| **id != u32::MAX) {
                *id = merged.get(*id as usize).copied().ok_or("topology component index overflow")?;
            }
        }
        result.component_references = semio_framework_mesh_engine::ComponentReferenceTable::from_entries(entries);
        result.positions.extend(mesh.positions);
        result.normals.extend(mesh.normals);
        result.colors.extend(mesh.colors);
        result.indices.extend(mesh.indices.into_iter().map(|index| index + offset));
        result.uvs.extend(mesh.uvs);
        result.face_ids.extend(mesh.face_ids);
        result.vertex_ids.extend(mesh.vertex_ids);
        extend_new_segments(&mut result.edge_positions, mesh.edge_positions, &drawn_edges);
        extend_new_segments(&mut result.edge_uvs, mesh.edge_uvs, &drawn_edges);
        extend_new_segments(&mut result.edge_is_seam, mesh.edge_is_seam, &drawn_edges);
        extend_new_segments(&mut result.edge_ids, mesh.edge_ids, &drawn_edges);
    }
    Ok(result)
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadVertex {
    pub id: String,
    pub position: [f64; 3],
}

/// 📐️ One edge's curve. `kind` is the family (`line`/`arc`/`circle`/`ellipse`/`nurbs`); every other
/// field is that family's parameters, exactly as the TypeScript `EdgeCurve`
/// (`✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧮️preview/🌀️curve-sampling/🟦️.ts`) carries them.
///
/// 🩸️ Until ticket 26/09/17 packet W14g this struct carried ONLY `kind`, so every curved edge
/// degraded to its two boundary vertices wherever the editor tessellated one — a circle picked and
/// drew as a single chord where React's `edgeSamplePoints` draws 64 samples
/// (`📓️w2f-cad-spatial-editor-wgpu.md` §5.2).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadEdgeCurve {
    pub kind: String,
    /// ⭕️ `arc`/`circle` centre.
    #[value(default)]
    pub center: Option<[f64; 3]>,
    /// ⭕️ `circle`/`ellipse` plane normal.
    #[value(default)]
    pub normal: Option<[f64; 3]>,
    /// ⭕️ `circle` radius.
    #[value(default)]
    pub radius: Option<f64>,
    /// 🥚️ `ellipse` major axis direction and the two radii.
    #[value(default)]
    pub major_axis: Option<[f64; 3]>,
    #[value(default)]
    pub major_radius: Option<f64>,
    #[value(default)]
    pub minor_radius: Option<f64>,
    /// 📈️ `nurbs` poles (control points, or interpolation points when `through`).
    #[value(default)]
    pub poles: Vec<[f64; 3]>,
    #[value(default)]
    pub degree: Option<u32>,
    #[value(default)]
    pub through: bool,
    /// 📍️ An ALREADY-SAMPLED polyline, when the producer tessellated the curve itself. It wins over
    /// every parameter above, so an importer that has the kernel's own tessellation in hand never
    /// has to round-trip it through the parametric families.
    #[value(default)]
    pub points: Vec<[f64; 3]>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadEdge {
    pub id: String,
    pub vertex_ids: Vec<String>,
    pub curve: CadEdgeCurve,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadWire {
    pub id: String,
    pub edge_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadPlaneSurface {
    pub kind: String,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadFace {
    pub id: String,
    pub wire_ids: Vec<String>,
    pub surface: CadPlaneSurface,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadShell {
    pub id: String,
    pub face_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadSolid {
    pub id: String,
    pub shell_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadPrimitiveSlot {
    pub slot: String,
    pub primitive_id: String,
    pub kind: String,
}

/// 🧱️ EPHEMERAL import-time working object — the bridge's OUTPUT shape (id/label/typology/
/// placement/kernel handle), never persisted. A caller composing this into the document pushes it
/// into a `SemioModelSnapshot` CHILD (as a `SemioModelElement` with a `GeometryRef` naming this
/// `solid_handle`) through the composition mechanism — never back onto `CadSnapshot` directly.
///
/// 📍️ `origin` is, in the frame `orientation` turns and `scale` stretches, per body: the minimum corner of a box (and of the
/// box around exact topology, which is local to it); the base centre of a cylinder's axis, a cylinder typology without
/// topology of its own; the centre of a sphere. The asset simulator reads every scene object as a box.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadObject {
    pub id: String,
    pub label: CadObjectName,
    pub typology: String,
    #[value(default = "default_true")]
    pub visible: bool,
    #[value(default)]
    pub locked: bool,
    #[value(default)]
    pub origin: [f64; 3],
    #[value(default)]
    pub orientation: Option<[f64; 4]>,
    #[value(default)]
    pub scale: Option<[f64; 3]>,
    #[value(default, rename = "meshUrl")]
    pub mesh_url: Option<String>,
    #[value(default)]
    pub extent: Option<[f64; 3]>,
    #[value(default, rename = "solidHandle")]
    pub solid_handle: Option<String>,
    #[value(default)]
    pub primitives: Vec<CadPrimitiveSlot>,
    #[value(default, skip_serializing_if = "CadStyling::is_unset")]
    pub styling: CadStyling,
}

/// 🎨️ What an object records about its organisation and look: the layer and model-tree node it belongs to and its own colour and material, each inherited or unassigned when absent.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct CadStyling {
    pub layer: Option<String>,
    pub node: Option<String>,
    pub color: Option<String>,
    pub material: Option<String>,
}

impl CadStyling {
    /// 🈳️ Whether the object records none of the facets.
    pub fn is_unset(&self) -> bool {
        *self == Self::default()
    }

    /// 🏷️ The recorded facets under their property keys.
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [("layer", &self.layer), ("node", &self.node), ("color", &self.color), ("material", &self.material)].into_iter().filter_map(|(key, value)| Some((key, value.as_deref()?)))
    }
}

impl CadObject {
    /// 🎯️ Whether the object may be picked and dragged: itself and its layer are shown and unlocked.
    pub fn is_pickable(&self, layers: &[crate::snapshot::CadLayer]) -> bool {
        self.visible && !self.locked && !layers.iter().any(|layer| (layer.hidden || layer.locked) && self.styling.layer.as_ref() == Some(&layer.id))
    }
}

/// 👁️ `objects` as they are shown, picked and exported under `layers`: a hidden layer hides and a locked layer locks its objects, and an object without its own colour or material takes its layer's. The colour a shown object carries is its own, else its own material's, else its layer's, else the layer material's.
pub fn cad_presented_objects(objects: &[CadObject], layers: &[crate::snapshot::CadLayer]) -> Vec<CadObject> {
    let material_color = |id: Option<&String>| id.and_then(|id| crate::snapshot::cad_material(id)).map(|material| material.color.to_string());
    objects
        .iter()
        .map(|object| {
            let layer = object.styling.layer.as_ref().and_then(|id| layers.iter().find(|layer| &layer.id == id));
            let mut shown = object.clone();
            shown.styling.color = object.styling.color.clone().or_else(|| material_color(object.styling.material.as_ref())).or_else(|| layer.and_then(|layer| layer.color.clone())).or_else(|| material_color(layer.and_then(|layer| layer.material.as_ref())));
            shown.styling.material = object.styling.material.clone().or_else(|| layer.and_then(|layer| layer.material.clone()));
            shown.visible = object.visible && !layer.is_some_and(|layer| layer.hidden);
            shown.locked = object.locked || layer.is_some_and(|layer| layer.locked);
            shown
        })
        .collect()
}

/// 🏷️ A cad object's name, stored language-neutrally in the event log and resolved at display time with the viewer's locale (`object_name`, `editor::cad::terminology`): a name the user typed is `Literal` text, a name the editor generated is the stable key it came from plus its ordinal, never a word of any language.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum CadObjectName {
    Literal { text: String },
    Interaction {
        #[value(rename = "interactionId")]
        interaction_id: String,
        ordinal: u32,
        #[value(default)]
        part: Option<u32>,
    },
    Typology {
        #[value(default)]
        ordinal: Option<u32>,
    },
}

impl CadObjectName {
    pub fn literal(text: impl Into<String>) -> Self {
        Self::Literal { text: text.into() }
    }

    /// 🧩️ The `part`-th piece of a name generated for a multi-object commit (a polyline's segments); any other name is unchanged.
    pub fn with_part(&self, part: u32) -> Self {
        match self {
            Self::Interaction { interaction_id, ordinal, .. } => Self::Interaction { interaction_id: interaction_id.clone(), ordinal: *ordinal, part: Some(part) },
            other => other.clone(),
        }
    }
}

fn default_true() -> bool {
    true
}
//#endregion 🔖️EphemeralImportTypes

//#region 🔖️Parse
pub fn parse_geometry(value: Option<&DslValue>) -> CadGeometry {
    value.and_then(|entry| <CadGeometry as semio_framework_value::FromValue>::from_value(entry.clone()).ok()).unwrap_or_default()
}

fn vertex_map(geometry: &CadGeometry) -> HashMap<String, [f64; 3]> {
    geometry.vertices.iter().map(|vertex| (vertex.id.clone(), vertex.position)).collect()
}

fn edge_map(geometry: &CadGeometry) -> HashMap<String, &CadEdge> {
    geometry.edges.iter().map(|edge| (edge.id.clone(), edge)).collect()
}

fn wire_map(geometry: &CadGeometry) -> HashMap<String, &CadWire> {
    geometry.wires.iter().map(|wire| (wire.id.clone(), wire)).collect()
}

fn face_map(geometry: &CadGeometry) -> HashMap<String, &CadFace> {
    geometry.faces.iter().map(|face| (face.id.clone(), face)).collect()
}

fn shell_map(geometry: &CadGeometry) -> HashMap<String, &CadShell> {
    geometry.shells.iter().map(|shell| (shell.id.clone(), shell)).collect()
}

fn solid_map(geometry: &CadGeometry) -> HashMap<String, &CadSolid> {
    geometry.solids.iter().map(|solid| (solid.id.clone(), solid)).collect()
}
//#endregion 🔖️Parse

//#region 🔖️KernelBuild
fn to_vec3(point: [f64; 3]) -> Vec3 {
    [point[0], point[1], point[2]]
}

fn dedupe_consecutive_points(points: Vec<Vec3>) -> Vec<Vec3> {
    const EPS: f64 = 1e-9;
    let mut deduped: Vec<Vec3> = Vec::new();
    for point in points {
        if let Some(last) = deduped.last() {
            if (point[0] - last[0]).abs() < EPS && (point[1] - last[1]).abs() < EPS && (point[2] - last[2]).abs() < EPS {
                continue;
            }
        }
        deduped.push(point);
    }
    deduped
}

fn wire_vertex_chain(wire: &CadWire, edges: &HashMap<String, &CadEdge>) -> Vec<String> {
    let Some(first_edge_id) = wire.edge_ids.first() else {
        return Vec::new();
    };
    let Some(first_edge) = edges.get(first_edge_id) else {
        return Vec::new();
    };
    if first_edge.vertex_ids.len() < 2 {
        return Vec::new();
    }
    let mut start = first_edge.vertex_ids[0].clone();
    let mut end = first_edge.vertex_ids[1].clone();
    if let Some(second_edge_id) = wire.edge_ids.get(1) {
        if let Some(second_edge) = edges.get(second_edge_id) {
            if second_edge.vertex_ids.len() >= 2 {
                let shares_start = second_edge.vertex_ids[0] == start || second_edge.vertex_ids[1] == start;
                let shares_end = second_edge.vertex_ids[0] == end || second_edge.vertex_ids[1] == end;
                if shares_start && !shares_end {
                    std::mem::swap(&mut start, &mut end);
                }
            }
        }
    }
    let mut chain = vec![start];
    let mut tip = end.clone();
    chain.push(tip.clone());
    for edge_id in wire.edge_ids.iter().skip(1) {
        let Some(edge) = edges.get(edge_id) else {
            continue;
        };
        if edge.vertex_ids.len() < 2 || edge.vertex_ids[0] == edge.vertex_ids[1] {
            continue;
        }
        let (vertex_a, vertex_b) = (&edge.vertex_ids[0], &edge.vertex_ids[1]);
        if vertex_a == &tip {
            chain.push(vertex_b.clone());
            tip = vertex_b.clone();
        } else if vertex_b == &tip {
            chain.push(vertex_a.clone());
            tip = vertex_a.clone();
        }
    }
    chain
}

fn wire_points(wire: &CadWire, edges: &HashMap<String, &CadEdge>, vertices: &HashMap<String, [f64; 3]>) -> Vec<Vec3> {
    dedupe_consecutive_points(wire_vertex_chain(wire, edges).iter().filter_map(|vertex_id| vertices.get(vertex_id).map(|position| to_vec3(*position))).collect())
}

/// 🧭️ Orients the boundary by the authored plane normal before the kernel infers its plane.
fn face_boundary_points(face: &CadFace, wires: &HashMap<String, &CadWire>, edges: &HashMap<String, &CadEdge>, vertices: &HashMap<String, [f64; 3]>) -> Vec<Vec3> {
    let Some(wire) = face.wire_ids.iter().find_map(|wire_id| wires.get(wire_id)) else { return Vec::new() };
    let mut points = wire_points(wire, edges, vertices);
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let Some(&[ox, oy, oz]) = points.first() else { return points };
    let [nx, ny, nz] = face.surface.normal;
    let mut oriented_area = 0.0;
    for pair in points.windows(2) {
        let [ax, ay, az] = pair[0];
        let [bx, by, bz] = pair[1];
        let (ax, ay, az) = (ax - ox, ay - oy, az - oz);
        let (bx, by, bz) = (bx - ox, by - oy, bz - oz);
        oriented_area += nx * (ay * bz - az * by) + ny * (az * bx - ax * bz) + nz * (ax * by - ay * bx);
    }
    if oriented_area < 0.0 {
        points[1..].reverse();
    }
    points
}

pub fn import_geometry_handles(kernel: &mut Brep, geometry: &CadGeometry) -> HashMap<String, String> {
    let vertices = vertex_map(geometry);
    let edges = edge_map(geometry);
    let wires = wire_map(geometry);
    let faces = face_map(geometry);
    let shells = shell_map(geometry);
    let _solids = solid_map(geometry);
    let mut handles: HashMap<String, String> = HashMap::new();

    for wire in &geometry.wires {
        let points = wire_points(wire, &edges, &vertices);
        if points.len() < 2 {
            continue;
        }
        if let Ok(handle) = kernel.polyline_wire(&points) {
            handles.insert(wire.id.clone(), handle.0.clone());
        }
    }

    for face in &geometry.faces {
        let points = face_boundary_points(face, &wires, &edges, &vertices);
        if points.len() < 3 {
            continue;
        }
        if let Ok(handle) = kernel.planar_face_from_points(&points) {
            handles.insert(face.id.clone(), handle.0.clone());
        }
    }

    for shell in &geometry.shells {
        let face_handles: Vec<GeometryHandle> = shell.face_ids.iter().filter_map(|face_id| faces.get(face_id)).filter_map(|face| handles.get(&face.id).cloned().map(GeometryHandle)).collect();
        if face_handles.is_empty() {
            continue;
        }
        if let Ok(solid) = kernel.sew_faces(&face_handles, 0.01) {
            handles.insert(shell.id.clone(), solid.0.clone());
        }
    }

    for solid in &geometry.solids {
        let shell_handles: Vec<GeometryHandle> = solid.shell_ids.iter().filter_map(|shell_id| handles.get(shell_id).cloned().map(GeometryHandle)).collect();
        if shell_handles.len() == 1 {
            handles.insert(solid.id.clone(), shell_handles[0].0.clone());
            continue;
        }
        let face_handles: Vec<GeometryHandle> = solid.shell_ids.iter().filter_map(|shell_id| shells.get(shell_id)).flat_map(|shell| shell.face_ids.iter()).filter_map(|face_id| handles.get(face_id).cloned().map(GeometryHandle)).collect();
        if face_handles.is_empty() {
            continue;
        }
        if let Ok(built) = kernel.sew_faces(&face_handles, 0.01) {
            handles.insert(solid.id.clone(), built.0.clone());
        }
    }

    handles
}

pub fn resolve_primitive_handle(primitives: &[CadPrimitiveSlot], handles: &HashMap<String, String>) -> Option<(String, String)> {
    for primitive in primitives {
        if let Some(handle) = handles.get(&primitive.primitive_id) {
            return Some((handle.clone(), primitive.kind.clone()));
        }
    }
    None
}

/// ⚪️ Collects the world-space vertex positions reachable from a solid/shell/face/wire/edge id by
/// descending the authored topology graph (fixture vertex positions are already world-absolute).
fn primitive_vertex_positions(geometry: &CadGeometry, primitive_id: &str) -> Vec<[f64; 3]> {
    let vertices = vertex_map(geometry);
    let edges = edge_map(geometry);
    let wires = wire_map(geometry);
    let faces = face_map(geometry);
    let shells = shell_map(geometry);
    let solids = solid_map(geometry);

    let wire_ids: Vec<&String> = if let Some(solid) = solids.get(primitive_id) {
        solid.shell_ids.iter().filter_map(|shell_id| shells.get(shell_id)).flat_map(|shell| shell.face_ids.iter()).filter_map(|face_id| faces.get(face_id)).flat_map(|face| face.wire_ids.iter()).collect()
    } else if let Some(shell) = shells.get(primitive_id) {
        shell.face_ids.iter().filter_map(|face_id| faces.get(face_id)).flat_map(|face| face.wire_ids.iter()).collect()
    } else if let Some(face) = faces.get(primitive_id) {
        face.wire_ids.iter().collect()
    } else {
        Vec::new()
    };

    let edge_ids: Vec<&String> = if let Some(wire) = wires.get(primitive_id) { wire.edge_ids.iter().collect() } else { wire_ids.into_iter().filter_map(|wire_id| wires.get(wire_id)).flat_map(|wire| wire.edge_ids.iter()).collect() };

    let vertex_ids: Vec<&String> = if let Some(edge) = edges.get(primitive_id) { edge.vertex_ids.iter().collect() } else { edge_ids.into_iter().filter_map(|edge_id| edges.get(edge_id)).flat_map(|edge| edge.vertex_ids.iter()).collect() };

    vertex_ids.into_iter().filter_map(|id| vertices.get(id).copied()).collect()
}

fn extent_from_positions(positions: &[[f64; 3]]) -> Option<[f64; 3]> {
    if positions.is_empty() {
        return None;
    }
    let mut min = [f64::MAX; 3];
    let mut max = [f64::MIN; 3];
    for position in positions {
        for axis in 0..3 {
            min[axis] = min[axis].min(position[axis]);
            max[axis] = max[axis].max(position[axis]);
        }
    }
    Some([max[0] - min[0], max[1] - min[1], max[2] - min[2]])
}

/// 📏️ Derives an object's world-space bounding extent from its authored geometry, trying each
/// primitive slot in order (mirrors `resolve_primitive_handle`'s slot priority).
pub(crate) fn extent_from_host_snapshot_primitives(geometry: &CadGeometry, primitives: &[CadPrimitiveSlot]) -> Option<[f64; 3]> {
    primitives.iter().find_map(|primitive| extent_from_positions(&primitive_vertex_positions(geometry, &primitive.primitive_id)))
}

fn centroid_from_positions(positions: &[[f64; 3]]) -> Option<[f64; 3]> {
    if positions.is_empty() {
        return None;
    }
    let mut min = [f64::MAX; 3];
    let mut max = [f64::MIN; 3];
    for position in positions {
        for axis in 0..3 {
            min[axis] = min[axis].min(position[axis]);
            max[axis] = max[axis].max(position[axis]);
        }
    }
    Some([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5])
}

/// 🎯️ World-space centroid of the first primitive slot that resolves against authored geometry.
pub fn centroid_from_host_snapshot_primitives(geometry: &CadGeometry, primitives: &[CadPrimitiveSlot]) -> Option<[f64; 3]> {
    primitives.iter().find_map(|primitive| centroid_from_positions(&primitive_vertex_positions(geometry, &primitive.primitive_id)))
}

/// 🧵️ Tessellates an object through a kernel handle when that handle is still resident.
pub fn tessellate_object_mesh(kernel: &mut Brep, object: &CadObject, kind: &str) -> Option<MeshData> {
    let handle_id = object.solid_handle.as_deref()?;
    if kernel.kind(&GeometryHandle(handle_id.into())).is_err() {
        return None;
    }
    tessellate_geometry_handle(kernel, handle_id, kind)
}

/// 🧵️ Re-imports fixture geometry and tessellates the object's primitive slots.
pub fn tessellate_object_mesh_from_host_snapshot(kernel: &mut Brep, object: &CadObject, geometry: &CadGeometry) -> Option<MeshData> {
    if object.primitives.is_empty() {
        return None;
    }
    let handles = import_geometry_handles(kernel, geometry);
    let (handle_id, kind) = resolve_primitive_handle(&object.primitives, &handles)?;
    tessellate_geometry_handle(kernel, &handle_id, &kind)
}

/// 🧰️ The raw geometry imported into one kernel on the first object that needs it, shared by every object tessellated from it.
#[derive(Default)]
pub struct CadHostImport(Option<(Brep, HashMap<String, String>)>);

impl CadHostImport {
    /// 🥽️ [`tessellate_object_mesh_from_host_snapshot`] over the shared import of `geometry`.
    pub fn tessellate(&mut self, object: &CadObject, geometry: &CadGeometry) -> Option<MeshData> {
        if object.primitives.is_empty() {
            return None;
        }
        let (kernel, handles) = self.0.get_or_insert_with(|| {
            let mut kernel = Brep::new();
            let handles = import_geometry_handles(&mut kernel, geometry);
            (kernel, handles)
        });
        let (handle_id, kind) = resolve_primitive_handle(&object.primitives, handles)?;
        tessellate_geometry_handle(kernel, &handle_id, &kind)
    }
}

fn triangle_area(mesh: &MeshData, triangle_index: usize) -> f32 {
    let i0 = mesh.indices[triangle_index * 3] as usize;
    let i1 = mesh.indices[triangle_index * 3 + 1] as usize;
    let i2 = mesh.indices[triangle_index * 3 + 2] as usize;
    let p0 = [mesh.positions[i0 * 3], mesh.positions[i0 * 3 + 1], mesh.positions[i0 * 3 + 2]];
    let p1 = [mesh.positions[i1 * 3], mesh.positions[i1 * 3 + 1], mesh.positions[i1 * 3 + 2]];
    let p2 = [mesh.positions[i2 * 3], mesh.positions[i2 * 3 + 1], mesh.positions[i2 * 3 + 2]];
    let e0 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e1 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let cross = [e0[1] * e1[2] - e0[2] * e1[1], e0[2] * e1[0] - e0[0] * e1[2], e0[0] * e1[1] - e0[1] * e1[0]];
    0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
}

/// 🧹 Drops zero-area triangles left by edge-first fan tessellation (duplicate/collinear samples).
fn strip_degenerate_triangles(mesh: MeshData) -> MeshData {
    if mesh.indices.len() < 3 {
        return mesh;
    }
    let mut indices = Vec::with_capacity(mesh.indices.len());
    for triangle_index in 0..(mesh.indices.len() / 3) {
        if triangle_area(&mesh, triangle_index) > 1e-10 {
            let base = triangle_index * 3;
            indices.extend_from_slice(&mesh.indices[base..base + 3]);
        }
    }
    MeshData { indices, ..mesh }
}

/// 📏️ The coarsest a drawn mesh lies from its surface, metres.
pub const DRAWN_DEFLECTION: f64 = 0.1;

/// 📐️ The widest angle one chord of a drawn circle spans, radians.
pub const DRAWN_ANGLE: f64 = std::f64::consts::TAU / 48.0;

/// 📏️ How far the drawn mesh of a shape `size` across may lie from it, at most `coarsest`: the sag of a [`DRAWN_ANGLE`] chord
/// on the circle of a round solid that size (its radius is the diagonal of its bounds over `2√3`), so that the outline of a
/// curved solid reads round at every size.
pub fn drawn_deflection(size: f64, coarsest: f64) -> f64 {
    (size / (2.0 * 3.0_f64.sqrt()) * (1.0 - (DRAWN_ANGLE * 0.5).cos())).clamp(1e-6, coarsest)
}

/// 📏️ [`drawn_deflection`] of the kernel shape `handle`.
pub fn shape_deflection(kernel: &Brep, handle: &GeometryHandle, coarsest: f64) -> f64 {
    kernel.bounds_sync(handle).map_or(coarsest, |bounds| drawn_deflection((0..3).map(|axis| (bounds.max[axis] - bounds.min[axis]).powi(2)).sum::<f64>().sqrt(), coarsest))
}

/// 📦️ The exact axis-aligned bounds of an owned topology in its own frame.
pub fn owned_brep_bounds(snapshot: &semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot) -> Option<([f64; 3], [f64; 3])> {
    let mut kernel = Brep::new();
    let roots = kernel.merge_representation(semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot(snapshot).ok()?);
    roots.iter().filter_map(|root| kernel.bounds_sync(root).ok()).map(|bounds| (bounds.min, bounds.max)).reduce(|(low, high), (min, max)| (std::array::from_fn(|axis| low[axis].min(min[axis])), std::array::from_fn(|axis| high[axis].max(max[axis]))))
}

pub fn tessellate_geometry_handle(kernel: &mut Brep, handle_id: &str, kind: &str) -> Option<MeshData> {
    let handle = GeometryHandle(handle_id.into());
    if kind == "curve" {
        return curve_mesh_from_wire(kernel, &handle);
    }
    let deflection = shape_deflection(kernel, &handle, DRAWN_DEFLECTION);
    if let Ok(mesh) = kernel.tessellate(&handle, deflection) {
        let data = strip_degenerate_triangles(mesh_data_from_mesh_transfer(&mesh).ok()?);
        if data.indices.len() < 3 {
            return None;
        }
        return Some(data);
    }
    None
}

fn curve_mesh_from_wire(kernel: &mut Brep, wire: &GeometryHandle) -> Option<MeshData> {
    let mesh = kernel.tessellate(wire, shape_deflection(kernel, wire, DRAWN_DEFLECTION)).ok()?;
    mesh_data_from_mesh_transfer(&mesh).ok()
}

//#region 🔖️MeshImport
/// 📦️ Real `semio/mesh` snapshot for one triangle mesh (one `SemioMesh`/one `SemioPrimitive`,
/// indexed positions verbatim, no normals/uvs since `MeshData` carries indices shared across a
/// flat position pool rather than glTF-style parallel per-vertex arrays — `None` for degenerate
/// input (not a multiple of 3 indices), never a fabricated triangle).
pub fn semio_mesh_snapshot_from_mesh_data(mesh: &MeshData) -> Option<SemioMeshSnapshot> {
    if mesh.indices.is_empty() || !mesh.indices.len().is_multiple_of(3) || mesh.positions.is_empty() {
        return None;
    }
    let positions: Vec<SemioPoint3> = mesh.positions.as_chunks::<3>().0.iter().map(|c| SemioPoint3 { x: c[0] as f64, y: c[1] as f64, z: c[2] as f64 }).collect();
    Some(SemioMeshSnapshot {
        schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(),
        meshes: vec![SemioMesh {
            id: "mesh-0".into(),
            primitives: vec![SemioPrimitive { id: "mesh-0-prim-0".into(), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: mesh.indices.clone(), material_id: None }],
        }],
        materials: Vec::new(),
        textures: Vec::new(),
    })
}

/// 📦️ Serializes triangle mesh data to real OBJ text (stdio's own `semio/mesh` → `obj` codec) the
/// kernel's OBJ reader can round-trip into a solid; `None` when the mesh has no real triangles.


pub fn mesh_extent(mesh: &MeshData) -> Option<[f64; 3]> {
    if mesh.positions.is_empty() {
        return None;
    }
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for vertex in mesh.positions.as_chunks::<3>().0 {
        for axis in 0..3 {
            min[axis] = min[axis].min(vertex[axis]);
            max[axis] = max[axis].max(vertex[axis]);
        }
    }
    Some([(max[0] - min[0]) as f64, (max[1] - min[1]) as f64, (max[2] - min[2]) as f64])
}

/// 🧱️ Builds a `CadObject` from an arbitrary triangle mesh (e.g. a tessellated DWG layer) by
/// importing it into the brep kernel as a solid via the OBJ reader, so it plays through the same
/// `solidHandle`/`primitives` path fixture geometry uses. Falls back to an extent-only object
/// with no primitives (rendered via the typology bounding-box mesh fallback) when the mesh has
/// no triangles or the kernel is unable to import it.

//#endregion 🔖️MeshImport

pub fn object_label_from_id(object_id: &str) -> String {
    object_id.split('-').next_back().map_or_else(|| object_id.to_string(), str::to_string)
}

pub fn objects_from_host_snapshot_model(kernel: &mut Brep, objects_value: &[DslValue], geometry: &CadGeometry) -> Vec<CadObject> {
    let handles = import_geometry_handles(kernel, geometry);
    objects_value
        .iter()
        .filter_map(|entry| {
            let object_id = entry.get("id")?.as_str()?;
            let typology = entry.get("typology").and_then(|value| value.as_str()).unwrap_or("").to_string();
            let primitives = primitives_from_json(entry);
            let (solid_handle, _primary_kind) = resolve_primitive_handle(&primitives, &handles).map_or((None, String::new()), |(handle, kind)| (Some(handle), kind));
            let extent = extent_from_host_snapshot_primitives(geometry, &primitives);
            Some(CadObject {
                id: object_id.into(),
                label: CadObjectName::literal(object_label_from_id(object_id)),
                typology,
                visible: true,
                locked: false,
                origin: [0.0, 0.0, 0.0],
                orientation: Some([0.0, 0.0, 0.0, 1.0]),
                scale: None,
                mesh_url: None,
                extent,
                solid_handle,
                primitives,
                styling: Default::default(),
            })
        })
        .collect()
}

fn primitives_from_json(entry: &DslValue) -> Vec<CadPrimitiveSlot> {
    let Some(primitives) = entry.get("primitives") else {
        return Vec::new();
    };
    if let Some(map) = primitives.as_object() {
        return map.iter().map(|(slot, value)| CadPrimitiveSlot { slot: slot.clone(), primitive_id: value.as_str().unwrap_or_default().into(), kind: slot.clone() }).collect();
    }
    if let Some(rows) = primitives.as_array() {
        return rows
            .iter()
            .filter_map(|row| {
                let kind = row.get("kind")?.as_str()?;
                let primitive_id = row.get("id")?.as_str()?;
                let slot = row.get("slot").and_then(|value| value.as_str()).unwrap_or(kind);
                Some(CadPrimitiveSlot { slot: slot.into(), primitive_id: primitive_id.into(), kind: kind.into() })
            })
            .collect();
    }
    Vec::new()
}
//#endregion 🔖️KernelBuild

//#region 🔖️ModelBridge
/// 🏷️ The property set a cad object's authoring state rides in on its composed model element — label, visibility, lock,
/// mesh URL, extent and authored primitive slots have no `SemioModelElement` field of their own, and the child is the
/// pane's only source of truth (design §20.15), so the bridge is lossless both ways.
pub const CAD_OBJECT_PSET: &str = "cad";
/// 🧱️ One ordered primitive slot is a native logical property set.
pub const CAD_PRIMITIVE_PSET: &str = "cad.primitive";

/// 🏷️ The name properties a cad object's [`CAD_OBJECT_PSET`] carries: a typed name as `label` text, a generated name as its key and ordinals only.
fn object_name_properties(name: &CadObjectName, properties: &mut Vec<semio_s_artifact_stdio_semio_model::schema::snapshot::Property>) {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PsetValue};
    let text = |key: &str, value: &str| Property { key: key.into(), value: PsetValue::Text { value: value.into() } };
    let number = |key: &str, value: u32| Property { key: key.into(), value: PsetValue::Number { value: f64::from(value) } };
    match name {
        CadObjectName::Literal { text: literal } => properties.push(text("label", literal)),
        CadObjectName::Interaction { interaction_id, ordinal, part } => {
            properties.push(text("nameKind", "interaction")); properties.push(text("nameInteraction", interaction_id)); properties.push(number("nameOrdinal", *ordinal));
            if let Some(part) = part { properties.push(number("namePart", *part)); }
        },
        CadObjectName::Typology { ordinal } => {
            properties.push(text("nameKind", "typology"));
            if let Some(ordinal) = ordinal { properties.push(number("nameOrdinal", *ordinal)); }
        },
    }
}

/// 📏️ Quotes the exact requested heap bytes for one canonical CAD Model element.
pub fn model_element_allocation_bytes(object: &CadObject) -> Option<usize> {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PropertySet};
    let (name_count, name_bytes) = match &object.label {
        CadObjectName::Literal { text } => (1usize, "label".len().checked_add(text.len())?),
        CadObjectName::Interaction { interaction_id, part, .. } => (3 + usize::from(part.is_some()), "nameKind".len().checked_add("interaction".len())?.checked_add("nameInteraction".len())?.checked_add(interaction_id.len())?.checked_add("nameOrdinal".len())?.checked_add(if part.is_some() { "namePart".len() } else { 0 })?),
        CadObjectName::Typology { ordinal } => (1 + usize::from(ordinal.is_some()), "nameKind".len().checked_add("typology".len())?.checked_add(if ordinal.is_some() { "nameOrdinal".len() } else { 0 })?),
    };
    let count = name_count.checked_add(object.styling.entries().count())?.checked_add(4)?.checked_add(usize::from(object.mesh_url.is_some()))?.checked_add(if object.extent.is_some() { 3 } else { 0 })?;
    let mut bytes = count.checked_mul(std::mem::size_of::<Property>())?.checked_add((object.primitives.len().checked_add(1)?).checked_mul(std::mem::size_of::<PropertySet>())?)?;
    for value in [object.id.as_str(), object.typology.as_str(), "cad", "visible", "locked", "hasOrientation", "hasScale"] { bytes = bytes.checked_add(value.len())?; }
    for (key, value) in object.styling.entries() { bytes = bytes.checked_add(key.len())?.checked_add(value.len())?; }
    bytes = bytes.checked_add(name_bytes)?.checked_add(object.solid_handle.as_ref().map_or(0, String::len))?;
    if let Some(url) = &object.mesh_url { bytes = bytes.checked_add("meshUrl".len())?.checked_add(url.len())?; }
    if object.extent.is_some() { bytes = bytes.checked_add("extentX".len() + "extentY".len() + "extentZ".len())?; }
    for primitive in &object.primitives {
        bytes = bytes.checked_add(3usize.checked_mul(std::mem::size_of::<Property>())?)?.checked_add(CAD_PRIMITIVE_PSET.len())?.checked_add("slot".len() + "primitiveId".len() + "kind".len())?.checked_add(primitive.slot.len())?.checked_add(primitive.primitive_id.len())?.checked_add(primitive.kind.len())?;
    }
    Some(bytes)
}

/// 🌉️ WRITE direction: one `CadObject` → one `SemioModelElement`, exactly invertible by
/// [`cad_object_from_model_element`]. `typology` rides `ElementClass::Other{name}`, `origin`/`orientation`/`scale` the
/// placement, `solid_handle` `GeometryRef::Brep`, and every authoring field the [`CAD_OBJECT_PSET`] property set.
pub fn model_element_from_cad_object(object: &CadObject) -> SemioModelElement {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PropertySet, PsetValue};
    let [ox, oy, oz] = object.origin;
    let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let scale = object.scale.unwrap_or([1.0, 1.0, 1.0]);
    let text = |key: &str, value: &str| Property { key: key.into(), value: PsetValue::Text { value: value.into() } };
    let flag = |key: &str, value: bool| Property { key: key.into(), value: PsetValue::Boolean { value } };
    let number = |key: &str, value: f64| Property { key: key.into(), value: PsetValue::Number { value } };
    let names = match &object.label { CadObjectName::Literal { .. } => 1, CadObjectName::Interaction { part, .. } => 3 + usize::from(part.is_some()), CadObjectName::Typology { ordinal } => 1 + usize::from(ordinal.is_some()) };
    let mut properties = Vec::with_capacity(names + object.styling.entries().count() + 4 + usize::from(object.mesh_url.is_some()) + if object.extent.is_some() { 3 } else { 0 });
    object_name_properties(&object.label, &mut properties);
    properties.extend(object.styling.entries().map(|(key, value)| text(key, value)));
    properties.extend([flag("visible", object.visible), flag("locked", object.locked), flag("hasOrientation", object.orientation.is_some()), flag("hasScale", object.scale.is_some())]);
    properties.extend(object.mesh_url.as_deref().map(|url| text("meshUrl", url)));
    properties.extend(object.extent.into_iter().flat_map(|[x, y, z]| [number("extentX", x), number("extentY", y), number("extentZ", z)]));
    let mut psets = Vec::with_capacity(1 + object.primitives.len());
    psets.push(PropertySet { name: CAD_OBJECT_PSET.into(), properties });
    psets.extend(object.primitives.iter().map(|primitive| PropertySet { name: CAD_PRIMITIVE_PSET.into(), properties: vec![text("slot", &primitive.slot),text("primitiveId", &primitive.primitive_id),text("kind", &primitive.kind)] }));
    SemioModelElement {
        id: object.id.clone(),
        class: ElementClass::Other { name: object.typology.clone() },
        placement: SemioTransform {
            translation: SemioPoint3 { x: ox, y: oy, z: oz },
            rotation: SemioQuaternion { x: orientation[0], y: orientation[1], z: orientation[2], w: orientation[3] },
            scale: SemioPoint3 { x: scale[0], y: scale[1], z: scale[2] },
        },
        geometry: object.solid_handle.clone().map_or(GeometryRef::None, |brep_id| GeometryRef::Brep { brep_id }),
        spatial_id: None,
        psets,
    }
}

/// 🌉️ WRITE direction: a pane's full object list → a `SemioModelSnapshot` ready to become a
/// composed child's content (see `store::os_store::artifact_child::ArtifactChild`/`crate::cad_model_child_handle`).
pub fn semio_model_snapshot_from_objects(objects: &[CadObject]) -> SemioModelSnapshot {
    SemioModelSnapshot { schema: STDIO_SEMIOMODEL_DOCUMENT_SCHEMA.into(), spatial: Vec::new(), elements: objects.iter().map(model_element_from_cad_object).collect(), relations: Vec::new() }
}

/// 🏷️ Borrows the slot, primitive identity and kind from each complete authored primitive property set.
pub fn authored_cad_primitive_slots(element: &SemioModelElement) -> impl Iterator<Item = (&str, &str, &str)> {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::PsetValue;
    element.psets.iter().filter(|set| set.name == CAD_PRIMITIVE_PSET).filter_map(|set| {
        let field = |key| set.properties.iter().find(|property| property.key == key).and_then(|property| match &property.value {
            PsetValue::Text { value } => Some(value.as_str()),
            _ => None,
        });
        Some((field("slot")?, field("primitiveId")?, field("kind")?))
    })
}

/// 🌉️ READ direction: the inverse of `model_element_from_cad_object`. An element without the [`CAD_OBJECT_PSET`] (one
/// an IFC import or another editor wrote) reads computed authoring state — its id's last segment as label, visible,
/// unlocked, one solid slot per brep — never a fabricated echo. A placement a relative child leaf turned or scaled
/// reads as set even when the object recorded none.
pub fn cad_object_from_model_element(element: &SemioModelElement) -> CadObject {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::PsetValue;
    let typology = match &element.class {
        ElementClass::Other { name } => name.clone(),
        ElementClass::Wall => "building.building.wall".into(),
        ElementClass::Slab => "building.building.slab".into(),
        ElementClass::Column => "building.building.column".into(),
        ElementClass::Beam => "building.building.beam".into(),
        ElementClass::Door => "building.building.door".into(),
        ElementClass::Window => "building.building.window".into(),
        ElementClass::Roof => "energy.energy.roof".into(),
        ElementClass::Stair => "building.building.stair".into(),
        ElementClass::Furniture => "building.building.furniture".into(),
    };
    let solid_handle = match &element.geometry {
        GeometryRef::Brep { brep_id } => Some(brep_id.clone()),
        GeometryRef::Mesh { mesh_id } => Some(mesh_id.clone()),
        GeometryRef::None => None,
    };
    let authored = element.psets.iter().find(|set| set.name == CAD_OBJECT_PSET).map_or(&[][..], |set| set.properties.as_slice());
    let value = |key: &str| authored.iter().find(|property| property.key == key).map(|property| &property.value);
    let text = |key: &str| match value(key) {
        Some(PsetValue::Text { value }) => Some(value.clone()),
        _ => None,
    };
    let flag = |key: &str| match value(key) {
        Some(PsetValue::Boolean { value }) => Some(*value),
        _ => None,
    };
    let number = |key: &str| match value(key) {
        Some(PsetValue::Number { value }) => Some(*value),
        _ => None,
    };
    let t = &element.placement;
    let rotation = [t.rotation.x, t.rotation.y, t.rotation.z, t.rotation.w];
    let scale = [t.scale.x, t.scale.y, t.scale.z];
    let mut primitives: Vec<CadPrimitiveSlot> = authored_cad_primitive_slots(element)
        .map(|(slot, primitive_id, kind)| CadPrimitiveSlot { slot: slot.into(), primitive_id: primitive_id.into(), kind: kind.into() })
        .collect();
    if primitives.is_empty() { primitives = solid_handle.clone().map(|primitive_id| vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id, kind: "solid".into() }]).unwrap_or_default(); }
    CadObject {
        id: element.id.clone(),
        label: match text("nameKind").as_deref() {
            Some("interaction") => match (text("nameInteraction"), number("nameOrdinal")) {
                (Some(interaction_id), Some(ordinal)) => CadObjectName::Interaction { interaction_id, ordinal: ordinal as u32, part: number("namePart").map(|part| part as u32) },
                _ => CadObjectName::literal(object_label_from_id(&element.id)),
            },
            Some("typology") => CadObjectName::Typology { ordinal: number("nameOrdinal").map(|ordinal| ordinal as u32) },
            _ => CadObjectName::literal(text("label").unwrap_or_else(|| object_label_from_id(&element.id))),
        },
        typology,
        visible: flag("visible").unwrap_or(true),
        locked: flag("locked").unwrap_or(false),
        origin: [t.translation.x, t.translation.y, t.translation.z],
        orientation: (flag("hasOrientation").unwrap_or(true) || rotation != [0.0, 0.0, 0.0, 1.0]).then_some(rotation),
        scale: (flag("hasScale").unwrap_or(true) || scale != [1.0, 1.0, 1.0]).then_some(scale),
        mesh_url: text("meshUrl"),
        extent: number("extentX").zip(number("extentY")).zip(number("extentZ")).map(|((x, y), z)| [x, y, z]),
        solid_handle,
        primitives,
        styling: CadStyling { layer: text("layer"), node: text("node"), color: text("color"), material: text("material") },
    }
}

/// 🌉️ READ direction: every element in a resolved `SemioModelSnapshot` child → this pane's
/// `CadObject` list — what `crate::CadComposedPanes::compose` calls per pane.
pub fn objects_from_model_snapshot(model: &SemioModelSnapshot) -> Vec<CadObject> {
    model.elements.iter().map(cad_object_from_model_element).collect()
}
//#endregion 🔖️ModelBridge

//#region 🔖️CrossArtifactFixtures
//#endregion 🔖️CrossArtifactFixtures



#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
pub mod tests;
