use super::*;
use std::collections::BTreeMap;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn number(value: &serde_json::Value) -> usize {
    value.as_u64().expect("whole number") as usize
}

fn rows<const N: usize>(value: &serde_json::Value) -> Vec<[f64; N]> {
    value.as_array().expect("rows").iter().map(|row| std::array::from_fn(|at| row[at].as_f64().expect("number"))).collect()
}

fn mesh(name: &str) -> EditableMesh {
    let value = &fixture()["meshes"][name];
    EditableMesh {
        positions: rows::<3>(&value["positions"]).into_iter().map(|row| row.map(|x| x as f32)).collect(),
        normals: Vec::new(),
        uvs: rows::<2>(&value["uvs"]).into_iter().map(|row| row.map(|x| x as f32)).collect(),
        colors: rows::<3>(&value["colors"]).into_iter().map(|row| row.map(|x| x as f32)).collect(),
        indices: rows::<3>(&value["indices"]).into_iter().map(|row| row.map(|x| x as u32)).collect(),
    }
}

fn operation(value: &serde_json::Value) -> MeshEditOperation {
    let real = |key: &str| value[key].as_f64().expect("number") as f32;
    match value["kind"].as_str().expect("kind") {
        "simplify" => MeshEditOperation::Simplify { target_triangles: number(&value["targetTriangles"]) },
        "smooth" => MeshEditOperation::Smooth { iterations: number(&value["iterations"]), lambda: real("lambda"), mu: real("mu") },
        "fillHoles" => MeshEditOperation::FillHoles { max_rim_vertices: number(&value["maxRimVertices"]) },
        "removeSmallComponents" => MeshEditOperation::RemoveSmallComponents { min_triangles: number(&value["minTriangles"]) },
        "keepLargestComponent" => MeshEditOperation::KeepLargestComponent,
        "deleteTriangles" => MeshEditOperation::DeleteTriangles { triangles: value["triangles"].as_array().expect("triangles").iter().map(|at| number(at) as u32).collect() },
        "flipNormals" => MeshEditOperation::FlipNormals,
        other => panic!("unknown operation {other}"),
    }
}

fn run(mesh: EditableMesh, operation: MeshEditOperation, budget: usize) -> (EditableMesh, EditReport) {
    let mut edit = MeshEdit::new(mesh, operation).expect("admitted");
    let mut last = edit.progress();
    loop {
        let done = edit.step(budget);
        let now = edit.progress();
        assert!(now.0 >= last.0 && now.0 <= now.1 && now.1 == last.1, "progress {last:?} -> {now:?}");
        assert_eq!(done, now.0 == now.1);
        last = now;
        if done {
            return edit.finish();
        }
    }
}

struct Shape {
    points: usize,
    components: usize,
    boundary: usize,
    overused: usize,
    volume: f64,
    area: f64,
}

fn shape(mesh: &EditableMesh) -> Shape {
    let mut ids: BTreeMap<[u32; 3], usize> = BTreeMap::new();
    let point: Vec<usize> = mesh
        .positions
        .iter()
        .map(|p| {
            let next = ids.len();
            *ids.entry(p.map(|x| (x + 0.0).to_bits())).or_insert(next)
        })
        .collect();
    let mut label: Vec<usize> = (0..ids.len()).collect();
    let mut directed: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut edges: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let (mut volume, mut area) = (0.0, 0.0);
    for triangle in &mesh.indices {
        let ids = triangle.map(|i| point[i as usize]);
        for corner in 0..3 {
            let (a, b) = (ids[corner], ids[(corner + 1) % 3]);
            *directed.entry((a, b)).or_default() += 1;
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            let (from, to) = (label[a], label[b]);
            label.iter_mut().filter(|l| **l == from).for_each(|l| *l = to);
        }
        let [a, b, c] = triangle.map(|i| mesh.positions[i as usize].map(f64::from));
        volume += dot(a, cross(b, c)) / 6.0;
        let normal = face_normal([a, b, c]);
        area += dot(normal, normal).sqrt() / 2.0;
    }
    let mut components: Vec<usize> = mesh.indices.iter().map(|t| label[point[t[0] as usize]]).collect();
    components.sort_unstable();
    components.dedup();
    Shape { points: ids.len(), components: components.len(), boundary: edges.values().filter(|&&n| n == 1).count(), overused: directed.values().filter(|&&n| n > 1).count(), volume, area }
}

#[test]
fn every_fixture_case_matches_its_numbers() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let expect = &case["expect"];
        let input = mesh(case["mesh"].as_str().expect("mesh"));
        let (output, report) = run(input.clone(), operation(&case["operation"]), 7);
        let shape = shape(&output);
        let count = |key: &str, actual: usize| {
            if let Some(wanted) = expect.get(key) {
                assert_eq!(actual, number(wanted), "{name}: {key}");
            }
        };
        let measure = |key: &str, actual: f64| {
            if let Some(wanted) = expect.get(key) {
                assert!((actual - wanted.as_f64().expect("number")).abs() < 1e-5, "{name}: {key} {actual}");
            }
        };
        count("triangles", output.indices.len());
        count("vertices", output.positions.len());
        count("points", shape.points);
        count("components", shape.components);
        count("boundaryEdges", shape.boundary);
        count("holesFilled", report.holes_filled);
        count("holesSkipped", report.holes_skipped);
        count("componentsRemoved", report.components_removed);
        measure("volume", shape.volume);
        measure("area", shape.area);
        if let Some(limit) = expect.get("maxTriangles") {
            assert!(output.indices.len() <= number(limit), "{name}: {} triangles", output.indices.len());
        }
        assert_eq!(shape.overused, 0, "{name}: an edge is used twice in one direction");
        assert_eq!((report.triangles_before, report.triangles_after), (input.indices.len(), output.indices.len()), "{name}");
        assert_eq!((report.vertices_before, report.vertices_after), (input.positions.len(), output.positions.len()), "{name}");
        assert!(output.uvs.is_empty() == input.uvs.is_empty() && output.colors.is_empty() == input.colors.is_empty(), "{name}: attributes");
        assert!(output.uvs.is_empty() || output.uvs.len() == output.positions.len(), "{name}: uv length");
        assert!(output.colors.is_empty() || output.colors.len() == output.positions.len(), "{name}: colour length");
        assert!(output.normals.is_empty() || output.normals.len() == output.positions.len(), "{name}: normal length");
    }
}

#[test]
fn chart_coordinates_survive_every_topology_edit() {
    let fixture = fixture();
    let charts: Vec<([f64; 3], [f64; 3], [f64; 3], [f64; 2])> = fixture["charts"]
        .as_array()
        .expect("charts")
        .iter()
        .map(|chart| {
            let row = |key: &str| -> [f64; 3] { std::array::from_fn(|at| chart[key][at].as_f64().expect("number")) };
            (row("origin"), row("s"), row("t"), [chart["cell"][0].as_f64().expect("u"), chart["cell"][1].as_f64().expect("v")])
        })
        .collect();
    for operation in [MeshEditOperation::Simplify { target_triangles: 12 }, MeshEditOperation::Simplify { target_triangles: 24 }, MeshEditOperation::DeleteTriangles { triangles: vec![3, 20] }, MeshEditOperation::FlipNormals] {
        let (output, _) = run(mesh("cube"), operation.clone(), 1);
        for triangle in &output.indices {
            let inside = charts.iter().any(|(origin, s, t, cell)| {
                let normal = cross(*s, *t);
                triangle.iter().all(|&i| {
                    let offset = sub(output.positions[i as usize].map(f64::from), *origin);
                    let uv = [(cell[0] + 0.05 + 0.9 * dot(offset, *s)) / 3.0, (cell[1] + 0.05 + 0.9 * dot(offset, *t)) / 2.0];
                    dot(offset, normal).abs() < 1e-6 && (0..2).all(|axis| (f64::from(output.uvs[i as usize][axis]) - uv[axis]).abs() < 1e-6)
                })
            });
            assert!(inside, "{operation:?}: {triangle:?} left its chart");
        }
    }
}

#[test]
fn smoothing_keeps_coordinates_and_simplifying_keeps_colours_in_place() {
    let cube = mesh("cube");
    let (smoothed, _) = run(cube.clone(), MeshEditOperation::Smooth { iterations: 3, lambda: 0.5, mu: -0.53 }, 5);
    let ordered = |mesh: &EditableMesh| -> Vec<[u32; 2]> {
        let mut uvs: Vec<[u32; 2]> = mesh.uvs.iter().map(|uv| uv.map(f32::to_bits)).collect();
        uvs.sort_unstable();
        uvs
    };
    assert_eq!(ordered(&smoothed), ordered(&cube));
    let (simplified, _) = run(mesh("grid"), MeshEditOperation::Simplify { target_triangles: 8 }, 3);
    for (at, position) in simplified.positions.iter().enumerate() {
        let expected = [position[0] / 4.0, position[1] / 4.0];
        assert_eq!(simplified.uvs[at], expected);
        assert_eq!(simplified.colors[at], [expected[0], expected[1], 0.5]);
    }
}

#[test]
fn a_filled_hole_is_neutral_and_samples_one_texel() {
    let mut open = mesh("openCube");
    open.colors = vec![[1.0, 0.0, 0.0]; open.positions.len()];
    let kept = open.indices.len();
    let (output, _) = run(open, MeshEditOperation::FillHoles { max_rim_vertices: 8 }, 1);
    for triangle in &output.indices[kept..] {
        let uv = output.uvs[triangle[0] as usize];
        for &i in triangle {
            assert_eq!(output.colors[i as usize], NEUTRAL_COLOR);
            assert_eq!(output.uvs[i as usize], uv);
        }
    }
    assert_eq!(output.indices.len() - kept, 6);
}

#[test]
fn the_budget_never_changes_the_result() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let input = mesh(case["mesh"].as_str().expect("mesh"));
        assert_eq!(run(input.clone(), operation(&case["operation"]), 1), run(input, operation(&case["operation"]), usize::MAX), "{}", case["name"]);
    }
}

#[test]
fn an_empty_mesh_passes_every_operation() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let operation = operation(&case["operation"]);
        if !matches!(operation, MeshEditOperation::DeleteTriangles { .. }) {
            assert_eq!(run(EditableMesh::default(), operation, 1).0, EditableMesh::default());
        }
    }
}

#[test]
fn broken_input_is_refused() {
    let refusal = |mesh: EditableMesh, operation: MeshEditOperation| MeshEdit::new(mesh, operation).err();
    let mut short = mesh("cube");
    short.uvs.pop();
    assert_eq!(refusal(short, MeshEditOperation::FlipNormals), Some(MeshEditError::AttributeLength));
    let mut dangling = mesh("cube");
    dangling.indices[0][0] = 999;
    assert_eq!(refusal(dangling, MeshEditOperation::FlipNormals), Some(MeshEditError::IndexOutOfRange));
    let mut broken = mesh("cube");
    broken.positions[0][0] = f32::NAN;
    assert_eq!(refusal(broken, MeshEditOperation::FlipNormals), Some(MeshEditError::NonFinite));
    assert_eq!(refusal(mesh("cube"), MeshEditOperation::DeleteTriangles { triangles: vec![48] }), Some(MeshEditError::SelectionOutOfRange));
    assert_eq!(refusal(mesh("cube"), MeshEditOperation::Smooth { iterations: 1, lambda: f32::INFINITY, mu: 0.0 }), Some(MeshEditError::InvalidParameter));
}

#[test]
fn cropping_keeps_only_the_triangles_whose_centroid_lies_in_the_box() {
    let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [5.0, 0.0, 0.0], [6.0, 0.0, 0.0], [5.0, 1.0, 0.0]];
    let source = EditableMesh { positions, indices: vec![[0, 1, 2], [3, 4, 5]], ..EditableMesh::default() };
    let operation = MeshEditOperation::Crop { center: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], half: [2.0; 3] };
    let (cropped, report) = MeshEdit::new(source, operation).expect("admitted").finish();
    assert_eq!((cropped.indices.len(), cropped.positions.len(), report.triangles_before), (1, 3, 2));
    assert!(cropped.positions.iter().all(|position| position[0] <= 1.0));
}
