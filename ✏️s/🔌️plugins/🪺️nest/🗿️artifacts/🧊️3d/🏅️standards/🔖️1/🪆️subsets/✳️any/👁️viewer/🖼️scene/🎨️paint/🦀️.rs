//! 🎨️ The `World3dScene` of a layout in scene metres: container cages, obstacles, part meshes, markers that tell pinned, held and faulty copies apart without colour, the section plane and the measuring tape.

use super::*;
use semio_framework_pack_json::{json, ArtifactCanonicalJsonNode, ArtifactCanonicalJsonScalarBytes};
use semio_plugin::{world3d_camera_projection_json, world3d_projection_pose, World3dAnnotation, World3dAnnotationLayer, World3dDimension, World3dMarker, World3dMarkerShape, World3dScene, World3dSection, World3dText, World3dTone, WorldProjectionConfig, WORLD3D_ANNOTATIONS_MAX};

/// 📏️ Scene units per millimetre.
pub const UNIT: f64 = 0.001;
const BAR: f64 = 4.0;
const CYLINDER_SIDES: usize = 24;
const CONTAINER_EDGES: usize = 600;
const UNIT_MESH: &str = "nest:unit";

/// 🎥️ An orbit camera in millimetres; a `distance` of `0` frames the containers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Orbit {
    pub target: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
}

/// 🖍️ What one client sees beyond the document.
#[derive(Clone, Debug, Default)]
pub struct Marks<'a> {
    pub selected: BTreeSet<String>,
    pub held: BTreeSet<String>,
    pub peer_held: BTreeSet<String>,
    pub waiting_drag: BTreeMap<PlacementKey, V3>,
    pub preview: &'a [Placement3d],
    pub has_preview: bool,
    pub preview_order: &'a [PlacementKey],
    pub preview_faulty: BTreeSet<String>,
    pub measure: Vec<V3>,
    pub measure_selection: bool,
    pub labels: bool,
    pub load_step: usize,
    pub waiting_page: u32,
    pub target_reveal: Option<&'a str>,
    pub section: Option<(usize, f64)>,
}

fn metres(v: V3) -> V3 {
    v.map(|c| c * UNIT)
}

fn bin_extent(bins: &[Bin]) -> (V3, V3) {
    if bins.is_empty() {
        return ([0.0; 3], [1000.0; 3]);
    }
    bins.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), bin| ([0, 1, 2].map(|i| min[i].min(bin.min[i])), [0, 1, 2].map(|i| max[i].max(bin.max[i]))))
}

/// 📦️ The bounds of the cages in the placement projection.
pub fn extent(document: &Nest3dSnapshot, rows: &[Placement3d], children: Option<&ViewerChildMeshes>) -> (V3, V3) {
    bin_extent(&bins_for_with(document, rows, children))
}

/// 🎯️ The cages and the working layout on the current waiting page for an explicit camera frame.
pub fn frame_extent(document: &Nest3dSnapshot, rows: &[Placement3d], marks: &Marks<'_>, children: Option<&ViewerChildMeshes>) -> (V3, V3) {
    let bins = bins_for_reveal(document, rows, children, marks.target_reveal);
    let bounds = bin_extent(&bins);
    if marks.load_step != 0 { return bounds; }
    visible_in_with(document, marks, rows, &bins, children).iter().fold(bounds, |(min, max), body| (
        [0, 1, 2].map(|axis| min[axis].min(body.min[axis])),
        [0, 1, 2].map(|axis| max[axis].max(body.max[axis])),
    ))
}

fn camera_at((min, max): (V3, V3), orbit: &Orbit) -> String {
    let projection = WorldProjectionConfig::default();
    if orbit.distance.is_finite() && orbit.distance > 0.0 {
        let pitch = orbit.pitch.clamp(-1.5, 1.5);
        let direction = [pitch.cos() * orbit.yaw.sin(), -pitch.cos() * orbit.yaw.cos(), pitch.sin()];
        let target = metres(orbit.target);
        let position = [0, 1, 2].map(|i| target[i] + direction[i] * orbit.distance * UNIT);
        return world3d_camera_projection_json(position, target, Some([0.0, 0.0, 1.0]), 1.0, &projection);
    }
    let target = metres([0, 1, 2].map(|i| (min[i] + max[i]) / 2.0));
    let span = (0..3).map(|i| (max[i] - min[i]) * UNIT).fold(1.0, f64::max);
    let (position, up) = world3d_projection_pose(&projection, target, span * 2.2);
    world3d_camera_projection_json(position, target, Some(up), 1.0, &projection)
}

fn normals(positions: &[f64], indices: &[u32]) -> Vec<f64> {
    let mut normals = vec![0.0; positions.len()];
    let corner = |i: u32| [0, 1, 2].map(|k| positions[3 * i as usize + k]);
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [corner(t[0]), corner(t[1]), corner(t[2])];
        let [u, v] = [[0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k])];
        let face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        for &i in t {
            for k in 0..3 {
                normals[3 * i as usize + k] += face[k];
            }
        }
    }
    for normal in normals.chunks_exact_mut(3) {
        let length = normal[0].hypot(normal[1]).hypot(normal[2]);
        if length.is_finite() && length > f64::EPSILON {
            normal.iter_mut().for_each(|c| *c /= length);
        } else {
            normal.copy_from_slice(&[0.0, 0.0, 1.0]);
        }
    }
    normals
}

fn write_mesh_array<'a>(out: &mut String, values: impl IntoIterator<Item = ArtifactCanonicalJsonNode<'a>>) {
    out.push('[');
    let mut scalar = ArtifactCanonicalJsonScalarBytes { bytes: [0; 64], length: 0 };
    for (index, node) in values.into_iter().enumerate() {
        if index != 0 { out.push(','); }
        match scalar.write_node(node) {
            Ok(_) => out.push_str(std::str::from_utf8(&scalar.bytes[..scalar.length]).expect("canonical number encodes as ASCII")),
            Err(_) => out.push_str("null"),
        }
    }
    out.push(']');
}

fn write_mesh_entry(out: &mut String, id: &str, positions: &[f64], indices: &[u32], colour: [u8; 4]) {
    let count = positions.len() / 3;
    if count == 0 || !positions.len().is_multiple_of(3) || !indices.len().is_multiple_of(3)
        || positions.iter().any(|value| !value.is_finite()) || indices.iter().any(|&index| index as usize >= count)
    {
        return;
    }
    if out.len() > 1 { out.push(','); }
    out.push_str("{\"id\":");
    out.push_str(&semio_framework_pack_json::to_string(&json!(id)));
    out.push_str(",\"data\":{\"positions\":");
    write_mesh_array(out, positions.iter().copied().map(ArtifactCanonicalJsonNode::F64));
    out.push_str(",\"normals\":");
    write_mesh_array(out, normals(positions, indices).into_iter().map(ArtifactCanonicalJsonNode::F64));
    out.push_str(",\"colors\":");
    let rgba = colour.map(|value| ArtifactCanonicalJsonNode::F64(f64::from(value) / 255.0));
    write_mesh_array(out, (0..count).flat_map(|_| rgba));
    out.push_str(",\"indices\":");
    write_mesh_array(out, indices.iter().map(|&index| ArtifactCanonicalJsonNode::U64(u64::from(index))));
    out.push_str(",\"uvs\":[]}}");
}

/// 🥽️ One mesh per part in millimetres, and the unit box every bar and obstacle stretches.
pub fn meshes_json(document: &Nest3dSnapshot) -> String {
    meshes_json_with(document, None)
}

fn meshes_json_with(document: &Nest3dSnapshot, children: Option<&ViewerChildMeshes>) -> String {
    meshes_json_for(document.parts.iter(), children)
}

fn meshes_json_for<'a>(parts: impl IntoIterator<Item = &'a Part3d>, children: Option<&ViewerChildMeshes>) -> String {
    let mut meshes = String::from("[");
    if let Ok(unit) = export::part_mesh(&Part3d { shape: Shape3d::Box { width: 1.0, depth: 1.0, height: 1.0 }, ..Part3d::default() }) {
        write_mesh_entry(&mut meshes, UNIT_MESH, &unit.positions, &unit.indices, [128, 128, 128, 255]);
    }
    for part in parts {
        let id = format!("part:{}", part.id);
        let colour = part.color.map_or([150, 170, 190, 255], |c| [c.r, c.g, c.b, c.a]);
        match (&part.shape, children) {
            (Shape3d::Mesh { positions, indices }, _) => write_mesh_entry(&mut meshes, &id, positions, indices, colour),
            (Shape3d::MeshChild { .. }, Some(children)) => {
                if let Some(mesh) = children.parts.get(&part.id) {
                    write_mesh_entry(&mut meshes, &id, &mesh.positions, &mesh.indices, colour);
                }
            }
            _ => {
                let (positions, indices) = part_mesh(part);
                write_mesh_entry(&mut meshes, &id, &positions, &indices, colour);
            }
        }
    }
    meshes.push(']');
    meshes
}

fn record(id: &str, target: &str, mesh: &str, position: V3, rotation: [f64; 4], scale: V3, label: &str) -> semio_framework_pack_json::Value {
    let granularity = selection_granularity(target);
    json!({ "id": id, "interactionId": target, "interactionGranularityId": granularity, "hoverTargets": [{ "granularity": granularity, "id": target }], "meshId": mesh, "position": metres(position).to_vec(), "rotation": rotation.to_vec(), "scale": scale.map(|s| s * UNIT).to_vec(), "label": label })
}

fn bar(id: String, target: &str, from: V3, to: V3, thickness: f64) -> semio_framework_pack_json::Value {
    let along = [0, 1, 2].map(|i| to[i] - from[i]);
    let length = along.iter().map(|c| c * c).sum::<f64>().sqrt();
    let turn = if length < 1e-9 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        let axis = [0.0, -along[2] / length, along[1] / length];
        axis_angle(axis, (along[0] / length).clamp(-1.0, 1.0).acos()).unwrap_or(if along[0] < 0.0 { [0.0, 0.0, 1.0, 0.0] } else { [0.0, 0.0, 0.0, 1.0] })
    };
    let half = rotate(turn, [0.0, thickness / 2.0, thickness / 2.0]);
    record(&id, target, UNIT_MESH, [0, 1, 2].map(|i| from[i] - half[i]), turn, [length, thickness, thickness], "")
}

fn box_edges(min: V3, max: V3) -> impl Iterator<Item = (V3, V3)> {
    (0..8usize).flat_map(move |corner| {
        (0..3).filter(move |axis| corner >> axis & 1 == 0).map(move |axis| {
            let point = |c: usize| [0, 1, 2].map(|i| if c >> i & 1 == 1 { max[i] } else { min[i] });
            (point(corner), point(corner | 1 << axis))
        })
    })
}

fn container_edges(container: &Container3d) -> Vec<(V3, V3)> {
    container_edges_with(container, None)
}

fn mesh_cage(positions: &[f64], indices: &[u32], scale: [f64; 3]) -> Vec<(V3, V3)> {
    let Some((min, _)) = export::scaled_mesh_bounds(positions, scale) else { return Vec::new() };
    let corner = |i: u32| [0, 1, 2].map(|k| {
        let value = positions[3 * i as usize + k];
        if scale[k] == 1.0 { value } else { min[k] + (value - min[k]) * scale[k] }
    });
    let mut edges = BTreeSet::new();
    for triangle in indices.chunks_exact(3) {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]];
        if a.max(b).max(c) as usize >= positions.len() / 3 { continue; }
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let edge = (from.min(to), from.max(to));
            if edges.len() == CONTAINER_EDGES && edges.last().is_some_and(|last| edge >= *last) { continue; }
            edges.insert(edge);
            if edges.len() > CONTAINER_EDGES { edges.pop_last(); }
        }
    }
    edges.into_iter().map(|(a, b)| (corner(a), corner(b))).collect()
}

fn container_edges_with(container: &Container3d, children: Option<&ViewerChildMeshes>) -> Vec<(V3, V3)> {
    match &container.shape {
        ContainerShape3d::Cylinder { radius, height } => (0..CYLINDER_SIDES)
            .flat_map(|side| {
                let point = |s: usize, z: f64| {
                    let angle = std::f64::consts::TAU * s as f64 / CYLINDER_SIDES as f64;
                    [radius + radius * angle.cos(), radius + radius * angle.sin(), z]
                };
                let mut edges = vec![(point(side, 0.0), point(side + 1, 0.0)), (point(side, *height), point(side + 1, *height))];
                if side % 6 == 0 {
                    edges.push((point(side, 0.0), point(side, *height)));
                }
                edges
            })
            .collect(),
        ContainerShape3d::Mesh { positions, indices, scale, .. } => mesh_cage(positions, indices, *scale),
        ContainerShape3d::MeshChild { child, scale } => {
            if let Some(children) = children {
                return children.containers.get(&container.id).map_or_else(Vec::new, |mesh| mesh_cage(&mesh.positions, &mesh.indices, *scale));
            }
            let Ok((vertices, triangles)) = resolve_mesh_child(child) else { return Vec::new() };
            let positions: Vec<_> = vertices.into_iter().flatten().collect();
            let indices: Vec<_> = triangles.into_iter().flatten().collect();
            mesh_cage(&positions, &indices, *scale)
        }
        ContainerShape3d::Box { .. } => {
            let (min, max) = container_bounds(container);
            box_edges(min, max).collect()
        }
    }
}

/// 🧱️ The bodies visible at a loading step: every body while the step is `0`, else the first copies of the sequence.
pub fn visible(document: &Nest3dSnapshot, marks: &Marks<'_>) -> Vec<Body> {
    let rows = displayed_rows(document, marks);
    visible_in(document, marks, rows, &bins_for(document, rows))
}

fn displayed_rows<'a>(document: &'a Nest3dSnapshot, marks: &Marks<'a>) -> &'a [Placement3d] {
    if !marks.has_preview { &document.placements } else { marks.preview }
}

fn apply_waiting_drag(bodies: &mut [Body], positions: &BTreeMap<PlacementKey, V3>) {
    if positions.is_empty() { return; }
    for body in bodies.iter_mut().filter(|body| body.staged) {
        let Some(&next) = positions.get(&body.row.placement_key()) else { continue };
        let old = [body.row.pose.x, body.row.pose.y, body.row.pose.z];
        let shift = |point: V3| std::array::from_fn(|axis| point[axis] + (next[axis] - old[axis]));
        let (min, max) = (shift(body.min), shift(body.max));
        if min.into_iter().chain(max).any(|coordinate| !coordinate.is_finite()) { continue; }
        body.min = min;
        body.max = max;
        [body.row.pose.x, body.row.pose.y, body.row.pose.z] = next;
    }
}

fn visible_in(document: &Nest3dSnapshot, marks: &Marks<'_>, rows: &[Placement3d], bins: &[Bin]) -> Vec<Body> {
    visible_in_with(document, marks, rows, bins, None)
}

fn visible_in_with(document: &Nest3dSnapshot, marks: &Marks<'_>, rows: &[Placement3d], bins: &[Bin], children: Option<&ViewerChildMeshes>) -> Vec<Body> {
    if marks.load_step == 0 {
        let selected: Vec<_> = if marks.waiting_drag.is_empty() { marks.selected.iter().cloned().collect() } else { marks.waiting_drag.keys().map(key_id).collect() };
        let mut all = bodies_in_with(document, rows, bins, &selected, marks.waiting_page, children);
        apply_waiting_drag(&mut all, &marks.waiting_drag);
        return all;
    }
    let order = if !marks.has_preview { sequence(document, children) } else { complete_sequence(rows, marks.preview_order.to_vec()) };
    let loaded: BTreeSet<_> = order.into_iter().take(marks.load_step).collect();
    let rows: Vec<_> = rows.iter().filter(|row| loaded.contains(&row.placement_key())).cloned().collect();
    projected_bodies(document, &rows, bins, None, children)
}

fn instances(document: &Nest3dSnapshot, bins: &[Bin], bodies: &[Body], children: Option<&ViewerChildMeshes>) -> Vec<semio_framework_pack_json::Value> {
    instances_with_reveal(document, bins, bodies, children, None)
}

fn instances_with_reveal(document: &Nest3dSnapshot, bins: &[Bin], bodies: &[Body], children: Option<&ViewerChildMeshes>, reveal: Option<&str>) -> Vec<semio_framework_pack_json::Value> {
    let mut out = Vec::new();
    let mut cages = BTreeMap::new();
    for bin in bins {
        let Some(container) = document.container(&bin.container_id) else { continue };
        let target = format!("container:{}", container.id);
        let copy_target = target_copy_id(&container.id, bin.copy);
        let interaction = if reveal == Some(copy_target.as_str()) { copy_target.as_str() } else { target.as_str() };
        let shift = |p: V3| [0, 1, 2].map(|i| p[i] + bin.offset[i]);
        let edges = cages.entry(container.id.as_str()).or_insert_with(|| container_edges_with(container, children));
        for (index, &(from, to)) in edges.iter().enumerate() {
            out.push(bar(format!("{target}@{}/{index}", bin.copy), interaction, shift(from), shift(to), BAR));
        }
        for obstacle in &container.obstacles {
            let obstacle_target = obstacle_key(&container.id, &obstacle.id);
            out.push(record(&format!("{obstacle_target}@{}", bin.copy), &obstacle_target, UNIT_MESH, shift([obstacle.x, obstacle.y, obstacle.z]), [0.0, 0.0, 0.0, 1.0], [obstacle.width, obstacle.depth, obstacle.height], &obstacle.id));
        }
    }
    for body in bodies {
        let Some(part) = document.parts.get(body.part) else { continue };
        let pose = &body.row.pose;
        out.push(record(&body.id, &body.id, &format!("part:{}", part.id), [pose.x + body.offset[0], pose.y + body.offset[1], pose.z + body.offset[2]], [pose.qx, pose.qy, pose.qz, pose.qw], [1.0; 3], &crate::scene::copy_label(&body.row.placement_key())));
        if body.row.pinned || (body.staged && document.is_waiting_reserved(&body.row.placement_key())) {
            for (index, (from, to)) in box_edges(body.min, body.max).enumerate() {
                out.push(bar(format!("{}/pin{index}", body.id), &body.id, from, to, BAR * 2.0));
            }
        }
    }
    out
}

fn marker(id: String, at: V3, shape: World3dMarkerShape, tone: World3dTone, en: String, de: String) -> World3dAnnotation {
    World3dAnnotation::Marker(World3dMarker { id, position: metres(at), shape, axis: None, text: World3dText::new(en, de), tone, color: None })
}

/// 📏️ The first two visible, selected copy centres whose coordinates can be measured.
pub fn selection_measurement(bodies: &[Body], selected: impl Fn(&str) -> bool) -> Option<[V3; 2]> {
    let mut centres = bodies.iter().filter(|body| selected(&body.id)).map(Body::centre)
        .filter(|centre| centre.iter().all(|coordinate| coordinate.is_finite()));
    Some([centres.next()?, centres.next()?])
}

/// 📐️ A command's measurement from the same projection as the viewport.
pub fn layout_measurement(document: &Nest3dSnapshot, rows: &[Placement3d], marks: &Marks<'_>, children: Option<&ViewerChildMeshes>) -> Option<[V3; 2]> {
    let bins = bins_for_reveal(document, rows, children, marks.target_reveal);
    selection_measurement(&visible_in_with(document, marks, rows, &bins, children), |id| marks.selected.contains(id))
}

/// 🏷️ The measuring tape and markers for faults, active copies and pins, in display priority.
pub fn annotations(document: &Nest3dSnapshot, bodies: &[Body], marks: &Marks<'_>, faulty: &BTreeSet<String>) -> Vec<World3dAnnotation> {
    let mut out = Vec::new();
    let endpoints = match marks.measure.as_slice() {
        [from, to] => Some([*from, *to]),
        [] if marks.measure_selection => selection_measurement(bodies, |id| marks.selected.contains(id)),
        _ => None,
    };
    if let Some([from, to]) = endpoints {
        let [dx, dy, dz] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
        let length = dx.hypot(dy).hypot(dz);
        if length.is_finite() {
            let text = format!("{length:.1} mm");
            out.push(World3dAnnotation::Dimension(World3dDimension { id: "measure".into(), from: metres(from), to: metres(to), offset: [0.0, 0.0, 0.05], text: World3dText::new(text.clone(), text.replace('.', ",")), tone: World3dTone::Info, color: None }));
        }
    }
    let is_active = |id: &str| marks.held.contains(id) || marks.peer_held.contains(id) || (marks.labels && marks.selected.contains(id));
    let faults = bodies.iter().filter(|body| faulty.contains(&body.id));
    let active = bodies.iter().filter(|body| is_active(&body.id) && !faulty.contains(&body.id));
    let reserved = |body: &Body| body.staged && document.is_waiting_reserved(&body.row.placement_key());
    let pins = bodies.iter().filter(|body| (body.row.pinned || reserved(body)) && !faulty.contains(&body.id) && !is_active(&body.id));
    let remaining = WORLD3D_ANNOTATIONS_MAX.saturating_sub(out.len());
    for body in faults.chain(active).chain(pins).take(remaining) {
        let id = &body.id;
        let label = crate::scene::copy_label(&body.row.placement_key());
        let top = [body.centre()[0], body.centre()[1], body.max[2]];
        let (mut flags, mut shape, mut tone) = (Vec::new(), World3dMarkerShape::Dot, World3dTone::Neutral);
        if reserved(body) {
            flags.push(("[P]", "waiting · pinned", "wartend · fixiert"));
            shape = World3dMarkerShape::Cross;
        } else if body.row.pinned {
            flags.push(("[P]", "pinned", "fixiert"));
            shape = World3dMarkerShape::Cross;
        }
        if marks.held.contains(id) {
            flags.push(("[H]", "held", "gehalten"));
            (shape, tone) = (World3dMarkerShape::Ring, World3dTone::Primary);
        }
        if marks.peer_held.contains(id) {
            flags.push(("[H*]", "held by someone else", "von anderen gehalten"));
            (shape, tone) = (World3dMarkerShape::Ring, World3dTone::Secondary);
        }
        if faulty.contains(id) {
            flags.push(("!", "breaks a rule", "verletzt eine Regel"));
            tone = World3dTone::Danger;
        }
        let symbols = flags.iter().map(|flag| flag.0).collect::<Vec<_>>().join(" ");
        let words = |german: bool| flags.iter().map(|flag| if german { flag.2 } else { flag.1 }).collect::<Vec<_>>().join(", ");
        out.push(marker(format!("mark:{id}"), top, shape, tone, format!("{symbols} {label} {}", words(false)).trim().to_string(), format!("{symbols} {label} {}", words(true)).trim().to_string()));
    }
    out
}

fn section((min, max): (V3, V3), axis: usize, fraction: f64) -> World3dSection {
    let mut origin = [0.0; 3];
    origin[axis] = (min[axis] + (max[axis] - min[axis]) * fraction.clamp(0.0, 1.0)) * UNIT;
    let mut normal = [0.0; 3];
    normal[axis] = 1.0;
    World3dSection::new(origin, normal).capped(World3dTone::Neutral)
}

/// 🌍️ The scene of a layout; `selection` is the finished selection lane of the caller.
pub fn world(document: &Nest3dSnapshot, orbit: &Orbit, marks: &Marks<'_>, selection: String) -> World3dScene {
    world_with_children(document, orbit, marks, selection, None)
}

pub fn world_with_children(document: &Nest3dSnapshot, orbit: &Orbit, marks: &Marks<'_>, selection: String, children: Option<&ViewerChildMeshes>) -> World3dScene {
    world_with_projection(document, marks, children, |_, _, _| (*orbit, selection))
}

/// 📐️ Builds the scene and derives view controls from the same visible geometry.
pub fn world_with_projection(
    document: &Nest3dSnapshot,
    marks: &Marks<'_>,
    children: Option<&ViewerChildMeshes>,
    view: impl FnOnce((V3, V3), &[Bin], &[Body]) -> (Orbit, String),
) -> World3dScene {
    let rows = displayed_rows(document, marks);
    let bins = bins_for_reveal(document, rows, children, marks.target_reveal);
    let bounds = bin_extent(&bins);
    let bodies = visible_in_with(document, marks, rows, &bins, children);
    let (orbit, selection) = view(bounds, &bins, &bodies);
    let instances = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(instances_with_reveal(document, &bins, &bodies, children, marks.target_reveal)));
    let part_indices: BTreeSet<_> = bodies.iter().map(|body| body.part).collect();
    let parts = part_indices.into_iter().filter_map(|index| document.parts.get(index));
    let mut scene = World3dScene::base(camera_at(bounds, &orbit), meshes_json_for(parts, children), instances, selection);
    let committed_faults;
    let faulty = if !marks.has_preview {
        committed_faults = violating(&violations_with_capture(document, children));
        &committed_faults
    } else {
        &marks.preview_faulty
    };
    let items = annotations(document, &bodies, marks, faulty);
    scene.annotations = (!items.is_empty()).then(|| World3dAnnotationLayer::new(items));
    if let Some((axis, fraction)) = marks.section {
        scene.modelling_options.get_or_insert_with(Default::default).section = Some(section(bounds, axis, fraction));
    }
    scene
}

#[cfg(test)]
mod mesh_scale_tests {
    use super::*;

    #[test]
    fn revealed_target_cage_exposes_its_physical_copy_identity() {
        let document = Nest3dSnapshot { containers: vec![crate::schema::snapshot::Container3d { id: "a#b".into(), quantity: 5, ..Default::default() }], ..Default::default() };
        let target = target_copy_id("a#b", 4);
        let bins = bins_for_reveal(&document, &[], None, Some(&target));
        let records = instances_with_reveal(&document, &bins, &[], None, Some(&target));
        assert!(records.iter().any(|row| row["interactionId"] == target && row["interactionGranularityId"] == "target-copy"));
        assert!(records.iter().any(|row| row["interactionId"] == "container:a#b"));
    }

    #[test]
    fn measuring_uses_the_rendered_copy_centres_and_hides_with_one_copy() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/live-measurement.json")).unwrap();
        let centres: [V3; 2] = serde_json::from_value(fixture["centres"].clone()).unwrap();
        let bodies = centres.into_iter().enumerate().map(|(index, centre)| Body {
            id: format!("copy:part#{index}"), part: 0, row: Placement3d::default(), staged: index == 0,
            offset: [0.0; 3], min: centre, max: centre,
        }).collect::<Vec<_>>();
        let mut marks = Marks { measure_selection: true, selected: bodies.iter().map(|body| body.id.clone()).collect(), ..Default::default() };
        let items = annotations(&Nest3dSnapshot::default(), &bodies, &marks, &BTreeSet::new());
        let Some(World3dAnnotation::Dimension(dimension)) = items.first() else { panic!("expected tape") };
        assert_eq!((dimension.from, dimension.to), (metres(centres[0]), metres(centres[1])));
        assert!(annotations(&Nest3dSnapshot::default(), &bodies[..1], &marks, &BTreeSet::new()).is_empty());
        marks.measure = centres.to_vec();
        assert_eq!(annotations(&Nest3dSnapshot::default(), &[], &marks, &BTreeSet::new()).len(), 1);
    }

    #[test]
    fn streamed_mesh_arrays_preserve_the_renderer_payload() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/mesh-stream.json")).unwrap();
        let id = fixture["id"].as_str().unwrap();
        let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let invalid: Vec<u32> = serde_json::from_value(fixture["invalidIndices"].clone()).unwrap();
        assert!(mesh_cage(&positions, &invalid, [1.0; 3]).is_empty());
        assert!(crate::io::mesh_formats::Mesh::validate_buffers(&positions, &indices).is_ok());
        assert!(crate::io::mesh_formats::Mesh::validate_buffers(&positions, &invalid).is_err());
        let colour: [u8; 4] = serde_json::from_value(fixture["color"].clone()).unwrap();
        let mut mesh = String::from("[");
        write_mesh_entry(&mut mesh, "bad", &positions, &invalid, colour);
        assert_eq!(mesh, "[");
        write_mesh_entry(&mut mesh, id, &positions, &indices, colour);
        write_mesh_entry(&mut mesh, id, &positions, &indices, colour);
        mesh.push(']');
        let rows: Vec<serde_json::Value> = serde_json::from_str(&mesh).unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            assert_eq!(row["id"], fixture["id"]);
            assert_eq!(serde_json::from_value::<Vec<f64>>(row["data"]["positions"].clone()).unwrap(), positions);
            assert_eq!(serde_json::from_value::<Vec<f64>>(row["data"]["normals"].clone()).unwrap(), serde_json::from_value::<Vec<f64>>(fixture["normals"].clone()).unwrap());
            assert_eq!(serde_json::from_value::<Vec<f64>>(row["data"]["colors"].clone()).unwrap(), [0.0, 1.0, 0.0, 1.0].repeat(3));
            assert_eq!(row["data"]["indices"], fixture["indices"]);
            assert_eq!(row["data"]["uvs"], serde_json::json!([]));
        }
    }

    #[test]
    fn records_share_hover_identity_per_target_and_copy() {
        let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/hover-targets.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let groups = fixture["groups"].as_array().unwrap();
        for entry in fixture["instances"].as_array().unwrap() {
            let id = entry["id"].as_str().unwrap();
            let target = entry["target"].as_str().unwrap();
            let row = record(id, target, UNIT_MESH, [0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3], "");
            let group = groups.iter().find(|group| group["id"].as_str() == Some(target)).unwrap();
            let granularity = group["granularity"].as_str().unwrap();
            assert!(group["instances"].as_array().unwrap().iter().any(|id_value| id_value.as_str() == Some(id)));
            assert_eq!(row["hoverTargets"], json!([{ "granularity": granularity, "id": target }]));
            assert_eq!(row["interactionId"].as_str(), Some(target));
        }
    }

    #[test]
    fn obstacle_surfaces_select_the_authored_obstacle_across_copies() {
        use crate::schema::snapshot::Obstacle;

        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hover-targets.json")).unwrap();
        let mut document = Nest3dSnapshot::default();
        for case in fixture["obstacleCopies"].as_array().unwrap() {
            let container = case["container"].as_str().unwrap();
            let obstacle = case["obstacle"].as_str().unwrap();
            if document.container(container).is_none() {
                document.containers.push(Container3d {
                    id: container.into(),
                    obstacles: vec![Obstacle { id: obstacle.into(), x: 1.0, y: 1.0, z: 1.0, width: 1.0, depth: 1.0, height: 1.0 }],
                    ..Default::default()
                });
            }
            let copy = case["copy"].as_u64().unwrap() as u32;
            let bins = [Bin { container_id: container.into(), copy, offset: [0.0; 3], min: [0.0; 3], max: [10.0; 3] }];
            let physical_id = format!("{}@{copy}", obstacle_key(container, obstacle));
            let rows = instances(&document, &bins, &[], None);
            let row = rows.iter().find(|row| row["id"].as_str() == Some(&physical_id)).unwrap();
            let target = case["target"].as_str().unwrap();
            assert_eq!(parse_obstacle_key(target), Some((container, obstacle)));
            assert_eq!(row["interactionId"].as_str(), Some(target));
            assert_eq!(row["interactionGranularityId"].as_str(), Some("obstacle"));
            assert_eq!(row["hoverTargets"], json!([{ "granularity": "obstacle", "id": target }]));
            assert!(rows.iter().any(|row| row["interactionGranularityId"].as_str() == Some("container")));
        }
    }

    #[test]
    fn obstacle_instances_with_delimiters_keep_distinct_physical_ids() {
        use crate::schema::snapshot::Obstacle;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/obstacle-instance-identity.json")).unwrap();
        let mut document = Nest3dSnapshot::default();
        let mut bins = Vec::new();
        for case in fixture["cases"].as_array().unwrap() {
            let container = case["container"].as_str().unwrap();
            let obstacle = case["obstacle"].as_str().unwrap();
            let copy = case["copy"].as_u64().unwrap() as u32;
            assert_eq!(format!("container:{container}@{copy}/obstacle:{obstacle}"), fixture["oldCollision"].as_str().unwrap());
            document.containers.push(Container3d { id: container.into(), obstacles: vec![Obstacle { id: obstacle.into(), x: 1.0, y: 1.0, z: 1.0, width: 1.0, depth: 1.0, height: 1.0 }], ..Default::default() });
            bins.push(Bin { container_id: container.into(), copy, offset: [0.0; 3], min: [0.0; 3], max: [10.0; 3] });
        }
        let rows = instances(&document, &bins, &[], None);
        let targets = fixture["cases"].as_array().unwrap().iter().map(|case| obstacle_key(case["container"].as_str().unwrap(), case["obstacle"].as_str().unwrap())).collect::<BTreeSet<_>>();
        let surfaces = rows.iter().filter(|row| row["interactionId"].as_str().is_some_and(|id| targets.contains(id))).collect::<Vec<_>>();
        assert_eq!(surfaces.len(), 2);
        assert_eq!(surfaces.iter().map(|row| row["id"].as_str().unwrap()).collect::<BTreeSet<_>>().len(), 2);
        assert_eq!(surfaces.iter().map(|row| row["interactionId"].as_str().unwrap()).collect::<BTreeSet<_>>().len(), 2);
    }

    #[test]
    fn waiting_hold_moves_only_the_staged_body_and_can_be_cleared() {
        let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/waiting-drag-pose.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let array = |value: &semio_framework_pack_json::Value| -> V3 { std::array::from_fn(|axis| value[axis].as_f64().unwrap()) };
        let key = PlacementKey { part_id: fixture["key"]["partId"].as_str().unwrap().into(), copy: fixture["key"]["copy"].as_u64().unwrap() as u32 };
        let [x, y, z] = array(&fixture["authoredPosition"]);
        let row = Placement3d { part_id: key.part_id.clone(), copy: key.copy, pose: crate::schema::snapshot::Pose3d { x, y, z, ..Default::default() }, ..Default::default() };
        let initial = Body { id: key_id(&key), part: 0, row, staged: true, offset: [0.0; 3], min: array(&fixture["initialBounds"][0]), max: array(&fixture["initialBounds"][1]) };
        let mut placed = initial.clone();
        placed.staged = false;
        let mut bodies = [initial.clone(), placed.clone()];
        let next = array(&fixture["heldPosition"]);
        apply_waiting_drag(&mut bodies, &BTreeMap::from([(key, next)]));
        let live = &bodies[0];
        assert_eq!([live.row.pose.x, live.row.pose.y, live.row.pose.z], next);
        assert_eq!([live.min, live.max], [array(&fixture["heldBounds"][0]), array(&fixture["heldBounds"][1])]);
        assert_eq!(bodies[1], placed);
        let mut cancelled = [initial.clone()];
        apply_waiting_drag(&mut cancelled, &BTreeMap::new());
        assert_eq!(cancelled[0], initial);
    }

    #[test]
    fn scene_mesh_table_follows_waiting_pages_selected_copies_and_playback() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/mesh-page-residency.json")).unwrap();
        let parts = cases["stock"].as_array().unwrap().iter().map(|item| Part3d { id: item["id"].as_str().unwrap().into(), quantity: item["quantity"].as_u64().unwrap() as u32, ..Default::default() }).collect();
        let mut document = Nest3dSnapshot { parts, containers: vec![Container3d { id: "target".into(), quantity: 1, ..Default::default() }], ..Default::default() };
        let check = |frame: World3dScene, shown: &serde_json::Value| {
            let meshes: Vec<serde_json::Value> = serde_json::from_str(&frame.meshes_json).unwrap();
            let instances: Vec<serde_json::Value> = serde_json::from_str(&frame.instances_json).unwrap();
            let expected: Vec<_> = std::iter::once(UNIT_MESH.to_owned()).chain(shown.as_array().unwrap().iter().map(|id| format!("part:{}", id.as_str().unwrap()))).collect();
            assert_eq!(meshes.iter().map(|mesh| mesh["id"].as_str().unwrap()).collect::<Vec<_>>(), expected);
            assert!(instances.iter().all(|body| meshes.iter().any(|mesh| mesh["id"] == body["meshId"])));
            frame.meshes_json
        };
        let pages: Vec<_> = cases["pages"].as_array().unwrap().iter().map(|case| {
            let marks = Marks {
                waiting_page: case["page"].as_u64().unwrap() as u32,
                selected: case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect(),
                ..Default::default()
            };
            check(world(&document, &Orbit::default(), &marks, "[]".into()), &case["shown"])
        }).collect();
        assert_eq!(pages.first(), pages.last());

        let order: Vec<_> = cases["loadingOrder"].as_array().unwrap().iter().map(|id| PlacementKey { part_id: id.as_str().unwrap().into(), copy: 0 }).collect();
        document.placements = order.iter().map(|key| Placement3d { part_id: key.part_id.clone(), copy: key.copy, container_id: "target".into(), ..Default::default() }).collect();
        for case in cases["loading"].as_array().unwrap() {
            let marks = Marks { load_step: case["step"].as_u64().unwrap() as usize, has_preview: true, preview: &document.placements, preview_order: &order, ..Default::default() };
            check(world(&document, &Orbit::default(), &marks, "[]".into()), &case["shown"]);
        }
    }

    #[test]
    fn captured_child_geometry_updates_bins_bodies_meshes_and_edges() {
        let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/viewer-child-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let positions = |name: &str| fixture[name].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
        let indices = fixture["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let document = Nest3dSnapshot {
            parts: vec![Part3d { id: "p".into(), quantity: 1, shape: Shape3d::MeshChild { child: child() }, ..Part3d::default() }],
            containers: vec![Container3d { id: "c".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [1.0; 3] }, ..Container3d::default() }],
            ..Nest3dSnapshot::default()
        };
        let make = |name, revision| ViewerChildMesh { revision: [revision; 32], positions: positions(name), indices: indices.clone() };
        let mut children = ViewerChildMeshes::default();
        assert!(bins_for_with(&document, &[], Some(&children)).is_empty());
        assert!(meshes_json_with(&document, Some(&children)).find("part:p").is_none());
        for (name, revision, width) in [("positionsA", 1, 2.0), ("positionsB", 2, 4.0)] {
            children.parts.insert("p".into(), make(name, revision));
            children.containers.insert("c".into(), make(name, revision));
            let bins = bins_for_with(&document, &[], Some(&children));
            assert_eq!(bins[0].max[0] - bins[0].min[0], width);
            let bodies = bodies_in_with(&document, &[], &bins, &[], 0, Some(&children));
            assert_eq!(bodies[0].max[0] - bodies[0].min[0], width);
            assert!(meshes_json_with(&document, Some(&children)).contains("part:p"));
            let edges = container_edges_with(&document.containers[0], Some(&children));
            assert!(edges.contains(&([1.0, 2.0, 3.0], [1.0 + width, 2.0, 3.0])));
        }
    }

    #[test]
    fn committed_linked_geometry_shows_a_fault_marker() {
        use crate::schema::snapshot::Pose3d;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut document = Nest3dSnapshot {
            parts: vec![Part3d { id: "p".into(), quantity: 1, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }],
            containers: vec![Container3d { id: "c".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [fixture["containerScale"].as_f64().unwrap(); 3] }, ..Default::default() }],
            placements: vec![Placement3d { part_id: "p".into(), container_id: "c".into(), pose: Pose3d { x: fixture["outsideX"].as_f64().unwrap(), y: 1.0, z: 1.0, ..Default::default() }, ..Default::default() }],
            ..Default::default()
        };
        document.rules.gravity = false;
        let mesh = ViewerChildMesh { revision: [1; 32], positions: serde_json::from_value(fixture["positions"].clone()).unwrap(), indices: serde_json::from_value(fixture["indices"].clone()).unwrap() };
        let mut children = ViewerChildMeshes::default();
        children.parts.insert("p".into(), mesh.clone());
        children.containers.insert("c".into(), mesh);
        let frame = world_with_children(&document, &Orbit::default(), &Marks::default(), "[]".into(), Some(&children));
        let marks = frame.annotations.expect("linked geometry is audited");
        assert!(marks.items.iter().any(|item| matches!(item, World3dAnnotation::Marker(marker)
            if marker.id == "mark:copy:p#0" && marker.tone == World3dTone::Danger)));
    }

    #[test]
    fn linked_geometry_has_the_same_canvas_pick_identity_as_stock() {
        let fixture: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(include_str!("🧪️tests/🧫️fixtures/editor-linked-interaction.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let document = Nest3dSnapshot { parts: vec![Part3d { id: "p".into(), quantity: 1, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }, Part3d { id: "b".into(), quantity: 1, ..Default::default() }], containers: vec![Container3d { id: "c".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [1.0; 3] }, ..Default::default() }, Container3d { id: "box".into(), quantity: 1, ..Default::default() }], ..Default::default() };
        let mut children = ViewerChildMeshes::default();
        let mesh = ViewerChildMesh { revision: [1; 32], positions: vec![0.0,0.0,0.0, 10.0,0.0,0.0, 0.0,10.0,10.0], indices: vec![0,1,2] };
        children.parts.insert("p".into(), mesh.clone()); children.containers.insert("c".into(), mesh);
        let bins = bins_for_with(&document, &[], Some(&children));
        let bodies = bodies_in_with(&document, &[], &bins, &[], 0, Some(&children));
        let records = instances(&document, &bins, &bodies, Some(&children));
        for case in fixture["cases"].as_array().unwrap() {
            let expected = case["id"].as_str().unwrap();
            let granularity = case["granularity"].as_str().unwrap();
            let targets = records.iter().filter(|row| row["interactionId"].as_str() == Some(expected)).collect::<Vec<_>>();
            assert!(!targets.is_empty(), "missing {expected}");
            for row in targets {
                assert_eq!(row["interactionGranularityId"].as_str(), Some(granularity));
                assert_eq!(row["hoverTargets"][0]["id"].as_str(), Some(expected));
            }
        }
    }

    #[test]
    fn target_edge_sampling_keeps_the_same_sorted_prefix() {
        let positions: Vec<f64> = (0..699).flat_map(|i| [i as f64, (i % 5) as f64, (i % 7) as f64]).collect();
        let indices: Vec<u32> = (0..699).collect();
        let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
        let container = Container3d { shape: ContainerShape3d::Mesh { positions: positions.clone(), indices: indices.clone(), source_id, scale: [1.0; 3] }, ..Container3d::default() };
        let all: BTreeSet<_> = indices.chunks_exact(3).flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (a.min(b), a.max(b))).collect();
        let corner = |i: u32| [0, 1, 2].map(|axis| positions[3 * i as usize + axis]);
        let expected: Vec<_> = all.into_iter().take(CONTAINER_EDGES).map(|(a, b)| (corner(a), corner(b))).collect();
        assert_eq!(container_edges(&container), expected);
    }

    #[test]
    fn target_edges_follow_anchored_scale() {
        let positions = vec![1.0, 2.0, 3.0, 3.0, 2.0, 3.0, 1.0, 5.0, 3.0, 1.0, 2.0, 7.0];
        let indices = vec![0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];
        let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
        let container = Container3d { shape: ContainerShape3d::Mesh { positions, indices, source_id, scale: [2.0, 3.0, 0.5] }, ..Container3d::default() };
        let edges = container_edges(&container);
        assert!(edges.contains(&([1.0, 2.0, 3.0], [5.0, 2.0, 3.0])));
        assert!(edges.contains(&([1.0, 2.0, 3.0], [1.0, 11.0, 3.0])));
        assert!(edges.contains(&([1.0, 2.0, 3.0], [1.0, 2.0, 5.0])));
    }
}
