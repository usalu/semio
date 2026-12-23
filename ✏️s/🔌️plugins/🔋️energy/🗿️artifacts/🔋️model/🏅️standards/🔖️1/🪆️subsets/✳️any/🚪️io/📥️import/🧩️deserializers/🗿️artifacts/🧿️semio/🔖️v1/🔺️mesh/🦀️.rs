//! 🔺️ `s.stdio.semio@v1/mesh` -> model: metres, `y` up, so `(x, y, z)` is read `(x, -z, y)`. A mesh is a zone, each planar connected patch of
//! triangles a surface, a patch tagged `energy-window` a window in the host whose hole it fills.

use super::{gaps, surface, window, zone, EntityIds};
use crate::export::semio::{class_of_tag, loss, mesh::MATERIAL_PREFIX, newell};
use crate::model::{EntityId, Model, SurfaceClass};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use std::collections::{BTreeMap, BTreeSet};

/// 🧭️ Roof above 45 degrees up, floor below 45 degrees down, else a wall.
pub fn class_by_tilt(normal: Option<[f64; 3]>) -> SurfaceClass {
    match normal {
        Some([_, _, z]) if z > std::f64::consts::FRAC_1_SQRT_2 => SurfaceClass::Roof,
        Some([_, _, z]) if z < -std::f64::consts::FRAC_1_SQRT_2 => SurfaceClass::Floor,
        _ => SurfaceClass::ExteriorWall,
    }
}

struct Patch {
    rings: Vec<Vec<usize>>,
    triangles: Vec<[usize; 3]>,
}

struct Welded {
    points: Vec<[f64; 3]>,
    patches: Vec<Patch>,
}

fn triangles(primitive: &SemioPrimitive) -> Option<Vec<[u32; 3]>> {
    let indices: Vec<u32> = if primitive.indices.is_empty() { (0..primitive.positions.len() as u32).collect() } else { primitive.indices.clone() };
    Some(match primitive.topology {
        SemioTopology::Triangles => indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        SemioTopology::TriangleStrip => indices.windows(3).enumerate().map(|(n, t)| if n % 2 == 0 { [t[0], t[1], t[2]] } else { [t[1], t[0], t[2]] }).collect(),
        SemioTopology::TriangleFan => indices.get(1..).unwrap_or_default().windows(2).map(|t| [indices[0], t[0], t[1]]).collect(),
        _ => return None,
    })
}

fn root(parents: &mut [usize], mut node: usize) -> usize {
    while parents[node] != node {
        parents[node] = parents[parents[node]];
        node = parents[node];
    }
    node
}

fn loops(triangles: &[[usize; 3]]) -> Option<Vec<Vec<usize>>> {
    let mut edges = BTreeSet::new();
    for [a, b, c] in triangles {
        for (from, to) in [(*a, *b), (*b, *c), (*c, *a)] {
            if !edges.remove(&(to, from)) && !edges.insert((from, to)) {
                return None;
            }
        }
    }
    let mut next = BTreeMap::new();
    for (from, to) in edges {
        if next.insert(from, to).is_some() {
            return None;
        }
    }
    let mut rings = Vec::new();
    while let Some((&start, _)) = next.iter().next() {
        let (mut ring, mut at) = (Vec::new(), start);
        while let Some(to) = next.remove(&at) {
            ring.push(at);
            at = to;
        }
        if at != start {
            return None;
        }
        rings.push(ring);
    }
    Some(rings)
}

fn weld(primitive: &SemioPrimitive) -> Option<Welded> {
    let source = triangles(primitive)?;
    let mut points = Vec::new();
    let mut seen = BTreeMap::new();
    let mut corner = |index: u32| -> Option<usize> {
        let p = primitive.positions.get(index as usize)?;
        let point = [p.x + 0.0, -p.z + 0.0, p.y + 0.0];
        if point.iter().any(|value| !value.is_finite()) {
            return None;
        }
        Some(*seen.entry(point.map(f64::to_bits)).or_insert_with(|| {
            points.push(point);
            points.len() - 1
        }))
    };
    let mut corners = Vec::new();
    for [a, b, c] in source {
        corners.push([corner(a)?, corner(b)?, corner(c)?]);
    }
    let normals: Vec<Option<[f64; 3]>> = corners.iter().map(|t| newell(&t.map(|index| points[index]))).collect();
    let mut parents: Vec<usize> = (0..corners.len()).collect();
    let mut edges: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (index, [a, b, c]) in corners.iter().enumerate() {
        for (from, to) in [(*a, *b), (*b, *c), (*c, *a)] {
            let Some(other) = edges.insert((from.min(to), from.max(to)), index) else { continue };
            if let (Some(left), Some(right)) = (normals[index], normals[other]) {
                if left[0] * right[0] + left[1] * right[1] + left[2] * right[2] > 1.0 - 1e-9 {
                    let (x, y) = (root(&mut parents, index), root(&mut parents, other));
                    parents[x] = y;
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<[usize; 3]>> = BTreeMap::new();
    for (index, triangle) in corners.iter().enumerate() {
        if normals[index].is_some() {
            groups.entry(root(&mut parents, index)).or_default().push(*triangle);
        }
    }
    let mut patches = Vec::new();
    for group in groups.into_values() {
        match loops(&group) {
            Some(mut rings) => {
                let measure = |ring: &Vec<usize>| super::area(&ring.iter().map(|index| points[*index]).collect::<Vec<_>>());
                rings.sort_by(|a, b| measure(b).total_cmp(&measure(a)));
                patches.push(Patch { rings, triangles: group });
            }
            None => patches.extend(group.into_iter().map(|triangle| Patch { rings: vec![triangle.to_vec()], triangles: vec![triangle] })),
        }
    }
    Some(Welded { points, patches })
}

fn same_points(left: &[[f64; 3]], right: &[[f64; 3]]) -> bool {
    let key = |ring: &[[f64; 3]]| ring.iter().map(|point| point.map(f64::to_bits)).collect::<BTreeSet<_>>();
    left.len() == right.len() && key(left) == key(right)
}

/// 🔺️ The energy model a zone mesh states.
pub fn energy_of(hub: &SemioMeshSnapshot) -> Result<(EnergyModelSnapshot, Vec<Diagnostic>), ValueError> {
    let mut model = Model::default();
    let mut diagnostics = Vec::new();
    let (mut zone_ids, mut surface_ids, mut window_ids) = (EntityIds::default(), EntityIds::default(), EntityIds::default());
    for mesh in &hub.meshes {
        let zone_id = zone_ids.take(None);
        model.zones.push(zone(zone_id, mesh.id.clone()));
        let (mut faces, mut panes) = (Vec::new(), Vec::new());
        for primitive in &mesh.primitives {
            let tag = primitive.material_id.as_deref().and_then(|id| id.strip_prefix(MATERIAL_PREFIX));
            let Some(welded) = weld(primitive) else {
                diagnostics.push(loss("energy.import.primitive-skipped", format!("primitive {:?} is not made of finite triangles and is not imported", primitive.id)));
                continue;
            };
            let count = welded.patches.len();
            for (index, patch) in welded.patches.into_iter().enumerate() {
                let name = if count == 1 { primitive.id.clone() } else { format!("{}#{index}", primitive.id) };
                let ring = |ring: &[usize]| ring.iter().map(|index| welded.points[*index]).collect::<Vec<_>>();
                let rings: Vec<Vec<[f64; 3]>> = patch.rings.iter().map(|one| ring(one)).collect();
                let triangles: Vec<Vec<[f64; 3]>> = patch.triangles.iter().map(|one| ring(one)).collect();
                if tag == Some("window") {
                    panes.push((name, rings[0].clone()));
                } else {
                    faces.push((name, tag.and_then(class_of_tag), rings, triangles));
                }
            }
        }
        let mut hosted = Vec::new();
        for (name, outline) in panes {
            let host = faces.iter().position(|(_, _, rings, _)| rings.iter().skip(1).any(|hole| same_points(hole, &outline)));
            match host {
                Some(host) => {
                    let position = faces[host].2.iter().skip(1).position(|hole| same_points(hole, &outline)).map(|position| position + 1);
                    if let Some(position) = position {
                        faces[host].2.remove(position);
                    }
                    hosted.push((host, name, outline));
                }
                None => diagnostics.push(loss("energy.import.window-without-host", format!("window patch {name:?} fills no hole of a surface and is not imported"))),
            }
        }
        let mut hosts: BTreeMap<usize, EntityId> = BTreeMap::new();
        for (index, (name, class, rings, triangles)) in faces.into_iter().enumerate() {
            let class = class.unwrap_or_else(|| {
                diagnostics.push(loss("energy.import.class-derived", format!("surface {name:?} states no class; it is read from its tilt")));
                class_by_tilt(newell(&rings[0]))
            });
            if rings.len() == 1 {
                let id = surface_ids.take(None);
                hosts.insert(index, id);
                model.surfaces.push(surface(id, name, zone_id, class, rings.into_iter().next().unwrap_or_default()));
            } else {
                diagnostics.push(loss("energy.import.hole-split", format!("surface {name:?} has an open hole; it is imported as its triangles")));
                for (part, triangle) in triangles.into_iter().enumerate() {
                    let id = surface_ids.take(None);
                    hosts.entry(index).or_insert(id);
                    model.surfaces.push(surface(id, format!("{name}#{part}"), zone_id, class, triangle));
                }
            }
        }
        for (host, name, outline) in hosted {
            if let Some(id) = hosts.get(&host) {
                model.fenestrations.push(window(window_ids.take(None), name, *id, outline));
            }
        }
    }
    if !model.surfaces.is_empty() {
        diagnostics.push(loss("energy.import.boundary-missing", "the mesh states no boundary conditions or exposure; every surface faces outdoor air without sun or wind"));
    }
    if !model.zones.is_empty() {
        diagnostics.push(loss("energy.import.zone-attributes-missing", "the mesh states no zone volume or conditioning"));
    }
    if !model.fenestrations.is_empty() {
        diagnostics.push(loss("energy.import.window-optics-missing", "the mesh states no U value, SHGC or VLT of its windows"));
    }
    diagnostics.extend(gaps(&model));
    Ok((EnergyModelSnapshot::from_model(&model)?, diagnostics))
}
