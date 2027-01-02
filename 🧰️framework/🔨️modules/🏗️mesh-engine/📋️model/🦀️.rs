//! 📋️ Canonical mesh values, owned channel validation and their wire projections.

pub use protocol::causal::HistoryFoldIndex;
pub use semio_framework_mesh_component_references::ComponentReferenceTable;

#[path="🧵️preview-staging/🦀️.rs"]
mod preview_staging;
pub use preview_staging::{PreviewPartCounts, PreviewPartStage};
#[path="🧵️preview-flatten/🦀️.rs"]
mod preview_flatten;
pub use preview_flatten::{PreviewChannelFlatten, PreviewNumericChannels};

#[cfg(any(test, feature = "testkit"))]
use serde::{Deserialize, Serialize};

use semio_framework_pack_json as json;

#[path="🧬️fields/🦀️.rs"]
mod fields;

#[cfg(test)]
#[path="../🧪️allocation/🦀️.rs"]
mod component_reference_custody_tests;

/// 🎨️ Attribute identities share the existing mesh value and its topology domains.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value_derive::RetireOwned, semio_framework_value_derive::RetainedClone, semio_framework_value::NativeJsonBorrow)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize), serde(rename_all = "camelCase"))]
#[value(crate = "::pack::value", rename_all = "camelCase")]
pub enum MeshAttributeDomain { Vertex, Corner, Face, Edge }

/// 🧭️ Authored channel meaning controls transforms and preview expansion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value_derive::RetireOwned, semio_framework_value_derive::RetainedClone, semio_framework_value::NativeJsonBorrow)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize), serde(rename_all = "camelCase"))]
#[value(crate = "::pack::value", rename_all = "camelCase")]
pub enum MeshAttributeSemantic { Normal, Uv, Color, Material, Custom }

/// 🧵️ New topology declares how source values combine rather than silently discarding them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value_derive::RetireOwned, semio_framework_value_derive::RetainedClone, semio_framework_value::NativeJsonBorrow)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize), serde(rename_all = "camelCase"))]
#[value(crate = "::pack::value", rename_all = "camelCase")]
pub enum MeshAttributeInterpolation { Linear, Nearest, Constant }

/// 📦️ First-party owned values permit numeric channels and structured custom metadata.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::NativeJsonBorrow)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
#[value(crate = "::pack::value")]
pub struct MeshAttribute {
    pub domain: MeshAttributeDomain,
    pub semantic: MeshAttributeSemantic,
    pub interpolation: MeshAttributeInterpolation,
    pub values: Vec<pack::value::DslValue>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub indices: Option<Vec<u32>>,
}

impl MeshAttribute {
    /// 🔎️ Resolves the owned sample for one domain element.
    pub fn value_at(&self, index: usize) -> Option<&pack::value::DslValue> {
        let sample = match &self.indices { Some(indices) => *indices.get(index)? as usize, None => index };
        self.values.get(sample)
    }
    /// 📏️ Counts domain elements independently of shared sample storage.
    pub fn domain_len(&self) -> usize { self.indices.as_ref().map_or(self.values.len(), Vec::len) }
}

/// 🖼️ Texture bytes are owned by the same mesh payload as their material references.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::NativeJsonBorrow)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
#[value(crate = "::pack::value")]
pub struct MeshTexture { pub mime: String, pub bytes: Vec<u8> }

/// 🪡️ Native surface fields indexed by persisted polygon order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value_derive::RetireOwned, semio_framework_value::NativeJsonBorrow)]
#[value(crate = "::pack::value", rename_all = "camelCase")]
pub enum PolygonSurfaceKind { SmoothFace, VertexNormal, CornerUv, SeamEdge }

/// 🎨️ One sparse smooth face, vertex normal, corner UV, or seam edge.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value_derive::RetireOwned, semio_framework_value::NativeJsonBorrow)]
#[value(crate = "::pack::value")]
pub struct PolygonSurfaceSample {
    pub kind: PolygonSurfaceKind,
    pub index: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<[f32; 3]>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub uv: Option<[f32; 2]>,
}

/// 🥽️ Canonical indexed polygon source shared by artifact edits and inference.
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue)]
#[value(crate = "::pack::value")]
pub struct PolygonMeshSource {
    pub vertices:Vec<[f32;3]>,
    pub faces:Vec<Vec<u32>>,
    #[value(default,skip_serializing_if="HistoryFoldIndex::is_empty")]
    pub attributes:HistoryFoldIndex<String,MeshAttribute>,
    #[value(default,skip_serializing_if="HistoryFoldIndex::is_empty")]
    pub materials:HistoryFoldIndex<String,pack::value::DslValue>,
    #[value(default,skip_serializing_if="HistoryFoldIndex::is_empty")]
    pub textures:HistoryFoldIndex<String,MeshTexture>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub surface: Vec<PolygonSurfaceSample>,
}

/// 🌐️ The sampling grid of a closed surface of revolution around the Y axis.
#[derive(Clone, Copy)]
pub struct ParametricMeshGrid {
    surface: ParametricSurface,
    segments: usize,
    rings: usize,
}

#[derive(Clone, Copy)]
enum ParametricSurface {
    Sphere(f32),
    Torus { major: f32, minor: f32 },
}

impl ParametricMeshGrid {
    pub fn uv_sphere(radius: f32, segments: u32, rings: u32) -> Result<Self, String> {
        if !radius.is_finite() || radius <= 0.0 || !(2..=1024).contains(&rings) {
            return Err("invalid uv sphere dimensions".into());
        }
        Self::grid(ParametricSurface::Sphere(radius), segments, rings)
    }

    pub fn torus(major: f32, minor: f32, segments: u32, rings: u32) -> Result<Self, String> {
        if !(major + minor).is_finite() || minor <= 0.0 || major <= minor || !(3..=1024).contains(&rings) {
            return Err("invalid torus dimensions".into());
        }
        Self::grid(ParametricSurface::Torus { major, minor }, segments, rings)
    }

    fn grid(surface: ParametricSurface, segments: u32, rings: u32) -> Result<Self, String> {
        if !(3..=1024).contains(&segments) || segments * rings > PARAMETRIC_FACE_LIMIT as u32 {
            return Err("invalid parametric mesh resolution".into());
        }
        Ok(Self { surface, segments: segments as usize, rings: rings as usize })
    }

    pub fn face_count(self) -> usize { self.segments * self.rings }

    pub fn vertex_count(self) -> usize {
        match self.surface {
            ParametricSurface::Sphere(_) => 2 + self.segments * (self.rings - 1),
            ParametricSurface::Torus { .. } => self.face_count(),
        }
    }

    pub fn vertex(self, index: usize) -> Option<[f32; 3]> {
        use std::f64::consts::{PI, TAU};
        if index >= self.vertex_count() { return None; }
        let (ring_radius, y, segment) = match self.surface {
            ParametricSurface::Sphere(radius) => {
                if index == 0 { return Some([0.0, radius, 0.0]); }
                if index + 1 == self.vertex_count() { return Some([0.0, -radius, 0.0]); }
                let ring = 1 + (index - 1) / self.segments;
                let phi = ring as f64 / self.rings as f64 * PI;
                (radius as f64 * phi.sin(), radius as f64 * phi.cos(), (index - 1) % self.segments)
            }
            ParametricSurface::Torus { major, minor } => {
                let phi = (index / self.segments) as f64 / self.rings as f64 * TAU;
                (major as f64 + minor as f64 * phi.cos(), minor as f64 * phi.sin(), index % self.segments)
            }
        };
        let theta = segment as f64 / self.segments as f64 * TAU;
        Some([(ring_radius * theta.cos()) as f32, y as f32, (ring_radius * theta.sin()) as f32])
    }

    pub fn face(self, index: usize) -> Option<Vec<u32>> {
        if index >= self.face_count() { return None; }
        let ring = index / self.segments;
        let segment = index % self.segments;
        let next = (segment + 1) % self.segments;
        Some(match self.surface {
            ParametricSurface::Sphere(_) => {
                let at = |r, s| (1 + (r - 1) * self.segments + s) as u32;
                if ring == 0 { vec![0, at(1, next), at(1, segment)] }
                else if ring + 1 == self.rings { vec![self.vertex_count() as u32 - 1, at(ring, segment), at(ring, next)] }
                else { vec![at(ring, segment), at(ring, next), at(ring + 1, next), at(ring + 1, segment)] }
            }
            ParametricSurface::Torus { .. } => {
                let at = |r, s| (r % self.rings * self.segments + s) as u32;
                vec![at(ring, segment), at(ring + 1, segment), at(ring + 1, next), at(ring, next)]
            }
        })
    }

    fn polygon_source(self) -> PolygonMeshSource {
        PolygonMeshSource {
            vertices: (0..self.vertex_count()).filter_map(|i| self.vertex(i)).collect(),
            faces: (0..self.face_count()).filter_map(|i| self.face(i)).collect(),
            surface: Vec::new(),
            attributes: HistoryFoldIndex::new(), materials: HistoryFoldIndex::new(), textures: HistoryFoldIndex::new(),
        }
    }
}

impl PolygonMeshSource {
    pub fn uv_sphere(radius: f32, segments: u32, rings: u32) -> Result<Self, String> {
        Ok(ParametricMeshGrid::uv_sphere(radius, segments, rings)?.polygon_source())
    }

    pub fn torus(major: f32, minor: f32, segments: u32, rings: u32) -> Result<Self, String> {
        Ok(ParametricMeshGrid::torus(major, minor, segments, rings)?.polygon_source())
    }
}

const PARAMETRIC_FACE_LIMIT:usize=100_000;

/// ✅️ Validates owned polygon channels independently of geometry evaluation.
pub fn validate_polygon_mesh_attributes(vertex_count:usize,face_count:usize,halfedge_count:usize,attributes:&HistoryFoldIndex<String,MeshAttribute>,materials:&HistoryFoldIndex<String,pack::value::DslValue>,textures:&HistoryFoldIndex<String,MeshTexture>)->Result<(),String> {
    if vertex_count>100_000 || face_count>100_000 || halfedge_count>600_000 || attributes.len()>64 {return Err("mesh declaration capacity exceeded".into());}
    validate_mesh_surface_assets(materials,textures)?;
    for (name,attribute) in attributes {validate_mesh_attribute(name,attribute,vertex_count,face_count,halfedge_count,materials)?;}
    Ok(())
}

#[path="../✅️source-validation/🦀️.rs"]
mod source_validation;
pub use source_validation::{validate_mesh_attribute,validate_mesh_surface_assets};
pub use source_validation::{mesh_name_valid,validate_mesh_attribute_sample,validate_mesh_material_field};

#[path="../🌲️canonical/🦀️.rs"]
mod canonical_tree;
pub use canonical_tree::{MeshCanonicalDecoder,MeshCanonicalIntakeSource};
//#region MeshData
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(any(test, feature = "testkit"), derive(Serialize, Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub struct MeshData {
    #[cfg_attr(any(test, feature = "testkit"), serde(default))]
    pub positions: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default))]
    pub normals: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default))]
    pub colors: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default))]
    pub indices: Vec<u32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub uvs: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub face_ids: Vec<u32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub vertex_ids: Vec<u32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub edge_positions: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub edge_ids: Vec<u32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub edge_vertex_ids: Vec<u32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub edge_uvs: Vec<f32>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub edge_is_seam: Vec<u8>,
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    pub paint_texture_base64: Option<String>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "HistoryFoldIndex::is_empty"))]
    pub attributes: HistoryFoldIndex<String,MeshAttribute>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "HistoryFoldIndex::is_empty"))]
    pub materials: HistoryFoldIndex<String,pack::value::DslValue>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "HistoryFoldIndex::is_empty"))]
    pub textures: HistoryFoldIndex<String,MeshTexture>,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "ComponentReferenceTable::is_empty"))]
    pub component_references: ComponentReferenceTable,
}

pack::value::artifact_retire_struct!(MeshData {positions,normals,colors,indices,uvs,face_ids,vertex_ids,edge_positions,edge_ids,edge_vertex_ids,edge_uvs,edge_is_seam,paint_texture_base64,attributes,materials,textures,component_references});
pack::value::artifact_retire_struct!(MeshAttribute {domain,semantic,interpolation,values,indices});
pack::value::artifact_retire_struct!(MeshTexture {mime,bytes});
pack::value::artifact_retire_struct!(PolygonMeshSource {vertices,faces,attributes,materials,textures,surface});

/// 🌱️ Projects canonical mesh members without any wire representation.
impl pack::value::ToValue for MeshData {
    fn to_value(&self)->pack::value::DslValue {
        use pack::value::{DslValue,ToValue};
        let mut fields=vec![("positions".into(),self.positions.to_value()),("normals".into(),self.normals.to_value()),("colors".into(),self.colors.to_value()),("indices".into(),self.indices.to_value())];
        macro_rules! sparse {($name:literal,$field:ident)=>{if !self.$field.is_empty(){fields.push(($name.into(),self.$field.to_value()));}};}
        sparse!("uvs",uvs);sparse!("faceIds",face_ids);sparse!("vertexIds",vertex_ids);sparse!("edgePositions",edge_positions);sparse!("edgeIds",edge_ids);sparse!("edgeVertexIds",edge_vertex_ids);sparse!("edgeUvs",edge_uvs);sparse!("edgeIsSeam",edge_is_seam);
        if let Some(texture)=&self.paint_texture_base64{fields.push(("paintTextureBase64".into(),texture.to_value()));}
        sparse!("attributes",attributes);sparse!("materials",materials);sparse!("textures",textures);sparse!("componentReferences",component_references);
        DslValue::Object(fields)
    }
}

/// 🔀️ Admits canonical mesh members and validates component references.
impl pack::value::FromValue for MeshData {
    fn from_value(value: pack::value::DslValue) -> Result<Self, pack::value::ValueError> {
        use pack::value::FromValue;
        let entries = value.into_object()?;
        let field = |key: &str| entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone());
        fn decode_vec<T: FromValue>(field: Option<pack::value::DslValue>, key: &str) -> Result<Vec<T>, pack::value::ValueError> {
            match field {
                Some(value) => Vec::<T>::from_value(value).map_err(|error| error.under(key)),
                None => Ok(Vec::new()),
            }
        }
        let mesh=MeshData {
            positions: decode_vec(field("positions"), "positions")?,
            normals: decode_vec(field("normals"), "normals")?,
            colors: decode_vec(field("colors"), "colors")?,
            indices: decode_vec(field("indices"), "indices")?,
            uvs: decode_vec(field("uvs"), "uvs")?,
            face_ids: decode_vec(field("faceIds"), "faceIds")?,
            vertex_ids: decode_vec(field("vertexIds"), "vertexIds")?,
            edge_positions: decode_vec(field("edgePositions"), "edgePositions")?,
            edge_ids: decode_vec(field("edgeIds"), "edgeIds")?,
            edge_vertex_ids: decode_vec(field("edgeVertexIds"), "edgeVertexIds")?,
            edge_uvs: decode_vec(field("edgeUvs"), "edgeUvs")?,
            edge_is_seam: decode_vec(field("edgeIsSeam"), "edgeIsSeam")?,
            attributes: field("attributes").map(HistoryFoldIndex::<String,MeshAttribute>::from_value).transpose()?.unwrap_or_default(),
            materials: field("materials").map(HistoryFoldIndex::<String,pack::value::DslValue>::from_value).transpose()?.unwrap_or_default(),
            textures: field("textures").map(HistoryFoldIndex::<String,MeshTexture>::from_value).transpose()?.unwrap_or_default(),
            component_references: field("componentReferences").map(ComponentReferenceTable::from_value).transpose()?.unwrap_or_default(),
            paint_texture_base64: match field("paintTextureBase64") {
                None | Some(pack::value::DslValue::Null) => None,
                Some(value) => Some(String::from_value(value).map_err(|error| error.under("paintTextureBase64"))?),
            },
        };
        mesh.validate_component_references().map_err(|message|pack::value::ValueError::new(pack::value::ValueRefusalKind::InvalidValue,message))?;
        Ok(mesh)
    }
}

impl MeshData {
    /// 🎯️ Validates lossless component labels against their numeric picking buffers.
    pub fn validate_component_references(&self)->Result<(),String> {
        if !self.edge_vertex_ids.is_empty() && (self.edge_positions.len() % 3 != 0 || self.edge_vertex_ids.len() != self.edge_positions.len() / 3) { return Err("edge vertex identities must match edge endpoints".into()); }
        for(domain,labels)in &self.component_references {
            let(ids,count)=match domain.as_str() {"face"=>(&self.face_ids,self.indices.len()/3),"edge"=>(&self.edge_ids,self.edge_positions.len()/6),"vertex"=>(&self.vertex_ids,self.positions.len()/3),_=>return Err("analytic component references contain an unknown domain".into())};
            if labels.len()>600_000 || labels.len()>count || ids.len()!=count || ids.iter().any(|id|*id as usize>=labels.len() && !(domain=="vertex" && *id==u32::MAX)) || labels.iter().any(|label|!mesh_name_valid(label)) {return Err("analytic component references require complete picking buffers and bounded full labels".into());}
        }
        Ok(())
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 3
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn compute_normals(&mut self) {
        self.normals = vec![0.0; self.vertex_count() * 3];
        for triangle in 0..self.triangle_count() {
            self.accumulate_triangle_normal(self.indices.as_chunks::<3>().0[triangle]);
        }
        for vertex in 0..self.vertex_count() {
            self.normalize_vertex_normal(vertex);
        }
    }

    /// 🔺️ Adds one indexed triangle's area-weighted normal to its vertex accumulators.
    pub fn accumulate_triangle_normal(&mut self, triangle: [u32; 3]) {
        let positions = self.positions.as_chunks::<3>().0;
        let [p0, p1, p2] = triangle.map(|index| positions[index as usize]);
        let e0 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e1 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let normal = [e0[1] * e1[2] - e0[2] * e1[1], e0[2] * e1[0] - e0[0] * e1[2], e0[0] * e1[1] - e0[1] * e1[0]];
        let normals = self.normals.as_chunks_mut::<3>().0;
        for index in triangle {
            let target = &mut normals[index as usize];
            target[0] += normal[0];
            target[1] += normal[1];
            target[2] += normal[2];
        }
    }

    /// 🧭️ Normalizes one accumulated vertex normal after the last incident triangle.
    pub fn normalize_vertex_normal(&mut self, vertex: usize) {
        let normal = &mut self.normals.as_chunks_mut::<3>().0[vertex];
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if length > 1e-8 {
            normal[0] /= length;
            normal[1] /= length;
            normal[2] /= length;
        }
    }

    pub fn aabb(&self) -> ([f32; 3], [f32; 3]) {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for chunk in self.positions.as_chunks::<3>().0 {
            for axis in 0..3 {
                min[axis] = min[axis].min(chunk[axis]);
                max[axis] = max[axis].max(chunk[axis]);
            }
        }
        (min, max)
    }

    pub fn merge(&mut self, other: &MeshData) {
        let base = self.vertex_count() as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.colors.extend_from_slice(&other.colors);
        self.indices.extend(other.indices.iter().map(|index| index + base));
    }
}
//#endregion MeshData

/// 🌉️ `pack::json!` leaf conversion, mirroring this type's own serde attributes exactly: keys are
/// camelCase, `positions`/`normals`/`colors`/`indices` are always emitted, and the remaining fields
/// carry `skip_serializing_if` so they appear only when non-empty/`Some`. Widening `f32` to `f64`
/// matches what `serde_json` itself does for `f32`, so the emitted numbers are unchanged.
/// Needed because the viewer/editor main-window template moved from `serde_json::json!` (which
/// reached this type through `Serialize`) to `pack::json!` (which reaches leaves through `From`).
impl From<MeshData> for json::Value {
    fn from(mesh: MeshData) -> Self {
        fn floats(values: Vec<f32>) -> json::Value {
            json::Value::Array(values.into_iter().map(|v| json::Value::from(v as f64)).collect())
        }
        fn ints(values: Vec<u32>) -> json::Value {
            json::Value::Array(values.into_iter().map(json::Value::from).collect())
        }
        fn bytes(values: Vec<u8>) -> json::Value {
            json::Value::Array(values.into_iter().map(|v| json::Value::from(u32::from(v))).collect())
        }
        let mut object = json::Object::new();
        object.insert("positions", floats(mesh.positions));
        object.insert("normals", floats(mesh.normals));
        object.insert("colors", floats(mesh.colors));
        object.insert("indices", ints(mesh.indices));
        if !mesh.uvs.is_empty() { object.insert("uvs", floats(mesh.uvs)); }
        if !mesh.face_ids.is_empty() { object.insert("faceIds", ints(mesh.face_ids)); }
        if !mesh.vertex_ids.is_empty() { object.insert("vertexIds", ints(mesh.vertex_ids)); }
        if !mesh.edge_positions.is_empty() { object.insert("edgePositions", floats(mesh.edge_positions)); }
        if !mesh.edge_ids.is_empty() { object.insert("edgeIds", ints(mesh.edge_ids)); }
        if !mesh.edge_vertex_ids.is_empty() { object.insert("edgeVertexIds", ints(mesh.edge_vertex_ids)); }
        if !mesh.edge_uvs.is_empty() { object.insert("edgeUvs", floats(mesh.edge_uvs)); }
        if !mesh.edge_is_seam.is_empty() { object.insert("edgeIsSeam", bytes(mesh.edge_is_seam)); }
        if let Some(texture) = mesh.paint_texture_base64 { object.insert("paintTextureBase64", json::Value::from(texture)); }
        use pack::value::ToValue;
        if !mesh.attributes.is_empty() { object.insert("attributes", json::from_dsl_value(&mesh.attributes.to_value())); }
        if !mesh.materials.is_empty() { object.insert("materials", json::from_dsl_value(&mesh.materials.to_value())); }
        if !mesh.textures.is_empty() { object.insert("textures", json::from_dsl_value(&mesh.textures.to_value())); }
        if !mesh.component_references.is_empty() { object.insert("componentReferences", json::from_dsl_value(&mesh.component_references.to_value())); }
        json::Value::Object(object)
    }
}
