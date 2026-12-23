use semio_framework_3d_brep_analysis::*;
use semio_framework_3d_brep_representation::arena::SolidId;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_sphere, make_torus};
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_queries::planar_section::{PlanarSection, planar_section, spherical_strip_section};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::{Body, Shell};
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🔎️analysis/🔣️.json");
const MASS_TOLERANCE: f64 = 1e-6;

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("analysis fixture parses")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn param(case: &Value, key: &str) -> f64 {
    number(&case["params"][key])
}

fn build(body: &mut Body, case: &Value) -> SolidId {
    let mut rec = OpRecorder::new();
    let made = match case["primitive"].as_str().unwrap() {
        "box" => make_box(body, param(case, "width"), param(case, "depth"), param(case, "height"), &mut rec),
        "sphere" => make_sphere(body, param(case, "radius"), &mut rec),
        "cylinder" => make_cylinder(body, param(case, "radius"), param(case, "height"), &mut rec),
        "cone" => make_cone(body, param(case, "radius"), param(case, "height"), &mut rec),
        "torus" => make_torus(body, param(case, "major"), param(case, "minor"), &mut rec),
        other => panic!("unknown primitive {other}"),
    };
    made.expect("primitive builds")
}

fn close(actual: f64, expected: f64, relative: f64, what: &str) {
    assert!((actual - expected).abs() <= relative * expected.abs().max(1.0), "{what}: {actual} vs {expected}");
}

fn kind_name(kind: SurfaceKind) -> &'static str {
    match kind {
        SurfaceKind::Plane => "plane",
        SurfaceKind::Cylinder => "cylinder",
        SurfaceKind::Cone => "cone",
        SurfaceKind::Sphere => "sphere",
        SurfaceKind::Torus => "torus",
        SurfaceKind::Nurbs => "nurbs",
    }
}

#[test]
fn primitives_match_their_closed_form_mass_properties_and_bounds() {
    for case in fixture()["primitives"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = &case["expected"];
        let mut body = Body::new();
        let solid = build(&mut body, case);
        let scope = ShapeScope::solid(solid);
        let mass = mass_properties(&body, &scope, MASS_TOLERANCE).unwrap();
        let volumetric = mass.volumetric.expect("a solid has volume");
        close(volumetric.volume, number(&expected["volume"]), 1e-6, &format!("{name} volume"));
        close(mass.area, number(&expected["area"]), 1e-6, &format!("{name} area"));
        let centroid = triple(&expected["centroid"]);
        let scale = number(&expected["volume"]).cbrt();
        for axis in 0..3 {
            assert!((volumetric.centroid[axis] - centroid[axis]).abs() <= 1e-6 * scale, "{name} centroid[{axis}] {} vs {}", volumetric.centroid[axis], centroid[axis]);
        }
        let inertia_scale = (0..3).map(|i| number(&expected["inertia"][i][i])).fold(0.0, f64::max);
        for i in 0..3 {
            for j in 0..3 {
                let wanted = number(&expected["inertia"][i][j]);
                assert!((volumetric.inertia[i][j] - wanted).abs() <= 1e-5 * inertia_scale, "{name} inertia[{i}][{j}] {} vs {wanted}", volumetric.inertia[i][j]);
            }
        }
        let mut moments: Vec<f64> = (0..3).map(|i| number(&expected["inertia"][i][i])).collect();
        moments.sort_by(f64::total_cmp);
        for (actual, wanted) in volumetric.principal.values.iter().zip(&moments) {
            assert!((actual - wanted).abs() <= 1e-5 * inertia_scale, "{name} principal {actual} vs {wanted}");
        }
        for (k, axis) in volumetric.principal.axes.iter().enumerate() {
            for i in 0..3 {
                let image: f64 = (0..3).map(|j| volumetric.inertia[i][j] * axis[j]).sum();
                assert!((image - volumetric.principal.values[k] * axis[i]).abs() <= 1e-9 * inertia_scale, "{name} axis {k} is not an eigenvector");
            }
        }
        let bounds = bounding_box(&body, &scope).unwrap();
        assert!(bounds.exact, "{name} bounds are analytic");
        for axis in 0..3 {
            assert!((bounds.min[axis] - number(&expected["boundingBox"][0][axis])).abs() < 1e-9, "{name} bbox min[{axis}] {}", bounds.min[axis]);
            assert!((bounds.max[axis] - number(&expected["boundingBox"][1][axis])).abs() < 1e-9, "{name} bbox max[{axis}] {}", bounds.max[axis]);
        }
    }
}

#[test]
fn primitives_report_their_topology_validity_and_watertightness() {
    for case in fixture()["primitives"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let counts = &case["expected"]["counts"];
        let mut body = Body::new();
        let solid = build(&mut body, case);
        let scope = ShapeScope::solid(solid);
        let actual = topology_counts(&body, &scope).unwrap();
        let wanted = |key: &str| counts[key].as_u64().unwrap() as usize;
        assert_eq!((actual.solids, actual.shells, actual.faces, actual.loops, actual.inner_loops, actual.edges, actual.degenerate_edges, actual.vertices), (wanted("solids"), wanted("shells"), wanted("faces"), wanted("loops"), wanted("innerLoops"), wanted("edges"), wanted("degenerateEdges"), wanted("vertices")), "{name}");
        assert_eq!(actual.euler_characteristic, counts["eulerCharacteristic"].as_i64().unwrap(), "{name} euler");
        assert_eq!(actual.genus, counts["genus"].as_i64(), "{name} genus");
        assert_eq!(actual.closed_shells, 1, "{name}");
        let manifold = manifold_report(&body, &scope).unwrap();
        assert_eq!(manifold.verdict, Watertightness::Watertight, "{name}");
        assert!(manifold.closed && manifold.manifold && manifold.consistently_oriented, "{name}");
        let report = validity(&body, &scope).unwrap();
        assert!(report.ok, "{name}: {:?}", report.issues);
    }
}

#[test]
fn face_and_edge_tables_describe_every_primitive() {
    for case in fixture()["primitives"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = &case["expected"];
        let mut body = Body::new();
        let solid = build(&mut body, case);
        let scope = ShapeScope::solid(solid);
        let faces = face_table(&body, &scope, MASS_TOLERANCE).unwrap();
        let wanted_faces = expected["faces"].as_array().unwrap();
        assert_eq!(faces.len(), wanted_faces.len(), "{name}");
        let mut kinds: Vec<&str> = faces.iter().map(|row| kind_name(row.surface_kind)).collect();
        let mut wanted_kinds: Vec<&str> = expected["faceKinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
        kinds.sort_unstable();
        wanted_kinds.sort_unstable();
        assert_eq!(kinds, wanted_kinds, "{name}");
        let mut unmatched: Vec<&FaceRow> = faces.iter().collect();
        for wanted in wanted_faces {
            let position = unmatched
                .iter()
                .position(|row| {
                    let same_normal = match (&row.normal, wanted["normal"].as_array()) {
                        (None, None) => true,
                        (Some(n), Some(w)) => (0..3).all(|axis| (n[axis] - number(&w[axis])).abs() < 1e-9),
                        _ => false,
                    };
                    same_normal && (row.area - number(&wanted["area"])).abs() < 1e-5 * number(&wanted["area"]).max(1.0) && (0..3).all(|axis| (row.centroid[axis] - number(&wanted["centroid"][axis])).abs() < 1e-6)
                })
                .unwrap_or_else(|| panic!("{name}: no face row matches {wanted}; rows {faces:?}"));
            unmatched.remove(position);
        }
        let labels: std::collections::BTreeSet<u64> = faces.iter().map(|row| row.label).collect();
        assert_eq!(labels.len(), faces.len(), "{name}: face labels are unique");
        for row in &faces {
            assert!(row.adjacent.iter().all(|label| labels.contains(label) && *label != row.label), "{name}: adjacency stays inside the solid");
        }

        let edges = edge_table(&body, &scope).unwrap();
        let wanted_edges = &expected["edges"];
        assert_eq!(edges.len(), wanted_edges["count"].as_u64().unwrap() as usize, "{name}");
        let convex = edges.iter().filter(|row| row.dihedral.is_some_and(|d| d.convexity == Convexity::Convex)).count();
        let concave = edges.iter().filter(|row| row.dihedral.is_some_and(|d| d.convexity == Convexity::Concave)).count();
        let without = edges.iter().filter(|row| row.dihedral.is_none()).count();
        assert_eq!((convex, concave, without), (wanted_edges["convex"].as_u64().unwrap() as usize, wanted_edges["concave"].as_u64().unwrap() as usize, wanted_edges["noDihedral"].as_u64().unwrap() as usize), "{name}");
        if let Some(angle) = wanted_edges.get("interiorAngle") {
            for row in edges.iter().filter_map(|row| row.dihedral) {
                assert!((row.interior_angle - number(angle)).abs() < 1e-9, "{name}: interior angle {} vs {}", row.interior_angle, number(angle));
            }
        }
        let lengths: Vec<f64> = edges.iter().map(|row| row.length).collect();
        close(lengths.iter().copied().fold(f64::INFINITY, f64::min), number(&wanted_edges["lengths"]["min"]), 1e-9, &format!("{name} min edge"));
        close(lengths.iter().copied().fold(0.0, f64::max), number(&wanted_edges["lengths"]["max"]), 1e-9, &format!("{name} max edge"));
        close(lengths.iter().sum::<f64>(), number(&wanted_edges["lengths"]["total"]), 1e-9, &format!("{name} total edge length"));
    }
}

fn frame_for(case: &Value) -> Surface {
    let surface = &case["surface"];
    match surface["kind"].as_str().unwrap() {
        "sphere" => Surface::Sphere { frame: Frame3::WORLD, radius: number(&surface["radius"]) },
        "cylinder" => Surface::Cylinder { frame: Frame3::WORLD, radius: number(&surface["radius"]) },
        "cone" => Surface::Cone { frame: Frame3::WORLD, half_angle: number(&surface["halfAngle"]) },
        "torus" => Surface::Torus { frame: Frame3::WORLD, major_radius: number(&surface["major"]), minor_radius: number(&surface["minor"]) },
        "paraboloid" => {
            let heights = [1.0, -1.0, 1.0];
            let controls = (0..3).map(|i| (0..3).map(|j| Pnt3::new(i as f64 - 1.0, j as f64 - 1.0, heights[i] + heights[j])).collect()).collect();
            Surface::Nurbs { u_knots: KnotVector::clamped_uniform(3, 2), v_knots: KnotVector::clamped_uniform(3, 2), controls, weights: vec![vec![1.0; 3]; 3] }
        }
        other => panic!("unknown surface {other}"),
    }
}

#[test]
fn surface_differentials_match_the_closed_form_curvatures() {
    for case in fixture()["curvature"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let surface = frame_for(case);
        let flipped = case["flipped"].as_bool().unwrap_or(false);
        for sample in case["samples"].as_array().unwrap() {
            let d = surface_differential(&surface, flipped, number(&sample["u"]), number(&sample["v"])).unwrap();
            let principal = sample.get("principal").or_else(|| case["expected"].get("principal")).unwrap();
            for index in 0..2 {
                assert!((d.principal_curvatures[index] - number(&principal[index])).abs() < 1e-9, "{name}: k{index} {} vs {}", d.principal_curvatures[index], number(&principal[index]));
            }
            let gaussian = sample.get("gaussian").or_else(|| case["expected"].get("gaussian")).map(number).unwrap_or(d.gaussian);
            assert!((d.gaussian - gaussian).abs() < 1e-9, "{name}: K {} vs {gaussian}", d.gaussian);
            assert!((d.mean - (d.principal_curvatures[0] + d.principal_curvatures[1]) / 2.0).abs() < 1e-12);
            if let Some(mean) = sample.get("mean").or_else(|| case["expected"].get("mean")) {
                assert!((d.mean - number(mean)).abs() < 1e-9, "{name}: H {} vs {}", d.mean, number(mean));
            }
            if let Some(umbilic) = case["expected"].get("umbilic") {
                assert_eq!(d.umbilic, umbilic.as_bool().unwrap(), "{name}");
            }
            let [a, b] = d.principal_directions;
            let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
            assert!(dot(a, b).abs() < 1e-9 && (dot(a, a) - 1.0).abs() < 1e-9 && (dot(b, b) - 1.0).abs() < 1e-9, "{name}: orthonormal directions");
            assert!(dot(a, d.normal).abs() < 1e-9 && dot(b, d.normal).abs() < 1e-9, "{name}: directions are tangent");
            if case["expected"]["firstDirection"] == "circumferential" {
                let u = number(&sample["u"]);
                assert!((dot(a, [-u.sin(), u.cos(), 0.0]).abs() - 1.0).abs() < 1e-9, "{name}: first direction runs around the axis");
                assert!((dot(b, [0.0, 0.0, 1.0]).abs() - 1.0).abs() < 1e-9, "{name}: second direction runs along the axis");
            }
        }
    }
}

#[test]
fn a_singular_pole_has_no_differential() {
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 1.0 };
    assert!(surface_differential(&sphere, false, 0.3, std::f64::consts::FRAC_PI_2).is_err());
}

#[test]
fn flipping_a_face_negates_its_curvature_but_not_its_gaussian() {
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 2.0 };
    let outward = surface_differential(&sphere, false, 0.7, 0.3).unwrap();
    let inward = surface_differential(&sphere, true, 0.7, 0.3).unwrap();
    assert!((outward.mean + inward.mean).abs() < 1e-12);
    assert!((outward.gaussian - inward.gaussian).abs() < 1e-12);
}

fn placed_box(body: &mut Body, size: &Value, offset: &Value) -> SolidId {
    let mut scratch = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut scratch, number(&size[0]), number(&size[1]), number(&size[2]), &mut rec).unwrap();
    let delta = Vec3::new(number(&offset[0]), number(&offset[1]), number(&offset[2]));
    let ids: Vec<_> = scratch.vertices.ids().collect();
    for id in ids {
        let moved = scratch.vertices.get(id).unwrap().position + delta;
        scratch.vertices.get_mut(id).unwrap().position = moved;
    }
    let curve_ids: Vec<_> = scratch.curves3.ids().collect();
    for id in curve_ids {
        if let Curve3::Line { origin, .. } = scratch.curves3.get_mut(id).unwrap() {
            *origin = *origin + delta;
        }
    }
    let surface_ids: Vec<_> = scratch.surfaces.ids().collect();
    for id in surface_ids {
        if let Surface::Plane { frame } = scratch.surfaces.get_mut(id).unwrap() {
            frame.origin = frame.origin + delta;
        }
    }
    body.merge(&scratch).solids[&solid]
}

#[test]
fn solid_distances_match_the_fixture() {
    for case in fixture()["distances"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut body = Body::new();
        let a = placed_box(&mut body, &case["a"]["box"], &case["a"]["offset"]);
        let b = placed_box(&mut body, &case["b"]["box"], &case["b"]["offset"]);
        let pair = shape_distance(&body, &ShapeScope::solid(a), &ShapeScope::solid(b)).unwrap();
        assert!((pair.distance - number(&case["distance"])).abs() < 1e-9, "{name}: {} vs {}", pair.distance, case["distance"]);
        let gap = ((pair.point_a[0] - pair.point_b[0]).powi(2) + (pair.point_a[1] - pair.point_b[1]).powi(2) + (pair.point_a[2] - pair.point_b[2]).powi(2)).sqrt();
        assert!((gap - pair.distance).abs() < 1e-9, "{name}: witness points realise the distance");
        let reverse = shape_distance(&body, &ShapeScope::solid(b), &ShapeScope::solid(a)).unwrap();
        assert!((reverse.distance - pair.distance).abs() < 1e-9, "{name}: symmetric");
    }
}

#[test]
fn point_distances_match_the_fixture_and_carry_the_inside_sign() {
    for case in fixture()["pointDistances"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut body = Body::new();
        let solid = build(&mut body, &case["shape"]);
        let result = point_distance(&body, &ShapeScope::solid(solid), Pnt3::new(number(&case["point"][0]), number(&case["point"][1]), number(&case["point"][2]))).unwrap();
        assert!((result.distance - number(&case["distance"])).abs() < 1e-7, "{name}: {}", result.distance);
        assert!((result.signed.unwrap() - number(&case["signed"])).abs() < 1e-7, "{name}: signed {:?}", result.signed);
        for axis in 0..3 {
            assert!((result.closest[axis] - number(&case["closest"][axis])).abs() < 1e-6, "{name}: closest[{axis}] {}", result.closest[axis]);
        }
    }
}

#[test]
fn a_shell_missing_a_face_is_open_and_encloses_no_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let faces = body.solid_faces(solid);
    let label = body.new_label();
    let shell = body.shells.insert(Shell { faces: faces[..5].to_vec(), label });
    let scope = ShapeScope::shell(shell);
    let report = manifold_report(&body, &scope).unwrap();
    assert_eq!((report.verdict, report.boundary_edges, report.closed), (Watertightness::Open, 4, false));
    let mass = mass_properties(&body, &scope, MASS_TOLERANCE).unwrap();
    assert!(mass.volumetric.is_none());
    close(mass.area, 5.0, 1e-9, "open shell area");
    assert_eq!(topology_counts(&body, &scope).unwrap().genus, None);
    let whole = mass_properties(&body, &ShapeScope::shell(body.solids.get(solid).unwrap().outer), MASS_TOLERANCE).unwrap();
    close(whole.volumetric.unwrap().volume, 1.0, 1e-9, "closed shell volume");
}

#[test]
fn two_disjoint_lumps_in_one_shell_record_count_as_two_closed_shells_of_genus_zero() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let first = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let second = make_box(&mut body, 2.0, 2.0, 2.0, &mut rec).unwrap();
    let mut faces = body.solid_faces(first);
    faces.extend(body.solid_faces(second));
    let label = body.new_label();
    let shell = body.shells.insert(Shell { faces, label });
    let counts = topology_counts(&body, &ShapeScope::shell(shell)).unwrap();
    assert_eq!((counts.shells, counts.closed_shells, counts.genus, counts.euler_characteristic), (2, 2, Some(0), 4));
}

#[test]
fn one_misoriented_face_is_named_and_does_not_spoil_other_shapes() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let broken = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let sound = make_box(&mut body, 2.0, 2.0, 2.0, &mut rec).unwrap();
    let face = body.solid_faces(broken)[0];
    body.faces.get_mut(face).unwrap().flipped ^= true;
    let report = manifold_report(&body, &ShapeScope::solid(broken)).unwrap();
    assert_eq!((report.verdict, report.misoriented_edges), (Watertightness::Misoriented, 4));
    assert!(!validity(&body, &ShapeScope::solid(broken)).unwrap().ok);
    assert!(validity(&body, &ShapeScope::solid(sound)).unwrap().ok, "the sound box is judged alone");
    assert!(!validity(&body, &ShapeScope::compound(&[broken, sound])).unwrap().ok);
    assert_eq!(manifold_report(&body, &ShapeScope::solid(sound)).unwrap().verdict, Watertightness::Watertight);
}

#[test]
fn a_compound_combines_its_solids_with_the_parallel_axis_theorem() {
    let mut body = Body::new();
    let first = placed_box(&mut body, &serde_json::json!([1.0, 1.0, 1.0]), &serde_json::json!([0.0, 0.0, 0.0]));
    let second = placed_box(&mut body, &serde_json::json!([1.0, 1.0, 1.0]), &serde_json::json!([1.0, 0.0, 0.0]));
    let mass = mass_properties(&body, &ShapeScope::compound(&[first, second]), MASS_TOLERANCE).unwrap();
    let volumetric = mass.volumetric.unwrap();
    close(volumetric.volume, 2.0, 1e-12, "volume");
    close(mass.area, 12.0, 1e-12, "area counts every face of both boxes");
    assert!((volumetric.centroid[0] - 1.0).abs() < 1e-12 && (volumetric.centroid[1] - 0.5).abs() < 1e-12);
    let (w, d, h, m) = (2.0, 1.0, 1.0, 2.0);
    for (axis, wanted) in [m * (d * d + h * h) / 12.0, m * (w * w + h * h) / 12.0, m * (w * w + d * d) / 12.0].into_iter().enumerate() {
        assert!((volumetric.inertia[axis][axis] - wanted).abs() < 1e-9, "I[{axis}][{axis}] {}", volumetric.inertia[axis][axis]);
    }
    let topology = topology_counts(&body, &ShapeScope::compound(&[first, second])).unwrap();
    assert_eq!((topology.solids, topology.faces, topology.euler_characteristic, topology.genus), (2, 12, 4, Some(0)));
}

#[test]
fn a_single_edge_and_vertex_scope_report_what_they_can() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 2.0, 3.0, 4.0, &mut rec).unwrap();
    let edge = body.edges.ids().next().unwrap();
    let scope = ShapeScope::edge(edge);
    let bounds = bounding_box(&body, &scope).unwrap();
    assert!(bounds.min.iter().zip(&bounds.max).any(|(lo, hi)| hi > lo));
    assert!(mass_properties(&body, &scope, MASS_TOLERANCE).is_err());
    let counts = topology_counts(&body, &scope).unwrap();
    assert_eq!((counts.edges, counts.vertices, counts.faces, counts.genus), (1, 2, 0, None));
    assert_eq!(manifold_report(&body, &scope).unwrap().verdict, Watertightness::Open);
    let vertex = body.vertices.ids().next().unwrap();
    let nearest = point_distance(&body, &ShapeScope::vertex(vertex), Pnt3::new(10.0, 10.0, 10.0)).unwrap();
    assert!(nearest.signed.is_none() && nearest.distance > 0.0);
    let analysis = analyze_shape(&body, &ShapeScope::solid(solid), MASS_TOLERANCE).unwrap();
    assert!(analysis.unavailable.is_empty(), "{:?}", analysis.unavailable);
    assert_eq!((analysis.faces.len(), analysis.edges.len(), analysis.kind), (6, 12, ShapeKind::Solid));
    assert!(analysis.mass.is_some() && analysis.bounds.is_some() && analysis.validity.ok);
}

#[test]
fn analysis_values_round_trip_through_the_value_codec() {
    use semio_framework_value::{FromValue, ToValue};
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_cylinder(&mut body, 1.0, 3.0, &mut rec).unwrap();
    let analysis = analyze_shape(&body, &ShapeScope::solid(solid), MASS_TOLERANCE).unwrap();
    let back = ShapeAnalysis::from_value(analysis.to_value()).unwrap();
    assert_eq!(back, analysis);
}

#[test]
fn incremental_planar_measure_matches_box_mass_properties() {
    let mut body = Body::new();
    let solid = make_box(&mut body, 2.0, 3.0, 4.0, &mut OpRecorder::new()).unwrap();
    let mass = mass_properties(&body, &ShapeScope::solid(solid), MASS_TOLERANCE).unwrap();
    let volumetric=mass.volumetric.unwrap();
    for (measure_area, center, expected) in [(true, false, mass.area), (false, false, volumetric.volume), (false, true, volumetric.volume)] {
        let measure=PlanarMeasure::new(PlanarMeasureSource::Solid(solid),measure_area);
        let mut measure=if center{measure.with_centroid()}else{measure};
        let actual = (0..100).find_map(|_| {
            measure.next_demand(&body).unwrap();
            measure.step(&body).unwrap()
        }).expect("a box terminates within 100 turns");
        assert!((actual-expected).abs()<MASS_TOLERANCE);
        if center{
            let actual=measure.centroid().unwrap().to_array();
            assert!(actual.into_iter().zip(volumetric.centroid).all(|(a,b)|(a-b).abs()<MASS_TOLERANCE));
        }
    }
}

#[test]
fn planar_region_section_keeps_a_machined_void_in_both_directions(){
    let mut body=Body::new();
    let solid=placed_box(&mut body,&serde_json::json!([4,4,4]),&serde_json::json!([0,0,0]));
    let inner=placed_box(&mut body,&serde_json::json!([2,2,2]),&serde_json::json!([1,1,1]));
    let shell=body.solids.get(inner).unwrap().outer;
    for face in body.shells.get(shell).unwrap().faces.clone(){body.faces.get_mut(face).unwrap().flipped=true;}
    body.solids.get_mut(solid).unwrap().inners.push(shell);
    for sign in [-1.,1.]{
        let PlanarSection::Region(region)=planar_section(&body,solid,[0.,0.,2.],[0.,0.,sign],1e-6).unwrap().unwrap() else{panic!("void section");};
        let (outer,holes)=region.into_rings();
        let signed=|ring:&semio_framework_3d_brep_representation::contract::SectionPolygon|{
            let points=(0..ring.count()).map(|i|Pnt3::from_array(ring.point(i).unwrap())).collect::<Vec<_>>();
            let mut twice=0.;
            for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)){twice+=a.x*b.y-a.y*b.x;}
            twice*sign/2.
        };
        assert_eq!(signed(&outer),16.);
        let holes=holes.iter().flatten().map(signed).collect::<Vec<_>>();
        assert_eq!(holes,[-4.]);
    }
    assert!(matches!(planar_section(&body,solid,[0.,0.,3.5],[0.,0.,1.],1e-6),Some(Ok(PlanarSection::Convex(_)))));
    for z in [1.,3.] {
        assert!(matches!(planar_section(&body,solid,[0.,0.,z],[0.,0.,1.],1e-6),Some(Ok(PlanarSection::Convex(_)))));
    }
}

#[test]
fn retained_closest_point_visits_each_original_solid_boundary() {
    let mut body = Body::new();
    let size = serde_json::json!([2, 3, 4]);
    let solid = placed_box(&mut body, &size, &serde_json::json!([1, 2, 3]));
    let other = placed_box(&mut body, &size, &serde_json::json!([8, 2, 3]));
    let compound = PlanarMeasureSource::compound(&[solid, other]).unwrap();
    for (source, target, expected) in [
        (PlanarMeasureSource::Solid(solid), [1.2, 3.5, 5.0], [1.0, 3.5, 5.0]),
        (compound, [6.4, 3.5, 5.0], [8.0, 3.5, 5.0]),
        (compound, [9.8, 3.5, 5.0], [10.0, 3.5, 5.0]),
        (compound, [10.4, 5.8, 7.5], [10.0, 5.0, 7.0]),
    ] {
        let mut cursor = SolidClosest::new(source, Pnt3::from_array(target));
        let point = (0..1024).find_map(|_| {
            let demand = cursor.next_demand(&body).unwrap();
            assert!(demand.depth > 0 && demand.copy_bytes <= 128);
            cursor.step(&body).unwrap()
        }).expect("the bounded boundary traversal terminates");
        assert!(point.distance(Pnt3::from_array(expected)) < 1e-10);
    }
}

#[test]
fn original_nearest_uses_derived_analytic_solid_boundaries() {
    use semio_framework_3d_brep_representation::contract::{SphericalCaps,SphericalShell};
    use nearest_analytic::{frustum_bounds,frustum_nearest,spherical_caps_bounds,spherical_caps_nearest,spherical_shell_bounds,spherical_shell_nearest};
    let data:Value=serde_json::from_str(include_str!("../🧫️fixtures/derived-solid-nearest.json")).unwrap();
    let p=|v:&Value|Pnt3::from_array(serde_json::from_value(v.clone()).unwrap());
    let place=|v:&Value|Frame3{origin:p(v),..Frame3::WORLD};
    let ss=&data["sphereShell"];
    let bs=&data["boxShell"];
    let sb=&data["band"];
    let fr=&data["frustum"];
    let outer=SphericalShell::from_spheres([place(&ss["outer"]),place(&ss["inner"])],
        [number(&ss["outerRadius"]),number(&ss["innerRadius"])],1e-6).unwrap();
    let boxed=SphericalShell::from_box(p(&bs["origin"]),serde_json::from_value(bs["size"].clone()).unwrap(),
        place(&bs["inner"]),number(&bs["innerRadius"]),1e-6).unwrap();
    let band=SphericalCaps::from_band(Frame3::WORLD,number(&sb["radius"]),serde_json::from_value(sb["span"].clone()).unwrap(),1e-6).unwrap();
    let radii=serde_json::from_value(fr["radii"].clone()).unwrap();
    let bounds=[spherical_shell_bounds(outer),spherical_shell_bounds(boxed),spherical_caps_bounds(band),frustum_bounds(Frame3::WORLD,radii,number(&fr["height"]))];
    let place=&fr["placed"];
    let axes:[[f64;3];3]=serde_json::from_value(place["axes"].clone()).unwrap();
    let [x,y,z]=axes.map(Vec3::from_array);
    let rotated=frustum_bounds(Frame3{origin:p(&place["origin"]),x,y,z},radii,number(&fr["height"]));
    for (point,expected) in rotated.into_iter().zip(place["bounds"].as_array().unwrap()){assert!(point.distance(p(expected))<1e-10); }
    for (kind,queries) in [ss,bs,sb,fr].into_iter().enumerate(){
        for (point,expected) in bounds[kind].into_iter().zip(queries["bounds"].as_array().unwrap()){assert!(point.distance(p(expected))<1e-10); }
        for row in queries["queries"].as_array().unwrap(){
            let target=p(&row["target"]);
            let nearest=match kind{
                0=>spherical_shell_nearest(outer,target),
                1=>spherical_shell_nearest(boxed,target),
                2=>spherical_caps_nearest(band,target),
                _=>frustum_nearest(Frame3::WORLD,radii,number(&fr["height"]),target),
            }.unwrap();
            assert!(nearest.distance(p(&row["point"]))<1e-10);
        }
    }
}

#[test]
fn retained_nearest_on_a_weighted_planar_bilinear_patch() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/rational-plane-nearest.json")).unwrap();
    let knots = |axis: usize| {
        let [low, high]: [f64; 2] = serde_json::from_value(fixture["domain"][axis].clone()).unwrap();
        KnotVector::new(vec![low, low, high, high], 1, 2).unwrap()
    };
    let controls: Vec<Vec<[f64; 3]>> = serde_json::from_value(fixture["controls"].clone()).unwrap();
    let controls = controls.into_iter().map(|row| row.into_iter().map(Pnt3::from_array).collect()).collect();
    let mut surface = Surface::Nurbs { u_knots: knots(0), v_knots: knots(1), controls,
        weights: serde_json::from_value(fixture["weights"].clone()).unwrap() };
    let point = |v: &Value| Pnt3::from_array(serde_json::from_value(v.clone()).unwrap());
    for row in fixture["queries"].as_array().unwrap() {
        let target = point(&row["target"]);
        let (uv, corner, distance) = nearest_analytic::surface_nearest(&surface, target).unwrap();
        let expected: [f64; 2] = serde_json::from_value(row["uv"].clone()).unwrap();
        assert!(uv.into_iter().zip(expected).all(|(value, wanted)| (value - wanted).abs() < 1e-10));
        assert!(corner.distance(point(&row["point"])) < 1e-10);
        assert!((distance - row["distance"].as_f64().unwrap()).abs() < 1e-10);
    }
    let Surface::Nurbs { controls, .. } = &mut surface else { unreachable!(); };
    controls[1][1].z += 0.25;
    assert!(nearest_analytic::surface_nearest(&surface, Pnt3::new(0., 0., 0.)).is_err());
}

#[test]
fn analytic_measure_reads_fixed_curve_and_surface_geometry() {
    let line = Curve3::Line { origin: Pnt3::new(1.0, 2.0, 3.0), dir: Vec3::new(2.0, 0.0, 0.0) };
    assert_eq!(analytic_curve_sample(&line, 2.0, false).unwrap(), [5.0, 2.0, 3.0]);
    assert_eq!(analytic_curve_sample(&line, 2.0, true).unwrap(), [2.0, 0.0, 0.0]);
    assert_eq!(analytic_curve_curvature(&line, 2.0).unwrap(), 0.0);
    assert_eq!(analytic_curve_length(&line, (2.0, 5.0)).unwrap(), 6.0);

    let circle = Curve3::Circle { frame: Frame3::WORLD, radius: 2.0 };
    assert_eq!(analytic_curve_span(&circle).unwrap(), std::f64::consts::TAU);
    let plane = Surface::Plane { frame: Frame3::WORLD };
    assert_eq!(analytic_surface_sample(&plane, 2.0, 3.0, false).unwrap(), [2.0, 3.0, 0.0]);
    assert_eq!(analytic_surface_sample(&plane, 2.0, 3.0, true).unwrap(), [0.0, 0.0, 1.0]);
}

#[test]
fn spherical_strip_section_matches_exact_chords_and_parallel_disks() {
    use std::f64::consts::{PI,TAU};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/spherical-strip-section.json")).unwrap();
    let sphere_radius=number(&fixture["sphereRadius"]);
    let frame=Frame3::from_normal(Pnt3::default(),Vec3::Z).unwrap();
    for row in fixture["cases"].as_array().unwrap(){
        let span=[number(&row["axial"][0]),number(&row["axial"][1])];
        let plane=triple(&row["plane"]);
        let normal=triple(&row["normal"]);
        for normal in [normal,normal.map(|axis|-axis)]{
            let (basis,radius,arcs)=spherical_strip_section(frame,sphere_radius,span,plane,normal,1e-6).unwrap();
            assert!((basis.z-Vec3::from_array(normal)).norm()<1e-12);
            assert!((radius-number(&row["radius"])).abs()<1e-12);
            let arcs=arcs.into_iter().flatten().collect::<Vec<_>>();
            assert_eq!(arcs.len(),row["arcs"].as_u64().unwrap() as usize);
            let area=if arcs.is_empty(){PI*radius*radius}else{
                let factor=(0..arcs.len()).map(|index|{
                    let (start,end)=arcs[index];
                    assert!(start>=0. && end<=TAU && end>start);
                    let next=arcs[(index+1)%arcs.len()].0;
                    end-start+(next-end).sin()
                }).sum::<f64>()*0.5;
                radius*radius*factor
            };
            assert!((area-number(&row["area"])).abs()<1e-9,"{} {area}",row["name"]);
        }
    }
    for row in fixture["refused"].as_array().unwrap(){
        let span=[number(&row["axial"][0]),number(&row["axial"][1])];
        assert!(spherical_strip_section(frame,sphere_radius,span,triple(&row["plane"]),triple(&row["normal"]),1e-6).is_err());
    }
}

#[test]
fn planar_section_keeps_disconnected_material_faces() {
    use semio_framework_3d_brep_construction::{
        euler::make_vertex,
        primitives::{attach_face, finish_solid, line_edge},
    };
    use semio_framework_3d_brep_solid_boundaries::prism_boundary::{MAX_PRISM_CORNERS, PrismBoundary};

    let fixture: serde_json::Value = serde_json::from_str(
        include_str!("../🧫️fixtures/disconnected-planar-section.json"),
    ).unwrap();
    let profile = fixture["profile"].as_array().unwrap();
    let mut corners = [Pnt3::default(); MAX_PRISM_CORNERS];
    for (point, row) in corners.iter_mut().zip(profile) {
        *point = Pnt3::new(number(&row[0]), number(&row[1]), 0.);
    }
    let recipe = PrismBoundary::from_planar_ring(
        corners, profile.len(), Vec3::Z * number(&fixture["height"]), Vec3::Z,
    ).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let vertices: Vec<_> = (0..recipe.vertex_count()).map(|i| {
            make_vertex(&mut body, recipe.vertex(i), Default::default(), &mut rec)
        }).collect();
        let edges: Vec<_> = (0..recipe.edge_count()).map(|i| {
            let [a, b] = recipe.edge(i).vertices;
            line_edge(&mut body, recipe.vertex(a), recipe.vertex(b), vertices[a], vertices[b],
                Default::default(), &mut rec)
        }).collect();
        let faces = recipe.ring_sizes().iter().enumerate().map(|(face, &count)| {
            let support = body.surfaces.insert(recipe.surface(face));
            let members: Vec<_> = (0..count).map(|i| {
                let trim = recipe.trim(face, i);
                (edges[trim.edge], trim.forward)
            }).collect();
            attach_face(&mut body, support, &members, false, Default::default(), &mut rec)
        }).collect();
        let solid = finish_solid(&mut body, faces, &mut rec);
        for hole in row["voids"].as_array().unwrap() {
            let id = placed_box(&mut body, &hole["size"], &hole["origin"]);
            let shell = body.solids.get(id).unwrap().outer;
            for face in body.shells.get(shell).unwrap().faces.clone() {
                body.faces.get_mut(face).unwrap().flipped = true;
            }
            body.solids.get_mut(solid).unwrap().inners.push(shell);
        }
        for sign in [-1., 1.] {
            let origin = [0., number(&fixture["cut"]), 0.];
            let normal = [0., sign, 0.];
            let PlanarSection::Regions(regions) = planar_section(&body, solid, origin, normal, 1e-6).unwrap().unwrap()
                else { panic!("disconnected section faces: {row}"); };
            let signed = |ring: &semio_framework_3d_brep_representation::contract::SectionPolygon| {
                let points: Vec<_> = (0..ring.count()).map(|i| Pnt3::from_array(ring.point(i).unwrap())).collect();
                points.iter().zip(points.iter().cycle().skip(1))
                    .map(|(a,b)| a.z * b.x - a.x * b.z).sum::<f64>() * sign / 2.
            };
            let mut faces = regions.into_regions().map(|region| {
                let (outer, holes) = region.into_rings();
                let rings: Vec<_> = std::iter::once(signed(&outer)).chain(holes.iter().flatten().map(signed)).collect();
                serde_json::json!({ "area": rings.iter().sum::<f64>(), "rings": rings })
            }).collect::<Vec<_>>();
            faces.sort_by(|a,b| number(&a["area"]).total_cmp(&number(&b["area"])));
            let expected = row["faces"].as_array().unwrap();
            assert_eq!(faces.len(), expected.len());
            for (actual, wanted) in faces.iter().zip(expected) {
                assert_eq!(number(&actual["area"]), number(&wanted["area"]));
                let (actual, wanted) = (actual["rings"].as_array().unwrap(), wanted["rings"].as_array().unwrap());
                assert_eq!(actual.len(), wanted.len());
                assert!(actual.iter().zip(wanted).all(|(a, b)| number(a) == number(b)));
            }
        }
    }
}

#[path = "✂️disconnected-void-section.rs"]
mod disconnected_void_section;

#[path = "📏️measurement-laws.rs"]
mod measurement_laws;
