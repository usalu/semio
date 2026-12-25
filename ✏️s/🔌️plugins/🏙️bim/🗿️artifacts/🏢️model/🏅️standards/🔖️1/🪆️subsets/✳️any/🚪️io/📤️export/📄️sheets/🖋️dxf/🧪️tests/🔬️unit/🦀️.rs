//! 🧪️ The DXF of a sheet: the language-neutral clipping and placement fixture (the standard-library oracle `🐍️.py` beside it computes the same pieces by sampling), the sheets of the house read back by the stdio DXF parser, and the committed files of the room.

use super::*;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::PlanPolyline;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::tables::{PlacedTable, TableBlock, TableColumn, TableLine};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::ViewMap;
use semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::testkit::{house_with_sheets, inferred, labels, room, ROOM_DIR};
use semio_s_artifact_stdio_dxf_snapshot::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../../../../🧪️tests/🧫️fixtures/🚪️sheets/✂️dxf-viewport/🔣️.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("the fixture is JSON")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

fn vertices(value: &Value) -> Vec<PlanVertex> {
    value.as_array().expect("vertices").iter().map(|v| PlanVertex { x: number(&v[0]), y: number(&v[1]), bulge: number(&v[2]) }).collect()
}

fn bounds(value: &Value) -> PlanBounds {
    PlanBounds { min_x: number(&value["min_x"]), min_y: number(&value["min_y"]), max_x: number(&value["max_x"]), max_y: number(&value["max_y"]) }
}

fn close(actual: &[PlanVertex], expected: &[PlanVertex], name: &str) {
    assert_eq!(actual.len(), expected.len(), "{name}: {actual:?}");
    for (a, e) in actual.iter().zip(expected) {
        assert!((a.x - e.x).abs() < 1e-6 && (a.y - e.y).abs() < 1e-6 && (a.bulge - e.bulge).abs() < 1e-6, "{name}: {a:?} {e:?}");
    }
}

fn texts(snapshot: &DxfSnapshot, layer: &str) -> Vec<String> {
    snapshot.entities.iter().filter_map(|entity| match entity {
        DxfEntity::Text(text) if text.layer == layer => Some(text.value.clone()),
        _ => None,
    }).collect()
}

fn viewport(window: PaperRect, map: ViewMap, table: Option<PlacedTable>) -> PlacedViewport {
    let kind = table.is_none().then_some(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewKind::Plan);
    PlacedViewport { viewport: "vp".into(), view: "v".into(), label: "Plan".into(), kind, scale: 100, window, map, empty: false, cropped: true, table }
}

#[test]
fn the_fixture_paths_are_cut_to_the_window() {
    let doc = fixture();
    let window = bounds(&doc["window"]);
    for case in doc["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("a name");
        let pieces = clip::clip_path(&vertices(&case["vertices"]), case["closed"].as_bool().expect("closed"), &window);
        let expected = case["pieces"].as_array().expect("pieces");
        assert_eq!(pieces.len(), expected.len(), "{name}: {pieces:?}");
        for (piece, wanted) in pieces.iter().zip(expected) {
            assert_eq!(Some(piece.closed), wanted["closed"].as_bool(), "{name}");
            close(&piece.vertices, &vertices(&wanted["vertices"]), name);
        }
    }
}

#[test]
fn a_viewport_is_scaled_cut_and_flipped_onto_its_layer() {
    let doc = fixture();
    let place = &doc["placement"];
    let rect = &place["window"];
    let window = PaperRect { x: number(&rect["x"]), y: number(&rect["y"]), width: number(&rect["width"]), height: number(&rect["height"]) };
    let map = ViewMap { min_x: number(&place["map"]["min_x"]), max_y: number(&place["map"]["max_y"]), mm: number(&place["map"]["mm"]) };
    let layout = SheetLayout { height: number(&place["sheet_height"]), width: 420.0, viewports: vec![viewport(window, map, None)], ..SheetLayout::default() };
    let points = place["points"].as_array().expect("points");
    let path = points.iter().map(|p| PlanVertex { x: number(&p["view"][0]), y: number(&p["view"][1]), bulge: 0.0 }).collect();
    let mut drawing = inferred(&house_with_sheets()).view_linework["v-plan-st-ground"].clone();
    drawing.rescaled.clear();
    drawing.lines.regions.clear();
    drawing.lines.texts.clear();
    drawing.lines.polylines = vec![PlanPolyline { id: "p".into(), element: "w".into(), kind: PlanKind::WallCut, style: PlanStyle::Hidden, closed: false, vertices: path }];
    let snapshot = sheet_dxf_snapshot(&layout, &BTreeMap::from([("v", &drawing)]), &labels());
    let written = snapshot.entities.iter().find_map(|entity| match entity {
        DxfEntity::Polyline(line) if line.layer == "wall-cut" => Some(line),
        _ => None,
    });
    let line = written.expect("the wall is on its layer");
    for (vertex, point) in line.vertices.iter().zip(points) {
        assert_eq!([vertex.x, vertex.y], [number(&point["dxf"][0]), number(&point["dxf"][1])]);
    }
    assert_eq!(line.unknown_group_codes, vec![(6, DxfValue::Str { value: "DASHED".into() })]);
}

#[test]
fn a_placed_schedule_is_drawn_on_the_schedule_layer() {
    let rect = PaperRect { x: 20.0, y: 20.0, width: 60.0, height: 20.0 };
    let table = PlacedTable {
        columns: vec![TableColumn { field: None, key: "name".into(), heading: "Name".into(), width: 40.0, numeric: false }, TableColumn { field: None, key: "count".into(), heading: "Count".into(), width: 20.0, numeric: true }],
        blocks: vec![TableBlock { rect, header_height: 8.0, lines: vec![TableLine { total: false, group: false, y: 8.0, height: 6.0, cells: vec![vec!["Door".into()], vec!["3".into()]] }] }],
        text_size: 2.5,
        first: 0,
        shown: 1,
        rows: 1,
        cut: false,
    };
    let layout = SheetLayout { width: 297.0, height: 210.0, viewports: vec![viewport(rect, ViewMap::default(), Some(table))], ..SheetLayout::default() };
    let snapshot = sheet_dxf_snapshot(&layout, &BTreeMap::new(), &labels());
    assert_eq!(texts(&snapshot, SCHEDULE_LAYER), ["Name", "Count", "Door", "3"]);
}

#[test]
fn the_house_sheets_read_back_with_declared_layers_on_the_paper() {
    let model = house_with_sheets();
    let inferred = inferred(&model);
    let files = sheets_dxf(&model, &inferred, None, &labels());
    assert_eq!(files.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["A-101.dxf", "A-201.dxf", "A-301.dxf"]);
    let snapshot = parse_dxf_document(&files[0].1).expect("the document parses");
    let layers: Vec<&str> = snapshot.tables.layers.iter().map(|layer| layer.name.as_str()).collect();
    for expected in [FRAME_LAYER, TITLE_LAYER, REVISION_LAYER, CAPTION_LAYER, "wall-cut"] {
        assert!(layers.contains(&expected), "{expected}: {layers:?}");
    }
    for entity in &snapshot.entities {
        let (layer, points): (&str, Vec<[f64; 2]>) = match entity {
            DxfEntity::Polyline(line) => (&line.layer, line.vertices.iter().map(|v| [v.x, v.y]).collect()),
            DxfEntity::Line(line) => (&line.layer, vec![[line.start[0], line.start[1]], [line.end[0], line.end[1]]]),
            DxfEntity::Text(text) => (&text.layer, vec![[text.position[0], text.position[1]]]),
            other => panic!("unexpected entity {other:?}"),
        };
        assert!(layers.contains(&layer), "{layer}");
        assert!(points.iter().all(|[x, y]| (0.0..=420.0).contains(x) && (-20.0..=297.0).contains(y)), "{layer}: {points:?}");
    }
    let title = texts(&snapshot, TITLE_LAYER);
    for expected in ["A-101", "Floor plans", "House on the hill", "1:100"] {
        assert!(title.iter().any(|text| text == expected), "{expected}");
    }
    assert!(texts(&snapshot, REVISION_LAYER).iter().any(|text| text == "Window sizes"));
}

#[test]
fn the_committed_room_sheets_are_reproduced() {
    let model = room();
    let inferred = inferred(&model);
    for (name, document) in sheets_dxf(&model, &inferred, None, &labels()) {
        let path = format!("{ROOM_DIR}/{name}");
        if std::env::var_os("BIM_BLESS").is_some() {
            std::fs::write(&path, &document).expect("the file is written");
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{name}: {error}; run with BIM_BLESS=1")), document, "{name}");
    }
}
