//! 📐️ generation3d → `s.stdio.step@ap214`: every closed connected surface becomes its own faceted solid, written in metres by the stdio STEP geometry codec; an open surface is refused by name.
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
