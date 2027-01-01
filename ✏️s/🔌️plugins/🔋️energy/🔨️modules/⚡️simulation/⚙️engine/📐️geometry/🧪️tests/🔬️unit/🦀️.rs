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

#[test]
fn oblique_polygon_normal_survives_translation_and_winding_reversal() {
    let edge_u = [-1.125, -2.0625, 3.125];
    let edge_v = [1.3125, -0.1875, -0.875];
    let expected = [0.4885292231221406, 0.6370037909337716, 0.5962930223402598];
    for origin in [[0.0; 3], [79529628633524.0, -51585933967250.0, 47232585514106.0]] {
        let u = std::array::from_fn(|axis| origin[axis] + edge_u[axis]);
        let v = std::array::from_fn(|axis| origin[axis] + edge_v[axis]);
        let uv = std::array::from_fn(|axis| u[axis] + edge_v[axis]);
        let normal = polygon_normal(&[origin, u, uv, v]);
        let reversed = polygon_normal(&[origin, v, uv, u]);
        for axis in 0..3 {
            assert!((normal[axis] - expected[axis]).abs() < 1e-14);
            assert!((reversed[axis] + expected[axis]).abs() < 1e-14);
        }
    }
}

#[test]
fn projected_casters_follow_the_original_aperture_envelopes() {
    #[derive(serde::Deserialize)]
    struct Case { name: String, origin: [f64; 3], normal: [f64; 3], ring: Vec<[f64; 3]>, depth: f64, offset: f64, bounds: [[[f64; 3]; 2]; 3] }
    let cases: Vec<Case> = serde_json::from_str(include_str!("../🧫️fixtures/projections.json")).unwrap();
    for row in cases {
        let mut frame = ApertureProjection::new(row.normal, row.origin).unwrap();
        for vertex in row.ring {
            assert!(frame.include(vertex), "{}", row.name);
        }
        for (index, expected) in row.bounds.into_iter().enumerate() {
            let shade = frame.caster(index as u8, row.depth, row.offset).unwrap();
            let min = std::array::from_fn(|axis| shade.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min));
            let max = std::array::from_fn(|axis| shade.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max));
            assert_eq!([min, max], expected, "{}", row.name);
        }
    }
}


#[test]
fn opening_partition_advances_one_comparison_per_step() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/opening-partition.json")).unwrap();
    let bounds = |row: &serde_json::Value| OpeningRectangle {
        min: [row["min"][0].as_f64().unwrap(), row["min"][1].as_f64().unwrap()],
        max: [row["max"][0].as_f64().unwrap(), row["max"][1].as_f64().unwrap()],
    };
    for case in fixture["cases"].as_array().unwrap() {
        let host = bounds(&case["host"]);
        let openings: Vec<RectangularOpening> = case["openings"].as_array().unwrap().iter().map(|row| RectangularOpening {
            family: row["family"].as_u64().unwrap() as u8,
            id: row["id"].as_u64().unwrap() as u32,
            bounds: bounds(&row["bounds"]),
            area: row["area"].as_f64().unwrap(),
        }).collect();
        let mut cursor = OpeningPartition::new(host).unwrap();
        let mut result = None;
        for _ in 0..1000 {
            cursor = serde_json::from_str(&serde_json::to_string(&cursor).unwrap()).unwrap();
            match cursor.step(&openings) {
                Ok(Some(partition)) => { result = Some(Ok(partition)); break; }
                Ok(None) => {}
                Err(error) => { result = Some(Err(error)); break; }
            }
        }
        let result = result.expect("partition must finish");
        if let Some(expected) = case["error"].as_str() {
            let code = match result.unwrap_err() {
                OpeningPartitionError::InvalidHost => "host",
                OpeningPartitionError::InvalidArea { .. } => "area",
                OpeningPartitionError::OutsideHost { .. } => "outside",
                OpeningPartitionError::Duplicate { .. } => "duplicate",
                OpeningPartitionError::Overlap { .. } => "overlap",
            };
            assert_eq!(code, expected, "{}", case["name"]);
        } else {
            let result = result.unwrap();
            assert_eq!(result.gross, case["gross"].as_f64().unwrap(), "{}", case["name"]);
            assert_eq!(result.net, case["net"].as_f64().unwrap(), "{}", case["name"]);
        }
    }
}


#[test]
fn opening_partition_rejects_nonfinite_and_processes_one_pair_per_turn() {
    let host = OpeningRectangle { min: [0.0, 0.0], max: [10.0, 10.0] };
    assert!(matches!(OpeningPartition::new(OpeningRectangle { max: [f64::INFINITY, 10.0], ..host }), Err(OpeningPartitionError::InvalidHost)));
    let item = |family, id, left| RectangularOpening {
        family, id, bounds: OpeningRectangle { min: [left, 0.0], max: [left + 1.0, 1.0] }, area: 1.0,
    };
    let openings = [item(0, 1, 0.0), item(1, 2, 1.0), item(1, 3, 2.0)];
    let mut cursor = OpeningPartition::new(host).unwrap();
    let mut turns = 0;
    while cursor.step(&openings).unwrap().is_none() {
        turns += 1;
    }
    assert_eq!(turns, 9);
    assert_eq!(cursor.step(&openings).unwrap().unwrap().net, 97.0);
    let mut invalid = item(1, 4, 0.0);
    invalid.area = f64::NAN;
    assert!(matches!(OpeningPartition::new(host).unwrap().step(&[invalid]), Err(OpeningPartitionError::InvalidArea { family: 1, id: 4 })));
}
