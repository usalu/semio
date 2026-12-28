//! 🔷️ New content as a node: primitive shapes in glTF space (+Y up, outward normals, counter-clockwise triangles, texture
//! origin top left), punctual lights and cameras.
//! https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_lights_punctual

use super::unused::light_records;
use super::*;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

const MAXIMUM_SEGMENTS: u32 = 256;
const LARGEST: f64 = 1.0e9;

/// 🔷️ A primitive shape and its sizes; segment counts are clamped to 3 (rings 2) to 256.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GltfShape {
    Box { size: [f64; 3] },
    Sphere { radius: f64, segments: u32, rings: u32 },
    Cylinder { radius: f64, height: f64, segments: u32 },
    Plane { width: f64, depth: f64 },
    Cone { radius: f64, height: f64, segments: u32 },
    Torus { radius: f64, tube: f64, segments: u32, sides: u32 },
}

impl GltfShape {
    /// 🏷️ The shape of a command name with its default size of one unit.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "box" => Self::Box { size: [1.0; 3] },
            "sphere" => Self::Sphere { radius: 0.5, segments: 32, rings: 16 },
            "cylinder" => Self::Cylinder { radius: 0.5, height: 1.0, segments: 32 },
            "plane" => Self::Plane { width: 1.0, depth: 1.0 },
            "cone" => Self::Cone { radius: 0.5, height: 1.0, segments: 32 },
            "torus" => Self::Torus { radius: 0.5, tube: 0.2, segments: 48, sides: 16 },
            _ => return None,
        })
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Box { .. } => "box",
            Self::Sphere { .. } => "sphere",
            Self::Cylinder { .. } => "cylinder",
            Self::Plane { .. } => "plane",
            Self::Cone { .. } => "cone",
            Self::Torus { .. } => "torus",
        }
    }
}

#[derive(Default)]
struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn vertex(&mut self, position: [f64; 3], normal: [f64; 3], uv: [f64; 2]) {
        self.positions.push(position.map(|value| value as f32));
        self.normals.push(normal.map(|value| value as f32));
        self.uvs.push(uv.map(|value| value as f32));
    }

    /// 🕸️ A grid of `columns` by `rows` quads over `point(u, v)`; `first` and `last` mark rows that collapse to a point.
    fn grid(&mut self, columns: u32, rows: u32, first: bool, last: bool, point: impl Fn(f64, f64) -> ([f64; 3], [f64; 3], [f64; 2])) {
        let start = self.positions.len() as u32;
        for row in 0..=rows {
            for column in 0..=columns {
                let (position, normal, uv) = point(f64::from(column) / f64::from(columns), f64::from(row) / f64::from(rows));
                self.vertex(position, normal, uv);
            }
        }
        let stride = columns + 1;
        for row in 0..rows {
            for column in 0..columns {
                let a = start + row * stride + column;
                let (b, c, d) = (a + 1, a + stride, a + stride + 1);
                if !(first && row == 0) {
                    self.indices.extend([a, c, b]);
                }
                if !(last && row == rows - 1) {
                    self.indices.extend([b, c, d]);
                }
            }
        }
    }

    fn cap(&mut self, segments: u32, height: f64, radius: f64, up: f64) {
        self.grid(segments, 1, true, false, |u, v| {
            let (sin, cos) = (u * TAU).sin_cos();
            let (x, z) = (radius * v * cos, -up * radius * v * sin);
            ([x, height, z], [0.0, up, 0.0], [0.5 + x / (2.0 * radius), 0.5 + up * z / (2.0 * radius)])
        });
    }
}

fn geometry(shape: GltfShape) -> Result<Geometry, GltfCompositeError> {
    let sizes: [f64; 3] = match shape {
        GltfShape::Box { size } => size,
        GltfShape::Sphere { radius, .. } => [radius; 3],
        GltfShape::Cylinder { radius, height, .. } | GltfShape::Cone { radius, height, .. } => [radius, height, radius],
        GltfShape::Plane { width, depth } => [width, depth, width],
        GltfShape::Torus { radius, tube, .. } => [radius, tube, radius],
    };
    if !sizes.iter().all(|size| *size > 0.0 && *size <= LARGEST) {
        return Err(refuse("gltf.composite.invalid-size", "/meshes", "Sizes must be positive numbers.", "Maße müssen positive Zahlen sein."));
    }
    let around = |count: u32| count.clamp(3, MAXIMUM_SEGMENTS);
    let mut out = Geometry::default();
    match shape {
        GltfShape::Box { size } => {
            let faces: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
                ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
                ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
                ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
                ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
                ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            ];
            for (normal, right, down) in faces {
                out.grid(1, 1, false, false, |u, v| (std::array::from_fn(|axis| size[axis] * 0.5 * (normal[axis] + right[axis] * (2.0 * u - 1.0) + down[axis] * (2.0 * v - 1.0))), normal, [u, v]));
            }
        }
        GltfShape::Plane { width, depth } => out.grid(1, 1, false, false, |u, v| ([width * (u - 0.5), 0.0, depth * (v - 0.5)], [0.0, 1.0, 0.0], [u, v])),
        GltfShape::Sphere { radius, segments, rings } => out.grid(around(segments), rings.clamp(2, MAXIMUM_SEGMENTS), true, true, |u, v| {
            let ((sin, cos), (ring, up)) = ((u * TAU).sin_cos(), (v * std::f64::consts::PI).sin_cos());
            let normal = [ring * cos, up, -ring * sin];
            (normal.map(|value| value * radius), normal, [u, v])
        }),
        GltfShape::Cylinder { radius, height, segments } => {
            out.grid(around(segments), 1, false, false, |u, v| {
                let (sin, cos) = (u * TAU).sin_cos();
                ([radius * cos, height * (0.5 - v), -radius * sin], [cos, 0.0, -sin], [u, v])
            });
            out.cap(around(segments), height * 0.5, radius, 1.0);
            out.cap(around(segments), -height * 0.5, radius, -1.0);
        }
        GltfShape::Cone { radius, height, segments } => {
            let slant = radius.hypot(height);
            out.grid(around(segments), 1, true, false, |u, v| {
                let (sin, cos) = (u * TAU).sin_cos();
                ([radius * v * cos, height * (0.5 - v), -radius * v * sin], [height / slant * cos, radius / slant, -height / slant * sin], [u, v])
            });
            out.cap(around(segments), -height * 0.5, radius, -1.0);
        }
        GltfShape::Torus { radius, tube, segments, sides } => out.grid(around(segments), around(sides), false, false, |u, v| {
            let ((sin, cos), (rise, out_of)) = ((u * TAU).sin_cos(), (v * TAU).sin_cos());
            let reach = radius + tube * out_of;
            ([reach * cos, -tube * rise, -reach * sin], [out_of * cos, -rise, -out_of * sin], [u, v])
        }),
    }
    Ok(out)
}

fn floats<const N: usize>(values: &[[f32; N]]) -> Vec<u8> {
    values.iter().flatten().flat_map(|value| value.to_le_bytes()).collect()
}

pub(super) fn accessor(mutations: &mut Vec<GltfMutation>, position: usize, view: usize, component_type: GltfComponentType, kind: GltfAccessorType, count: usize, bounds: Option<(Vec<f64>, Vec<f64>)>) {
    let (min, max) = bounds.map_or((None, None), |(min, max)| (Some(min), Some(max)));
    let record = GltfAccessor { buffer_view: Some(view), byte_offset: 0, component_type, normalized: false, count, kind, max, min, sparse: None, name: None, extensions: None, extras: None };
    mutations.push(kinds::create_accessor::mutation(kinds::create_accessor::GltfCreateAccessorPayload { restoring: false, position, component_type, count, kind, accessor: Some(Box::new(record)) }));
}

/// ➕️ A new mesh of `shape` with positions, normals, texture coordinates and indices on a new node.
pub fn add_shape(snapshot: &GltfSnapshot, shape: GltfShape, parent: Option<GltfNodeParent>, material: Option<usize>) -> GltfCompositeResult {
    let document = &snapshot.document;
    if let Some(material) = material {
        entry(&document.materials, material, "materials")?;
    }
    let geometry = geometry(shape)?;
    let vertices = geometry.positions.len();
    let narrow = vertices <= usize::from(u16::MAX);
    let indices: Vec<u8> = geometry.indices.iter().flat_map(|index| index.to_le_bytes().into_iter().take(if narrow { 2 } else { 4 })).collect();
    let mut mutations = Vec::new();
    let mut binary = Binary::new(snapshot)?;
    let views = [
        binary.view(&floats(&geometry.positions), Some(34962), None)?,
        binary.view(&floats(&geometry.normals), Some(34962), None)?,
        binary.view(&floats(&geometry.uvs), Some(34962), None)?,
        binary.view(&indices, Some(34963), None)?,
    ];
    binary.finish(&mut mutations);
    let first = document.accessors.len();
    let bound = |pick: fn(f32, f32) -> f32| (0..3).map(|axis| f64::from(geometry.positions.iter().map(|position| position[axis]).reduce(pick).unwrap_or(0.0))).collect::<Vec<_>>();
    accessor(&mut mutations, first, views[0], GltfComponentType::Float, GltfAccessorType::Vec3, vertices, Some((bound(f32::min), bound(f32::max))));
    accessor(&mut mutations, first + 1, views[1], GltfComponentType::Float, GltfAccessorType::Vec3, vertices, None);
    accessor(&mut mutations, first + 2, views[2], GltfComponentType::Float, GltfAccessorType::Vec2, vertices, None);
    let component = if narrow { GltfComponentType::UnsignedShort } else { GltfComponentType::UnsignedInt };
    accessor(&mut mutations, first + 3, views[3], component, GltfAccessorType::Scalar, geometry.indices.len(), None);
    let primitive = GltfPrimitive { attributes: vec![("POSITION".into(), first), ("NORMAL".into(), first + 1), ("TEXCOORD_0".into(), first + 2)], indices: Some(first + 3), material, ..GltfPrimitive::default() };
    let mesh = document.meshes.len();
    let mut names = node_names(document);
    let name = unique_name(&mut names, shape.name());
    mutations.push(kinds::create_mesh::mutation(kinds::create_mesh::GltfCreateMeshPayload { restoring: false, position: mesh, mesh: Some(Box::new(GltfMesh { primitives: vec![primitive], name: Some(name.clone()), ..GltfMesh::default() })) }));
    place(document, &mut mutations, GltfNode { mesh: Some(mesh), name: Some(name), ..GltfNode::default() }, parent)?;
    Ok(mutations)
}

/// 💡️ The kind of a punctual light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GltfLightKind {
    Directional,
    Point,
    Spot,
}

/// 💡️ A punctual light; cone angles apply to spot lights, `range` to point and spot lights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GltfLight {
    pub kind: GltfLightKind,
    pub color: [f64; 3],
    pub intensity: f64,
    pub range: Option<f64>,
    pub inner_cone_angle: f64,
    pub outer_cone_angle: f64,
}

impl GltfLight {
    /// 🕯️ A white light: 3 lux for directional, 100 candela for point and spot.
    pub fn new(kind: GltfLightKind) -> Self {
        Self { kind, color: [1.0; 3], intensity: if kind == GltfLightKind::Directional { 3.0 } else { 100.0 }, range: None, inner_cone_angle: 0.0, outer_cone_angle: FRAC_PI_4 }
    }

    fn record(&self) -> Result<(&'static str, GltfJson), GltfCompositeError> {
        let cone = self.kind != GltfLightKind::Spot || (self.inner_cone_angle >= 0.0 && self.inner_cone_angle < self.outer_cone_angle && self.outer_cone_angle <= FRAC_PI_2);
        let color = self.color.iter().all(|channel| (0.0..=1.0).contains(channel));
        if !cone || !color || !(self.intensity >= 0.0 && self.intensity.is_finite()) || self.range.is_some_and(|range| !(range > 0.0 && range.is_finite())) {
            return Err(refuse("gltf.composite.invalid-light", "/extensions/KHR_lights_punctual", "The light values are out of range.", "Die Lichtwerte liegen außerhalb des gültigen Bereichs."));
        }
        let kind = match self.kind {
            GltfLightKind::Directional => "directional",
            GltfLightKind::Point => "point",
            GltfLightKind::Spot => "spot",
        };
        let mut members = vec![("type".to_string(), GltfJson::String(kind.to_string())), ("color".to_string(), GltfJson::Array(self.color.map(GltfJson::Number).to_vec())), ("intensity".to_string(), GltfJson::Number(self.intensity))];
        if let Some(range) = self.range.filter(|_| self.kind != GltfLightKind::Directional) {
            members.push(("range".to_string(), GltfJson::Number(range)));
        }
        if self.kind == GltfLightKind::Spot {
            members.push(("spot".to_string(), GltfJson::Object(vec![("innerConeAngle".to_string(), GltfJson::Number(self.inner_cone_angle)), ("outerConeAngle".to_string(), GltfJson::Number(self.outer_cone_angle))])));
        }
        Ok((kind, GltfJson::Object(members)))
    }
}

/// 💡️ Adds `light` to the file and places it on a new node; it shines along the node's -Z axis.
pub fn add_light(snapshot: &GltfSnapshot, light: &GltfLight, parent: Option<GltfNodeParent>) -> GltfCompositeResult {
    let document = &snapshot.document;
    let (kind, record) = light.record()?;
    let mut lights = light_records(document).to_vec();
    let index = lights.len();
    lights.push(record);
    let mut mutations = Vec::new();
    Declarations::new(document).declare(&mut mutations, LIGHTS, false);
    let extension = with_member(member(document.extensions.as_ref(), LIGHTS), "lights", Some(GltfJson::Array(lights)));
    let data = with_member(document.extensions.as_ref(), LIGHTS, extension);
    mutations.push(kinds::change_document_extension_data::mutation(kinds::change_document_extension_data::GltfChangeDocumentExtensionDataPayload { data }));
    let extensions = with_member(None, LIGHTS, with_member(None, "light", Some(number(index))));
    let name = unique_name(&mut node_names(document), kind);
    place(document, &mut mutations, GltfNode { extensions, name: Some(name), ..GltfNode::default() }, parent)?;
    Ok(mutations)
}

/// 🎥️ Adds a camera and places it on a new node; it looks along the node's -Z axis.
pub fn add_camera(snapshot: &GltfSnapshot, projection: GltfCameraProjection, parent: Option<GltfNodeParent>) -> GltfCompositeResult {
    let document = &snapshot.document;
    let positive = |value: f64| value > 0.0 && value.is_finite();
    let valid = match &projection {
        GltfCameraProjection::Perspective(lens) => positive(lens.yfov) && lens.yfov < std::f64::consts::PI && positive(lens.znear) && lens.zfar.is_none_or(|far| far.is_finite() && far > lens.znear) && lens.aspect_ratio.is_none_or(positive),
        GltfCameraProjection::Orthographic(frame) => positive(frame.xmag) && positive(frame.ymag) && frame.znear >= 0.0 && frame.zfar.is_finite() && frame.zfar > frame.znear,
    };
    if !valid {
        return Err(refuse("gltf.composite.invalid-camera", "/cameras", "The camera values are out of range.", "Die Kamerawerte liegen außerhalb des gültigen Bereichs."));
    }
    let camera = document.cameras.len();
    let record = GltfCamera { projection: projection.clone(), name: None, extensions: None, extras: None };
    let mut mutations = vec![kinds::create_camera::mutation(kinds::create_camera::GltfCreateCameraPayload { position: camera, projection, camera: Some(Box::new(record)) })];
    let name = unique_name(&mut node_names(document), "camera");
    place(document, &mut mutations, GltfNode { camera: Some(camera), name: Some(name), ..GltfNode::default() }, parent)?;
    Ok(mutations)
}
