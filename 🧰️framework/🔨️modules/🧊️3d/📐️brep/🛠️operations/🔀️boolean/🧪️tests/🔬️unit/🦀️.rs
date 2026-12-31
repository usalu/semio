#![cfg(test)]
#![allow(unused_imports)]

use semio_framework_3d_brep_boolean::*;
use semio_framework_3d_brep_boolean::testkit::*;
use semio_framework_3d_brep_construction::primitives::{make_convex_hull};
use semio_framework_3d_brep_representation::contract::{PointClassification};
use semio_framework_3d_brep_queries::mass_properties::{solid_volume};
use semio_framework_3d_brep_validation::validate_body;
use semio_framework_3d_brep_representation::arena::{SolidId};
use semio_framework_3d_brep_representation::error::{KernelError};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

use semio_framework_3d_brep_construction::primitives::{make_box, make_cylinder, make_sphere};
use semio_framework_3d_brep_construction::transform::transform_solid;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_test_fixtures::fixture_path;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn translate_solid(body: &mut Body, solid: SolidId, delta: Vec3, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    transform_solid(body, solid, &Affine3::translation(delta), rec)
}

/// 🧪 Regression guard for the `classification::point_in_solid` sphere-trim bug worked around
/// locally by [`local_point_in_solid`]: a plain, unsplit unit sphere's own center (and a
/// clearly-interior off-center point) must classify `Inside`.
#[semio_framework_async_macros::async_test]
async fn local_point_in_solid_handles_plain_sphere_interior() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let s = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    assert!(matches!(local_point_in_solid(&body, s, Pnt3::new(0.0, 0.0, 0.0), 1e-6), Ok(PointClassification::Inside)));
    assert!(matches!(local_point_in_solid(&body, s, Pnt3::new(0.5, 0.0, 0.0), 1e-6), Ok(PointClassification::Inside)));
    assert!(matches!(local_point_in_solid(&body, s, Pnt3::new(2.0, 0.0, 0.0), 1e-6), Ok(PointClassification::Outside)));
    let b = translate_solid(&mut body, s, Vec3::new(0.0, 0.0, 1.2), &mut rec).unwrap();
    let p = Pnt3::new(-0.44721359549995704, -5.410403269529241e-16, 0.8944271909999163);
    assert!(matches!(local_point_in_solid(&body, b, p, 1e-6), Ok(PointClassification::Inside)));
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn offset_unit_cube(body: &mut Body, offset: Pnt3, rec: &mut OpRecorder) -> SolidId {
    let corners = [
        offset + Vec3::new(0.0, 0.0, 0.0),
        offset + Vec3::new(1.0, 0.0, 0.0),
        offset + Vec3::new(1.0, 1.0, 0.0),
        offset + Vec3::new(0.0, 1.0, 0.0),
        offset + Vec3::new(0.0, 0.0, 1.0),
        offset + Vec3::new(1.0, 0.0, 1.0),
        offset + Vec3::new(1.0, 1.0, 1.0),
        offset + Vec3::new(0.0, 1.0, 1.0),
    ];
    make_convex_hull(body, &corners, rec).expect("offset cube hull")
}

#[semio_framework_async_macros::async_test]
async fn disjoint_unit_boxes_fuse_volume_near_two() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let b = offset_unit_cube(&mut body, Pnt3::new(2.0, 0.0, 0.0), &mut rec);
    let fused = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let vol = solid_volume(&body, fused, 1e-6).unwrap();
    assert!((vol - 2.0).abs() < 1e-3, "expected volume ≈ 2, got {vol}");
}

#[semio_framework_async_macros::async_test]
async fn overlapping_aabb_intersect_volume_matches_dims() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let b = offset_unit_cube(&mut body, Pnt3::new(0.5, 0.5, 0.5), &mut rec);
    let hit = boolean_solid(&mut body, a, b, BooleanOp::Intersect, 1e-6, &mut rec).unwrap();
    let vol = solid_volume(&body, hit, 1e-6).unwrap();
    let expected = 0.5 * 0.5 * 0.5;
    assert!((vol - expected).abs() < 1e-3, "expected {expected}, got {vol}");
}

#[semio_framework_async_macros::async_test]
async fn boolean_unite_is_deterministic() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let b = offset_unit_cube(&mut body, Pnt3::new(2.0, 0.0, 0.0), &mut rec);
    let faces_before = body.faces.len();
    let r1 = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let delta1 = body.faces.len() - faces_before;
    let n1 = body.solid_faces(r1).len();
    let faces_mid = body.faces.len();
    let r2 = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let delta2 = body.faces.len() - faces_mid;
    let n2 = body.solid_faces(r2).len();
    assert_eq!(delta1, delta2);
    assert_eq!(n1, n2);
}

/// 🧪 A cutter reaching 0.01 past the host leaves frames of that width outside it, which no fixed UV grid samples.
#[semio_framework_async_macros::async_test]
async fn a_cutter_through_a_mitred_prism_classifies_its_sliver_faces() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let outline = [(0.0, 0.0), (4.0, 0.0), (3.7, 0.3), (0.3, 0.3)];
    let corners: Vec<Pnt3> = [0.0, 3.0].into_iter().flat_map(|z| outline.map(|(x, y)| Pnt3::new(x, y, z))).collect();
    let wall = make_convex_hull(&mut body, &corners, &mut rec).unwrap();
    let tool = make_box(&mut body, 1.0, 0.32, 2.01, &mut rec).unwrap();
    let tool = translate_solid(&mut body, tool, Vec3::new(1.0, -0.01, -0.01), &mut rec).unwrap();
    let cut = boolean_solid(&mut body, wall, tool, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
    let volume = solid_volume(&body, cut, 1e-6).unwrap();
    assert!((volume - (3.7 * 0.3 * 3.0 - 1.0 * 0.3 * 2.0)).abs() < 1e-6, "cut volume {volume}");
}

/// 🧪 A cutter face lying in the plane of a mitre's inner edge meets that one host edge through both faces sharing it.
#[semio_framework_async_macros::async_test]
async fn a_cutter_face_through_an_inner_mitre_edge_cuts_once() {
    for (from, to) in [(0.3, 1.0), (3.0, 3.7)] {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let outline = [(0.0, 0.0), (4.0, 0.0), (3.7, 0.3), (0.3, 0.3)];
        let corners: Vec<Pnt3> = [0.0, 3.0].into_iter().flat_map(|z| outline.map(|(x, y)| Pnt3::new(x, y, z))).collect();
        let wall = make_convex_hull(&mut body, &corners, &mut rec).unwrap();
        let tool = make_box(&mut body, to - from, 0.32, 2.01, &mut rec).unwrap();
        let tool = translate_solid(&mut body, tool, Vec3::new(from, -0.01, -0.01), &mut rec).unwrap();
        let cut = boolean_solid(&mut body, wall, tool, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
        let volume = solid_volume(&body, cut, 1e-6).unwrap();
        assert!((volume - (3.7 * 0.3 * 3.0 - (to - from) * 0.3 * 2.0)).abs() < 1e-6, "{from}..{to}: cut volume {volume}");
    }
}

#[semio_framework_async_macros::async_test]
async fn cut_disjoint_preserves_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let b = offset_unit_cube(&mut body, Pnt3::new(3.0, 0.0, 0.0), &mut rec);
    let vol_a = solid_volume(&body, a, 1e-6).unwrap();
    let cut = boolean_solid(&mut body, a, b, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
    let vol_cut = solid_volume(&body, cut, 1e-6).unwrap();
    assert!((vol_cut - vol_a).abs() < 1e-3, "cut volume {vol_cut} vs A {vol_a}");
}

#[semio_framework_async_macros::async_test]
async fn adversarial_scale_sweep_determinism() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    for scale in [0.1_f64, 1.0, 10.0, 100.0] {
        let a = make_box(&mut body, scale, scale, scale, &mut rec).unwrap();
        let o = Pnt3::new(scale * 2.0, 0.0, 0.0);
        let corners = [
            o,
            Pnt3::new(o.x + scale, o.y, o.z),
            Pnt3::new(o.x + scale, o.y + scale, o.z),
            Pnt3::new(o.x, o.y + scale, o.z),
            Pnt3::new(o.x, o.y, o.z + scale),
            Pnt3::new(o.x + scale, o.y, o.z + scale),
            Pnt3::new(o.x + scale, o.y + scale, o.z + scale),
            Pnt3::new(o.x, o.y + scale, o.z + scale),
        ];
        let b = make_convex_hull(&mut body, &corners, &mut rec).unwrap();
        let u0 = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
        let u1 = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
        assert_eq!(body.solid_faces(u0).len(), body.solid_faces(u1).len());
        let v = solid_volume(&body, u0, scale * 1e-4).unwrap();
        assert!((v - 2.0 * scale.powi(3)).abs() < scale.powi(3) * 1e-2, "scale={scale} v={v}");
    }
}

#[semio_framework_async_macros::async_test]
async fn fuzz_random_aabb_intersect_volume_nonnegative() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let mut seed = 1u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let w = 0.5 + (seed % 50) as f64 * 0.1;
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let ox = (seed % 20) as f64 * 0.25;
        let a = make_box(&mut body, 2.0, 2.0, 2.0, &mut rec).unwrap();
        let o = Pnt3::new(ox, ox * 0.5, 0.0);
        let corners =
            [o, Pnt3::new(o.x + w, o.y, o.z), Pnt3::new(o.x + w, o.y + w, o.z), Pnt3::new(o.x, o.y + w, o.z), Pnt3::new(o.x, o.y, o.z + w), Pnt3::new(o.x + w, o.y, o.z + w), Pnt3::new(o.x + w, o.y + w, o.z + w), Pnt3::new(o.x, o.y + w, o.z + w)];
        let b = make_convex_hull(&mut body, &corners, &mut rec).unwrap();
        if let Ok(inter) = boolean_solid(&mut body, a, b, BooleanOp::Intersect, 1e-6, &mut rec) {
            assert!(solid_volume(&body, inter, 1e-3).unwrap() >= -1e-9);
        }
    }
}

// #region 🧪️ExactCurvedTests

/// 🧪 A cylinder through the center of a box, radius small enough that the cylinder only
/// crosses the box's top/bottom planar caps (as closed interior circles) and its own lateral
/// face only meets the box at those two caps too — every imprint curve in this scenario is the
/// "closed, fully interior" case, exercising `split_face_by_interior_curve` on both a planar
/// and a cylindrical support. Volume = box − (cylinder ∩ box) by the closed-form cylinder
/// volume clipped to the box's height.
#[semio_framework_async_macros::async_test]
async fn box_union_cylinder_through_exact_volume_and_validates() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_solid = make_box(&mut body, 4.0, 4.0, 2.0, &mut rec).unwrap();
    let box_solid = translate_solid(&mut body, box_solid, Vec3::new(-2.0, -2.0, -0.5), &mut rec).unwrap();
    let cyl = make_cylinder(&mut body, 0.5, 4.0, &mut rec).unwrap();
    let cyl = translate_solid(&mut body, cyl, Vec3::new(0.0, 0.0, -2.0), &mut rec).unwrap();
    let united = boolean_solid(&mut body, box_solid, cyl, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, united, 1e-4).unwrap();
    let box_vol = 4.0 * 4.0 * 2.0;
    let cyl_vol = std::f64::consts::PI * 0.5 * 0.5 * 4.0;
    let overlap_vol = std::f64::consts::PI * 0.5 * 0.5 * 2.0;
    let expected = box_vol + cyl_vol - overlap_vol;
    assert!((vol - expected).abs() / expected < 5e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 Same geometry, `Cut`: the cylinder bores a round hole through the box.
#[semio_framework_async_macros::async_test]
async fn box_minus_cylinder_bore_exact_volume_and_validates() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_solid = make_box(&mut body, 4.0, 4.0, 2.0, &mut rec).unwrap();
    let box_solid = translate_solid(&mut body, box_solid, Vec3::new(-2.0, -2.0, -0.5), &mut rec).unwrap();
    let cyl = make_cylinder(&mut body, 0.5, 4.0, &mut rec).unwrap();
    let cyl = translate_solid(&mut body, cyl, Vec3::new(0.0, 0.0, -2.0), &mut rec).unwrap();
    let bored = boolean_solid(&mut body, box_solid, cyl, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, bored, 1e-4).unwrap();
    let box_vol = 4.0 * 4.0 * 2.0;
    let bore_vol = std::f64::consts::PI * 0.5 * 0.5 * 2.0;
    let expected = box_vol - bore_vol;
    assert!((vol - expected).abs() / expected < 5e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 Two spheres overlapping (a lens): sphere/sphere intersection circle stays away from
/// either sphere's own seam/poles, so both sides see it as a closed interior curve.
#[semio_framework_async_macros::async_test]
async fn sphere_union_sphere_lens_exact_volume_and_validates() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b = translate_solid(&mut body, b, Vec3::new(0.0, 0.0, 1.2), &mut rec).unwrap();
    let united = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let sphere_vol = 4.0 / 3.0 * std::f64::consts::PI;
    let (r, d) = (1.0_f64, 1.2_f64);
    let lens = std::f64::consts::PI * (4.0 * r + d) * (2.0 * r - d).powi(2) / 12.0;
    let expected = 2.0 * sphere_vol - lens;
    let vol = solid_volume(&body, united, 1e-4).unwrap();
    assert!((vol - expected).abs() / expected < 1e-2, "expected≈{expected}, got {vol}");
}

/// 🧪 A∪A / A∩A / A∖A on a single sphere via its own coincident-face special case (a solid
/// booleaned with itself has every face pair exactly coincident).
#[semio_framework_async_macros::async_test]
async fn self_boolean_identities_on_a_sphere() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let a2 = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let vol_a = solid_volume(&body, a, 1e-6).unwrap();
    let union = boolean_solid(&mut body, a, a2, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    assert!((solid_volume(&body, union, 1e-6).unwrap() - vol_a).abs() / vol_a < 1e-6, "A∪A must equal A's volume");

    let mut body2 = Body::new();
    let mut rec2 = OpRecorder::new();
    let c = make_sphere(&mut body2, 1.0, &mut rec2).unwrap();
    let c2 = make_sphere(&mut body2, 1.0, &mut rec2).unwrap();
    let vol_c = solid_volume(&body2, c, 1e-6).unwrap();
    let inter = boolean_solid(&mut body2, c, c2, BooleanOp::Intersect, 1e-6, &mut rec2).unwrap();
    assert!((solid_volume(&body2, inter, 1e-6).unwrap() - vol_c).abs() / vol_c < 1e-6, "A∩A must equal A's volume");
}

/// 🧪 Commutativity of union/intersect (volume): `A∪B == B∪A`, `A∩B == B∩A`.
#[semio_framework_async_macros::async_test]
async fn union_and_intersect_are_commutative_by_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a1 = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b1 = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b1 = translate_solid(&mut body, b1, Vec3::new(0.0, 0.0, 1.2), &mut rec).unwrap();
    let u_ab = boolean_solid(&mut body, a1, b1, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let v_ab = solid_volume(&body, u_ab, 1e-4).unwrap();

    let mut body2 = Body::new();
    let mut rec2 = OpRecorder::new();
    let a2 = make_sphere(&mut body2, 1.0, &mut rec2).unwrap();
    let b2 = make_sphere(&mut body2, 1.0, &mut rec2).unwrap();
    let a2 = translate_solid(&mut body2, a2, Vec3::new(0.0, 0.0, 1.2), &mut rec2).unwrap();
    let u_ba = boolean_solid(&mut body2, b2, a2, BooleanOp::Unite, 1e-6, &mut rec2).unwrap();
    let v_ba = solid_volume(&body2, u_ba, 1e-4).unwrap();
    assert!((v_ab - v_ba).abs() / v_ab < 1e-6, "union must be commutative: {v_ab} vs {v_ba}");

    let mut body3 = Body::new();
    let mut rec3 = OpRecorder::new();
    let a3 = make_sphere(&mut body3, 1.0, &mut rec3).unwrap();
    let b3 = make_sphere(&mut body3, 1.0, &mut rec3).unwrap();
    let b3 = translate_solid(&mut body3, b3, Vec3::new(0.0, 0.0, 1.2), &mut rec3).unwrap();
    let i_ab = boolean_solid(&mut body3, a3, b3, BooleanOp::Intersect, 1e-6, &mut rec3).unwrap();
    let vi_ab = solid_volume(&body3, i_ab, 1e-4).unwrap();

    let mut body4 = Body::new();
    let mut rec4 = OpRecorder::new();
    let a4 = make_sphere(&mut body4, 1.0, &mut rec4).unwrap();
    let b4 = make_sphere(&mut body4, 1.0, &mut rec4).unwrap();
    let a4 = translate_solid(&mut body4, a4, Vec3::new(0.0, 0.0, 1.2), &mut rec4).unwrap();
    let i_ba = boolean_solid(&mut body4, b4, a4, BooleanOp::Intersect, 1e-6, &mut rec4).unwrap();
    let vi_ba = solid_volume(&body4, i_ba, 1e-4).unwrap();
    assert!((vi_ab - vi_ba).abs() / vi_ab < 1e-6, "intersect must be commutative: {vi_ab} vs {vi_ba}");
}

/// 🧪 A tangent (just-touching, not overlapping) sphere pair: union volume must be the exact
/// sum (no lens carved out), and the classifier must not choke on the near-zero-margin contact.
#[semio_framework_async_macros::async_test]
async fn tangent_spheres_union_volume_is_exact_sum() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b = make_sphere(&mut body, 1.0, &mut rec).unwrap();
    let b = translate_solid(&mut body, b, Vec3::new(2.0 + 1e-4, 0.0, 0.0), &mut rec).unwrap();
    let united = boolean_solid(&mut body, a, b, BooleanOp::Unite, 1e-3, &mut rec).unwrap();
    let vol = solid_volume(&body, united, 1e-4).unwrap();
    let expected = 2.0 * 4.0 / 3.0 * std::f64::consts::PI;
    assert!((vol - expected).abs() / expected < 1e-2, "expected≈{expected}, got {vol}");
}

// #endregion 🧪️ExactCurvedTests

/// 🧪 Every analytic primitive must be structurally valid on its own — the boolean re-runs
/// `validate_body` over its result and attributes anything it cannot pin on a pre-existing solid
/// to itself, so a primitive that is born invalid fails every boolean that touches it.
/// 🐛 Both halves of this were live: the sphere's two collapsed POLE edges (one use each, zero
/// length) were reported as `shell-not-closed` + `degenerate-edge`, and its single face measured
/// ZERO area (`sliver-face`) because the duplicate pole vertex in its UV boundary blocked every
/// ear of the triangulation. 🐛 And the cone was born INWARD: its lateral surface's frame paired a
/// `z = −Z` axis with an unmirrored `y = Y`, making the frame left-handed and negating `du × dv`,
/// so its signed volume came out exactly `−πr²h/3`. Each primitive's own closed-form volume is
/// asserted here WITH ITS SIGN, since `validate_body`'s orientation check is the only thing that
/// would otherwise catch it and a positive magnitude alone proves nothing.
#[semio_framework_async_macros::async_test]
async fn analytic_primitives_are_structurally_valid() {
    let pi = std::f64::consts::PI;
    for (name, expected) in [("sphere", 4.0 / 3.0 * pi), ("torus", 2.0 * pi * pi * 2.0 * 0.25), ("cylinder", 2.0 * pi), ("cone", pi / 3.0 * 2.0), ("box", 1.0)] {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = match name {
            "sphere" => make_sphere(&mut body, 1.0, &mut rec),
            "torus" => semio_framework_3d_brep_construction::primitives::make_torus(&mut body, 2.0, 0.5, &mut rec),
            "cylinder" => make_cylinder(&mut body, 1.0, 2.0, &mut rec),
            "cone" => semio_framework_3d_brep_construction::primitives::make_cone(&mut body, 1.0, 2.0, &mut rec),
            _ => make_box(&mut body, 1.0, 1.0, 1.0, &mut rec),
        }
        .unwrap();
        let issues = validate_body(&body);
        assert!(issues.is_empty(), "{name}: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
        let signed = semio_framework_3d_brep_queries::mass_properties::solid_signed_volume(&body, solid, 1e-4).unwrap();
        assert!((signed - expected).abs() <= 5e-3 * expected, "{name}: signed volume {signed}, expected {expected}");
    }
}

/// 🧪 A box slab cutting clean THROUGH a box (process3d's crosscut): the tool overhangs the stock on
/// four sides, so every stock face is split by two parallel open chains and each tool side face
/// receives a closed rectangle of four line segments. The result is two disjoint boxes.
#[semio_framework_async_macros::async_test]
async fn box_minus_box_through_slab_splits_into_two_boxes() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 3.0, 0.2, 0.3, &mut rec).unwrap();
    let stock = translate_solid(&mut body, stock, Vec3::new(-1.5, -0.1, 0.0), &mut rec).unwrap();
    let tool = make_box(&mut body, 0.02, 0.3, 0.4, &mut rec).unwrap();
    let tool = translate_solid(&mut body, tool, Vec3::new(1.34, -0.15, -0.05), &mut rec).unwrap();
    let cut = boolean_solid(&mut body, stock, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("{e:?}")).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, cut, 1e-4).unwrap();
    let expected = 3.0 * 0.2 * 0.3 - 0.02 * 0.2 * 0.3;
    assert!((vol - expected).abs() / expected < 1e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 A box pocket cutting THROUGH a box top-to-bottom while staying inside it laterally
/// (process3d's inference fixture): the stock's top and bottom faces each receive a closed
/// rectangle (hole), the tool's four side faces two parallel open chains. One solid with a
/// square through-hole.
#[semio_framework_async_macros::async_test]
async fn box_minus_box_through_pocket_leaves_a_square_hole() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let tool = make_box(&mut body, 0.4, 0.4, 1.2, &mut rec).unwrap();
    let tool = translate_solid(&mut body, tool, Vec3::new(0.3, 0.3, -0.1), &mut rec).unwrap();
    let cut = boolean_solid(&mut body, stock, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("{e:?}")).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, cut, 1e-4).unwrap();
    let expected = 1.0 - 0.4 * 0.4 * 1.0;
    assert!((vol - expected).abs() / expected < 1e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 A box pocket entering a box through one face and stopping inside it (a blind pocket): the
/// entered face receives a closed rectangle, the tool's four side faces one open chain each, and the
/// tool's far cap lies wholly inside the stock as the pocket floor.
#[semio_framework_async_macros::async_test]
async fn box_minus_box_blind_pocket_removes_the_pocket_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let tool = make_box(&mut body, 0.4, 0.4, 1.2, &mut rec).unwrap();
    let tool = translate_solid(&mut body, tool, Vec3::new(0.1, 0.1, -0.7), &mut rec).unwrap();
    let cut = boolean_solid(&mut body, stock, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("{e:?}")).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, cut, 1e-4).unwrap();
    let expected = 1.0 - 0.4 * 0.4 * 0.5;
    assert!((vol - expected).abs() / expected < 1e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 A notch whose tool is flush with the stock's top and both side faces (process3d's lap joint):
/// three coplanar face pairs, the tool otherwise inside the stock. The result is the stock with an
/// open rectangular notch, never a closed void.
#[semio_framework_async_macros::async_test]
async fn box_minus_box_flush_notch_removes_the_notch_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 3.0, 0.2, 0.3, &mut rec).unwrap();
    let stock = translate_solid(&mut body, stock, Vec3::new(-1.5, -0.1, 0.0), &mut rec).unwrap();
    let tool = make_box(&mut body, 0.3, 0.2, 0.08, &mut rec).unwrap();
    let tool = translate_solid(&mut body, tool, Vec3::new(0.45, -0.1, 0.22), &mut rec).unwrap();
    let cut = boolean_solid(&mut body, stock, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("{e:?}")).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, cut, 1e-4).unwrap();
    let expected = 3.0 * 0.2 * 0.3 - 0.3 * 0.2 * 0.08;
    assert!((vol - expected).abs() / expected < 1e-3, "expected≈{expected}, got {vol}");
}

/// 🧪 A cylinder entering a box through one face and stopping inside it (a blind bore, process3d's
/// dowel hole): the entered face receives a full circle, the cylinder's lateral face a seam-crossing
/// circle, and its far cap becomes the bore's floor.
#[semio_framework_async_macros::async_test]
async fn box_minus_cylinder_blind_bore_removes_the_bore_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let bit = make_cylinder(&mut body, 0.1, 1.0, &mut rec).unwrap();
    let bit = translate_solid(&mut body, bit, Vec3::new(0.5, 0.5, 0.5), &mut rec).unwrap();
    let bored = boolean_solid(&mut body, stock, bit, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("{e:?}")).unwrap();
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, bored, 1e-4).unwrap();
    let expected = 1.0 - std::f64::consts::PI * 0.1 * 0.1 * 0.5;
    assert!((vol - expected).abs() / expected < 5e-3, "expected≈{expected}, got {vol}");
}

/// 🧪️ Preserves coincident boundary occupancy across aligned and opposed outward orientations.
#[test]
fn coincident_face_boundary_selection_agrees_with_the_neutral_law() {
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/coincident-boundary/🔣️.json")).unwrap()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let op = match row["operation"].as_str().unwrap() { "union" => BooleanOp::Unite, "intersection" => BooleanOp::Intersect, "difference" => BooleanOp::Cut, _ => unreachable!() };
        assert_eq!(keep_coincident_boundary(op, row["aligned"].as_bool().unwrap()), row["retainsBoundary"].as_bool().unwrap(), "neutral coincident boundary: {row}");
    }
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let b = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let aligned = find_coincident_face_pairs(&body, &body.solid_faces(a), &body.solid_faces(b), 1e-6);
    assert_eq!(aligned.len(), 6);
    assert!(aligned.iter().all(|&(_, _, same)| same));
    let adjacent = translate_solid(&mut body, b, Vec3::new(0.0, 0.0, 1.0), &mut rec).unwrap();
    let opposed = find_coincident_face_pairs(&body, &body.solid_faces(a), &body.solid_faces(adjacent), 1e-6);
    assert_eq!(opposed.len(), 1);
    assert!(!opposed[0].2);
}


/// 🧪️ Retains one closed shared seam when a cylindrical bore is refilled by its matching tool.
#[semio_framework_async_macros::async_test]
async fn coincident_bore_refill_retains_a_closed_owned_seam() {
    let row: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/coincident-seam/🔣️.json")).unwrap()).unwrap();
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let dims = row["stock"].as_array().unwrap();
    let stock = make_box(&mut body, dims[0].as_f64().unwrap(), dims[1].as_f64().unwrap(), dims[2].as_f64().unwrap(), &mut rec).unwrap();
    let bit = make_cylinder(&mut body, row["radius"].as_f64().unwrap(), row["height"].as_f64().unwrap(), &mut rec).unwrap();
    let offset = row["translation"].as_array().unwrap();
    let bit = translate_solid(&mut body, bit, Vec3::new(offset[0].as_f64().unwrap(), offset[1].as_f64().unwrap(), offset[2].as_f64().unwrap()), &mut rec).unwrap();
    let bored = boolean_solid(&mut body, stock, bit, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
    let filled = boolean_solid(&mut body, bored, bit, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    let issues = validate_body(&body);
    assert_eq!(issues.is_empty(), row["closedShell"].as_bool().unwrap(), "neutral closed seam: {issues:?}");
    let volume = solid_volume(&body, filled, 1e-4).unwrap();
    assert!((volume - row["expectedVolume"].as_f64().unwrap()).abs() < 1e-3);
}

/// 🧪 A wide thin disc whose lateral surface clears the stock cuts a flat recess off the stock top: the disc's lower cap meets only the four side faces, so every surviving piece of that cap, including its ring outside the stock, needs an interior sample (process3d diamond-saw crosscut, 0.2 x 0.18 x 0.05 stock, 0.35 m blade, 4 mm kerf).
#[semio_framework_async_macros::async_test]
async fn wide_thin_disc_cuts_a_flat_recess_off_the_box_top() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let stock = make_box(&mut body, 0.2, 0.18, 0.05, &mut rec).unwrap();
    let stock = translate_solid(&mut body, stock, Vec3::new(-0.1, -0.09, -0.025), &mut rec).unwrap();
    let disc = make_cylinder(&mut body, 0.175, 0.004, &mut rec).unwrap();
    let disc = translate_solid(&mut body, disc, Vec3::new(0.0, 0.0, 0.023), &mut rec).unwrap();
    let recessed = boolean_solid(&mut body, stock, disc, BooleanOp::Cut, 1e-6, &mut rec).expect("flat recess");
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
    let vol = solid_volume(&body, recessed, 1e-4).unwrap();
    assert!((vol - (0.2 * 0.18 * 0.048)).abs() < 1e-7, "recessed volume {vol}");
}

/// 🧪️ Boolean chains on a fused solid: every later boolean after a fuse of overlapping or stacked boxes must succeed, validate and measure the volume the language-agnostic fixture `slit-union` declares (independent coordinate-compressed oracle).
#[semio_framework_async_macros::async_test]
async fn booleans_after_a_fuse_keep_their_volume_and_validate() {
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../../🧫️fixtures/slit-union/🔣️.json")).unwrap()).unwrap();
    let triple = |value: &serde_json::Value| {
        let v = value.as_array().unwrap();
        Vec3::new(v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap())
    };
    let mut failures = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let mut solids = std::collections::HashMap::new();
        for (key, value) in case["boxes"].as_object().unwrap() {
            let (min, max) = (triple(&value["min"]), triple(&value["max"]));
            let size = max - min;
            let solid = make_box(&mut body, size.x, size.y, size.z, &mut rec).unwrap();
            solids.insert(key.clone(), translate_solid(&mut body, solid, min, &mut rec).unwrap());
        }
        let mut failed = None;
        for step in case["steps"].as_array().unwrap() {
            let op = match step["operation"].as_str().unwrap() { "union" => BooleanOp::Unite, "intersection" => BooleanOp::Intersect, _ => BooleanOp::Cut };
            let (left, right) = (solids[step["left"].as_str().unwrap()], solids[step["right"].as_str().unwrap()]);
            match boolean_solid(&mut body, left, right, op, 1e-6, &mut rec) {
                Ok(id) => {
                    solids.insert(step["as"].as_str().unwrap().to_string(), id);
                }
                Err(error) => {
                    failed = Some(format!("step {}: {error}", step["as"]));
                    break;
                }
            }
        }
        if let Some(message) = failed {
            failures.push(format!("{name}: {message}"));
            continue;
        }
        let result = solids[case["result"].as_str().unwrap()];
        let issues = validate_body(&body);
        if !issues.is_empty() {
            failures.push(format!("{name}: validate_body {:?}", issues.iter().map(|i| format!("{}:{}", i.code, i.message)).collect::<Vec<_>>()));
            continue;
        }
        let volume = solid_volume(&body, result, 1e-6).unwrap();
        let expected = case["volume"].as_f64().unwrap();
        if (volume - expected).abs() > 1e-6 {
            failures.push(format!("{name}: volume {volume} expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{} of {} slit-union cases failed:\n{}", failures.len(), fixture["cases"].as_array().unwrap().len(), failures.join("\n"));
}

/// 🧪 Validating a boolean's result visits only what the result reaches: after a two-tool compound cut the arena still holds the target, both tools and the first cut, and the result's validation units (one per same-parameter sample, so tens per coedge) follow the 14-face result alone, a fraction of the whole body's.
#[test]
fn scoped_validation_units_follow_the_result_and_not_the_arena() {
    use semio_framework_3d_brep_representation::topology::EntityRef;
    use semio_framework_3d_brep_validation::BodyValidationJob;
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let mut current = make_box(&mut body, 4.0, 2.0, 2.0, &mut rec).unwrap();
    for x in [0.5, 2.5] {
        let tool = make_box(&mut body, 1.0, 1.0, 3.0, &mut rec).unwrap();
        let tool = translate_solid(&mut body, tool, Vec3::new(x, 0.5, -0.5), &mut rec).unwrap();
        current = boolean_solid(&mut body, current, tool, BooleanOp::Cut, 1e-6, &mut rec).unwrap();
    }
    let reach = body.reachable_from(&[EntityRef::Solid(current)]);
    let units = |scope: Option<&semio_framework_3d_brep_representation::topology::ReachSet>| {
        let mut job = BodyValidationJob::new(&body);
        while !job.is_complete() {
            job.step_scoped(&body, 1, scope);
        }
        let done = job.progress().units_done;
        (done, job.into_issues())
    };
    let (whole, whole_issues) = units(None);
    let (scoped, scoped_issues) = units(Some(&reach));
    assert!(whole_issues.is_empty() && scoped_issues.is_empty(), "{whole_issues:?} {scoped_issues:?}");
    assert_eq!(body.solid_faces(current).len(), 14);
    assert!(scoped * 3 < whole, "scoped {scoped} units vs whole body {whole}");
}

/// 🧪️ The edges of `solid` that are not used exactly twice with opposite sense by its faces: empty for a closed, consistently oriented shell.
fn open_edges(body: &Body, solid: SolidId) -> Vec<String> {
    let mut uses: std::collections::HashMap<_, Vec<bool>> = std::collections::HashMap::new();
    for face in body.solid_faces(solid) {
        let flipped = body.faces.get(face).unwrap().flipped;
        for coedge in body.face_coedges(face) {
            let coedge = body.coedges.get(coedge).unwrap();
            uses.entry(coedge.edge).or_default().push(coedge.forward != flipped);
        }
    }
    uses.iter().filter(|(_, sides)| sides.len() != 2 || sides[0] == sides[1]).map(|(edge, sides)| format!("{edge}:{sides:?}")).collect()
}

/// 🧪️ A tapering loft (4x4 square at z=0 to an offset 2x2 square at z=3) cut by the two axis slabs the interaction `edit.split` builds around the plane z=1: both halves must succeed, close their shell (every edge used twice with opposite sense) and measure the closed-form frustum volumes (`∫(4-2z/3)² dz`).
#[semio_framework_async_macros::async_test]
async fn loft_cut_by_axis_slabs_keeps_both_halves_and_their_volumes() {
    let square = |side: f64, offset: f64, z: f64| [Pnt3::new(offset, offset, z), Pnt3::new(offset + side, offset, z), Pnt3::new(offset + side, offset + side, z), Pnt3::new(offset, offset + side, z)];
    let upper = (3.0 / 2.0) * (((10.0f64 / 3.0).powi(3) - 8.0) / 3.0);
    let whole = (3.0 / 2.0) * ((64.0f64 - 8.0) / 3.0);
    let mut failures = Vec::new();
    for (name, base, expected) in [("upper", 1.0, upper), ("lower", -13.0, whole - upper)] {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let bottom = semio_framework_3d_brep_construction::primitives::make_planar_face_from_points(&mut body, &square(4.0, 0.0, 0.0), &mut rec).unwrap();
        let top = semio_framework_3d_brep_construction::primitives::make_planar_face_from_points(&mut body, &square(2.0, 1.0, 3.0), &mut rec).unwrap();
        let loft = semio_framework_3d_brep_sweep::loft_profiles(&mut body, &[bottom, top], false, &mut rec).unwrap();
        let open = open_edges(&body, loft);
        if !open.is_empty() {
            failures.push(format!("{name}: the loft operand's shell is not closed and consistently oriented: {open:?}"));
            continue;
        }
        let slab = make_box(&mut body, 28.0, 28.0, 14.0, &mut rec).unwrap();
        let slab = translate_solid(&mut body, slab, Vec3::new(-14.0, -14.0, base), &mut rec).unwrap();
        match boolean_solid(&mut body, loft, slab, BooleanOp::Intersect, 1e-6, &mut rec) {
            Err(error) => failures.push(format!("{name}: {error}")),
            Ok(result) => {
                let open = open_edges(&body, result);
                if !open.is_empty() {
                    failures.push(format!("{name}: the result shell is not closed and consistently oriented: {open:?}"));
                    continue;
                }
                let volume = solid_volume(&body, result, 1e-6).unwrap();
                if (volume - expected).abs() > 1e-4 * expected {
                    failures.push(format!("{name}: volume {volume} expected {expected}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}


#[test]
fn orthogonal_cut_face_roles_follow_neutral_area_oracle() {
    use semio_framework_3d_brep_boolean::certified_boundaries::{OrthogonalBoundary, OrthogonalFaceRole};
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/orthogonal-face-roles/🔣️.json")).unwrap();
    for row in rows["cases"].as_array().unwrap() {
        let bounds = |name: &str| std::array::from_fn(|side| std::array::from_fn(|axis| row[name][side][axis].as_f64().unwrap()));
        let boundary = OrthogonalBoundary::new(bounds("stock"), bounds("cutter"), BooleanOp::Cut).unwrap();
        let proof = boundary.material().with_face_labels(100).with_edge_labels(1000);
        let mut edge_roles = vec![false; boundary.edge_count()];
        let mut edge_uses = vec![0; boundary.edge_count()];
        let mut edge_normals: Vec<Option<Vec3>> = vec![None; boundary.edge_count()];
        let mut feature = vec![false; boundary.edge_count()];
        let mut area = [0.0, 0.0];
        for face in 0..boundary.ring_sizes().len() {
            let edge0 = boundary.edge(boundary.trim(face, 0).edge);
            let edge1 = boundary.edge(boundary.trim(face, 1).edge);
            let a = boundary.vertex(edge0.vertices[1]) - boundary.vertex(edge0.vertices[0]);
            let b = boundary.vertex(edge1.vertices[1]) - boundary.vertex(edge1.vertices[0]);
            let role = proof.face_role(100 + face as u64).unwrap();
            let normal = boundary.surface(face).normal(0.0, 0.0).unwrap();
            for member in 0..4 {
                let edge = boundary.trim(face, member).edge;
                edge_uses[edge] += 1;
                if let Some(first) = edge_normals[edge] { feature[edge] |= first.dot(normal) < 1.0 - 1e-10; }
                else { edge_normals[edge] = Some(normal); }
                edge_roles[edge] |= role == OrthogonalFaceRole::Cutter;
            }
            area[match role { OrthogonalFaceRole::Stock => 0, OrthogonalFaceRole::Cutter => 1 }] += a.cross(b).norm();
        }
        assert!((area[0] - row["stockArea"].as_f64().unwrap()).abs() < 1e-10);
        assert!((area[1] - row["cutterArea"].as_f64().unwrap()).abs() < 1e-10);
        let mut edge_length = [0.0, 0.0];
        let mut feature_length = [0.0, 0.0];
        for (edge, cutter) in edge_roles.into_iter().enumerate() {
            assert_eq!(edge_uses[edge], 2);
            let segment = boundary.edge(edge);
            let length = (boundary.vertex(segment.vertices[1]) - boundary.vertex(segment.vertices[0])).norm();
            edge_length[usize::from(cutter)] += length;
            if feature[edge] { feature_length[usize::from(cutter)] += length; }
            assert_eq!(proof.edge_is_feature(1000 + edge as u64), Some(feature[edge]));
            assert_eq!(proof.edge_role(1000 + edge as u64), Some(if cutter { OrthogonalFaceRole::Cutter } else { OrthogonalFaceRole::Stock }));
        }
        assert!((edge_length[0] - row["stockEdgeLength"].as_f64().unwrap()).abs() < 1e-10);
        assert!((edge_length[1] - row["cutterEdgeLength"].as_f64().unwrap()).abs() < 1e-10);
        assert!((feature_length[0] - row["stockFeatureLength"].as_f64().unwrap()).abs() < 1e-10);
        assert!((feature_length[1] - row["cutterFeatureLength"].as_f64().unwrap()).abs() < 1e-10);
        assert!(proof.edge_is_feature(999).is_none());
        assert!(proof.edge_is_feature(1000 + boundary.edge_count() as u64).is_none());
        assert!(proof.edge_role(999).is_none());
        assert!(proof.edge_role(1000 + boundary.edge_count() as u64).is_none());
        assert!(proof.face_role(99).is_none());
        assert!(proof.face_role(100 + boundary.ring_sizes().len() as u64).is_none());
        let next = proof.combine(semio_framework_3d_brep_boolean::certified_boundaries::OrthogonalCells::from_box([[0.,0.,0.],[3.,3.,3.]]).unwrap(), BooleanOp::Intersect).unwrap();
        assert!(next.material().with_face_labels(100).face_role(100).is_none());
        assert!(next.material().with_edge_labels(1000).edge_role(1000).is_none());
        assert!(next.material().with_edge_labels(1000).edge_is_feature(1000).is_none());
    }
}

#[test]
fn orthogonal_repeated_cut_preserves_ordered_sources() {
    use semio_framework_3d_brep_boolean::certified_boundaries::{OrthogonalBoundary, OrthogonalCells};
    let row: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/orthogonal-face-roles/repeated-cut.json")).unwrap();
    let bounds = |value: &serde_json::Value| std::array::from_fn(|side| std::array::from_fn(|axis| value[if side == 0 { "min" } else { "max" }][axis].as_f64().unwrap()));
    let first = OrthogonalBoundary::new(bounds(&row["stock"]), bounds(&row["cutters"][0]), BooleanOp::Cut).unwrap();
    let prior = first.material().with_face_labels(100).with_edge_labels(1000);
    assert_eq!(prior.cutter_count(), Some(1));
    let result = prior.combine(OrthogonalCells::from_box(bounds(&row["cutters"][1])).unwrap(), BooleanOp::Cut).unwrap();
    let proof = result.material().with_face_labels(200).with_edge_labels(2000);
    assert_eq!(proof.cutter_count(), Some(2));
    let mut areas = [0.0; 3];
    let mut edge_sources = vec![0; result.edge_count()];
    let mut edge_uses = vec![0; result.edge_count()];
    let mut volume = 0.0;
    for face in 0..result.ring_sizes().len() {
        let source = proof.face_source(200 + face as u64).unwrap();
        let a = result.edge(result.trim(face, 0).edge);
        let b = result.edge(result.trim(face, 1).edge);
        let u = result.vertex(a.vertices[1]) - result.vertex(a.vertices[0]);
        let v = result.vertex(b.vertices[1]) - result.vertex(b.vertices[0]);
        let area = u.cross(v).norm();
        areas[usize::from(source)] += area;
        let normal = result.surface(face).normal(0.0, 0.0).unwrap();
        let point = result.vertex(a.vertices[0]);
        volume += (point.x * normal.x + point.y * normal.y + point.z * normal.z) * area / 3.0;
        for member in 0..4 { let edge = result.trim(face, member).edge; edge_sources[edge] = edge_sources[edge].max(source); edge_uses[edge] += 1; }
    }
    assert!((volume - row["expected"]["volume"].as_f64().unwrap()).abs() < 1e-8);
    assert!(edge_uses.into_iter().all(|count| count == 2));
    for (i, area) in areas.into_iter().enumerate() { assert!((area - row["expected"]["areas"][i].as_f64().unwrap()).abs() < 1e-8); }
    for (edge, source) in edge_sources.into_iter().enumerate() { assert_eq!(proof.edge_source(2000 + edge as u64), Some(source)); }
    assert_eq!(proof.face_source(199), None);
    assert_eq!(proof.edge_source(1999), None);
    let unchanged = proof.combine(OrthogonalCells::from_box([[6., 0.5, 0.5], [7., 1.5, 1.5]]).unwrap(), BooleanOp::Cut).unwrap();
    let rebound = unchanged.material().with_face_labels(300).with_edge_labels(3000);
    assert_eq!(rebound.cutter_count(), Some(3));
    assert_eq!(rebound.face_source(200), None);
    assert_eq!(unchanged.ring_sizes().len(), result.ring_sizes().len());
    for face in 0..unchanged.ring_sizes().len() { assert_eq!(rebound.face_source(300 + face as u64), proof.face_source(200 + face as u64)); }
    let excess = OrthogonalCells::from_box([[0., 3., 0.], [0.5, 4., 4.]]).unwrap();
    assert!(proof.combine(excess, BooleanOp::Cut).is_err());
}
