//! 🌀️ Radii 3, 2 and 1 at each of the eight corners of a box: a torus piece and a canal face, both touching
//! their neighbours with the unit ball.

use super::super::*;
use super::*;
use semio_framework_3d_brep_surface::Surface;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🧭️corner-radii/🔣️.json");

#[test]
fn every_box_corner_of_three_radii_has_an_exact_torus_and_canal() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let size = [0, 1, 2].map(|axis| law["box"][axis].as_f64().unwrap());
    for index in 0..8usize {
        let corner = [0, 1, 2].map(|axis| if index >> axis & 1 == 1 { size[axis] } else { 0.0 });
        let mut kernel = Brep::new();
        let shape = kernel.box_prim_sync(size[0], size[1], size[2]).unwrap();
        let mut edges: Vec<Option<GeometryHandle>> = vec![None; 3];
        for handle in kernel.deconstruct_sync(&shape).unwrap().edges {
            let bounds = kernel.bounds_sync(&handle).unwrap();
            let axis = (0..3).find(|&i| bounds.max[i] - bounds.min[i] > 1e-3).unwrap();
            if (0..3).all(|i| i == axis || (bounds.min[i] - corner[i]).abs() < 1e-3) {
                edges[axis] = Some(handle);
            }
        }
        let edges = edges.into_iter().map(Option::unwrap).collect();
        let blended = kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: vec![2.0, 1.0, 3.0] }).unwrap();
        assert!(blended.notices.is_empty(), "{corner:?}");
        let body = &kernel.native.body;
        let solid = kernel.native.solid_id(&blended.value[0]).unwrap();
        let surfaces: Vec<&Surface> = body.solid_faces(solid).into_iter().map(|face| body.surfaces.get(body.faces.get(face).unwrap().surface).unwrap()).collect();
        assert_eq!(surfaces.iter().filter(|surface| matches!(surface, Surface::Torus { major_radius, minor_radius, .. } if (major_radius - 2.0).abs() < 1e-9 && (minor_radius - 1.0).abs() < 1e-9)).count(), 1, "{corner:?}");
        let canal = surfaces.iter().find(|surface| matches!(surface, Surface::Nurbs { .. })).unwrap();
        for step in 0..32 {
            let u = f64::from(step) / 32.0;
            let theta = std::f64::consts::FRAC_PI_2 * u;
            let across = ((3.0 + theta.sin()) / (1.0 + theta.sin())).sqrt();
            let center = [3.0 - theta.cos() * across, 2.0 - theta.sin(), 2.0 - theta.cos()];
            for v in [0.0, 0.5, 1.0] {
                let at = canal.eval(v, u);
                let at = [at.x, at.y, at.z];
                let local = [0, 1, 2].map(|i| (at[i] - corner[i]).abs());
                let off: f64 = (0..3).map(|i| (local[i] - center[i]).powi(2)).sum::<f64>().sqrt();
                assert!((off - 1.0).abs() < 1e-7, "{corner:?} {u} {v}: {off}");
                if v == 0.5 {
                    continue;
                }
                let on_large = (local[0] - 3.0).hypot(local[1] - 3.0);
                let on_middle = (local[1] - 2.0).hypot(local[2] - 2.0);
                let radial = if (on_large - 3.0).abs() < 1e-7 {
                    [(local[0] - 3.0) / 3.0, (local[1] - 3.0) / 3.0, 0.0]
                } else {
                    assert!((on_middle - 2.0).abs() < 1e-7, "{corner:?} {u} {v}: {on_large} {on_middle}");
                    [0.0, (local[1] - 2.0) / 2.0, (local[2] - 2.0) / 2.0]
                };
                let normal = canal.normal(v, u).unwrap();
                let along: f64 = [normal.x, normal.y, normal.z].iter().zip(radial).map(|(n, r)| n.abs() * r.abs()).sum();
                assert!((along - 1.0).abs() < 1e-6, "{corner:?} {u} {v}: {along}");
            }
        }
    }
}

/// 🧱️ A box whose edge along `least` is as long as the largest radius, blended at `corner` through the
/// one-shot or the budgeted path: that edge's own tangency curves vanish, on some of these corners as
/// the first edge of a side face's ring.
fn consumed(corner: usize, [one, two, least]: [usize; 3], law: &Value, budgeted: bool) {
    let radii: Vec<f64> = law["radii"].as_array().unwrap().iter().map(|radius| radius.as_f64().unwrap()).collect();
    let size = [0, 1, 2].map(|axis| if axis == least { radii[0] } else { law["across"].as_f64().unwrap() });
    let point = [0, 1, 2].map(|axis| if corner >> axis & 1 == 1 { size[axis] } else { 0.0 });
    let mut kernel = Brep::new();
    let shape = kernel.box_prim_sync(size[0], size[1], size[2]).unwrap();
    let mut edges: Vec<Option<GeometryHandle>> = vec![None; 3];
    for handle in kernel.deconstruct_sync(&shape).unwrap().edges {
        let bounds = kernel.bounds_sync(&handle).unwrap();
        let axis = (0..3).find(|&i| bounds.max[i] - bounds.min[i] > 1e-3).unwrap();
        if (0..3).all(|i| i == axis || (bounds.min[i] - point[i]).abs() < 1e-3) {
            edges[axis] = Some(handle);
        }
    }
    let edges = edges.into_iter().map(Option::unwrap).collect();
    let mut by_axis = vec![0.0; 3];
    (by_axis[one], by_axis[two], by_axis[least]) = (radii[0], radii[1], radii[2]);
    let operation = BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: by_axis };
    let case = format!("{point:?} {one} {two} {least} budgeted {budgeted}");
    let (out, notices) = if budgeted {
        let BrepOperationAdmission::Job(mut job) = kernel.operation_job_sync(operation).unwrap() else { panic!("{case}: no job") };
        loop {
            if let BrepOperationStep::Ready(handles) = kernel.step_operation_job_sync(&mut job, 1).unwrap_or_else(|error| panic!("{case}: {error}")) {
                break (handles[0].clone(), job.notices().len());
            }
        }
    } else {
        let blended = kernel.run_operation_noticed_sync(operation).unwrap_or_else(|error| panic!("{case}: {error}"));
        (blended.value[0].clone(), blended.notices.len())
    };
    assert_eq!(notices, 0, "{case}");
    let expected = law["volume"].as_f64().unwrap();
    let volume = kernel.volume_sync(&out).unwrap();
    assert!((volume - expected).abs() < law["tolerance"].as_f64().unwrap() * expected, "{case}: {volume} vs {expected}");
    let report: Value = serde_json::from_str(&kernel.validate_sync(&out).unwrap()).unwrap();
    assert_eq!(report["ok"].as_bool(), Some(true), "{case}: {report}");
}

#[test]
fn a_smallest_edge_consumed_by_the_largest_radius_still_closes_the_solid() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    for corner in 0..8usize {
        for axes in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            for budgeted in [false, true] {
                consumed(corner, axes, &law["consumed"], budgeted);
            }
        }
    }
}
