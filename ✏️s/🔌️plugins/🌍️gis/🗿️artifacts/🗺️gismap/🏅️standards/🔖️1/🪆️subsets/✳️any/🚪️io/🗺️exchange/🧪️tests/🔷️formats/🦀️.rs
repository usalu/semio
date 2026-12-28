//! 🧪️ The Python-written format vectors through the Shapefile, TopoJSON, WKT and coordinate system readers, with
//! truncated and damaged input.

use super::crs;
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use super::shape::Shape;
use super::spans::{Scan, Span};
use super::shapefile::{self, Attribute, Family};
use super::{topology, wkt};
use serde_json::{json, Value};

static VECTORS: &str = include_str!("../🧫️fixtures/🗂️formats/🔣️.json");

fn vectors(name: &str) -> Value {
    serde_json::from_str::<Value>(VECTORS).expect("vectors are JSON")[name].take()
}

fn bytes(value: &Value) -> Vec<u8> {
    let (mut held, mut bits, mut out) = (0u32, 0, Vec::new());
    for letter in value.as_str().expect("base64").bytes().filter(|letter| *letter != b'=') {
        let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".iter().position(|known| *known == letter).expect("digit");
        (held, bits) = ((held << 6) | digit as u32, bits + 6);
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
        }
    }
    out
}

fn shape(value: &Value) -> Shape {
    let (kind, body) = value.as_object().expect("shape").iter().next().expect("kind");
    fn path<T: serde::de::DeserializeOwned>(body: &Value) -> T {
        serde_json::from_value(body.clone()).expect("positions")
    }
    match kind.as_str() {
        "Point" => Shape::Point(path(body)),
        "MultiPoint" => Shape::MultiPoint(path(body)),
        "Line" => Shape::Line(path(body)),
        "MultiLine" => Shape::MultiLine(path(body)),
        "Polygon" => Shape::Polygon(path(body)),
        "MultiPolygon" => Shape::MultiPolygon(path(body)),
        _ => Shape::Collection(body.as_array().expect("members").iter().map(shape).collect()),
    }
}

fn close(left: &Shape, right: &Shape, tolerance: f64) -> bool {
    let flat = |shape: &Shape| {
        let mut positions = Vec::new();
        shape.clone().for_positions(&mut |position| positions.push(position.clone()));
        positions
    };
    let (left_positions, right_positions) = (flat(left), flat(right));
    std::mem::discriminant(left) == std::mem::discriminant(right) && left_positions.len() == right_positions.len() && left_positions.iter().zip(&right_positions).all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() <= tolerance))
}

fn attribute(value: &Attribute) -> Value {
    match value {
        Attribute::Text(text) => json!(text),
        Attribute::Integer(number) => json!(number),
        Attribute::Number(number) => json!(number),
        Attribute::Boolean(flag) => json!(flag),
    }
}

#[test]
fn shapefiles_read_as_the_python_writer_wrote_them() {
    for case in vectors("shapefile").as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let read = shapefile::shapes(&bytes(&case["shp"])).expect(name);
        let expected: Vec<Option<Shape>> = case["shapes"].as_array().expect("shapes").iter().map(|value| (!value.is_null()).then(|| shape(value))).collect();
        assert_eq!(read, expected, "{name}");
        let rows = shapefile::rows(&bytes(&case["dbf"]), case["cpg"].as_str()).expect(name);
        let rows: Vec<Value> = rows.iter().map(|row| row.as_ref().map_or(Value::Null, |row| Value::Object(row.iter().map(|(key, value)| (key.clone(), attribute(value))).collect()))).collect();
        assert_eq!(json!(rows), case["rows"], "{name}");
    }
}

#[test]
fn every_truncation_and_single_byte_damage_is_an_answer_and_never_a_panic() {
    for case in vectors("shapefile").as_array().expect("cases") {
        for part in ["shp", "dbf"] {
            let whole = bytes(&case[part]);
            let read = |input: &[u8]| {
                let _ = if part == "shp" { shapefile::shapes(input).map(|_| ()) } else { shapefile::rows(input, None).map(|_| ()) };
            };
            for length in 0..whole.len() {
                read(&whole[..length]);
            }
            for at in 0..whole.len() {
                for value in [0x00, 0x7f, 0xff] {
                    let mut damaged = whole.clone();
                    damaged[at] = value;
                    read(&damaged);
                }
            }
        }
        assert!(shapefile::shapes(&bytes(&case["shp"])[..99]).is_err());
    }
    assert!(shapefile::rows(&[3; 64], Some("cp932")).is_err());
}

#[test]
fn a_written_layer_reads_back_with_its_attributes() {
    let square = vec![vec![7.0, 46.0, 1.0], vec![7.4, 46.0, 2.0], vec![7.4, 46.4, 3.0], vec![7.0, 46.0, 1.0]];
    let hole = vec![vec![7.3, 46.1, 0.0], vec![7.35, 46.1, 0.0], vec![7.35, 46.15, 0.0], vec![7.3, 46.1, 0.0]];
    let areas = [Shape::Polygon(vec![square, hole])];
    let names = ["id".to_string(), "a very long name".to_string(), "a very long other".to_string(), "open".to_string()];
    let row = vec![Some(Attribute::Text("Zürich".to_string())), Some(Attribute::Number(-2.5)), None, Some(Attribute::Boolean(true))];
    let layer = shapefile::layer(Family::Areas, &areas, &names, &[row]);
    let Some(Shape::Polygon(rings)) = shapefile::shapes(&layer.shp).expect("shp").remove(0) else { panic!("one polygon") };
    assert_eq!((rings.len(), rings[0].len()), (2, 4));
    assert_eq!(layer.shx.len(), 108);
    let read = shapefile::rows(&layer.dbf, Some("UTF-8")).expect("dbf").remove(0).expect("row");
    assert_eq!(read, vec![("id".to_string(), Attribute::Text("Zürich".to_string())), ("a very lon".to_string(), Attribute::Number(-2.5)), ("open".to_string(), Attribute::Boolean(true))]);
    for (family, shape) in [(Family::Points, Shape::Point(vec![7.0, 46.0])), (Family::Lines, Shape::MultiLine(vec![vec![vec![7.0, 46.0], vec![7.1, 46.0]], vec![vec![8.0, 46.0], vec![8.1, 46.0]]]))] {
        let layer = shapefile::layer(family, std::slice::from_ref(&shape), &[], &[Vec::new()]);
        assert_eq!(shapefile::shapes(&layer.shp).expect("shp"), vec![Some(shape)]);
    }
}

#[test]
fn file_coordinates_convert_like_the_independent_formulas() {
    let cases = vectors("crs");
    let system = |name: &str| match name {
        "webMercator" => CoordinateSystem::WebMercator,
        "lv95" => CoordinateSystem::Lv95,
        "lv03" => CoordinateSystem::Lv03,
        "utm32n" => CoordinateSystem::Utm { zone: 32, south: false },
        "utm33n" => CoordinateSystem::Utm { zone: 33, south: false },
        _ => CoordinateSystem::Utm { zone: 19, south: true },
    };
    for case in cases["points"].as_array().expect("points") {
        let mut position: Vec<f64> = serde_json::from_value(case["projected"].clone()).expect("projected");
        crs::to_wgs84(system(case["system"].as_str().expect("system")), &mut position);
        let tolerance = case["tolerance"].as_f64().expect("tolerance");
        for (read, expected) in position.iter().zip(case["degrees"].as_array().expect("degrees")) {
            assert!((read - expected.as_f64().expect("degree")).abs() <= tolerance, "{case}: {position:?}");
        }
    }
    let mut document = json!({ "type": "FeatureCollection", "crs": { "type": "name", "properties": { "name": "EPSG:2056" } }, "features": [{ "type": "Feature", "properties": { "coordinates": [1, 2] }, "geometry": { "type": "Point", "coordinates": [2600000, 1200000] } }] });
    assert_eq!(crs::geojson_to_wgs84(&mut document), Ok(true));
    assert!(document.get("crs").is_none() && document["features"][0]["properties"]["coordinates"] == json!([1, 2]));
    assert!((document["features"][0]["geometry"]["coordinates"][0].as_f64().expect("lon") - 7.4386).abs() < 1e-3);
}

#[test]
fn topologies_expand_like_the_python_decoder() {
    for case in vectors("topojson").as_array().expect("cases") {
        let members = topology::members(&case["document"]).expect("topology");
        let expected: Vec<Shape> = case["shapes"].as_array().expect("shapes").iter().map(shape).collect();
        assert_eq!(members.len(), expected.len());
        for (member, expected) in members.iter().zip(&expected) {
            assert!(close(&member.shape, expected, 1e-9), "{:?} {expected:?}", member.shape);
        }
        assert_eq!((members[0].id, members[0].properties.map(|properties| &properties["name"])), (Some(&json!("square")), Some(&json!("Square"))));
    }
    for damaged in [json!({ "type": "Topology", "arcs": [], "objects": { "a": { "type": "LineString", "arcs": [7] } } }), json!({ "type": "Topology", "arcs": [[[0]]], "objects": {} }), json!({ "type": "FeatureCollection" })] {
        assert!(topology::members(&damaged).is_err());
    }
    let bomb = json!({ "type": "Topology", "arcs": [vec![[0, 0]; 4096]], "objects": { "a": { "type": "LineString", "arcs": vec![0; 4096] } } });
    assert!(topology::members(&bomb).is_err());
}

#[test]
fn well_known_text_reads_and_writes_every_geometry() {
    let cases = vectors("wkt");
    for case in cases["accepted"].as_array().expect("accepted") {
        let read = wkt::geometries(case["text"].as_str().expect("text")).expect("read");
        let expected: Vec<Shape> = case["shapes"].as_array().expect("shapes").iter().map(shape).collect();
        assert_eq!(read.len(), expected.len(), "{case}");
        for ((srid, read), expected) in read.iter().zip(&expected) {
            assert!(close(read, expected, 0.0), "{case}: {read:?}");
            assert_eq!(json!(srid), case["srid"]);
            assert_eq!(wkt::geometry(&wkt::text(read)).expect("written").as_ref(), Some(read));
        }
    }
    for text in cases["refused"].as_array().expect("refused") {
        assert!(wkt::geometries(text.as_str().expect("text")).is_err(), "{text}");
    }
}

fn scanned(mut scan: Scan, text: &str, budget: usize) -> Result<Vec<Span>, String> {
    let (mut at, mut found) = (0, Vec::new());
    while !scan.step(text.as_bytes(), &mut at, budget, &mut found)? {}
    Ok(found)
}

#[test]
fn scans_split_files_into_the_records_a_whole_parse_holds_at_any_step_size() {
    let collection = r#"{ "type": "FeatureCollection", "name": "features", "bbox": [1, 2], "features" : [ {"a": "]},{\" \\", "features": [1]}, 7 , "x,]", [1, [2]], null ], "after": {"features": []} }"#;
    let whole: Value = serde_json::from_str(collection).expect("JSON");
    let xml = r#"<?xml version="1.0"?><!DOCTYPE k [<!ENTITY a "b">]><k:kml a="<>"><!-- <Placemark> --><Folder><k:Placemark id="1"><name><![CDATA[</Placemark>]]></name></k:Placemark><Placemark/></Folder></k:kml>"#;
    let csv = "id,name\r\n1,\"a\nb \"\"c\"\"\"\n2,5\" pipe\r\n\r\n3,z";
    let geometries = "SRID=2056;POINT (1 2); LINESTRING EMPTY\nGEOMETRYCOLLECTION (POINT (1 2),\n POINT (3 4))POINT Z (1 2 3)\nSRID=4326;POINT(5 6)";
    for budget in [1, 2, 7, 64, 1 << 20] {
        let mut scan = Scan::Json(Default::default());
        let (mut at, mut found) = (0, Vec::new());
        while !scan.step(collection.as_bytes(), &mut at, budget, &mut found).expect("scan") {}
        let elements: Vec<Value> = found.iter().map(|span| serde_json::from_str(&collection[span.range.clone()]).expect("element")).collect();
        assert_eq!(Value::Array(elements), whole["features"], "{budget}");
        let Scan::Json(json) = scan else { panic!("a JSON scan") };
        let array = json.array.expect("array");
        let skeleton: Value = serde_json::from_str(&[&collection[..array.start], &collection[array.end..]].concat()).expect("skeleton");
        assert_eq!((&skeleton["features"], &skeleton["after"]), (&json!([]), &whole["after"]));
        let elements = scanned(Scan::xml("kml", &["Placemark"], false), xml, budget).expect("XML");
        assert_eq!(elements.iter().map(|span| &xml[span.range.clone()]).collect::<Vec<_>>(), [r#"<k:Placemark id="1"><name><![CDATA[</Placemark>]]></name></k:Placemark>"#, "<Placemark/>"], "{budget}");
        let records = scanned(Scan::Csv(Default::default()), csv, budget).expect("CSV");
        assert_eq!(records.iter().map(|span| &csv[span.range.clone()]).collect::<Vec<_>>(), ["id,name", "1,\"a\nb \"\"c\"\"\"", "2,5\" pipe", "", "3,z"], "{budget}");
        let found = scanned(Scan::Wkt(Default::default()), geometries, budget).expect("WKT");
        let split: Vec<(Option<u32>, Shape)> = found.iter().flat_map(|span| wkt::geometries(&geometries[span.range.clone()]).expect("fragment").into_iter().map(|(_, shape)| (span.srid, shape))).collect();
        assert_eq!(split, wkt::geometries(geometries).expect("whole"), "{budget}");
    }
    for (root, text, reason) in [("gpx", "<kml/>", "the root element is not <gpx>"), ("kml", "<kml><a></b></kml>", "not open"), ("kml", "<kml><a>", "ends inside"), ("kml", "<kml/><kml/>", "trailing content"), ("kml", "<kml a=\"", "ends inside")] {
        assert!(scanned(Scan::xml(root, &["Placemark"], false), text, 3).expect_err(text).contains(reason), "{text}");
    }
    assert!(scanned(Scan::xml("kml", &[], false), &format!("<kml>{}", "<a>".repeat(100)), 1 << 20).expect_err("deep").contains("deeper than 64"));
    for text in [r#"{"features": [1,,2]}"#, r#"{"features": [1"#, "}}"] {
        assert!(scanned(Scan::Json(Default::default()), text, 1).is_err(), "{text}");
    }
    for text in [collection, xml, csv, geometries] {
        for length in (0..text.len()).filter(|length| text.is_char_boundary(*length)) {
            for scan in [Scan::Json(Default::default()), Scan::xml("kml", &["Placemark"], false), Scan::Csv(Default::default()), Scan::Wkt(Default::default())] {
                let _ = scanned(scan, &text[..length], 5);
            }
        }
    }
}
