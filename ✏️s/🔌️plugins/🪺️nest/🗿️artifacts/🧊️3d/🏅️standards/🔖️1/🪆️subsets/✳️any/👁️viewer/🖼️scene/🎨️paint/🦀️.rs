//! 🎨️ The `World3dScene` of a layout in scene metres: container cages, obstacles, part meshes, markers that tell pinned, held and faulty copies apart without colour, the section plane and the measuring tape.

use super::*;
use semio_framework_pack_json::json;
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
pub struct Marks {
    pub selected: BTreeSet<String>,
    pub held: BTreeSet<String>,
    pub peer_held: BTreeSet<String>,
    pub preview: Vec<Placement3d>,
    pub measure: Vec<V3>,
    pub labels: bool,
    pub load_step: usize,
    pub section: Option<(usize, f64)>,
}

fn metres(v: V3) -> V3 {
    v.map(|c| c * UNIT)
}

/// 📦️ The bounds of everything drawn.
pub fn extent(document: &Nest3dSnapshot) -> (V3, V3) {
    let bins = bins(document);
    if bins.is_empty() {
        return ([0.0; 3], [1000.0; 3]);
    }
    bins.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(min, max), bin| ([0, 1, 2].map(|i| min[i].min(bin.min[i])), [0, 1, 2].map(|i| max[i].max(bin.max[i]))))
}

/// 🎥️ The camera of an orbit, or the framing pose while none is set; z is up.
pub fn camera_json(document: &Nest3dSnapshot, orbit: &Orbit) -> String {
    let projection = WorldProjectionConfig::default();
    if orbit.distance.is_finite() && orbit.distance > 0.0 {
        let pitch = orbit.pitch.clamp(-1.5, 1.5);
        let direction = [pitch.cos() * orbit.yaw.sin(), -pitch.cos() * orbit.yaw.cos(), pitch.sin()];
        let target = metres(orbit.target);
        let position = [0, 1, 2].map(|i| target[i] + direction[i] * orbit.distance * UNIT);
        return world3d_camera_projection_json(position, target, Some([0.0, 0.0, 1.0]), 1.0, &projection);
    }
    let (min, max) = extent(document);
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
        let length = normal.iter().map(|c| c * c).sum::<f64>().sqrt();
        if length > f64::EPSILON {
            normal.iter_mut().for_each(|c| *c /= length);
        } else {
            normal[2] = 1.0;
        }
    }
    normals
}

fn mesh_entry(id: &str, positions: &[f64], indices: &[u32], colour: [u8; 4]) -> semio_framework_pack_json::Value {
    let rgba = colour.map(|c| f64::from(c) / 255.0);
    let colors: Vec<f64> = positions.chunks_exact(3).flat_map(|_| rgba).collect();
    json!({ "id": id, "data": { "positions": positions.to_vec(), "normals": normals(positions, indices), "colors": colors, "indices": indices.to_vec(), "uvs": Vec::<f64>::new() } })
}

/// 🥽️ One mesh per part in millimetres, and the unit box every bar and obstacle stretches.
pub fn meshes_json(document: &Nest3dSnapshot) -> String {
    let unit = export::part_mesh(&Part3d { shape: Shape3d::Box { width: 1.0, depth: 1.0, height: 1.0 }, ..Part3d::default() });
    let mut meshes: Vec<semio_framework_pack_json::Value> = unit.iter().map(|mesh| mesh_entry(UNIT_MESH, &mesh.positions, &mesh.indices, [128, 128, 128, 255])).collect();
    for part in &document.parts {
        let (positions, indices) = part_mesh(part);
        let colour = part.color.map_or([150, 170, 190, 255], |c| [c.r, c.g, c.b, c.a]);
        meshes.push(mesh_entry(&format!("part:{}", part.id), &positions, &indices, colour));
    }
    semio_framework_pack_json::to_string(&semio_framework_pack_json::array(meshes))
}

fn record(id: &str, target: &str, mesh: &str, position: V3, rotation: [f64; 4], scale: V3, label: &str) -> semio_framework_pack_json::Value {
    json!({ "id": id, "interactionId": target, "meshId": mesh, "position": metres(position).to_vec(), "rotation": rotation.to_vec(), "scale": scale.map(|s| s * UNIT).to_vec(), "label": label })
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
        ContainerShape3d::Mesh { positions, indices } => {
            let corner = |i: u32| [0, 1, 2].map(|k| positions[3 * i as usize + k]);
            let edges: BTreeSet<(u32, u32)> = indices.chunks_exact(3).flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (a.min(b), a.max(b))).collect();
            edges.into_iter().take(CONTAINER_EDGES).map(|(a, b)| (corner(a), corner(b))).collect()
        }
        _ => {
            let (min, max) = container_bounds(container);
            box_edges(min, max).collect()
        }
    }
}

/// 🧱️ The bodies visible at a loading step: every body while the step is `0`, else the first copies of the sequence.
pub fn visible(document: &Nest3dSnapshot, marks: &Marks) -> Vec<Body> {
    let rows = if marks.preview.is_empty() { document.placements.clone() } else { marks.preview.clone() };
    let all = bodies(document, &rows);
    if marks.load_step == 0 {
        return all;
    }
    let loaded: BTreeSet<String> = sequence(document).iter().take(marks.load_step).map(key_id).collect();
    all.into_iter().filter(|body| loaded.contains(&body.id)).collect()
}

fn instances(document: &Nest3dSnapshot, bodies: &[Body]) -> Vec<semio_framework_pack_json::Value> {
    let mut out = Vec::new();
    for bin in bins(document) {
        let Some(container) = document.container(&bin.container_id) else { continue };
        let target = format!("container:{}", container.id);
        let shift = |p: V3| [0, 1, 2].map(|i| p[i] + bin.offset[i]);
        for (index, (from, to)) in container_edges(container).into_iter().enumerate() {
            out.push(bar(format!("{target}@{}/{index}", bin.copy), &target, shift(from), shift(to), BAR));
        }
        for obstacle in &container.obstacles {
            out.push(record(&format!("{target}@{}/obstacle:{}", bin.copy, obstacle.id), &target, UNIT_MESH, shift([obstacle.x, obstacle.y, obstacle.z]), [0.0, 0.0, 0.0, 1.0], [obstacle.width, obstacle.depth, obstacle.height], &obstacle.id));
        }
    }
    for body in bodies {
        let Some(part) = document.parts.get(body.part) else { continue };
        let pose = &body.row.pose;
        out.push(record(&body.id, &body.id, &format!("part:{}", part.id), [pose.x + body.offset[0], pose.y + body.offset[1], pose.z + body.offset[2]], [pose.qx, pose.qy, pose.qz, pose.qw], [1.0; 3], &body.id));
        if body.row.pinned {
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

/// 🏷️ The markers of pinned `[P]`, held `[H]`, peer-held `[H*]`, faulty `!` and selected copies, then the measuring tape.
pub fn annotations(bodies: &[Body], marks: &Marks, faulty: &BTreeSet<String>) -> Vec<World3dAnnotation> {
    let mut out = Vec::new();
    if let [from, to] = marks.measure.as_slice() {
        let length = [0, 1, 2].map(|i| to[i] - from[i]).iter().map(|c| c * c).sum::<f64>().sqrt();
        let text = format!("{length:.1} mm");
        out.push(World3dAnnotation::Dimension(World3dDimension { id: "measure".into(), from: metres(*from), to: metres(*to), offset: [0.0, 0.0, 0.05], text: World3dText::new(text.clone(), text.replace('.', ",")), tone: World3dTone::Info, color: None }));
    }
    for body in bodies {
        let id = &body.id;
        let top = [body.centre()[0], body.centre()[1], body.max[2]];
        let (mut flags, mut shape, mut tone) = (Vec::new(), World3dMarkerShape::Dot, World3dTone::Neutral);
        if body.row.pinned {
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
        if flags.is_empty() && !(marks.labels && marks.selected.contains(id)) {
            continue;
        }
        let symbols = flags.iter().map(|flag| flag.0).collect::<Vec<_>>().join(" ");
        let words = |german: bool| flags.iter().map(|flag| if german { flag.2 } else { flag.1 }).collect::<Vec<_>>().join(", ");
        out.push(marker(format!("mark:{id}"), top, shape, tone, format!("{symbols} {id} {}", words(false)).trim().to_string(), format!("{symbols} {id} {}", words(true)).trim().to_string()));
    }
    out.truncate(WORLD3D_ANNOTATIONS_MAX);
    out
}

fn section(document: &Nest3dSnapshot, axis: usize, fraction: f64) -> World3dSection {
    let (min, max) = extent(document);
    let mut origin = [0.0; 3];
    origin[axis] = (min[axis] + (max[axis] - min[axis]) * fraction.clamp(0.0, 1.0)) * UNIT;
    let mut normal = [0.0; 3];
    normal[axis] = 1.0;
    World3dSection::new(origin, normal).capped(World3dTone::Neutral)
}

/// 🌍️ The scene of a layout; `selection` is the finished selection lane of the caller.
pub fn world(document: &Nest3dSnapshot, orbit: &Orbit, marks: &Marks, selection: String) -> World3dScene {
    let bodies = visible(document, marks);
    let instances = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(instances(document, &bodies)));
    let mut scene = World3dScene::base(camera_json(document, orbit), meshes_json(document), instances, selection);
    let faulty = if marks.preview.is_empty() { violating(&violations(document)) } else { BTreeSet::new() };
    let items = annotations(&bodies, marks, &faulty);
    scene.annotations = (!items.is_empty()).then(|| World3dAnnotationLayer::new(items));
    if let Some((axis, fraction)) = marks.section {
        scene.modelling_options.get_or_insert_with(Default::default).section = Some(section(document, axis, fraction));
    }
    scene
}
