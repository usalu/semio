//! 🧪️ Hub edges of the gismap: the language-agnostic fixture, `geo` as the independent page transform and `geojson` as the
//! independent reader of the coordinates the table carries.

use super::*;
use geo::AffineOps;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn map() -> GisMapSnapshot {
    let fixture = fixture();
    let list = |key: &str| fixture[key].as_array().unwrap().iter().map(|record| map_feature(record["id"].as_str().unwrap().to_string(), record.as_object().unwrap().clone())).collect();
    gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: list("positions"), routes: list("routes"), regions: list("regions"), ..GisMapSnapshot::default() })
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|diagnostic| diagnostic.code.as_str()).collect()
}

fn geometry(snapshot: &GisMapSnapshot) -> Vec<(usize, Vec<Vec<Vec<f64>>>)> {
    features(snapshot).into_iter().enumerate().flat_map(|(family, list)| list.iter().map(move |feature| (family, shape(family, &members(feature)).unwrap().chains))).collect()
}

fn assert_close(left: &GisMapSnapshot, right: &GisMapSnapshot, tolerance: f64) {
    let flat = |map: &GisMapSnapshot| geometry(map).into_iter().map(|(family, chains)| (family, chains.iter().map(Vec::len).collect::<Vec<_>>(), chains.concat().into_iter().flat_map(|point| point.into_iter().take(2)).collect::<Vec<_>>())).collect::<Vec<_>>();
    let (left, right) = (flat(left), flat(right));
    assert_eq!(left.len(), right.len());
    for ((family, sizes, numbers), (other_family, other_sizes, other_numbers)) in left.into_iter().zip(right) {
        assert_eq!((family, sizes), (other_family, other_sizes));
        numbers.iter().zip(other_numbers).for_each(|(a, b)| assert!((a - b).abs() <= tolerance, "{a} != {b}"));
    }
}

fn vertices(node: &DrawNode, matrix: [f64; 6], out: &mut Vec<[f64; 2]>) {
    match node {
        DrawNode::Group { transform, children } => children.iter().for_each(|child| vertices(child, compose_affine(&matrix, &semio_transform_affine(transform)), out)),
        DrawNode::Path { segments, .. } if circle_normal_form(segments).is_some() => {
            let (centre, _) = circle_normal_form(segments).unwrap();
            out.push([matrix[0] * centre[0] + matrix[2] * centre[1] + matrix[4], matrix[1] * centre[0] + matrix[3] * centre[1] + matrix[5]]);
        }
        DrawNode::Path { segments, .. } => out.extend(segments.iter().filter_map(|segment| match segment {
            PathSegment::MoveTo { to } | PathSegment::LineTo { to } => Some([matrix[0] * to.x + matrix[2] * to.y + matrix[4], matrix[1] * to.x + matrix[3] * to.y + matrix[5]]),
            _ => None,
        })),
        _ => {}
    }
}

#[test]
fn drawing_is_a_north_up_page_that_agrees_with_geo() {
    let fixture = fixture();
    let number = |key: &str| fixture["drawing"][key].as_f64().unwrap();
    let outcome = map_to_drawing(&map());
    assert_eq!(codes(&outcome.diagnostics), ["gis.drawing.identity", "gis.drawing.properties", "gis.drawing.altitude"]);
    assert_eq!(outcome.value.layers[0].id, GIS_LAYER);
    assert_eq!(outcome.value.layers[0].name, "CRS84 origin=5.57,50.63");
    let scale = number("pageExtent") / (number("east") - number("west")).max(number("north") - number("south"));
    let oracle = geo::AffineTransform::new(scale, 0.0, number("pad") - scale * number("west"), 0.0, -scale, number("pad") + scale * number("north"));
    let expected: Vec<geo::Coord> = geometry(&map()).into_iter().flat_map(|(_, chains)| chains.concat()).map(|point| geo::Point::new(point[0], point[1]).affine_transform(&oracle).0).collect();
    let mut drawn = Vec::new();
    vertices(&outcome.value.layers[0].root, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &mut drawn);
    assert_eq!(drawn.len(), expected.len());
    drawn.iter().zip(expected).for_each(|(drawn, expected)| assert!((drawn[0] - expected.x).abs() < 1e-6 && (drawn[1] - expected.y).abs() < 1e-6, "{drawn:?} != {expected:?}"));
    assert!((outcome.value.canvas.width - (scale * 0.02 + 64.0)).abs() < 1e-6);
}

#[test]
fn drawing_round_trip_keeps_coordinates_and_reports_the_rest() {
    let imported = drawing_to_map(&map_to_drawing(&map()).value).unwrap();
    assert_close(&imported.value, &map(), 1e-12);
    assert_eq!(codes(&imported.diagnostics), ["gis.drawing.identity"]);
    assert_eq!(imported.value.positions[0].id, "position-0");
}

#[test]
fn large_coordinates_keep_their_precision_and_stay_small_in_the_drawing() {
    let ring = [[179.999_999_1, -89.999_999_2], [179.999_999_9, -89.999_999_2], [179.999_999_9, -89.999_999_0]];
    let payload = Map::from_iter([("ring".to_string(), Value::from(ring.map(|point| point.to_vec()).to_vec()))]);
    let map = gis_map_snapshot_with_derived_children(GisMapSnapshot { regions: vec![map_feature("polar".into(), payload)], ..GisMapSnapshot::default() });
    let drawing = map_to_drawing(&map).value;
    let DrawNode::Group { children, .. } = &drawing.layers[0].root else { panic!("georeferenced root") };
    let DrawNode::Path { segments, .. } = &children[0] else { panic!("region path") };
    assert!(segments.iter().all(|segment| !matches!(segment, PathSegment::LineTo { to } if to.x.abs() > 1e-5 || to.y.abs() > 1e-5)));
    assert_close(&drawing_to_map(&drawing).unwrap().value, &map, 1e-13);
}

#[test]
fn a_drawing_without_a_georeference_is_read_north_up_or_refused() {
    let line = |points: [[f64; 2]; 3], height: f64| SemioDrawingSnapshot {
        canvas: DrawCanvas { width: 100.0, height, background: None },
        layers: vec![DrawLayer { id: "sketch".into(), name: "sketch".into(), visible: true, root: DrawNode::Path { segments: points.iter().enumerate().map(|(index, p)| if index == 0 { PathSegment::MoveTo { to: SemioPoint2 { x: p[0], y: p[1] } } } else { PathSegment::LineTo { to: SemioPoint2 { x: p[0], y: p[1] } } }).collect(), style: None } }],
        ..SemioDrawingSnapshot::default()
    };
    let imported = drawing_to_map(&line([[10.0, 40.0], [30.0, 40.0], [30.0, 10.0]], 50.0)).unwrap();
    assert!(codes(&imported.diagnostics).contains(&"gis.drawing.crs"));
    assert_eq!(geometry(&imported.value), [(1, vec![vec![vec![10.0, 10.0], vec![30.0, 10.0], vec![30.0, 40.0]]])]);
    assert!(drawing_to_map(&line([[10.0, 400.0], [300.0, 400.0], [300.0, 10.0]], 500.0)).is_err());
}

fn rows(table: &SemioTableSnapshot) -> Vec<Vec<String>> {
    table.rows.iter().map(|row| row.cells.iter().map(|cell| cell_value(cell).as_str().unwrap().to_string()).collect()).collect()
}

#[test]
fn table_rows_are_the_fixture_wkt_and_read_back() {
    let fixture = fixture();
    let outcome = map_to_table(&map());
    assert!(outcome.diagnostics.is_empty());
    assert_eq!(outcome.value.columns.iter().map(|column| column.name.clone()).collect::<Vec<_>>(), serde_json::from_value::<Vec<String>>(fixture["table"]["columns"].clone()).unwrap());
    assert_eq!(rows(&outcome.value), serde_json::from_value::<Vec<Vec<String>>>(fixture["table"]["rows"].clone()).unwrap());
    let imported = table_to_map(&outcome.value).unwrap();
    assert!(imported.diagnostics.is_empty());
    let payloads = |map: &GisMapSnapshot| features(map).into_iter().flatten().map(|feature| (feature.id.clone(), Value::Object(members(feature)))).collect::<Vec<_>>();
    assert_eq!(payloads(&imported.value), payloads(&map()));
}

#[test]
fn table_coordinates_are_the_ones_geojson_reads_from_the_same_map() {
    let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::serialize_bytes(&map()).unwrap();
    let geojson::GeoJson::FeatureCollection(collection) = std::str::from_utf8(&bytes).unwrap().parse().unwrap() else { panic!("collection") };
    let read: Vec<Value> = collection.features.into_iter().map(|feature| serde_json::to_value(&feature.geometry.unwrap()).unwrap()["coordinates"].clone()).collect();
    let table = map_to_table(&map()).value;
    for (row, geojson) in rows(&table).into_iter().zip(read) {
        let numbers = |text: &str| text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|part| part.parse::<f64>().ok()).collect::<Vec<_>>();
        let mut expected = numbers(&geojson.to_string());
        let mut actual = numbers(&row[2]);
        expected.sort_by(f64::total_cmp);
        actual.sort_by(f64::total_cmp);
        assert_eq!(actual, expected, "{}", row[1]);
    }
}

#[test]
fn a_foreign_table_becomes_positions_and_a_table_without_coordinates_is_refused() {
    let text = |value: &str| SemioValue::Str { value: value.into() };
    let column = |name: &str| SemioTableColumn { name: name.into(), kind: SemioTableCellKind::Str };
    let table = SemioTableSnapshot { columns: vec![column("lon"), column("lat"), column("tree")], rows: vec![SemioTableRow { cells: vec![text("5.5"), SemioValue::Float { lexeme: "50.25".into() }, text("oak")] }], ..SemioTableSnapshot::default() };
    let imported = table_to_map(&table).unwrap();
    assert_eq!(codes(&imported.diagnostics), ["gis.table.crs"]);
    assert_eq!(geometry(&imported.value), [(0, vec![vec![vec![5.5, 50.25]]])]);
    assert_eq!(members(&imported.value.positions[0])["tree"], "oak");
    assert!(table_to_map(&SemioTableSnapshot { columns: vec![column("tree")], ..SemioTableSnapshot::default() }).is_err());
}

#[test]
fn registered_entries_run_on_snapshot_packs() {
    let routes: Vec<(&str, &str)> = entries().iter().map(|entry| (entry.from.subset.0, entry.into.subset.0)).collect();
    assert_eq!(routes, [("drawing", "*"), ("table", "*"), ("*", "drawing"), ("*", "table")]);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 512 };
    let (mut receive, mut publish) = (|_| true, |_| true);
    let mut decode = semio_framework_value::NativeDecodeControl::new_retained(&mut receive);
    let mut encode = semio_framework_value::NativeEncodeControl::new_retained(&mut publish);
    decode.admit_turn_capacity(grant.maximum_capacity_bytes).expect("decode allowance");
    encode.admit_turn_capacity(grant.maximum_capacity_bytes).expect("encode allowance");
    let mut control = IoRunControl::new(&mut decode, &mut encode, grant);
    let native = IoPayload::Binary(<GisMapSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&map()));
    let table = (entries()[3].run)(&native, &mut control).unwrap();
    let back = (entries()[1].run)(&table.value, &mut control).unwrap();
    let imported: GisMapSnapshot = unpack(&back.value).unwrap();
    assert_eq!(geometry(&imported), geometry(&map()));
}

#[test]
fn entries_match_the_descriptor_parity_fixture_of_the_typescript_mirror() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let registered: Vec<Value> = entries()
        .iter()
        .map(|entry| {
            let dialect = |d: Dialect| serde_json::json!({ "artifactKind": d.artifact_kind, "standard": d.standard.0, "subset": d.subset.0 });
            serde_json::json!({ "from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() })
        })
        .collect();
    assert_eq!(Value::from(registered), fixture["entries"]);
}
