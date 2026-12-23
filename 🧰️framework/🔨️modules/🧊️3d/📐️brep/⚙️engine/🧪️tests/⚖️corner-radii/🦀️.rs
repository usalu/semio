//! 🧭️ Three edges with their own radii at each of the eight corners of a box; the volumes of
//! `🧫️fixtures/🧭️corner-radii` are shared with the closed form and the Manifold oracle in `🟦️.test.ts`.

use super::super::*;
use super::*;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🧭️corner-radii/🔣️.json");

/// 🧱️ The edges of the box at `corner` along x, y and z, in this order.
fn corner_edges(kernel: &mut Brep, shape: &GeometryHandle, corner: [f64; 3]) -> Vec<GeometryHandle> {
    let all = kernel.deconstruct_sync(shape).unwrap().edges;
    let mut found: Vec<Option<GeometryHandle>> = vec![None; 3];
    for handle in all {
        let body = &kernel.native.body;
        let edge = body.edges.get(kernel.native.edge_id(&handle).unwrap()).unwrap();
        let [a, b] = [edge.v0, edge.v1].map(|v| body.vertices.get(v).unwrap().position).map(|p| [p.x, p.y, p.z]);
        let here = |p: [f64; 3]| (0..3).all(|i| (p[i] - corner[i]).abs() < 1e-9);
        if here(a) || here(b) {
            let axis = (0..3).find(|&i| (a[i] - b[i]).abs() > 1e-9).unwrap();
            found[axis] = Some(handle);
        }
    }
    found.into_iter().map(Option::unwrap).collect()
}

#[test]
fn every_box_corner_gives_each_edge_its_radius_in_the_listed_order() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let size = [0, 1, 2].map(|axis| law["box"][axis].as_f64().unwrap());
    for row in law["rows"].as_array().unwrap() {
        let radii: Vec<f64> = row["radii"].as_array().unwrap().iter().map(|r| r.as_f64().unwrap()).collect();
        for index in 0..8usize {
            let corner = [0, 1, 2].map(|axis| if index >> axis & 1 == 1 { size[axis] } else { 0.0 });
            let mut kernel = Brep::new();
            let shape = kernel.box_prim_sync(size[0], size[1], size[2]).unwrap();
            let edges = corner_edges(&mut kernel, &shape, corner);
            let case = format!("{} at {corner:?}", row["id"]);
            let blended = kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: radii.clone() }).unwrap_or_else(|error| panic!("{case}: {error}"));
            let codes: Vec<String> = blended.notices.iter().map(|notice| notice.code.to_string()).collect();
            let expected: Vec<String> = row["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap().to_string()).collect();
            assert_eq!(codes, expected, "{case}");
            let out = &blended.value[0];
            let expected = row["volume"].as_f64().unwrap();
            let volume = kernel.volume_sync(out).unwrap();
            assert!((volume - expected).abs() < row["tolerance"].as_f64().unwrap() * expected, "{case}: {volume} vs {expected}");
            let report: Value = serde_json::from_str(&kernel.validate_sync(out).unwrap()).unwrap();
            assert_eq!(report["ok"].as_bool(), Some(true), "{case}: {report}");
        }
    }
}

#[test]
fn one_edge_with_two_radii_is_refused() {
    let mut kernel = Brep::new();
    let shape = kernel.box_prim_sync(10.0, 8.0, 6.0).unwrap();
    let edge = corner_edges(&mut kernel, &shape, [0.0; 3]).remove(0);
    let edges = vec![edge.clone(), edge];
    assert!(kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: vec![1.0, 2.0] }).is_err());
}
