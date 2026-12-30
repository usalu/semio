//! 🧱️ Everything of a drawing that no camera changes, owned by itself so that the next export of the same asset can reuse it.

use std::collections::BTreeMap;

use infinite_world::world::World3dMeshAsset;
use ui_scene::math::{Mesh3dField, Mesh3dLease, Mesh3dPageCursor, SceneTextureSampler3d, SceneTextureWrap3d};

use semio_renderer_projected_linework::{
    brep::{decode_payload, Edge},
    intersections::{IntersectionStep, Intersections},
    section::{Body, Frame as PlaneFrame, Plane, SectionCut},
    texture_mean::{TextureMean, TextureReduction, TextureWrap},
    topology::{MeshTopology, MeshTopologyBuilder},
    union::Area,
};

use super::paint::Surface;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️lanes.rs"]
mod lanes;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🔺️triangles.rs"]
pub(super) mod triangles;

/// 🧩️ One primitive range: its material, source layer and node instance.
#[derive(Clone, Copy)]
pub(super) struct Primitive {
    pub surface: Surface,
    pub layer: u16,
    pub node: u16,
    pub source: Option<u16>,
    pub opacity: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Triangle {
    pub points: [[f32; 3]; 3],
    pub tint: [f32; 4],
    pub primitive: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Crossing {
    pub points: [[f64; 3]; 2],
    pub triangles: [u32; 2],
}

/// 🪢️ The welded surface of one node instance; its faces start at `first` in the model.
pub(super) struct Part {
    pub first: usize,
    pub topology: MeshTopology,
}

/// 🧭️ Geometry under one rotation and scale of the subject, with the welded topology of each node instance and the surface intersections.
pub(super) struct Frame {
    /// 📦️ Exact vertex bounds under the linear part of the pose.
    pub(super) bounds: Option<([f64; 3], [f64; 3])>,
    key: [u64; 9],
    pub points: Vec<[[f32; 3]; 3]>,
    pub parts: Vec<Part>,
    pub intersections: Option<Vec<Crossing>>,
    pub cut: Option<Box<FrameCut>>,
}

/// 🔪️ What a section added to a frame: the source triangle of every face, the faces the plane crossed and the cut faces.
/// The plane and all points are in the posed subject frame.
pub(super) struct FrameCut {
    pub plane: PlaneFrame,
    pub tolerance: f64,
    pub sources: Vec<u32>,
    pub crossed: Vec<bool>,
    pub bodies: Vec<Body>,
    /// 🧩️ United areas by the bodies that share them.
    pub united: BTreeMap<Vec<u32>, Vec<Area>>,
}

/// 🗿️ Decoded geometry, layers and authored curves of one asset, detached from every asset lease.
#[derive(Default)]
pub struct IconSvgModel {
    pub(super) layers: Vec<String>,
    pub(super) sources: Vec<crate::request::IconRenderSourceFields>,
    pub(super) origin: Option<[f64; 3]>,
    pub(super) primitives: Vec<Primitive>,
    pub(super) triangles: Vec<Triangle>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) funded_triangles: Option<triangles::FundedTriangles>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) source_triangle_ranges: Vec<std::ops::Range<usize>>,
    pub(super) authored: Vec<([[f32; 3]; 2], u16)>,
    pub(super) curves: Vec<(Edge, u16)>,
    pub(super) bounds: ([f32; 3], [f32; 3]),
    pub(super) frame: Option<Box<Frame>>,
    /// ✂️ The last sectioned frame, keyed by its plane in the posed subject frame.
    pub(super) section: Option<([u64; 6], Box<Frame>)>,
}

const RELEASE: usize = 4096;

impl Frame {
    /// 🧭️ The unit normal of one face of the model.
    pub(super) fn normal(&self, face: usize) -> [f64; 3] {
        let part = &self.parts[self.parts.partition_point(|part| part.first <= face) - 1];
        part.topology.normal(face - part.first)
    }

    /// 🧬️ The model triangle a face came from.
    pub(super) fn source(&self, face: usize) -> usize {
        self.cut.as_ref().map_or(face, |cut| cut.sources[face] as usize)
    }

    /// 🧹️ Releases one bounded part of the frame; true once empty.
    fn close_step(&mut self) -> bool {
        if !self.points.is_empty() {
            self.points.truncate(self.points.len().saturating_sub(RELEASE));
            return false;
        }
        if let Some(crossings) = self.intersections.as_mut().filter(|crossings| !crossings.is_empty()) {
            crossings.truncate(crossings.len().saturating_sub(RELEASE));
            return false;
        }
        if let Some(cut) = self.cut.as_mut() {
            if !cut.sources.is_empty() {
                cut.sources.truncate(cut.sources.len().saturating_sub(RELEASE));
                cut.crossed.truncate(cut.sources.len());
                return false;
            }
            if cut.united.pop_first().is_some() || cut.bodies.pop().is_some() {
                return false;
            }
            self.cut = None;
        }
        self.parts.pop().is_none()
    }
}

impl IconSvgModel {
    /// 🪟️ The frame a drawing sees, sectioned or whole.
    pub(super) fn drawn(&self, sectioned: bool) -> Option<&Frame> {
        if sectioned { self.section.as_ref().map(|(_, frame)| &**frame) } else { self.frame.as_deref() }
    }

    pub(super) fn drawn_mut(&mut self, sectioned: bool) -> Option<&mut Frame> {
        if sectioned { self.section.as_mut().map(|(_, frame)| &mut **frame) } else { self.frame.as_deref_mut() }
    }

    /// 🧹️ Releases one bounded part of the model; true once empty.
    pub fn close_step(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.funded_triangles.is_some() { return false }
        if let Some((_, frame)) = self.section.as_mut() {
            if frame.close_step() {
                self.section = None;
            }
            return false;
        }
        if let Some(frame) = self.frame.as_mut() {
            if frame.close_step() {
                self.frame = None;
            }
            return false;
        }
        macro_rules! release {
            ($($field:ident),*) => {$(
                if !self.$field.is_empty() {
                    self.$field.truncate(self.$field.len().saturating_sub(RELEASE));
                    return false;
                }
            )*};
        }
        release!(triangles, authored, curves, primitives, layers, sources);
        #[cfg(not(target_arch = "wasm32"))]
        if !self.source_triangle_ranges.is_empty() { self.source_triangle_ranges.pop(); return false }
        self.origin = None;
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.funded_triangles.is_some() || !self.source_triangle_ranges.is_empty() { return false }
        self.frame.is_none() && self.section.is_none() && self.triangles.is_empty() && self.authored.is_empty() && self.curves.is_empty() && self.primitives.is_empty() && self.layers.is_empty() && self.sources.is_empty() && self.origin.is_none()
    }

    pub fn triangle_count(&self) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(triangles) = &self.funded_triangles { return triangles.len() }
        self.triangles.len()
    }

    /// 🧭️ Returns the contiguous triangle range belonging to one merged source.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn source_triangle_range(&self, source: usize) -> Option<std::ops::Range<usize>> {
        self.source_triangle_ranges.get(source).cloned()
    }

    /// 📏️ Quotes the next funded triangle retirement turn.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn triangle_retirement_demand(&self) -> semio_framework_value::RetirementDemand {
        self.funded_triangles.as_ref().map_or_else(Default::default, |triangles| triangles.retirement_demand())
    }

    /// 🧹️ Retires one funded triangle allocation or one remaining model portion.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn close_step_with_triangle_authority(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::retained_clone::RetainedCloneProgress), String> {
        let mut receipt = Default::default();
        if let Some(triangles) = &mut self.funded_triangles {
            if triangles.retire(effect, &mut receipt)? { self.funded_triangles = None; }
            return Ok((false, receipt));
        }
        Ok((self.close_step(), receipt))
    }

    pub(super) fn triangle(&self, index: usize) -> Option<&Triangle> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(triangles) = &self.funded_triangles { return triangles.get(index) }
        self.triangles.get(index)
    }

    fn append_triangle(&mut self, triangle: Triangle) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(triangles) = &mut self.funded_triangles { return triangles.push(triangle) }
        self.triangles.push(triangle);
        Ok(())
    }

    pub(super) fn layer(&mut self, name: &str) -> u16 {
        let index = self.layers.iter().position(|layer| layer == name).unwrap_or_else(|| {
            self.layers.push(name.to_owned());
            self.layers.len() - 1
        });
        u16::try_from(index).unwrap_or(u16::MAX)
    }
}

/// 📤️ Copies an asset into a model in bounded steps.
pub(super) struct Extraction {
    pub model: IconSvgModel,
    mesh: Mesh3dLease,
    primitive: usize,
    index: u32,
    edge: u32,
    lanes: Vec<(Mesh3dPageCursor, Vec<u8>)>,
    loaded: usize,
    colors: Option<usize>,
    uvs: Option<usize>,
    texture: Option<Texture>,
    #[cfg(not(target_arch = "wasm32"))]
    lane_authority: Option<lanes::LaneAuthority>,
}

/// 🧵️ The base colour texture of the primitive being copied: first reduced row by row, then summed over its triangles.
enum Texture {
    Reducing { reduction: TextureReduction, row: u32, sampler: SceneTextureSampler3d },
    Summing(TextureMean),
}

/// 🪜️ Texel bytes reduced by one step.
const TEXEL_BYTES: usize = 1 << 16;

fn wrap(mode: SceneTextureWrap3d) -> TextureWrap {
    match mode {
        SceneTextureWrap3d::Repeat => TextureWrap::Repeat,
        SceneTextureWrap3d::ClampToEdge => TextureWrap::Clamp,
        SceneTextureWrap3d::MirrorRepeat => TextureWrap::Mirror,
    }
}

/// 🔢️ The little-endian scalars of one mesh item inside a copied lane.
fn item<const N: usize>(bytes: &[u8], index: u32) -> Option<[[u8; 4]; N]> {
    let start = index as usize * N * 4;
    let item = bytes.get(start..start + N * 4)?;
    Some(std::array::from_fn(|lane| item[lane * 4..lane * 4 + 4].try_into().expect("fixed mesh scalar")))
}

impl Extraction {
    fn mesh_item<const N: usize>(&self, lane: usize, index: u32) -> Option<[[u8; 4]; N]> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.lane_authority.is_some() { return self.lane_item(lane, index) }
        item::<N>(&self.lanes.get(lane)?.1, index)
    }

    pub(super) fn new(asset: &World3dMeshAsset) -> Result<Self, String> {
        let mesh = asset.mesh;
        let schema = match mesh.schema() {
            Ok(schema) if schema.indices.is_multiple_of(3) && (schema.indices > 0 || schema.edges > 0) => schema,
            Ok(_) => return Err("icon SVG mesh geometry was incomplete".into()),
            Err(fault) => return Err(format!("icon SVG mesh schema was unavailable: {fault:?}")),
        };
        if asset.appearance.primitives().iter().any(|primitive| primitive.first_index.checked_add(primitive.index_count).is_none_or(|end| end > schema.indices)) {
            return Err("icon SVG primitive range exceeded its mesh".into());
        }
        let mut model = IconSvgModel { bounds: mesh.aabb().map_err(|fault| format!("icon SVG mesh bounds were unavailable: {fault:?}"))?, ..Default::default() };
        let layers = asset.appearance.source_layers();
        for (index, primitive) in asset.appearance.primitives().iter().enumerate() {
            let layer = model.layer(layers.primitive_layer(index));
            model.primitives.push(Primitive { surface: Surface::authored(&primitive.material), layer, node: layers.primitive_node(index), source: None, opacity: 1.0 });
        }
        if let Some(source) = asset.appearance.projected_curve_source() {
            for edge in decode_payload(source)?.edges {
                let layer = model.layer(&edge.layer);
                model.curves.push((edge, layer));
            }
        }
        let textured = schema.uvs == schema.vertices && asset.appearance.primitives().iter().any(|primitive| primitive.material.base_color_texture.is_some());
        let colored = schema.colors == schema.vertices;
        let mut lanes = Vec::new();
        for field in [Mesh3dField::Indices, Mesh3dField::Positions].into_iter().chain(colored.then_some(Mesh3dField::Colors)).chain(textured.then_some(Mesh3dField::Uvs)) {
            lanes.push((mesh.page_cursor(field).map_err(|fault| format!("icon SVG mesh pages were unavailable: {fault:?}"))?, Vec::new()));
        }
        let (colors, uvs) = (colored.then_some(2), textured.then(|| lanes.len() - 1));
        Ok(Self { model, mesh, primitive: 0, index: 0, edge: 0, lanes, loaded: 0, colors, uvs, texture: None, #[cfg(not(target_arch = "wasm32"))] lane_authority: None })
    }

    /// 🔎️ The texture of a primitive about to be copied, if its texels are at hand.
    fn texture(&self, asset: &World3dMeshAsset, primitive: usize) -> Option<Texture> {
        self.uvs?;
        let material = &asset.appearance.primitives().get(primitive)?.material;
        let (width, height) = asset.appearance.texture_extent(material.base_color_texture.as_deref()?)?;
        Some(Texture::Reducing { reduction: TextureReduction::new(width as usize, height as usize)?, row: 0, sampler: material.texture_sampler })
    }

    /// 🖌️ Tints the finished primitive with the mean of its texture.
    fn paint(&mut self) {
        let Some(Texture::Summing(sum)) = self.texture.take() else { return };
        if let (Some(mean), Some(primitive)) = (sum.mean(), self.model.primitives.get_mut(self.primitive)) {
            for (channel, value) in primitive.surface.color.iter_mut().zip(mean) {
                *channel *= value as f32;
            }
        }
    }

    /// 🪜️ Copies one triangle or authored edge, or reduces a few texture rows; true once nothing is left.
    pub(super) fn step(&mut self, asset: &World3dMeshAsset) -> Result<bool, String> {
        if let Some((cursor, bytes)) = self.lanes.get_mut(self.loaded) {
            if cursor.next(|page| bytes.extend_from_slice(page)).map_err(|fault| format!("icon SVG mesh page read failed: {fault:?}"))?.is_none() {
                self.loaded += 1;
            }
            return Ok(false);
        }
        let schema = self.mesh.schema().map_err(|fault| format!("icon SVG mesh schema became unavailable: {fault:?}"))?;
        if let Some(range) = asset.appearance.primitives().get(self.primitive) {
            if self.index == 0 && self.texture.is_none() {
                self.texture = self.texture(asset, self.primitive);
            }
            if let Some(Texture::Reducing { reduction, row, sampler }) = self.texture.as_mut() {
                let key = range.material.base_color_texture.as_deref().unwrap_or_default();
                let mut taken = 0;
                while taken < TEXEL_BYTES {
                    let Some(complete) = asset.appearance.texture_rows(key, *row, |texels| (reduction.row(texels), texels.len())) else { return Ok(false) };
                    *row += 1;
                    taken += complete.1;
                    if complete.0 {
                        let (wrap_u, wrap_v) = (wrap(sampler.wrap_u), wrap(sampler.wrap_v));
                        let Some(Texture::Reducing { reduction, .. }) = self.texture.take() else { break };
                        self.texture = Some(Texture::Summing(reduction.finish(wrap_u, wrap_v)));
                        break;
                    }
                }
                return Ok(false);
            }
            if self.index + 2 >= range.index_count {
                self.paint();
                self.primitive += 1;
                self.index = 0;
                return Ok(false);
            }
            let offset = range.first_index + self.index;
            self.index += 3;
            let mut indices = [0u32; 3];
            for (lane, index) in indices.iter_mut().enumerate() {
                *index = self.mesh_item::<1>(0, offset + lane as u32).map(|[value]| u32::from_le_bytes(value)).ok_or("icon SVG index read failed")?;
                if *index >= schema.vertices {
                    return Err("icon SVG triangle referenced a missing vertex".into());
                }
            }
            let mut points = [[0.0; 3]; 3];
            let mut tint = [1.0; 4];
            for (point, index) in points.iter_mut().zip(indices) {
                *point = self.mesh_item::<3>(1, index).ok_or("icon SVG position read failed")?.map(f32::from_le_bytes);
            }
            if let Some(lane) = self.uvs.filter(|_| matches!(self.texture.as_ref(), Some(Texture::Summing(_)))) {
                let mut corners = [[0.0; 2]; 3];
                for (corner, index) in corners.iter_mut().zip(indices) {
                    *corner = self.mesh_item::<2>(lane, index).ok_or("icon SVG texture coordinate read failed")?.map(|value| f64::from(f32::from_le_bytes(value)));
                }
                if let Some(Texture::Summing(sum)) = self.texture.as_mut() { sum.add(corners); }
            }
            if let Some(lane) = self.colors {
                tint = [0.0; 4];
                for index in indices {
                    let color = self.mesh_item::<4>(lane, index).ok_or("icon SVG vertex color read failed")?.map(f32::from_le_bytes);
                    tint = std::array::from_fn(|channel| tint[channel] + color[channel] / 3.0);
                }
            }
            self.model.append_triangle(Triangle { points, tint, primitive: self.primitive as u32 })?;
            return Ok(false);
        }
        if self.edge >= schema.edges {
            return Ok(true);
        }
        let edge = self.edge;
        self.edge += 1;
        let layers = asset.appearance.source_layers();
        if let Some(range) = layers.edge_range(edge).filter(|range| range.authored) {
            let points = self.mesh.edge(edge).map_err(|fault| format!("icon SVG edge read failed: {fault:?}"))?;
            let layer = self.model.layer(layers.name(range.layer));
            self.model.authored.push((points, layer));
        }
        Ok(false)
    }
}

/// 🔄️ The rotation and scale of a subject, applied to geometry before it is welded; a reflection swaps the winding back.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    linear: [[f64; 3]; 3],
    pub reflected: bool,
}

impl Pose {
    pub(super) fn new(model: [[f64; 4]; 4]) -> Self {
        let linear: [[f64; 3]; 3] = std::array::from_fn(|column| std::array::from_fn(|row| model[column][row]));
        let [a, b, c] = linear;
        let determinant = a[0] * (b[1] * c[2] - b[2] * c[1]) - b[0] * (a[1] * c[2] - a[2] * c[1]) + c[0] * (a[1] * b[2] - a[2] * b[1]);
        Self { linear, reflected: determinant < 0.0 }
    }

    /// 🔺️ One triangle under the pose with its front face kept.
    pub(super) fn triangle(self, points: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
        let mut points = points.map(|point| self.apply(point));
        if self.reflected {
            points.swap(1, 2);
        }
        points
    }

    fn key(self) -> [u64; 9] {
        std::array::from_fn(|index| self.linear[index / 3][index % 3].to_bits())
    }

    pub(super) fn apply(self, point: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|row| (0..3).map(|column| self.linear[column][row] * f64::from(point[column])).sum::<f64>() as f32)
    }

    /// ✅️ Whether a retained frame was built for this pose.
    pub(super) fn matches(self, frame: &Frame) -> bool {
        frame.key == self.key()
    }
}

/// 🕸️ Welds a posed model in bounded steps, one node instance after the other.
pub(super) struct FrameBuilder {
    pose: Pose,
    builder: Option<MeshTopologyBuilder>,
    first: usize,
    parts: Vec<Part>,
    points: Vec<[[f32; 3]; 3]>,
    bounds: Option<([f64; 3], [f64; 3])>,
}

impl FrameBuilder {
    pub(super) fn new(pose: Pose, triangles: usize) -> Self {
        Self { pose, builder: None, first: 0, parts: Vec::new(), points: Vec::with_capacity(triangles), bounds: None }
    }

    /// 🔗️ Whether the next step links adjacency instead of adding a triangle.
    pub(super) fn linking(&self, count: usize, node: impl Fn(usize) -> u16) -> bool {
        self.builder.is_some() && (self.points.len() == count || self.points.len() != self.first && node(self.points.len()) != node(self.first))
    }

    /// 🪜️ Adds one triangle or links adjacency; the frame once complete.
    pub(super) fn step(&mut self, count: usize, node: impl Fn(usize) -> u16, triangle: impl Fn(usize) -> [[f32; 3]; 3], budget: usize) -> Option<Frame> {
        let next = self.points.len();
        if next < count && (next == self.first || node(next) == node(self.first)) {
            let points = triangle(next);
            let first = self.first;
            self.builder.get_or_insert_with(|| {
                let members = (first..count).take_while(|&index| node(index) == node(first)).count();
                MeshTopologyBuilder::with_capacity(members)
            })
            .add(points, None);
            self.points.push(points);
            let (mut low, mut high) = self.bounds.unwrap_or(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]));
            for point in points {
                for axis in 0..3 {
                    low[axis] = low[axis].min(f64::from(point[axis]));
                    high[axis] = high[axis].max(f64::from(point[axis]));
                }
            }
            self.bounds = Some((low, high));
            return None;
        }
        if let Some(builder) = self.builder.as_mut() {
            let topology = builder.step(budget)?;
            self.builder = None;
            self.parts.push(Part { first: self.first, topology });
            self.first = next;
            return None;
        }
        Some(Frame { key: self.pose.key(), bounds: self.bounds, points: std::mem::take(&mut self.points), parts: std::mem::take(&mut self.parts), intersections: None, cut: None })
    }
}

impl IconSvgModel {
    /// 🧿️ The node instance of a model triangle.
    pub(super) fn node(&self, triangle: usize) -> u16 {
        self.primitives[self.triangles[triangle].primitive as usize].node
    }
}

/// 🔪️ Cuts the welded frame with a plane and welds what is kept, in bounded steps; one body per node instance.
pub(super) struct SectionBuilder {
    pub key: [u64; 6],
    plane: Plane,
    pose: Pose,
    triangles: Vec<[[f64; 3]; 3]>,
    bodies: Vec<u32>,
    cut: Option<SectionCut>,
    kept: Option<(Vec<[[f32; 3]; 3]>, FrameCut)>,
    welding: Option<FrameBuilder>,
}

impl SectionBuilder {
    /// 🗝️ The cache key of a plane given in the posed subject frame.
    pub(super) fn key(plane: Plane) -> [u64; 6] {
        std::array::from_fn(|index| if index < 3 { plane.origin[index] } else { plane.normal[index - 3] }.to_bits())
    }

    pub(super) fn new(plane: Plane, pose: Pose) -> Self {
        Self { key: Self::key(plane), plane, pose, triangles: Vec::new(), bodies: Vec::new(), cut: None, kept: None, welding: None }
    }

    /// 🪜️ One bounded part of the work; the sectioned frame once complete.
    pub(super) fn step(&mut self, model: &IconSvgModel, budget: usize) -> Result<Option<Frame>, String> {
        let frame = model.frame.as_ref().ok_or("icon SVG frame was missing")?;
        if let Some((corners, cut)) = self.kept.as_ref() {
            let welding = self.welding.get_or_insert_with(|| FrameBuilder::new(self.pose, corners.len()));
            let node = |face: usize| model.node(cut.sources[face] as usize);
            let Some(mut sectioned) = welding.step(corners.len(), node, |face| corners[face], budget) else { return Ok(None) };
            sectioned.cut = self.kept.take().map(|(_, cut)| Box::new(cut));
            return Ok(Some(sectioned));
        }
        if let Some(cut) = self.cut.as_mut() {
            if cut.step() {
                let section = self.cut.take().expect("running cut").finish();
                let sources = section.sources.iter().map(|&source| source as u32).collect();
                let corners = section.corners.iter().map(|corners| corners.map(|point| point.map(|value| value as f32))).collect();
                let plane = PlaneFrame::new(self.plane).ok_or("icon SVG section plane was unusable")?;
                self.kept = Some((corners, FrameCut { plane, tolerance: section.tolerance, sources, crossed: section.crossed, bodies: section.bodies, united: BTreeMap::new() }));
            }
            return Ok(None);
        }
        let start = self.triangles.len();
        let end = frame.points.len().min(start + RELEASE);
        for face in start..end {
            let body = frame.parts.partition_point(|part| part.first <= face) - 1;
            self.triangles.push(frame.points[face].map(|point| point.map(f64::from)));
            self.bodies.push(body as u32);
        }
        if end == frame.points.len() {
            self.cut = Some(SectionCut::new(self.plane, std::mem::take(&mut self.triangles), std::mem::take(&mut self.bodies)).ok_or("icon SVG section plane was unusable")?);
        }
        Ok(None)
    }
}

/// ✂️ Feeds one frame to the intersection kernel and collects its segments.
#[derive(Default)]
pub(super) struct CrossingSearch {
    kernel: Intersections,
    inserted: usize,
    found: Vec<Crossing>,
}

impl CrossingSearch {
    pub(super) fn inserting(&self, frame: &Frame) -> bool {
        self.inserted < frame.points.len()
    }

    /// 🪜️ Inserts one triangle or searches; the segments once complete.
    pub(super) fn step(&mut self, model: &IconSvgModel, frame: &Frame) -> Result<Option<Vec<Crossing>>, String> {
        if let Some(points) = frame.points.get(self.inserted) {
            let body = model.triangles[frame.source(self.inserted)].primitive;
            self.kernel.insert(points.map(|point| point.map(f64::from)), body).map_err(|fault| format!("icon SVG intersections: {fault}"))?;
            self.inserted += 1;
            return Ok(None);
        }
        Ok(match self.kernel.step().map_err(|fault| format!("icon SVG intersections: {fault}"))? {
            IntersectionStep::Pending => None,
            IntersectionStep::Segments(segments) => {
                self.found.extend(segments.into_iter().map(|segment| Crossing { points: segment.points, triangles: segment.triangles }));
                None
            }
            IntersectionStep::Finished => Some(std::mem::take(&mut self.found)),
        })
    }

    pub(super) fn close_step(&mut self) -> bool {
        if !self.found.is_empty() {
            self.found.truncate(self.found.len().saturating_sub(RELEASE));
            return false;
        }
        self.kernel.close_step()
    }
}
