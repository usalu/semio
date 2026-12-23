//! 🫧️ Two edges of radius 3 and one of radius 1 at each of the eight corners of a box: the corner face is
//! the envelope of the unit ball touching both larger cylinders, tangent to them along its contact curves.

use super::super::*;
use super::*;
use semio_framework_3d_brep_surface::Surface;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/🧭️corner-radii/🔣️.json");

#[test]
fn the_corner_face_is_the_canal_of_the_smaller_ball_at_every_box_corner() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let size = [0, 1, 2].map(|axis| law["box"][axis].as_f64().unwrap());
    let (large, small) = (3.0_f64, 1.0_f64);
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
        let blended = kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: vec![large, small, large] }).unwrap();
        assert!(blended.notices.is_empty(), "{corner:?}");
        let body = &kernel.native.body;
        let solid = kernel.native.solid_id(&blended.value[0]).unwrap();
        let surfaces: Vec<&Surface> = body.solid_faces(solid).into_iter().map(|face| body.surfaces.get(body.faces.get(face).unwrap().surface).unwrap()).filter(|surface| matches!(surface, Surface::Nurbs { .. })).collect();
        assert_eq!(surfaces.len(), 1, "{corner:?}");
        let local = |p: [f64; 3]| [0, 1, 2].map(|i| (p[i] - corner[i]).abs());
        for step in 0..32 {
            let u = f64::from(step) / 32.0;
            let theta = std::f64::consts::FRAC_PI_2 * u;
            let inset = (large - small) * theta.cos();
            let center = [large - inset, large - (large - small) * theta.sin(), large - inset];
            for v in [0.0, 0.5, 1.0] {
                let at = surfaces[0].eval(v, u);
                let at = local([at.x, at.y, at.z]);
                let off: f64 = (0..3).map(|i| (at[i] - center[i]).powi(2)).sum::<f64>().sqrt();
                assert!((off - small).abs() < 1e-7, "{corner:?} {u} {v}: {off}");
                if v == 0.5 {
                    continue;
                }
                let on_x = (at[1] - large).hypot(at[2] - large);
                let on_z = (at[0] - large).hypot(at[1] - large);
                assert!((on_x - large).abs() < 1e-7 || (on_z - large).abs() < 1e-7, "{corner:?} {u} {v}: {on_x} {on_z}");
                let radial = if (on_x - large).abs() < 1e-7 { [0.0, at[1] - large, at[2] - large] } else { [at[0] - large, at[1] - large, 0.0] };
                let normal = surfaces[0].normal(v, u).unwrap();
                let along: f64 = [normal.x, normal.y, normal.z].iter().zip(radial).map(|(n, r)| n.abs() * r.abs() / large).sum();
                assert!((along - 1.0).abs() < 1e-6, "{corner:?} {u} {v}: {along}");
            }
        }
    }
}

/// 🧱️ The box with the radii 3, 1, 3 on the three edges at the origin, so that the pole is at `(3, 0, 3)`.
fn cornered(kernel: &mut Brep) -> GeometryHandle {
    let shape = kernel.box_prim_sync(10.0, 8.0, 6.0).unwrap();
    let mut edges: Vec<Option<GeometryHandle>> = vec![None; 3];
    for handle in kernel.deconstruct_sync(&shape).unwrap().edges {
        let bounds = kernel.bounds_sync(&handle).unwrap();
        let axis = (0..3).find(|&i| bounds.max[i] - bounds.min[i] > 1e-3).unwrap();
        if (0..3).all(|i| i == axis || bounds.min[i].abs() < 1e-3) {
            edges[axis] = Some(handle);
        }
    }
    let edges = edges.into_iter().map(Option::unwrap).collect();
    kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius: 0.0, tangent_chain: false, radii: vec![3.0, 1.0, 3.0] }).unwrap().value.remove(0)
}

fn assert_valid(kernel: &Brep, shape: &GeometryHandle) {
    let report = kernel.validity_sync(shape).unwrap();
    assert!(report.ok, "{:?}", report.issues.iter().map(|issue| (&issue.code, &issue.entity)).collect::<Vec<_>>());
}

#[test]
fn the_corner_face_with_its_pole_tessellates_to_a_closed_mesh() {
    let mut kernel = Brep::new();
    let out = cornered(&mut kernel);
    assert_valid(&kernel, &out);
    let mesh = kernel.tessellate_sync(&out, 0.005).unwrap();
    let key = |i: u32| [0, 1, 2].map(|axis| (f64::from(mesh.position[3 * i as usize + axis]) * 1e4).round() as i64);
    let mut edges = std::collections::BTreeMap::new();
    let mut volume = 0.0;
    for triangle in mesh.index.chunks_exact(3) {
        let corners = [key(triangle[0]), key(triangle[1]), key(triangle[2])];
        for i in 0..3 {
            let (a, b) = (corners[i], corners[(i + 1) % 3]);
            if a != b {
                *edges.entry(if a < b { (a, b) } else { (b, a) }).or_insert(0) += if a < b { 1 } else { -1 };
            }
        }
        let [a, b, c] = corners.map(|p| p.map(|x| x as f64 * 1e-4));
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    assert!(edges.values().all(|&balance| balance == 0), "{} open edges", edges.values().filter(|&&balance| balance != 0).count());
    assert!((volume - 450.19).abs() < 1.0, "{volume}");
    assert!(mesh.index.len() < 600_000, "refinement did not converge: {} indices", mesh.index.len());
    for (position, normal) in mesh.position.chunks_exact(3).zip(mesh.normal.chunks_exact(3)) {
        if (position[0] - 3.0).abs() < 1e-4 && position[1].abs() < 1e-4 && (position[2] - 3.0).abs() < 1e-4 {
            assert!(normal[1] < -0.999, "{normal:?}");
        }
    }
    assert!(!kernel.export_stl_sync(&[out], 0.01).unwrap().is_empty());
}

#[test]
fn a_boolean_through_the_pole_keeps_the_volume() {
    let mut kernel = Brep::new();
    let out = cornered(&mut kernel);
    let whole = kernel.volume_sync(&out).unwrap();
    let block = kernel.box_prim_sync(3.0, 4.0, 8.0).unwrap();
    let block = kernel.translate_sync(&block, [1.5, -2.0, -1.0].into()).unwrap();
    let outside = kernel.cut_sync(&out, &block).unwrap();
    let inside = kernel.intersect_sync(&out, &block).unwrap();
    assert_valid(&kernel, &outside);
    assert_valid(&kernel, &inside);
    let sum = kernel.volume_sync(&outside).unwrap() + kernel.volume_sync(&inside).unwrap();
    assert!((sum - whole).abs() < 1e-3 * whole, "{sum} vs {whole}");
}
