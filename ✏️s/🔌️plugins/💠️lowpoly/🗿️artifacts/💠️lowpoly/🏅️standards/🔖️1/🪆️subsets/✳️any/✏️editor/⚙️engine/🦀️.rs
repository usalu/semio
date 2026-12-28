//! ⚙️ Lowpoly play app engine — the mutable mesh-editing compute session (`LowpolyDocument`)
//! wrapping `kernel_3d_mesh`, plus the mesh media-export leaf that depends on it. A short-lived,
//! freshly-constructed compute session (never a persisted field on the app itself — see the
//! `TransformSession`/`mesh_edit` call sites in `🖌️session/🦀️.rs`), so it lives here in the
//! app's own `⚙️engine` slot rather than the artifact (ticket
//! 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): an artifact is schema + io, never an engine.
//! Relocated verbatim from the deleted `🗿️artifacts/💠️lowpoly/…/⚙️engine/🦀️.rs`.


use semio_framework_3d::mesh::{MeshModelingOps};
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolyPaintLayer, snapshot::LowpolySelection, snapshot::LowpolySnapshot, snapshot::new_object_id};
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, Vec3, VertexId};
use semio_plugin::MeshData;
use std::sync::Arc;

#[path = "🗃️cache/🦀️.rs"]
mod cache;
pub use cache::*;

#[path = "⚠️errors/🦀️.rs"]
mod errors;
pub use errors::LowpolyCoreError;

/// 🧲️ Resolves the selected component IDs against one borrowed mesh, preserving first encounter order.
pub fn mesh_selection_vertex_ids(mesh: &HalfedgeMesh, selection: &LowpolySelection) -> Result<Vec<VertexId>, LowpolyCoreError> {
    let ids = &selection.ids;
    if selection.mode == "vertex" {
        return Ok(ids.iter().copied().map(VertexId).collect());
    }
    let mut vertices = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |vertex: VertexId| {
        if seen.insert(vertex.0) {
            vertices.push(vertex);
        }
    };
    match selection.mode.as_str() {
        "face" => {
            for &id in ids {
                for vertex in mesh.face_vertex_ids(FaceId(id))? {
                    push(vertex);
                }
            }
        }
        "edge" => {
            for &id in ids {
                let (start, end) = mesh.edge_endpoints(EdgeId(id))?;
                push(start);
                push(end);
            }
        }
        _ => {}
    }
    Ok(vertices)
}

//#region 🔖️ComputeSession
/// 🛠️ Mutable compute session built from a projection clone plus ephemeral editing context
/// (active object + selection). Its kernel meshes come from the render cache ([`cached_mesh`]) and are copied only when an
/// edit reaches them. The program runs a mesh/paint edit against it, then reads the mutated mesh state and pixels back
/// out to construct the typed operation it emits. Never the source of truth.
pub struct LowpolyDocument {
    snapshot: LowpolySnapshot,
    active_object_id: String,
    selection: LowpolySelection,
    meshes: Vec<Arc<HalfedgeMesh>>,
    /// ✏️ Which `meshes` slots an edit reached through `active_mesh_mut` since the last
    /// `reload_meshes`/`sync_meshes_to_snapshot` — the only ones `sync_meshes_to_snapshot` re-encodes.
    /// Re-encoding every object's JSON on every edit cost `addPrimitive` 11.6 ms on the concrete-forest
    /// document in a debug build (the 8 ms interactive-step law), for objects the edit never touched.
    dirty: Vec<bool>,
    id_seed: String,
}

fn prepare_paint_mesh(mesh: &mut HalfedgeMesh) -> Result<(), LowpolyCoreError> {
    Ok(mesh.unwrap_uv()?)
}

impl LowpolyDocument {
    pub fn new(snapshot: LowpolySnapshot) -> Result<Self, LowpolyCoreError> {
        let active_object_id = snapshot.objects.first().map(|object| object.id.clone()).unwrap_or_default();
        Self::with_context(snapshot, active_object_id, LowpolySelection::default())
    }

    pub fn with_context(snapshot: LowpolySnapshot, active_object_id: String, selection: LowpolySelection) -> Result<Self, LowpolyCoreError> {
        let mut doc = Self { snapshot, active_object_id, selection, meshes: Vec::new(), dirty: Vec::new(), id_seed: String::new() };
        doc.reload_meshes()?;
        for layer in doc.snapshot.objects.iter().flat_map(|object| &object.paint_layers) {
            layer.validate_pixels()?;
        }
        Ok(doc)
    }

    /// 👁️ A read session for renders: the cached meshes of `snapshot` over object rows without mesh state, source text
    /// or paint pixels, so a pointer or camera move copies no geometry.
    pub fn view(snapshot: &LowpolySnapshot, active_object_id: String, selection: LowpolySelection) -> Result<Self, LowpolyCoreError> {
        let mut meshes = Vec::with_capacity(snapshot.objects.len());
        for object in &snapshot.objects {
            meshes.push(Arc::clone(&cached_mesh(object)?.halfedge));
        }
        let objects = snapshot.objects.iter().map(|object| LowpolyObject { id: object.id.clone(), name: object.name.clone(), transform: object.transform.clone(), smooth_shading: object.smooth_shading, mesh: object.mesh.clone(), paint_layers: Vec::new(), texture_size: object.texture_size, mesh_content: String::new(), mesh_state: None }).collect();
        let dirty = vec![false; meshes.len()];
        Ok(Self { snapshot: LowpolySnapshot { schema: snapshot.schema.clone(), objects, groups: snapshot.groups.clone() }, active_object_id, selection, meshes, dirty, id_seed: String::new() })
    }

    /// 🪪️ The authoring seed new object ids are minted from ([`new_object_id`]).
    pub fn set_id_seed(&mut self, seed: &str) {
        self.id_seed = seed.into();
    }

    pub fn snapshot(&self) -> &LowpolySnapshot {
        &self.snapshot
    }

    pub fn snapshot_mut(&mut self) -> &mut LowpolySnapshot {
        &mut self.snapshot
    }

    pub fn active_object_id(&self) -> &str {
        &self.active_object_id
    }

    pub fn selection(&self) -> &LowpolySelection {
        &self.selection
    }

    /// 🎯️ Refuses a component selection that names a vertex, edge or face the active mesh no longer has, as happens after
    /// an undo or another user's edit.
    pub fn check_selection(&self) -> Result<(), LowpolyCoreError> {
        let mesh = self.active_mesh()?;
        let count = match self.selection.mode.as_str() {
            "vertex" => mesh.vertex_count(),
            "edge" => mesh.halfedge_count(),
            "face" => mesh.face_count(),
            _ => return Ok(()),
        };
        match self.selection.ids.iter().find(|id| **id as usize >= count) {
            Some(id) => Err(LowpolyCoreError::SelectionStale(*id)),
            None => Ok(()),
        }
    }

    pub fn ensure_all_paint_buffers(&mut self) -> Result<(),LowpolyCoreError> {
        for object in &self.snapshot.objects { for layer in &object.paint_layers { layer.validate_pixels()?; } }
        for object in &mut self.snapshot.objects {
            let bytes = object.texture_side() * object.texture_side() * 4;
            if object.paint_layers.is_empty() {
                object.paint_layers.push(LowpolyPaintLayer::new("Base"));
            }
            for layer in &mut object.paint_layers {
                if layer.pixels.is_empty() {
                    layer.pixels = vec![0u8; bytes];
                }
            }
        }
        Ok(())
    }

    pub fn layer_pixels(&self, object_id: &str, layer_index: usize) -> Result<&[u8], LowpolyCoreError> {
        semio_s_artifact_lowpoly_lowpoly_model::layer_pixels_at(&self.snapshot, object_id, layer_index).ok_or(LowpolyCoreError::LayerIndexOutOfRange)
    }

    pub fn layer_pixels_mut(&mut self, object_id: &str, layer_index: usize) -> Result<&mut Vec<u8>, LowpolyCoreError> {
        self.ensure_paint_layer(object_id, layer_index)?;
        semio_s_artifact_lowpoly_lowpoly_model::object_mut(&mut self.snapshot, object_id).and_then(|object| object.paint_layers.get_mut(layer_index)).map(|layer| &mut layer.pixels).ok_or(LowpolyCoreError::LayerIndexOutOfRange)
    }

    /// 🕸️ Load actual topology from the persisted managed owner; source text remains independent.
    pub fn reload_meshes(&mut self) -> Result<(), LowpolyCoreError> {
        self.meshes.clear();
        self.dirty.clear();
        for object in &self.snapshot.objects {
            self.meshes.push(Arc::clone(&cached_mesh(object)?.halfedge));
            self.dirty.push(false);
        }
        Ok(())
    }

    /// 🕸️ Publish edited typed state and its managed identity without rewriting literal source text.
    pub fn sync_meshes_to_snapshot(&mut self) -> Result<(), LowpolyCoreError> {
        for ((object, mesh), dirty) in self.snapshot.objects.iter_mut().zip(self.meshes.iter()).zip(self.dirty.iter_mut()) {
            if !*dirty {
                continue;
            }
            let state=semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState::from_mesh(HalfedgeMesh::clone(mesh));
            object.mesh=Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&object.id,&state));
            object.mesh_state=Some(state);
            *dirty = false;
        }
        Ok(())
    }

    pub fn active_index(&self) -> Option<usize> {
        self.snapshot.objects.iter().position(|o| o.id == self.active_object_id)
    }

    pub fn active_mesh_mut(&mut self) -> Result<&mut HalfedgeMesh, LowpolyCoreError> {
        let idx = self.active_index().ok_or(LowpolyCoreError::NoActiveObject)?;
        if let Some(dirty) = self.dirty.get_mut(idx) {
            *dirty = true;
        }
        self.meshes.get_mut(idx).map(Arc::make_mut).ok_or(LowpolyCoreError::MeshMissing)
    }

    pub fn active_mesh(&self) -> Result<&HalfedgeMesh, LowpolyCoreError> {
        let idx = self.active_index().ok_or(LowpolyCoreError::NoActiveObject)?;
        self.meshes.get(idx).map(Arc::as_ref).ok_or(LowpolyCoreError::MeshMissing)
    }

    pub fn mesh_at(&self, index: usize) -> Option<&HalfedgeMesh> {
        self.meshes.get(index).map(Arc::as_ref)
    }

    pub fn object_index(&self, object_id: &str) -> Result<usize, LowpolyCoreError> {
        self.snapshot.objects.iter().position(|o| o.id == object_id).ok_or(LowpolyCoreError::ObjectNotFound)
    }

    pub fn selected_face_ids(&self) -> Vec<FaceId> {
        if self.selection.mode != "face" {
            return Vec::new();
        }
        self.selection.ids.iter().map(|&id| FaceId(id)).collect()
    }

    pub fn selected_vertex_ids(&self) -> Vec<VertexId> {
        if self.selection.mode != "vertex" {
            return Vec::new();
        }
        self.selection.ids.iter().map(|&id| VertexId(id)).collect()
    }

    pub fn selected_edge_ids(&self) -> Vec<EdgeId> {
        if self.selection.mode != "edge" {
            return Vec::new();
        }
        self.selection.ids.iter().map(|&id| EdgeId(id)).collect()
    }

    pub fn normalize_selection_mode(mode: &str) -> String {
        if mode == "object" {
            "mesh".into()
        } else {
            mode.into()
        }
    }

    pub fn apply_selection(&mut self, mode: &str, ids: Vec<u32>) {
        self.selection.mode = Self::normalize_selection_mode(mode);
        self.selection.ids = ids;
    }

    pub fn selection_vertex_ids(&self) -> Result<Vec<VertexId>, LowpolyCoreError> {
        mesh_selection_vertex_ids(self.active_mesh()?, &self.selection)
    }

    pub fn selection_transform_pivot(&self) -> Result<Vec3, LowpolyCoreError> {
        let mesh = self.active_mesh()?;
        if self.selection.mode == "mesh" {
            let count = mesh.vertex_count();
            if count == 0 {
                return Ok(Vec3::new(0.0, 0.0, 0.0));
            }
            let mut sum = Vec3::new(0.0, 0.0, 0.0);
            for index in 0..count {
                sum = sum.add(mesh.vertex_position(VertexId(index as u32))?);
            }
            return Ok(sum.scale(1.0 / count as f32));
        }
        let verts = self.selection_vertex_ids()?;
        if verts.is_empty() {
            return Ok(Vec3::new(0.0, 0.0, 0.0));
        }
        let mut sum = Vec3::new(0.0, 0.0, 0.0);
        for vid in &verts {
            sum = sum.add(mesh.vertex_position(*vid)?);
        }
        Ok(sum.scale(1.0 / verts.len() as f32))
    }

    /// ➕️ Appends a primitive object, making it active, and returns its new id.
    pub fn add_primitive(&mut self, kind: &str) -> Result<String, LowpolyCoreError> {
        let mut mesh = match kind {
            "box" => HalfedgeMesh::box_prim(1.0, 1.0, 1.0),
            "plane" => HalfedgeMesh::plane_prim(2.0, 2.0),
            "cylinder" => HalfedgeMesh::cylinder_prim(0.5, 1.0, 12),
            "cone" => HalfedgeMesh::cone_prim(0.5, 1.0, 12),
            "ico_sphere" => HalfedgeMesh::ico_sphere_prim(0.5, 1),
            _ => return Err(LowpolyCoreError::UnknownPrimitive(kind.to_string())),
        }?;
        prepare_paint_mesh(&mut mesh)?;
        let id = new_object_id(&self.id_seed, &self.snapshot);
        let state=semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState::from_mesh(mesh.clone());
        let mesh_handle=semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&id,&state);
        self.snapshot.objects.push(LowpolyObject { texture_size: None, mesh_state:Some(state), id: id.clone(), name: kind.into(), transform: Default::default(), smooth_shading: false, mesh: Some(mesh_handle), paint_layers: vec![LowpolyPaintLayer::new("Base")], mesh_content:String::new() });
        self.meshes.push(Arc::new(mesh));
        self.dirty.push(false);
        self.active_object_id = id.clone();
        Ok(id)
    }

    pub fn ensure_paint_layer(&mut self, object_id: &str, layer_index: usize) -> Result<(), LowpolyCoreError> {
        let idx = self.object_index(object_id)?;
        for layer in &self.snapshot.objects[idx].paint_layers { layer.validate_pixels()?; }
        if self.snapshot.objects[idx].paint_layers.is_empty() && layer_index>0 { return Err(LowpolyCoreError::LayerIndexOutOfRange); }
        if self.snapshot.objects[idx].paint_layers.is_empty() {
            self.snapshot.objects[idx].paint_layers.push(LowpolyPaintLayer::new("Base"));
        }
        let bytes = self.snapshot.objects[idx].texture_side() * self.snapshot.objects[idx].texture_side() * 4;
        let Some(layer) = self.snapshot.objects[idx].paint_layers.get_mut(layer_index) else {
            return Err(LowpolyCoreError::LayerIndexOutOfRange);
        };
        if layer.pixels.is_empty() {
            layer.pixels = vec![0u8; bytes];
        }
        Ok(())
    }

    /// 🌉️ Returns `semio_framework_value::DslValue` directly — every call site (the peer-owned
    /// `mesh_data_from_transfer` in `🧬️schema/🦀️.rs`, the UV window, and the model window's
    /// tessellation export) only ever reads keys off it through `semio_framework_value::FromValue`/`.get(...)`, so the
    /// old `serde_json::Value` bridge at the end of this fn was pure overhead, not a real boundary.
    pub fn tessellate_transfer_json(mesh: &HalfedgeMesh) -> Result<semio_framework_value::DslValue, LowpolyCoreError> {
        let transfer = mesh.tessellate()?;
        Ok(semio_framework_value::DslValue::object([
            ("positions".to_string(), semio_framework_value::ToValue::to_value(&transfer.positions)),
            ("normals".to_string(), semio_framework_value::ToValue::to_value(&transfer.normals)),
            ("indices".to_string(), semio_framework_value::ToValue::to_value(&transfer.indices)),
            ("edgePositions".to_string(), semio_framework_value::ToValue::to_value(&transfer.edge_positions)),
            ("faceIds".to_string(), semio_framework_value::ToValue::to_value(&transfer.face_ids)),
            ("vertexIds".to_string(), semio_framework_value::ToValue::to_value(&transfer.vertex_ids)),
            ("edgeIds".to_string(), semio_framework_value::ToValue::to_value(&transfer.edge_ids)),
            ("edgeUvs".to_string(), semio_framework_value::ToValue::to_value(&transfer.edge_uvs)),
            ("edgeIsSeam".to_string(), semio_framework_value::ToValue::to_value(&transfer.edge_is_seam)),
            ("uvs".to_string(), semio_framework_value::ToValue::to_value(&transfer.uvs)),
        ]))
    }

    pub fn tessellate_all_json(&self) -> Result<String, LowpolyCoreError> {
        let active = self.active_object_id.clone();
        let mut items: Vec<semio_framework_value::DslValue> = Vec::new();
        for (idx, object) in self.snapshot.objects.iter().enumerate() {
            let mesh = self.meshes.get(idx).ok_or(LowpolyCoreError::MeshMissing)?;
            let tessellation: semio_framework_value::DslValue = Self::tessellate_transfer_json(mesh)?;
            items.push(semio_framework_value::DslValue::object([
                ("id".to_string(), semio_framework_value::DslValue::String(object.id.clone())),
                ("index".to_string(), semio_framework_value::DslValue::uint(idx as u64)),
                ("name".to_string(), semio_framework_value::DslValue::String(object.name.clone())),
                (
                    "transform".to_string(),
                    semio_framework_value::DslValue::object([
                        ("position".to_string(), semio_framework_value::ToValue::to_value(&object.transform.position)),
                        ("rotation".to_string(), semio_framework_value::ToValue::to_value(&object.transform.rotation)),
                        ("scale".to_string(), semio_framework_value::ToValue::to_value(&object.transform.scale)),
                    ]),
                ),
                ("smoothShading".to_string(), semio_framework_value::DslValue::Bool(object.smooth_shading)),
                ("active".to_string(), semio_framework_value::DslValue::Bool(object.id == active)),
                ("tessellation".to_string(), tessellation),
            ]));
        }
        Ok(semio_framework_pack_json::to_json_string(&items))
    }

    pub fn composite_layers(&self, object_id: &str) -> Result<Vec<u8>, LowpolyCoreError> {
        let idx = self.object_index(object_id)?;
        Ok(semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&self.snapshot.objects[idx].paint_layers, self.snapshot.objects[idx].texture_side())?)
    }

    /// 🖌️ Stamps a soft brush (or eraser) into a layer's pixel buffer in place.
    #[allow(clippy::too_many_arguments, reason = "1:1 forwarder for stamp_brush's own justified 8 args plus object_id/layer_index; a params struct would only move the same fields around for this single call site")]
    pub fn paint_stroke(&mut self, object_id: &str, layer_index: usize, u: f32, v: f32, radius: f32, color: [u8; 4], hardness: f32, opacity: f32, eraser: bool) -> Result<(), LowpolyCoreError> {
        let layer_pixels = self.layer_pixels_mut(object_id, layer_index)?;
        semio_s_artifact_lowpoly_lowpoly_model::stamp_brush(layer_pixels, u, v, radius, color, hardness, opacity, eraser)?;
        Ok(())
    }

    pub fn fill_bucket(&mut self, object_id: &str, layer_index: usize, u: f32, v: f32, color: [u8; 4]) -> Result<(), LowpolyCoreError> {
        let layer_pixels = self.layer_pixels_mut(object_id, layer_index)?;
        semio_s_artifact_lowpoly_lowpoly_model::flood_fill(layer_pixels, u, v, color)?;
        Ok(())
    }

    pub fn sample_pixel(&self, object_id: &str, u: f32, v: f32) -> Result<[u8; 4], LowpolyCoreError> {
        let composite = self.composite_layers(object_id)?;
        Ok(semio_s_artifact_lowpoly_lowpoly_model::sample_pixel_from(&composite, u, v)?)
    }
}
//#endregion 🔖️ComputeSession

//#region 🔖️MediaExport
/// 🔺️ The first object's render buffers for media export, from the render cache; a mesh that cannot be built or
/// tessellated is an error, never an empty export. See [`cached_mesh`].
pub fn lowpoly_mesh_from_document(snapshot: &LowpolySnapshot) -> Result<MeshData, LowpolyCoreError> {
    let object = snapshot.objects.first().ok_or(LowpolyCoreError::NoActiveObject)?;
    Ok(MeshData::clone(&*cached_mesh(object)?.data()?))
}
//#endregion 🔖️MediaExport

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
