//! 🧱️ Everything of a drawing that no camera changes, owned by itself so that the next export of the same asset can reuse it.

use infinite_world::world::World3dMeshAsset;
use ui_scene::math::{Mesh3dField, Mesh3dLease};

use semio_renderer_projected_linework::{
    brep::{decode_payload, Edge},
    intersections::{IntersectionStep, Intersections},
    topology::{MeshTopology, MeshTopologyBuilder},
};

use super::paint::Surface;

/// 🧩️ One primitive range: its material and source layer.
pub(super) struct Primitive {
    pub surface: Surface,
    pub layer: u16,
}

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

/// 🧭️ Geometry under one rotation and scale of the subject, with its welded topology and surface intersections.
pub(super) struct Frame {
    key: [u64; 9],
    pub points: Vec<[[f32; 3]; 3]>,
    pub topology: MeshTopology,
    pub intersections: Option<Vec<Crossing>>,
}

/// 🗿️ Decoded geometry, layers and authored curves of one asset, detached from every asset lease.
#[derive(Default)]
pub struct IconSvgModel {
    pub(super) layers: Vec<String>,
    pub(super) primitives: Vec<Primitive>,
    pub(super) triangles: Vec<Triangle>,
    pub(super) authored: Vec<([[f32; 3]; 2], u16)>,
    pub(super) curves: Vec<(Edge, u16)>,
    pub(super) bounds: ([f32; 3], [f32; 3]),
    pub(super) frame: Option<Box<Frame>>,
}

const RELEASE: usize = 4096;

impl IconSvgModel {
    /// 🧹️ Releases one bounded part of the model; true once empty.
    pub fn close_step(&mut self) -> bool {
        if let Some(frame) = self.frame.as_mut() {
            if !frame.points.is_empty() {
                frame.points.truncate(frame.points.len().saturating_sub(RELEASE));
                return false;
            }
            if let Some(crossings) = frame.intersections.as_mut().filter(|crossings| !crossings.is_empty()) {
                crossings.truncate(crossings.len().saturating_sub(RELEASE));
                return false;
            }
            self.frame = None;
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
        release!(triangles, authored, curves, primitives, layers);
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.frame.is_none() && self.triangles.is_empty() && self.authored.is_empty() && self.curves.is_empty() && self.primitives.is_empty() && self.layers.is_empty()
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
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
}

impl Extraction {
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
            model.primitives.push(Primitive { surface: Surface::authored(&primitive.material), layer });
        }
        if let Some(source) = asset.appearance.projected_curve_source() {
            for edge in decode_payload(source)?.edges {
                let layer = model.layer(&edge.layer);
                model.curves.push((edge, layer));
            }
        }
        Ok(Self { model, mesh, primitive: 0, index: 0, edge: 0 })
    }

    /// 🪜️ Copies one triangle or authored edge; true once nothing is left.
    pub(super) fn step(&mut self, asset: &World3dMeshAsset) -> Result<bool, String> {
        let schema = self.mesh.schema().map_err(|fault| format!("icon SVG mesh schema became unavailable: {fault:?}"))?;
        if let Some(range) = asset.appearance.primitives().get(self.primitive) {
            if self.index + 2 >= range.index_count {
                self.primitive += 1;
                self.index = 0;
                return Ok(false);
            }
            let offset = range.first_index + self.index;
            self.index += 3;
            let mut indices = [0u32; 3];
            for (lane, index) in indices.iter_mut().enumerate() {
                *index = self.mesh.u32(Mesh3dField::Indices, offset + lane as u32).map_err(|fault| format!("icon SVG index read failed: {fault:?}"))?;
                if *index >= schema.vertices {
                    return Err("icon SVG triangle referenced a missing vertex".into());
                }
            }
            let mut points = [[0.0; 3]; 3];
            let mut tint = [1.0; 4];
            for (point, index) in points.iter_mut().zip(indices) {
                *point = self.mesh.vec3(Mesh3dField::Positions, index).map_err(|fault| format!("icon SVG position read failed: {fault:?}"))?;
            }
            if schema.colors == schema.vertices {
                tint = [0.0; 4];
                for index in indices {
                    let color = self.mesh.vec4(Mesh3dField::Colors, index).map_err(|fault| format!("icon SVG vertex color read failed: {fault:?}"))?;
                    tint = std::array::from_fn(|channel| tint[channel] + color[channel] / 3.0);
                }
            }
            self.model.triangles.push(Triangle { points, tint, primitive: self.primitive as u32 });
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

/// 🕸️ Welds a posed model in bounded steps.
pub(super) struct FrameBuilder {
    pose: Pose,
    builder: MeshTopologyBuilder,
    points: Vec<[[f32; 3]; 3]>,
}

impl FrameBuilder {
    pub(super) fn new(pose: Pose, triangles: usize) -> Self {
        Self { pose, builder: MeshTopologyBuilder::with_capacity(triangles), points: Vec::with_capacity(triangles) }
    }

    /// 🪜️ Adds one triangle or links adjacency; the frame once complete.
    pub(super) fn step(&mut self, model: &IconSvgModel, budget: usize) -> Option<Frame> {
        if let Some(triangle) = model.triangles.get(self.points.len()) {
            let mut points = triangle.points.map(|point| self.pose.apply(point));
            if self.pose.reflected {
                points.swap(1, 2);
            }
            self.builder.add(points, None);
            self.points.push(points);
            return None;
        }
        let topology = self.builder.step(budget)?;
        Some(Frame { key: self.pose.key(), points: std::mem::take(&mut self.points), topology, intersections: None })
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
            let body = model.triangles[self.inserted].primitive;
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
