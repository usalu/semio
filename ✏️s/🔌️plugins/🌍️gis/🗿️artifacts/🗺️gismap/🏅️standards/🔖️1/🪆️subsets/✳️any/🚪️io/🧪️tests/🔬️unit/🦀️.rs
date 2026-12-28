use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{dwg::v_ac1024::any as dwg_out, dxf::v_r12::any as dxf_out, png::v1_2::any as png_out, svg::v1_1::any as svg_out, txt::v_utf_8::any as txt_out};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{dwg::v_ac1024::any as dwg_in, dxf::v_r12::any as dxf_in, txt::v_utf_8::any as txt_in};
use crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl;
use crate::{GisMapSnapshot, MapFeature};
use crate::standards::v1::subsets::any::map_composition::{gis_map_snapshot_with_derived_children};
use geo::{Area, Coord, LineString, Polygon};
use semio_framework_test_fixtures::fixture_text;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn feature(id: &str, data: serde_json::Value) -> MapFeature {
    MapFeature { id: id.into(), data: value_to_dsl(&data) }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn map() -> GisMapSnapshot {
    gis_map_snapshot_with_derived_children(GisMapSnapshot {
        positions: vec![feature("p0", serde_json::json!({ "id": "p0", "lon": 5.5818, "lat": 50.603 })), feature("p1", serde_json::json!({ "id": "p1", "lon": 5.59, "lat": 50.61 }))],
        routes: vec![feature("r0", serde_json::json!({ "id": "r0", "points": [[5.5818, 50.603], [5.5825, 50.6035], [5.5901, 50.6099]] }))],
        regions: vec![feature("g0", serde_json::json!({ "id": "g0", "points": [[5.58, 50.60], [5.60, 50.60], [5.60, 50.62], [5.58, 50.62]] }))],
        ..GisMapSnapshot::default()
    })
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn chain(feature: &MapFeature) -> Vec<[f64; 2]> {
    let value = crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value(&feature.data);
    value["points"].as_array().expect("points").iter().map(|p| [p[0].as_f64().expect("x"), p[1].as_f64().expect("y")]).collect()
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn lon_lat(feature: &MapFeature) -> [f64; 2] {
    let value = crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value(&feature.data);
    [value["lon"].as_f64().expect("lon"), value["lat"].as_f64().expect("lat")]
}

/// 🔮️ `geo` (third-party, test-only) measures the region before export and after import.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn geo_area(ring: &[[f64; 2]]) -> f64 {
    Polygon::new(LineString::from(ring.iter().map(|p| Coord { x: p[0], y: p[1] }).collect::<Vec<_>>()), Vec::new()).unsigned_area()
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn assert_world_round_trip(back: &GisMapSnapshot) {
    let original = map();
    assert_eq!((back.positions.len(), back.routes.len(), back.regions.len()), (2, 1, 1));
    for (a, b) in original.positions.iter().zip(&back.positions) {
        let (a, b) = (lon_lat(a), lon_lat(b));
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} vs {b:?}");
    }
    assert_eq!(chain(&back.routes[0]), chain(&original.routes[0]));
    let area = geo_area(&chain(&original.regions[0]));
    assert!((geo_area(&chain(&back.regions[0])) - area).abs() < 1e-12 * area.max(1.0), "region area survives");
}

#[test]
fn dxf_carries_every_feature_in_world_coordinates() {
    let bytes = dxf_out::serialize_bytes(&map()).expect("dxf export");
    let text = String::from_utf8(bytes.clone()).expect("dxf is text");
    assert!(text.contains("CIRCLE") && text.contains("POLYLINE") && text.contains("5.5818"), "{text}");
    assert_world_round_trip(&dxf_in::deserialize_bytes(&bytes).expect("dxf import"));
}

#[test]
fn dwg_carries_every_feature_in_world_coordinates() {
    let bytes = dwg_out::serialize_bytes(&map()).expect("dwg export");
    assert!(bytes.starts_with(b"AC10"), "a DWG version sentinel opens the file");
    assert_world_round_trip(&dwg_in::deserialize_bytes(&bytes).expect("dwg import"));
}

/// ✍️ A hand-written DXF with one circle and one line, far south and west of the origin, where a mirrored axis would show.
fn drawing_file(x: f64, y: f64) -> String {
    format!("0\nSECTION\n2\nENTITIES\n0\nCIRCLE\n8\n0\n10\n{x}\n20\n{y}\n40\n0.001\n0\nLINE\n8\n0\n10\n{x}\n20\n{y}\n11\n{}\n21\n{}\n0\nENDSEC\n0\nEOF\n", x + 0.5, y + 0.25)
}

#[test]
fn a_foreign_drawing_keeps_its_world_offsets_and_refuses_coordinates_off_the_globe() {
    let back = dxf_in::deserialize_bytes(drawing_file(-70.5, -33.5).as_bytes()).expect("dxf import");
    assert_eq!(lon_lat(&back.positions[0]), [-70.5, -33.5]);
    assert_eq!(chain(&back.routes[0]), vec![[-70.5, -33.5], [-70.0, -33.25]]);
    assert!(dxf_in::deserialize_bytes(drawing_file(2_600_000.0, 1_200_000.0).as_bytes()).is_err(), "projected metres are not lon lat");
}

#[test]
fn page_formats_are_real_files_of_their_format() {
    let svg = String::from_utf8(svg_out::serialize_bytes(&map()).expect("svg")).expect("utf-8");
    assert!(svg.contains("<svg") && svg.matches("<path").count() == 4, "{svg}");
    let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(&png_out::serialize_bytes(&map()).expect("png")).expect("decodes as png");
    let preview = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::png_preview(&png).expect("owned PNG preview");
    assert!((1087..=1089).contains(&preview.height), "a city-scale map fills the picture: 1024 page units plus the pad: {}", preview.height);
    assert!((700..=730).contains(&preview.width), "longitude is shortened by the cosine of the latitude: {}", preview.width);
    assert!(preview.bytes.chunks(4).filter(|px| px[3] > 0).count() > 100, "markers and lines are painted");
}

mod holes {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{dwg::v_ac1024::any as dwg_out, dxf::v_r12::any as dxf_out, svg::v1_1::any as svg_out};
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{dwg::v_ac1024::any as dwg_in, dxf::v_r12::any as dxf_in, json::v_rfc8259::geojson as geojson_in};
    use crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value;
    use crate::GisMapSnapshot;
    use geo::{Area, Contains, LineString, Polygon};
    use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, PathSegment};
    use serde_json::Value;

    static VECTORS: &str = include_str!("../🧫️fixtures/🕳️holes/🔣️.json");

    fn vectors() -> Value {
        serde_json::from_str(VECTORS).expect("vectors are JSON")
    }

    fn source() -> GisMapSnapshot {
        geojson_in::deserialize_bytes(vectors()["source"].to_string().as_bytes()).expect("import")
    }

    fn line(value: &Value) -> LineString<f64> {
        LineString::from(value.as_array().expect("ring").iter().map(|point| (point[0].as_f64().expect("x"), point[1].as_f64().expect("y"))).collect::<Vec<_>>())
    }

    /// 🔮️ `geo` (third-party, test-only) measures every region read back, holes cut out.
    fn assert_regions(back: &GisMapSnapshot) {
        let vectors = vectors();
        let expected = vectors["regions"].as_array().expect("regions");
        assert_eq!(back.regions.len(), expected.len());
        for (region, expected) in back.regions.iter().zip(expected) {
            let data = dsl_to_value(&region.data);
            let outline = data.get("ring").or_else(|| data.get("points")).expect("outline");
            let holes: Vec<LineString<f64>> = data.get("holes").and_then(Value::as_array).map(|holes| holes.iter().map(line).collect()).unwrap_or_default();
            assert_eq!(holes.len() as u64, expected["holes"].as_u64().expect("holes"), "{}", region.id);
            assert!((Polygon::new(line(outline), holes).unsigned_area() - expected["area"].as_f64().expect("area")).abs() < 1e-9, "{}", region.id);
        }
    }

    #[test]
    fn dxf_and_dwg_read_holes_back_as_holes() {
        assert_regions(&source());
        assert_regions(&dxf_in::deserialize_bytes(&dxf_out::serialize_bytes(&source()).expect("dxf")).expect("dxf import"));
        assert_regions(&dwg_in::deserialize_bytes(&dwg_out::serialize_bytes(&source()).expect("dwg")).expect("dwg import"));
    }

    #[test]
    fn pictures_draw_a_hole_as_a_further_sub_path_inside_its_outline() {
        let drawing = svg_out::page_drawing(&source());
        let DrawNode::Group { children, .. } = &drawing.layers[0].root else { panic!("a group") };
        let DrawNode::Path { segments, .. } = &children[0] else { panic!("a path") };
        let mut rings: Vec<Vec<(f64, f64)>> = Vec::new();
        for segment in segments {
            match segment {
                PathSegment::MoveTo { to } => rings.push(vec![(to.x, to.y)]),
                PathSegment::LineTo { to } => rings.last_mut().expect("a ring").push((to.x, to.y)),
                _ => {}
            }
        }
        assert_eq!(rings.len(), 2);
        assert!(Polygon::new(LineString::from(rings[0].clone()), Vec::new()).contains(&Polygon::new(LineString::from(rings[1].clone()), Vec::new())));
        let svg = String::from_utf8(svg_out::serialize_bytes(&source()).expect("svg")).expect("utf-8");
        let subpaths: usize = svg.split(" d=\"").skip(1).map(|rest| rest.split('"').next().unwrap_or_default().matches('M').count()).sum();
        let picture = &vectors()["picture"];
        assert_eq!((svg.matches("<path").count() as u64, subpaths as u64), (picture["paths"].as_u64().expect("paths"), picture["subpaths"].as_u64().expect("subpaths")), "{svg}");
    }
}

#[test]
fn txt_is_the_exact_dsl_carrier() {
    let bytes = txt_out::serialize_bytes(&map()).expect("txt export");
    assert_eq!(txt_in::deserialize_bytes(&bytes).expect("txt import"), map());
}

mod geojson_io {
    use super::feature;
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson as geojson_out;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson as geojson_in;
    use crate::standards::v1::subsets::any::io::text::snapshot::dsl_to_value;
    use crate::{GisMapSnapshot, MapFeature};
use crate::standards::v1::subsets::any::map_composition::{gis_map_snapshot_with_derived_children};
    use serde_json::Value;
    use std::str::FromStr;

    static VECTORS: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🌍️geojson-io/🔣️.json"));

    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn features(value: &Value) -> Vec<MapFeature> {
        value.as_array().expect("feature array").iter().map(|item| feature(item["id"].as_str().expect("id"), item["data"].clone())).collect()
    }

    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn map_of(value: &Value) -> GisMapSnapshot {
        gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: features(&value["positions"]), routes: features(&value["routes"]), regions: features(&value["regions"]), ..GisMapSnapshot::default() })
    }

    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn json_of(features: &[MapFeature]) -> Vec<(String, Value)> {
        features.iter().map(|feature| (feature.id.clone(), dsl_to_value(&feature.data))).collect()
    }

    #[test]
    fn language_neutral_vectors_export_and_import_exactly() {
        let vectors: Value = serde_json::from_str((*VECTORS)).expect("vectors are JSON");
        for case in vectors["export"].as_array().expect("export cases") {
            let written: Value = serde_json::from_slice(&geojson_out::serialize_bytes(&map_of(&case["map"])).expect("export")).expect("exported JSON");
            assert_eq!(written, case["geojson"], "{}", case["id"]);
        }
        for case in vectors["import"].as_array().expect("import cases") {
            let imported = geojson_in::deserialize_bytes(case["geojson"].to_string().as_bytes()).expect("import");
            let expected = map_of(&case["map"]);
            assert_eq!(json_of(&imported.positions), json_of(&expected.positions), "{}", case["id"]);
            assert_eq!(json_of(&imported.routes), json_of(&expected.routes), "{}", case["id"]);
            assert_eq!(json_of(&imported.regions), json_of(&expected.regions), "{}", case["id"]);
            assert_eq!(imported, expected, "{}", case["id"]);
        }
    }

    /// 🧭️ A region payload with the RFC 7946 winding its export writes: `geo` judges each ring, an exterior turns counter-clockwise
    /// and a hole clockwise, and the first vertex stays.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn right_handed(mut data: Value) -> Value {
        fn wind(ring: &mut Value, counter_clockwise: bool) {
            let points = ring.as_array_mut().expect("ring");
            let mut line = geo::LineString::from(points.iter().map(|point| (point[0].as_f64().expect("lon"), point[1].as_f64().expect("lat"))).collect::<Vec<_>>());
            line.close();
            if geo::algorithm::Winding::is_ccw(&line) != counter_clockwise {
                points[1..].reverse();
            }
        }
        wind(&mut data["ring"], true);
        if let Some(holes) = data.get_mut("holes").and_then(Value::as_array_mut) {
            holes.iter_mut().for_each(|hole| wind(hole, false));
        }
        data
    }

    /// 🔮️ The third-party `geojson` crate reads the export of the bundled Liège example — 152 points
    /// and 149 routes — with the coordinates the map holds, and the sibling import restores the map.
    #[test]
    fn geojson_crate_reads_the_bundled_example_export() {
        let example = crate::standards::v1::subsets::any::io::text::snapshot::default_document();
        let bytes = geojson_out::serialize_bytes(&example).expect("the bundled example exports");
        let geojson::GeoJson::FeatureCollection(collection) = geojson::GeoJson::from_str(std::str::from_utf8(&bytes).expect("utf-8")).expect("the geojson crate reads our export") else {
            panic!("the export is a FeatureCollection")
        };
        assert_eq!(collection.features.len(), example.positions.len() + example.routes.len() + example.regions.len());
        assert_eq!((example.positions.len(), example.routes.len()), (152, 149));
        for (oracle, position) in collection.features.iter().zip(&example.positions) {
            let data = dsl_to_value(&position.data);
            let Some(geojson::Geometry { value: geojson::GeometryValue::Point { coordinates }, .. }) = &oracle.geometry else { panic!("{} is a Point", position.id) };
            assert_eq!(coordinates.as_slice(), [data["lon"].as_f64().expect("lon"), data["lat"].as_f64().expect("lat")].as_slice());
            assert_eq!(oracle.properties.as_ref().and_then(|properties| properties.get("kind")), data.get("kind"));
        }
        for (oracle, route) in collection.features[example.positions.len()..].iter().zip(&example.routes) {
            let Some(geojson::Geometry { value: geojson::GeometryValue::LineString { coordinates }, .. }) = &oracle.geometry else { panic!("{} is a LineString", route.id) };
            let expected: Vec<Vec<f64>> = serde_json::from_value(dsl_to_value(&route.data)["points"].clone()).expect("points");
            assert_eq!(coordinates.iter().map(|position| position.as_slice().to_vec()).collect::<Vec<_>>(), expected);
        }
        let back = geojson_in::deserialize_bytes(&bytes).expect("our import reads our export");
        let regions: Vec<(String, Value)> = json_of(&example.regions).into_iter().map(|(id, data)| (id, right_handed(data))).collect();
        assert_eq!((json_of(&back.positions), json_of(&back.routes), json_of(&back.regions)), (json_of(&example.positions), json_of(&example.routes), regions));
    }

    /// 🔮️ A FeatureCollection the `geojson` crate writes (a region with a hole, a 3D point) imports as
    /// map features, and the oracle's own polygon area survives our export of them.
    #[test]
    fn import_reads_what_the_geojson_crate_writes() {
        let exterior = vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0], [0.0, 0.0]];
        let hole = vec![[1.0, 1.0], [1.0, 2.0], [2.0, 2.0], [2.0, 1.0], [1.0, 1.0]];
        let written = geojson::GeoJson::from(geojson::FeatureCollection {
            features: vec![
                geojson::Feature { id: Some(geojson::feature::Id::String("tower".into())), geometry: Some(geojson::Geometry::new_point([5.6, 50.6, 90.0])), properties: None, ..Default::default() },
                geojson::Feature { id: Some(geojson::feature::Id::String("yard".into())), geometry: Some(geojson::Geometry::new_polygon([exterior.clone(), hole.clone()])), properties: None, ..Default::default() },
            ],
            bbox: None,
            foreign_members: None,
        })
        .to_string_pretty()
        .expect("oracle writes");
        let imported = geojson_in::deserialize_bytes(written.as_bytes()).expect("import");
        assert_eq!(dsl_to_value(&imported.positions[0].data), serde_json::json!({ "id": "tower", "lon": 5.6, "lat": 50.6, "alt": 90.0 }));
        assert_eq!(dsl_to_value(&imported.regions[0].data)["holes"].as_array().expect("holes").len(), 1);
        let again = geojson::GeoJson::from_str(std::str::from_utf8(&geojson_out::serialize_bytes(&imported).expect("export")).expect("utf-8")).expect("oracle reads");
        let geojson::GeoJson::FeatureCollection(collection) = again else { panic!("collection") };
        let Some(geojson::Geometry { value: geojson::GeometryValue::Polygon { coordinates }, .. }) = &collection.features[1].geometry else { panic!("polygon") };
        let area = |ring: &[geojson::Position]| super::geo_area(&ring.iter().map(|position| [position[0], position[1]]).collect::<Vec<_>>());
        assert_eq!((area(&coordinates[0]), area(&coordinates[1])), (12.0, 1.0), "exterior and hole areas survive the round trip");
    }
}

#[test]
fn gis_diff_native_round_trip_matches_owned_json_oracle() {
    use protocol::{DiffBinary,DiffText};
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🚪️diff-native-ownership/🔣️.json")).expect("authored fixture");
    let diff:crate::GisMapDiff=semio_framework_pack_json::from_json_str(&fixture["diff"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).expect("owned diff");
    let text=diff.print_diff();
    let oracle:serde_json::Value=serde_json::from_str(&text).expect("independent JSON parser");
    assert_eq!(oracle,fixture["diff"]);
    assert_eq!(crate::GisMapDiff::parse_diff(&text).expect("text diff"),diff);
    let binary=diff.encode_diff().expect("binary diff");
    assert_eq!(crate::GisMapDiff::decode_diff(&binary).expect("binary diff"),diff);
}

mod import_refusals {
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{json::v_rfc8259::geojson as geojson_in, txt::v_utf_8::any as txt_in};
    use crate::standards::v1::subsets::any::io::text::snapshot::hex_decode;
    use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any as json_out;
    use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any as json_in;
    use serde_json::Value;

    static VECTORS: std::sync::LazyLock<&str> = std::sync::LazyLock::new(|| super::fixture_text!("../../../../../../🚪️io/🧪️tests/🧫️fixtures/🚫️import-refusals/🔣️.json"));

    fn json_source(families: &Value) -> String {
        let mut document: Value = serde_json::from_slice(&json_out::serialize_bytes(&crate::GisMapSnapshot::default()).expect("export")).expect("exported JSON");
        for (family, features) in families.as_object().expect("families") {
            document[family] = features.clone();
        }
        document.to_string()
    }

    #[test]
    fn language_neutral_vectors_are_refused_with_their_reason() {
        let vectors: Value = serde_json::from_str(*VECTORS).expect("vectors are JSON");
        for case in vectors["cases"].as_array().expect("cases") {
            let read = match case["format"].as_str().expect("format") {
                "geojson" => geojson_in::deserialize_bytes,
                "json" => json_in::deserialize_bytes,
                _ => txt_in::deserialize_bytes,
            };
            let source = case["source"].as_str().map_or_else(|| json_source(&case["source"]), str::to_string);
            let error = read(source.as_bytes()).expect_err("refused").to_string();
            assert!(error.contains(case["reason"].as_str().expect("reason")), "{}: {error}", case["id"]);
        }
        for text in vectors["hex"].as_array().expect("hex cases") {
            assert!(hex_decode(text.as_str().expect("text")).is_err(), "{text}");
        }
    }

    #[test]
    fn a_file_above_the_limit_is_refused_before_parsing() {
        let bytes = vec![b' '; json_in::MAX_IMPORT_BYTES + 1];
        for read in [geojson_in::deserialize_bytes, json_in::deserialize_bytes, txt_in::deserialize_bytes] {
            assert!(read(&bytes).expect_err("refused").to_string().contains("import limit"));
        }
    }
}
