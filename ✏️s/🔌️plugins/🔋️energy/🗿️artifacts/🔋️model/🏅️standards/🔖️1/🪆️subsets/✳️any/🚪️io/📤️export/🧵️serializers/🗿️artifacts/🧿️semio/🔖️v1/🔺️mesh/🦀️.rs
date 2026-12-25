//! 🔺️ model -> `s.stdio.semio@v1/mesh`: metres, `y` up (glTF), so `(x, y, z)` is written `(x, z, -y)`. One mesh per zone, one primitive per
//! surface (its windows cut out) and per window; the material id tags the surface class.

use super::{class_tag, loss, newell, openings, physics_losses, plain_model, Ids};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_geometry::{triangulation::triangulate, Point};
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba};
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};

/// 🏷️ The material id prefix of energy class tags.
pub const MATERIAL_PREFIX: &str = "energy-";

/// 🧭️ Two in-plane axes whose cross product is the unit normal.
pub fn plane_axes(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let helper = if normal[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let u = cross(helper, normal);
    let length = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = [u[0] / length, u[1] / length, u[2] / length];
    (u, cross(normal, u))
}

/// 📏️ Whether triangles of `covered` area fill the outline minus its cuts.
fn covers(covered: f64, outline: &[Point], cuts: &[Vec<Point>]) -> bool {
    let area = |ring: &[Point]| ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| (a.x - ring[0].x) * (b.y - ring[0].y) - (b.x - ring[0].x) * (a.y - ring[0].y)).sum::<f64>().abs() / 2.0;
    let whole = area(outline);
    (covered - (whole - cuts.iter().map(|cut| area(cut)).sum::<f64>())).abs() <= 1e-6 * whole.max(1.0)
}

fn primitive(id: String, tag: &str, outer: &[[f64; 3]], holes: &[Vec<[f64; 3]>], diagnostics: &mut Vec<Diagnostic>) -> Option<SemioPrimitive> {
    let Some(normal) = newell(outer) else {
        diagnostics.push(loss("energy.hub.degenerate-surface", format!("{id:?} encloses no area and is left out")));
        return None;
    };
    let (u, v) = plane_axes(normal);
    let flat = |ring: &[[f64; 3]]| ring.iter().map(|p| Point::new(p[0] * u[0] + p[1] * u[1] + p[2] * u[2], p[0] * v[0] + p[1] * v[1] + p[2] * v[2])).collect::<Vec<_>>();
    let (outline, cuts) = (flat(outer), holes.iter().map(|hole| flat(hole)).collect::<Vec<_>>());
    let triangulation = triangulate(&outline, &cuts);
    if !covers(triangulation.area(), &outline, &cuts) || triangulation.triangles.is_empty() {
        diagnostics.push(loss("energy.hub.untriangulable-surface", format!("{id:?} cannot be split into triangles that cover it exactly and is left out")));
        return None;
    }
    let positions = outer.iter().chain(holes.iter().flatten()).map(|[x, y, z]| SemioPoint3 { x: *x, y: *z, z: -*y }).collect();
    let indices = triangulation.triangles.iter().flatten().copied().collect();
    Some(SemioPrimitive { id, topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices, material_id: Some(format!("{MATERIAL_PREFIX}{tag}")) })
}

/// 🔺️ The zone meshes of an energy model.
pub fn mesh_of(snapshot: &EnergyModelSnapshot) -> Result<(SemioMeshSnapshot, Vec<Diagnostic>), ValueError> {
    let model = plain_model(snapshot)?;
    let mut diagnostics = physics_losses(&model);
    let mut hub = SemioMeshSnapshot::default();
    let (mut zone_ids, mut primitive_ids) = (Ids::default(), Ids::default());
    for zone in &model.zones {
        let mut primitives = Vec::new();
        for surface in model.surfaces.iter().filter(|surface| surface.zone_id == zone.id) {
            let openings = openings(&model, surface, &mut diagnostics);
            let holes: Vec<Vec<[f64; 3]>> = openings.iter().map(|opening| opening.ring.clone()).collect();
            primitives.extend(primitive(primitive_ids.take(&surface.name, "surface", surface.id.0), class_tag(surface.class), &surface.vertices_m, &holes, &mut diagnostics));
            for opening in &openings {
                primitives.extend(primitive(primitive_ids.take(&opening.window.name, "window", opening.window.id.0), "window", &opening.ring, &[], &mut diagnostics));
            }
        }
        hub.meshes.push(SemioMesh { id: zone_ids.take(&zone.name, "zone", zone.id.0), primitives });
    }
    for material in hub.meshes.iter().flat_map(|mesh| &mesh.primitives).filter_map(|primitive| primitive.material_id.clone()).collect::<std::collections::BTreeSet<_>>() {
        hub.materials.push(SemioMaterial { id: material, base_color: SemioRgba { r: 0.8, g: 0.8, b: 0.8, a: 1.0 }, metallic: 0.0, roughness: 1.0, ..Default::default() });
    }
    diagnostics.push(loss("energy.hub.boundary-dropped", "boundary conditions, exposure, multipliers, zone volumes and window optics are not carried by a mesh"));
    Ok((hub, diagnostics))
}
