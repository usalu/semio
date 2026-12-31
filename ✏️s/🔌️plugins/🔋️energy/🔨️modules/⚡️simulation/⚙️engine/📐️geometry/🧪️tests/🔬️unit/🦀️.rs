use super::*;
use geometry::Mat4;

#[test]
fn unit_square_area() {
    let verts = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    assert!((surface_area_m2(&verts) - 1.0).abs() < 1e-6);
}

#[test]
fn horizontal_roof_tilt_zero() {
    let ta = surface_tilt_azimuth([0.0, 0.0, 1.0], 0.0);
    assert!(ta.tilt_deg.abs() < 1e-6);
}

#[test]
fn vertical_wall_tilt_ninety() {
    let ta = surface_tilt_azimuth([1.0, 0.0, 0.0], 0.0);
    assert!((ta.tilt_deg - 90.0).abs() < 1e-6);
}

#[test]
fn box_volume() {
    let floor = [[0.0, 0.0, 0.0], [0.0, 3.0, 0.0], [4.0, 3.0, 0.0], [4.0, 0.0, 0.0]];
    let ceiling = [[0.0, 0.0, 3.0], [4.0, 0.0, 3.0], [4.0, 3.0, 3.0], [0.0, 3.0, 3.0]];
    let walls = [
        [[0.0, 0.0, 0.0], [0.0, 0.0, 3.0], [0.0, 3.0, 3.0], [0.0, 3.0, 0.0]],
        [[4.0, 0.0, 0.0], [4.0, 3.0, 0.0], [4.0, 3.0, 3.0], [4.0, 0.0, 3.0]],
        [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]],
        [[0.0, 3.0, 0.0], [0.0, 3.0, 3.0], [4.0, 3.0, 3.0], [4.0, 3.0, 0.0]],
    ];
    let mut surfaces: Vec<&[[f64; 3]]> = vec![&floor, &ceiling];
    for w in &walls {
        surfaces.push(w);
    }
    let vol = zone_volume_from_surfaces(&surfaces);
    assert!((vol - 36.0).abs() < 0.5);
}

#[test]
fn planar_validation_ok() {
    let verts = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 2.0, 0.0]];
    assert_eq!(validate_polygon_planar(&verts, 1e-6), PlanarValidation::Ok);
}

#[test]
fn identity_transform_preserves_vertices() {
    let verts = [[1.0, 2.0, 3.0]];
    let out = transform_vertices(&verts, Mat4::identity());
    assert!((out[0][0] - 1.0).abs() < 1e-5);
}

#[test]
fn triangle_fan_area_preserves_precision_and_fan_magnitudes() {
    let cases: &[(&str, &[[f64; 3]], f64)] = &[
        ("large-origin-rectangle", &[[1000000000.0, 1000000000.0, 1000000000.0], [1000000000.5, 1000000000.0, 1000000000.0], [1000000000.5, 1000000002.0, 1000000000.0], [1000000000.0, 1000000002.0, 1000000000.0]], 1.0),
        ("origin-rectangle", &[[0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.5, 2.0, 0.0], [0.0, 2.0, 0.0]], 1.0),
        ("concave-notch", &[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 3.0, 0.0], [2.0, 3.0, 0.0], [2.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 3.0, 0.0], [0.0, 3.0, 0.0]], 11.0),
        ("nonplanar", &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.0, 1.0, 0.0]], 1.4142135623730951),
        ("two-vertices", &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], 0.0),
    ];
    for (name, vertices, expected) in cases {
        let actual = surface_area_m2(vertices);
        assert!((actual - *expected).abs() < 1e-12, "{name}: {actual} != {expected}");
    }
}

#[test]
fn polygon_normals_keep_the_direction_over_the_f64_range() {
    let cases: &[(&str, [f64; 3], [f64; 3])] = &[
        ("ordinary", [3.0, 0.0, 4.0], [0.6, 0.0, 0.8]),
        ("horizontal-overflow", [0.0, 0.0, 200000000000000000000.0], [0.0, 0.0, 1.0]),
        ("sloped-overflow", [300000000000000000000.0, 0.0, 400000000000000000000.0], [0.6, 0.0, 0.8]),
        ("unrepresentable-in-single-precision", [1.7976931348623157e+308, -1.7976931348623157e+308, 0.0], [0.7071067811865475, -0.7071067811865475, 0.0]),
        ("below-threshold", [0.0, 0.0, 1e-10], [0.0, 0.0, 0.0]),
    ];
    for (name, vector, expected) in cases {
        let actual = normalize_polygon_normal(*vector);
        for (coordinate, reference) in actual.into_iter().zip(*expected) {
            assert!((coordinate - reference).abs() < 1e-14, "{name}: {actual:?}");
        }
    }

    let roof = [[0.0, 0.0, 0.0], [1e10, 0.0, 0.0], [1e10, 1e10, 0.0], [0.0, 1e10, 0.0]];
    let normal = polygon_normal(&roof);
    assert_eq!(normal, [0.0, 0.0, 1.0]);
    assert_eq!(surface_tilt_azimuth(normal, 0.0).tilt_deg, 0.0);
    assert!(!polygon_lies_on_plane(&[[1.0, 1.0, 2.0]], &roof, 0.001));
    assert!(normalize_polygon_normal([f64::INFINITY, 0.0, 0.0]).iter().all(|part| part.is_nan()));
}
