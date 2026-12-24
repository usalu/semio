//! 🎨️ Fillets and chamfers of picked solid edges against the language-agnostic table that its Python oracle writes and
//! OpenCASCADE reproduces: volume, area, faces, the largest size, the refusals, and the drawn lines against the built edges.
use semio_framework_3d_brep_engine::{BlendShape, Brep, GeometryHandle};
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🔣️.json");

fn point(value: &Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().unwrap())
}

fn length(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or_else(|| panic!("no {key} in {value}"))
}

fn prism(kernel: &mut Brep, outline: &Value, low: f64, height: f64) -> GeometryHandle {
    let ring: Vec<[f64; 3]> = outline.as_array().unwrap().iter().map(|corner| [corner[0].as_f64().unwrap(), corner[1].as_f64().unwrap(), low]).collect();
    let face = kernel.planar_face_from_points_sync(&ring).unwrap();
    kernel.extrude_sync(&face, [0.0, 0.0, 1.0], height).unwrap()
}

fn block(kernel: &mut Brep, size: &Value, origin: [f64; 3]) -> GeometryHandle {
    let [x, y, z] = point(size);
    let block = kernel.box_prim_sync(x, y, z).unwrap();
    kernel.translate_sync(&block, origin).unwrap()
}

fn post(kernel: &mut Brep, solid: &Value, low: f64, height: f64) -> GeometryHandle {
    let size = point(&solid["size"]);
    let post = kernel.cylinder_prim_sync(length(solid, "radius"), height).unwrap();
    kernel.translate_sync(&post, [size[0] * 0.5, size[1] * 0.5, low]).unwrap()
}

fn build(kernel: &mut Brep, solid: &Value) -> GeometryHandle {
    match solid["kind"].as_str().unwrap() {
        "prism" => {
            let height = length(solid, "height");
            let body = prism(kernel, &solid["outline"], 0.0, height);
            solid["holes"].as_array().into_iter().flatten().fold(body, |body, hole| {
                let hole = prism(kernel, hole, -1.0, height + 2.0);
                kernel.cut_sync(&body, &hole).unwrap()
            })
        }
        "polyhedron" if solid["without"].is_object() => {
            let body = block(kernel, &solid["size"], [0.0; 3]);
            let without = &solid["without"];
            let larger = serde_json::json!(point(&without["size"]).map(|side| side + 1.0));
            let notch = block(kernel, &larger, point(&without["origin"]));
            kernel.cut_sync(&body, &notch).unwrap()
        }
        "polyhedron" => {
            let points: Vec<[f64; 3]> = solid["points"].as_array().unwrap().iter().map(point).collect();
            kernel.convex_hull_sync(&points).unwrap()
        }
        "cylinder" => kernel.cylinder_prim_sync(length(solid, "radius"), length(solid, "height")).unwrap(),
        "bore" => {
            let body = block(kernel, &solid["size"], [0.0; 3]);
            let depth = length(solid, "depth");
            let through = depth >= point(&solid["size"])[2];
            let low = point(&solid["size"])[2] - depth - if through { 1.0 } else { 0.0 };
            let tool = post(kernel, solid, low, depth + if through { 2.0 } else { 1.0 });
            kernel.cut_sync(&body, &tool).unwrap()
        }
        "boss" => {
            let body = block(kernel, &solid["size"], [0.0; 3]);
            let top = point(&solid["size"])[2];
            let tool = post(kernel, solid, top, length(solid, "depth"));
            kernel.fuse_sync(&body, &tool).unwrap()
        }
        other => panic!("unknown solid {other}"),
    }
}

fn picked(kernel: &mut Brep, solid: &GeometryHandle, at: [f64; 3]) -> GeometryHandle {
    let edges = kernel.deconstruct_sync(solid).unwrap().edges;
    let gap = |edge: &GeometryHandle| kernel.closest_point_sync(edge, at).unwrap().distance;
    edges.iter().min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap().clone()
}

/// 🚧️ The cases on the rim of an opening, which the kernel refuses to blend.
const RIMS: [&str; 8] = ["fillet: edge of an opening", "fillet: rim of a bore", "fillet: foot of a boss", "fillet: rim of a bore together with the top around it", "chamfer: edge of an opening", "chamfer: rim of a bore", "chamfer: foot of a boss", "chamfer: rim of a bore together with the top around it"];

#[test]
fn solid_edge_blends_match_the_table() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expect = &case["expect"];
        let size = length(case, "size");
        let shape = if case["blend"] == "fillet" { BlendShape::Fillet } else { BlendShape::Chamfer };
        let mut kernel = Brep::new();
        let solid = build(&mut kernel, &case["solid"]);
        let before = kernel.volume_sync(&solid).unwrap();
        let edges: Vec<GeometryHandle> = case["edges"].as_array().unwrap().iter().map(|at| picked(&mut kernel, &solid, point(at))).collect();
        let analysis = kernel.edge_blend_sync(&solid, &edges, shape);
        if let Some(largest) = expect["limit"].as_f64() {
            let found = analysis.as_ref().unwrap_or_else(|refusal| panic!("{name}: {refusal:?}")).largest;
            assert!((found - largest).abs() < 1e-6, "{name}: largest size {found}, expected {largest}");
        }
        let result = match shape {
            BlendShape::Fillet => kernel.fillet_edges_sync(&solid, &edges, size),
            BlendShape::Chamfer => kernel.chamfer_edges_sync(&solid, &edges, size),
        };
        if RIMS.contains(&name) {
            assert_eq!(analysis.unwrap_err().reason.code(), "edge-hole-rim", "{name}");
            continue;
        }
        if let Some(code) = expect["refused"].as_str() {
            match analysis {
                Ok(analysis) => assert!(code == "radius-too-large" && size > analysis.largest, "{name}: analysed although {code}"),
                Err(refusal) => assert_eq!(refusal.reason.code(), code, "{name}"),
            }
            continue;
        }
        let blended = result.unwrap_or_else(|error| panic!("{name}: {error}"));
        kernel.validate_gate_sync(&blended).unwrap_or_else(|issues| panic!("{name}: {issues:?}"));
        assert_eq!(kernel.volume_sync(&solid).unwrap(), before, "{name}: the input solid stays as it was");
        for (figure, found) in [("volume", kernel.volume_sync(&blended).unwrap()), ("area", kernel.area_sync(&blended).unwrap())] {
            let expected = length(expect, figure);
            assert!((found - expected).abs() <= 5e-4 * expected, "{name}: {figure} {found}, expected {expected}");
        }
        let topology = kernel.deconstruct_sync(&blended).unwrap();
        assert_eq!(topology.faces.len() as u64, expect["faces"].as_u64().unwrap(), "{name}: faces");
        for line in &analysis.unwrap().lines {
            for at in line {
                let drawn = std::array::from_fn(|axis| at.at[axis] + at.rate[axis] * size);
                let gap = topology.edges.iter().map(|edge| kernel.closest_point_sync(edge, drawn).unwrap().distance).fold(f64::INFINITY, f64::min);
                assert!(gap < 1e-6, "{name}: the drawn point {drawn:?} is {gap} from every edge of the result");
            }
        }
    }
}

/// 🔎️ A drawn edge finds its exact edge again, and a line that is no edge finds none.
#[test]
fn a_drawn_line_names_its_edge() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim_sync(4.0, 3.0, 2.0).unwrap();
    let found = kernel.drawn_edge_sync(&solid, &[[4.0, 0.00001, 2.0], [0.0, 0.0, 2.0]]).unwrap().unwrap();
    assert!(kernel.closest_point_sync(&found, [2.0, 0.0, 2.0]).unwrap().distance < 1e-9);
    assert!(kernel.drawn_edge_sync(&solid, &[[0.0, 0.0, 0.0], [4.0, 3.0, 2.0]]).unwrap().is_none());
    let round = kernel.cylinder_prim_sync(1.0, 2.0).unwrap();
    let rim: Vec<[f64; 3]> = (0..=32).map(|step| std::f64::consts::TAU * f64::from(step) / 32.0).map(|angle| [angle.cos(), angle.sin(), 2.0]).collect();
    let found = kernel.drawn_edge_sync(&round, &rim).unwrap().unwrap();
    assert_eq!(kernel.edges_around_sync(&round, &rim[1..]).unwrap(), vec![found.clone()], "the rim borders the top");
    assert_eq!(kernel.edges_around_sync(&solid, &[[0.0, 0.0, 2.0], [4.0, 0.0, 2.0], [4.0, 3.0, 2.0], [0.0, 3.0, 2.0]]).unwrap().len(), 4);
    assert!(kernel.closest_point_sync(&found, [0.0, 1.0, 2.0]).unwrap().distance < 1e-9);
}
