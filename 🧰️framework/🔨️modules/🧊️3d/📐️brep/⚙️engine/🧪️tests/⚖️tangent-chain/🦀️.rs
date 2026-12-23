//! 🔗️ One selected top edge of a box with rounded upright edges takes its whole tangent chain; the
//! volumes of `🧫️fixtures/🔗️tangent-chain` are shared with the Manifold oracle in `🟦️.test.ts`.

use super::super::*;
use super::*;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🔗️tangent-chain/🔣️.json");

/// 🧱️ The box of the law with its four upright edges rounded, and one straight edge of its top face.
fn rounded(kernel: &mut Brep, law: &Value) -> (GeometryHandle, GeometryHandle) {
    let [width, depth, height] = [0, 1, 2].map(|axis| law["box"][axis].as_f64().unwrap());
    let stock = kernel.box_prim_sync(width, depth, height).unwrap();
    let pick = |kernel: &mut Brep, shape: &GeometryHandle, wanted: &dyn Fn([f64; 3], [f64; 3]) -> bool| -> Vec<GeometryHandle> {
        let all = kernel.deconstruct_sync(shape).unwrap().edges;
        all.into_iter()
            .filter(|handle| {
                let body = &kernel.native.body;
                let edge = body.edges.get(kernel.native.edge_id(handle).unwrap()).unwrap();
                let [a, b] = [edge.v0, edge.v1].map(|v| body.vertices.get(v).unwrap().position);
                wanted([a.x, a.y, a.z], [b.x, b.y, b.z])
            })
            .collect()
    };
    let upright = pick(kernel, &stock, &|a, b| (a[2] - b[2]).abs() > 1.0);
    assert_eq!(upright.len(), 4);
    let shape = kernel.fillet_edges_sync(&stock, &upright, law["corner"].as_f64().unwrap()).unwrap();
    let top = pick(kernel, &shape, &|a, b| (a[2] - height).abs() < 1e-9 && (b[2] - height).abs() < 1e-9 && a[1].abs() < 1e-9 && b[1].abs() < 1e-9);
    assert_eq!(top.len(), 1);
    (shape, top[0].clone())
}

#[test]
fn one_top_edge_takes_its_tangent_chain_and_keeps_the_analytic_volume() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let amount = law["amount"].as_f64().unwrap();
    for kind in ["fillet", "chamfer"] {
        let mut kernel = Brep::new();
        let (shape, edge) = rounded(&mut kernel, &law);
        let edges = vec![edge];
        let operation = match kind {
            "fillet" => BrepOperation::FilletEdges { shape, edges, radius: amount, tangent_chain: true, radii: Vec::new() },
            _ => BrepOperation::ChamferEdges { shape, edges, distance: amount, tangent_chain: true },
        };
        let blended = kernel.run_operation_noticed_sync(operation).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert_eq!(blended.notices.len(), 1, "{kind}");
        assert_eq!(blended.notices[0].code, "blend.tangent-chain", "{kind}");
        let out = &blended.value[0];
        let expected = law[kind]["volume"].as_f64().unwrap();
        let volume = kernel.volume_sync(out).unwrap();
        assert!((volume - expected).abs() < 1e-3 * expected, "{kind}: {volume} vs {expected}");
        let report: Value = serde_json::from_str(&kernel.validate_sync(out).unwrap()).unwrap();
        assert_eq!(report["ok"].as_bool(), Some(true), "{kind}: {report}");
    }
}

#[test]
fn without_the_chain_one_edge_of_a_tangent_run_stays_refused() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let mut kernel = Brep::new();
    let (shape, edge) = rounded(&mut kernel, &law);
    assert!(kernel.fillet_edges_sync(&shape, &[edge], law["amount"].as_f64().unwrap()).is_err());
}
