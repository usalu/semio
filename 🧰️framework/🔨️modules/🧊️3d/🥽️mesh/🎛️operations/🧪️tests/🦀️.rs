//! 🔬️ Operation laws over the language-neutral fixture: topology, measures, faults, untouched base and preserved channels.

use semio_framework_3d_mesh_document::{FaceId, HalfedgeMesh, VertexId};
use super::{primitive, PrimitiveKind, PrimitiveParams};
use semio_framework_3d_mesh_operations::*;
use semio_framework_value::DslValue;

mod polygon {
    pub fn key(a: usize, b: usize) -> (usize, usize) {
        (a.min(b), a.max(b))
    }

    pub fn widen(a: [f32; 3]) -> [f64; 3] {
        a.map(f64::from)
    }

    pub fn narrow(a: [f64; 3]) -> [f32; 3] {
        a.map(|v| v as f32)
    }

    pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    pub fn length(a: [f64; 3]) -> f64 {
        dot(a, a).sqrt()
    }

    pub fn newell(points: impl Iterator<Item = [f64; 3]> + Clone) -> [f64; 3] {
        let mut normal = [0.0; 3];
        for (a, b) in points.clone().zip(points.clone().skip(1).chain(points.take(1))) {
            normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
            normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
            normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normal
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/operations.json")).expect("operation fixture json")
}

struct Measure {
    vertices: usize,
    faces: usize,
    closed: bool,
    euler: i64,
    volume: f64,
    area: f64,
    min: [f64; 3],
    max: [f64; 3],
}

fn measure(mesh: &HalfedgeMesh) -> Measure {
    let positions = mesh.positions();
    let polygons = mesh.polygons();
    let mut edges = std::collections::HashMap::<(u32, u32), i64>::new();
    let (mut volume, mut area) = (0.0, 0.0);
    for face in &polygons {
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
        let points: Vec<[f64; 3]> = face.iter().map(|&v| polygon::widen(positions[v as usize])).collect();
        let normal = polygon::newell(points.iter().copied());
        area += polygon::length(normal) * 0.5;
        volume += polygon::dot(points[0], normal) / 6.0;
    }
    let bound = |pick: fn(f64, f64) -> f64, start: f64| std::array::from_fn(|i| positions.iter().fold(start, |held, p| pick(held, f64::from(p[i]))));
    Measure {
        vertices: positions.len(),
        faces: polygons.len(),
        closed: edges.values().all(|&n| n == 2),
        euler: positions.len() as i64 - edges.len() as i64 + polygons.len() as i64,
        volume,
        area,
        min: bound(f64::min, f64::MAX),
        max: bound(f64::max, f64::MIN),
    }
}

fn triple(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|i| value[i].as_f64().expect("number"))
}

fn vertex_at(mesh: &HalfedgeMesh, point: [f64; 3]) -> u32 {
    mesh.positions().iter().position(|p| (0..3).all(|i| (f64::from(p[i]) - point[i]).abs() < 1e-5)).expect("vertex") as u32
}

fn selection(mesh: &HalfedgeMesh, case: &serde_json::Value) -> MeshSelection {
    if let Some(vertices) = case.get("vertices") {
        return match vertices.as_array() {
            Some(list) => MeshSelection::Vertices(list.iter().map(|p| VertexId(vertex_at(mesh, triple(p)))).collect()),
            None => MeshSelection::Vertices((0..mesh.vertex_count() as u32).map(VertexId).collect()),
        };
    }
    if let Some(edges) = case.get("edges") {
        return match edges.as_array() {
            Some(list) => MeshSelection::Edges(
                list.iter()
                    .map(|pair| {
                        let (a, b) = (vertex_at(mesh, triple(&pair[0])), vertex_at(mesh, triple(&pair[1])));
                        mesh.edge_ids().into_iter().find(|&id| mesh.edge_endpoints(id).is_ok_and(|(x, y)| polygon::key(x.0 as usize, y.0 as usize) == polygon::key(a as usize, b as usize))).expect("edge")
                    })
                    .collect(),
            ),
            None => MeshSelection::Edges(mesh.edge_ids()),
        };
    }
    match case.get("faces").and_then(serde_json::Value::as_array) {
        Some(list) => MeshSelection::Faces(
            list.iter()
                .map(|normal| {
                    let normal = triple(normal);
                    (0..mesh.face_count() as u32)
                        .map(FaceId)
                        .find(|&face| mesh.face_normal(face).is_ok_and(|n| (0..3).all(|i| (f64::from(n.0[i]) - normal[i]).abs() < 1e-5)))
                        .expect("face")
                })
                .collect(),
        ),
        None => MeshSelection::Faces((0..mesh.face_count() as u32).map(FaceId).collect()),
    }
}

fn base(case: &serde_json::Value) -> HalfedgeMesh {
    let spec = &case["base"];
    let mut params = PrimitiveParams::of(PrimitiveKind::from_name(spec["kind"].as_str().expect("kind")).expect("known kind"));
    if let Some(segments) = spec["segments"].as_u64() {
        params.segments = segments as u32;
    }
    let mesh = primitive(&params).expect("primitive");
    let top = |mesh: &HalfedgeMesh| selection(mesh, &serde_json::json!({ "faces": [[0, 1, 0]] }));
    match case["prepare"].as_str() {
        Some("close-ring") => {
            let mut faces = mesh.polygons();
            for face in &mut faces {
                face.push(face[0]);
            }
            HalfedgeMesh::from_faces(&mesh.positions(), &faces).expect("explicitly closed rings")
        }
        Some("triangulate") => triangulate(&mesh, &MeshSelection::All).expect("prepare").mesh,
        Some("delete-top") => delete(&mesh, &top(&mesh)).expect("prepare").mesh,
        Some("flip-top") => flip_faces(&mesh, &top(&mesh)).expect("prepare").mesh,
        _ => mesh,
    }
}

fn apply(mesh: &HalfedgeMesh, case: &serde_json::Value) -> MeshOperationResult {
    let chosen = selection(mesh, case);
    let p = &case["params"];
    let number = |name: &str, default: f32| p[name].as_f64().map_or(default, |v| v as f32);
    let flag = |name: &str, default: bool| p[name].as_bool().unwrap_or(default);
    let count = |name: &str, default: u32| p[name].as_u64().map_or(default, |v| v as u32);
    match case["operation"].as_str().expect("operation") {
        "extrude" => extrude(mesh, &chosen, &ExtrudeParams { distance: number("distance", 0.25), individual: flag("individual", false) }),
        "inset" => inset(mesh, &chosen, &InsetParams { amount: number("amount", 0.1), individual: flag("individual", false) }),
        "bevel" => bevel(mesh, &chosen, &BevelParams { amount: number("amount", 0.05), segments: count("segments", 1) }),
        "subdivide" => subdivide(mesh, &chosen, &SubdivideParams { levels: count("levels", 1), smooth: flag("smooth", false) }),
        "loop_cut" => loop_cut(mesh, &chosen, &LoopCutParams { cuts: count("cuts", 1) }),
        "triangulate" => triangulate(mesh, &chosen),
        "mirror" => mirror(mesh, &chosen, &MirrorParams { bisect: flag("bisect", true), offset: number("offset", 0.0), ..MirrorParams::default() }),
        "delete" => delete(mesh, &chosen),
        "dissolve" => dissolve(mesh, &chosen),
        "merge" => {
            let mode = match p["mode"].as_str() {
                Some("first") => MergeMode::First,
                Some("last") => MergeMode::Last,
                Some("distance") => MergeMode::ByDistance,
                _ => MergeMode::Center,
            };
            merge(mesh, &chosen, &MergeParams { mode, distance: number("distance", 0.001) })
        }
        "set_shading" => set_shading(mesh, &chosen, flag("smooth", true)),
        "flip_faces" => flip_faces(mesh, &chosen),
        "knife" => {
            let point: [f64; 3] = triple(&p["point"]);
            let normal: [f64; 3] = triple(&p["normal"]);
            knife(mesh, &chosen, &KnifeParams { point: polygon::narrow(point), normal: polygon::narrow(normal) })
        }
        "fill_holes" => fill_holes(mesh, &MeshSelection::All),
        "snap" => snap(mesh, &chosen, &SnapParams { grid: number("grid", 0.25), ..SnapParams::default() }),
        "recalculate_normals" => recalculate_normals(mesh, &chosen, false),
        "decimate" => decimate(mesh, &chosen, &DecimateParams { ratio: number("ratio", 0.5) }),
        other => panic!("unknown operation {other}"),
    }
}

fn check(name: &str, mesh: &HalfedgeMesh, expected: &serde_json::Value, tolerance: f64) {
    let held = measure(mesh);
    assert!(mesh.positions().iter().flatten().all(|c| c.is_finite()), "{name}: finite");
    if let Some(v) = expected["vertices"].as_u64() {
        assert_eq!(held.vertices as u64, v, "{name}: vertices");
    }
    if let Some(v) = expected["faces"].as_u64() {
        assert_eq!(held.faces as u64, v, "{name}: faces");
    }
    if let Some(v) = expected["smooth"].as_u64() {
        assert_eq!(mesh.faces.iter().filter(|face| face.smooth).count() as u64, v, "{name}: smooth faces");
    }
    if let Some(v) = expected["maximumFaces"].as_u64() {
        assert!(held.faces as u64 <= v, "{name}: {} faces", held.faces);
    }
    if let Some(v) = expected["closed"].as_bool() {
        assert_eq!(held.closed, v, "{name}: closed");
    }
    if let Some(v) = expected["euler"].as_i64() {
        assert_eq!(held.euler, v, "{name}: euler");
    }
    for (key, value) in [("volume", held.volume), ("area", held.area)] {
        if let Some(v) = expected[key].as_f64() {
            assert!((value - v).abs() < tolerance, "{name}: {key} {value} != {v}");
        }
    }
    for (key, value) in [("min", held.min), ("max", held.max)] {
        if expected[key].is_array() {
            let want = triple(&expected[key]);
            assert!((0..3).all(|i| (value[i] - want[i]).abs() < tolerance), "{name}: {key} {value:?} != {want:?}");
        }
    }
}

#[test]
fn operations_match_the_fixture() {
    let fixture = fixture();
    let tolerance = fixture["tolerance"].as_f64().expect("tolerance");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mesh = base(case);
        let before = mesh.clone();
        let result = apply(&mesh, case);
        assert_eq!(mesh.polygons(), before.polygons(), "{name}: base untouched");
        assert_eq!(mesh.positions(), before.positions(), "{name}: base untouched");
        match case["expected"]["fault"].as_str() {
            Some(code) => assert_eq!(result.expect_err(name).code(), code, "{name}"),
            None => check(name, &result.unwrap_or_else(|fault| panic!("{name}: {fault}")).mesh, &case["expected"], tolerance),
        }
    }
}

#[test]
fn primitives_match_the_fixture() {
    let fixture = fixture();
    for case in fixture["primitives"].as_array().expect("primitives") {
        let name = case["kind"].as_str().expect("kind");
        let mesh = primitive(&PrimitiveParams::of(PrimitiveKind::from_name(name).expect("known"))).expect(name);
        check(name, &mesh, case, 1e-4);
        assert!(measure(&mesh).volume >= -1e-6, "{name}: outward");
    }
}

fn channelled() -> HalfedgeMesh {
    let mut mesh = primitive(&PrimitiveParams::of(PrimitiveKind::Box)).expect("box");
    let normals = (0..mesh.halfedge_count())
        .map(|h| {
            let face = mesh.halfedges[h].face.expect("face");
            DslValue::Array(mesh.face_normal(FaceId(face)).expect("normal").0.iter().map(|&c| DslValue::float(f64::from(c))).collect())
        })
        .collect();
    let groups = (0..mesh.face_count()).map(|f| DslValue::float(f as f64)).collect();
    use semio_framework_3d_mesh_document::{MeshAttribute, MeshAttributeDomain, MeshAttributeInterpolation, MeshAttributeSemantic};
    mesh.set_attribute("normal".into(), MeshAttribute { domain: MeshAttributeDomain::Corner, semantic: MeshAttributeSemantic::Normal, interpolation: MeshAttributeInterpolation::Linear, values: normals, indices: None }).expect("normal channel");
    mesh.set_attribute("group".into(), MeshAttribute { domain: MeshAttributeDomain::Face, semantic: MeshAttributeSemantic::Custom, interpolation: MeshAttributeInterpolation::Nearest, values: groups, indices: None }).expect("group channel");
    let seam = mesh.edge_ids()[0];
    mesh.mark_uv_seam(&[seam], true);
    mesh
}

#[test]
fn channels_seams_and_uvs_survive_every_topology_edit() {
    let mesh = channelled();
    let top = selection(&mesh, &serde_json::json!({ "faces": [[0, 1, 0]] }));
    let edits: Vec<(&str, MeshOperationResult)> = vec![
        ("extrude", extrude(&mesh, &top, &ExtrudeParams::default())),
        ("inset", inset(&mesh, &top, &InsetParams::default())),
        ("bevel", bevel(&mesh, &MeshSelection::All, &BevelParams::default())),
        ("subdivide", subdivide(&mesh, &top, &SubdivideParams::default())),
        ("delete", delete(&mesh, &top)),
        ("triangulate", triangulate(&mesh, &MeshSelection::All)),
        ("mirror", mirror(&mesh, &MeshSelection::All, &MirrorParams::default())),
        ("decimate", decimate(&subdivide(&mesh, &MeshSelection::All, &SubdivideParams::default()).expect("dense").mesh, &MeshSelection::All, &DecimateParams::default())),
    ];
    for (name, edit) in edits {
        let result = edit.unwrap_or_else(|fault| panic!("{name}: {fault}")).mesh;
        let normal = result.attributes().get("normal").expect("normal channel");
        let group = result.attributes().get("group").expect("group channel");
        assert_eq!(normal.domain_len(), result.halfedge_count(), "{name}: normal cardinality");
        assert_eq!(group.domain_len(), result.face_count(), "{name}: group cardinality");
        assert!(result.edge_ids().iter().any(|&id| result.is_uv_seam(id)), "{name}: seam kept");
        assert!(result.halfedges.iter().any(|h| h.uv != [0.0, 0.0]), "{name}: uvs kept");
    }
}

#[test]
fn selections_grow_loop_and_link() {
    let mesh = primitive(&PrimitiveParams { segments: 3, ..PrimitiveParams::of(PrimitiveKind::Plane) }).expect("grid");
    let middle = MeshSelection::Faces(vec![FaceId(4)]);
    let MeshSelection::Faces(grown) = grow(&mesh, &middle).expect("grow") else { panic!("faces") };
    assert_eq!(grown.len(), 9);
    let MeshSelection::Faces(shrunk) = shrink(&mesh, &MeshSelection::Faces(grown)).expect("shrink") else { panic!("faces") };
    assert_eq!(shrunk.len(), 9, "an open border is not a selection border");
    let MeshSelection::Faces(rest) = invert_selection(&mesh, &middle).expect("invert") else { panic!("faces") };
    assert_eq!(rest.len(), 8);
    let edge = MeshSelection::Edges(vec![mesh.edge_ids().into_iter().find(|&id| mesh.edge_endpoints(id).is_ok_and(|(a, b)| {
        let (a, b) = (mesh.positions()[a.0 as usize], mesh.positions()[b.0 as usize]);
        (a[0] - b[0]).abs() < 1e-5 && (a[0].abs() - 1.0 / 3.0).abs() < 1e-5 && (a[2] + b[2]).abs() < 1e-5
    })).expect("inner edge")]);
    let MeshSelection::Edges(looped) = loop_selection(&mesh, &edge).expect("loop") else { panic!("edges") };
    assert_eq!(looped.len(), 3);
    let MeshSelection::Edges(ring) = ring_selection(&mesh, &edge).expect("ring") else { panic!("edges") };
    assert_eq!(ring.len(), 4);
    let MeshSelection::Faces(all) = linked(&mesh, &middle).expect("linked") else { panic!("faces") };
    assert_eq!(all.len(), 9);
    let cube = primitive(&PrimitiveParams::default()).expect("box");
    let MeshSelection::Faces(flat) = select_similar(&cube, &MeshSelection::Faces(vec![FaceId(0)]), SimilarBy::Normal).expect("normal") else { panic!("faces") };
    assert_eq!(flat.len(), 1);
    let MeshSelection::Faces(folded) = select_similar(&cube, &MeshSelection::Faces(vec![FaceId(0)]), SimilarBy::Angle(1.6)).expect("angle") else { panic!("faces") };
    assert_eq!(folded.len(), 6);
}

#[test]
fn bridging_two_faces_keeps_a_closed_surface() {
    let cube = primitive(&PrimitiveParams::default()).expect("box");
    let shifted = transform_selection(&cube, &MeshSelection::All, &TransformParams { translate: [2.0, 0.0, 0.0], ..TransformParams::default() }).expect("shift").mesh;
    let mut positions = cube.positions();
    positions.extend(shifted.positions());
    let mut faces = cube.polygons();
    faces.extend(shifted.polygons().into_iter().map(|face| face.into_iter().map(|v| v + 8).collect()));
    let two = HalfedgeMesh::from_faces(&positions, &faces).expect("two boxes");
    let facing = |x: f32, normal: f32| {
        MeshSelection::Faces(vec![(0..12).map(FaceId).find(|&f| two.face_normal(f).is_ok_and(|n| (n.0[0] - normal).abs() < 1e-5) && two.face_vertex_ids(f).expect("loop").iter().all(|v| (two.positions()[v.0 as usize][0] - x).abs() < 1e-5)).expect("face")])
    };
    let (MeshSelection::Faces(mut chosen), MeshSelection::Faces(second)) = (facing(0.5, 1.0), facing(1.5, -1.0)) else { panic!("faces") };
    chosen.extend(second);
    let bridged = bridge(&two, &MeshSelection::Faces(chosen)).expect("bridge").mesh;
    let held = measure(&bridged);
    assert!(held.closed);
    assert_eq!((held.faces, held.euler), (14, 2));
    assert!((held.volume - 3.0).abs() < 1e-4, "{}", held.volume);
}

#[test]
fn measures_placing_and_joining_objects() {
    let cube = primitive(&PrimitiveParams::default()).expect("box");
    let placed = Placement { position: [3.0, 0.0, 0.0], rotation: [0.0, 90.0, 0.0], scale: [2.0, 1.0, 1.0] };
    let held = statistics(&cube, &placed);
    assert_eq!((held.vertices, held.edges, held.faces, held.triangles), (8, 12, 6, 12));
    assert!((held.volume.expect("closed") - 2.0).abs() < 1e-5 && (held.area - 10.0).abs() < 1e-5);
    assert!((held.min[0] - 2.5).abs() < 1e-5 && (held.max[2] - 1.0).abs() < 1e-5);
    let joined = join(&[(&cube, Placement::default()), (&cube, placed)], &Placement::default()).expect("join");
    let both = measure(&joined);
    assert_eq!((both.faces, both.vertices, both.closed), (12, 16, true));
    assert!((both.volume - 3.0).abs() < 1e-5);
    let mirrored = place(&cube, &Placement { scale: [-1.0, 1.0, 1.0], ..Placement::default() }).expect("place");
    assert!((measure(&mirrored).volume - 1.0).abs() < 1e-5, "outward after mirroring");
}
