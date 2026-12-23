//! ⚪️ Three variable fillets meeting at the origin corner of a cube; the volumes of
//! `🧫️fixtures/⚪️variable-corner` are shared with the Manifold oracle in `🟦️.test.ts`.

use super::super::*;
use super::*;
use semio_framework_3d_brep_construction::staged::{drive_solid, StagedOperation};
use semio_framework_3d_brep_offset::blend::BlendJob;
use semio_framework_3d_brep_representation::topology::EntityRef;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/⚪️variable-corner/🔣️.json");

/// 🧭️ The three edges of `shape` at the corner `(at, at, at)`, turned so that they all start (or all end)
/// there when `starts` says so: a box builds them in both directions.
fn corner_edges(kernel: &mut Brep, shape: &GeometryHandle, starts: Option<bool>, at: f64) -> Vec<GeometryHandle> {
    let all = kernel.deconstruct_sync(shape).unwrap().edges;
    let mut selected = Vec::new();
    for handle in all {
        let id = kernel.native.edge_id(&handle).unwrap();
        let body = &kernel.native.body;
        let edge = body.edges.get(id).unwrap();
        let [first, second] = [edge.v0, edge.v1].map(|v| body.vertices.get(v).unwrap().position);
        let at_corner = |p: [f64; 3]| p.iter().all(|c| (c - at).abs() < 1e-9);
        let (first, second) = (at_corner([first.x, first.y, first.z]), at_corner([second.x, second.y, second.z]));
        if !first && !second {
            continue;
        }
        if starts.is_some_and(|wanted| wanted != first) {
            let coedges = kernel.native.body.edge_coedges(id);
            let edge = kernel.native.body.edges.get_mut(id).unwrap();
            std::mem::swap(&mut edge.v0, &mut edge.v1);
            edge.range = (edge.range.1, edge.range.0);
            for coedge in coedges {
                let coedge = kernel.native.body.coedges.get_mut(coedge).unwrap();
                coedge.forward = !coedge.forward;
                coedge.prange = (coedge.prange.1, coedge.prange.0);
            }
        }
        selected.push(handle);
    }
    assert_eq!(selected.len(), 3);
    selected
}

#[test]
fn a_common_ball_keeps_the_radii_and_mixed_directions_take_the_smaller_one() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let size = law["size"].as_f64().unwrap();
    for row in law["rows"].as_array().unwrap() {
        let mut kernel = Brep::new();
        let shape = kernel.box_prim_sync(size, size, size).unwrap();
        let mut selected = corner_edges(&mut kernel, &shape, row["starts"].as_bool(), 0.0);
        if row["corners"] == 2 {
            selected.extend(corner_edges(&mut kernel, &shape, row["starts"].as_bool(), size));
        }
        let solid = kernel.native.solid_id(&shape).unwrap();
        let ids = kernel.scoped_solid_edges(solid, &selected).unwrap();
        let mut x = kernel.extraction(&[&shape]).unwrap();
        let solid = x.solid(solid).unwrap();
        let ids = x.edges(&ids).unwrap();
        let mut job = BlendJob::variable_fillet(&x.body, solid, &ids, row["radiusStart"].as_f64().unwrap(), row["radiusEnd"].as_f64().unwrap()).unwrap();
        let out = drive_solid(&mut job, &mut x.body, &mut OpRecorder::new()).unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        let codes: Vec<String> = job.notices().iter().map(|notice| notice.code.to_string()).collect();
        let expected: Vec<String> = row["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap().to_string()).collect();
        assert_eq!(codes, expected, "{}", row["id"]);
        let map = kernel.native.body.absorb(&x.body, &[EntityRef::Solid(out)], x.base);
        let out = kernel.native.register_solid(map.solids[&out]);
        let expected = row["volume"].as_f64().unwrap();
        let volume = kernel.volume_sync(&out).unwrap();
        assert!((volume - expected).abs() < 1e-3 * expected, "{}: {volume} vs {expected}", row["id"]);
        let report: Value = serde_json::from_str(&kernel.validate_sync(&out).unwrap()).unwrap();
        assert_eq!(report["ok"].as_bool(), Some(true), "{}: {report}", row["id"]);
    }
}
