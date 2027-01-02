//! 🪓️ Section cuts of the vector export on the shared fixture of the React drawing.

use super::tests::{drive, length, mesh_asset, parse, render, retire, Drawn, DrawnPath};
use super::IconSvgExport;
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str::<Value>(include_str!("../🧫️fixtures/🔪️section-cut/🔣️.json")).expect("section cut fixture")["drawings"].take()
}

/// 📦️ The fixture room, one node per box.
fn room(fixture: &Value) -> Value {
    const CORNERS: [[usize; 4]; 6] = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    let primitives: Vec<Value> = fixture["room"].as_array().unwrap().iter().enumerate().map(|(node, part)| {
        let positions: Vec<[f64; 3]> = (0..8).map(|corner| std::array::from_fn(|axis| part["box"][corner >> axis & 1][axis].as_f64().unwrap())).collect();
        let indices: Vec<usize> = CORNERS.iter().flat_map(|[a, b, c, d]| [*a, *b, *c, *a, *c, *d]).collect();
        json!({"layer": part["layer"], "color": part["color"], "opacity": 1, "doubleSided": false, "node": node, "positions": positions, "indices": indices})
    }).collect();
    json!({"primitives": primitives})
}

fn request(fixture: &Value, case: &Value) -> Value {
    json!({
        "assetUrl": "room.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"], "background": "#ffffff",
        "camera": {"projection": "orthographic", "zoom": fixture["zoom"], "position": case["camera"]["position"], "target": case["camera"]["target"], "up": case["camera"]["up"]},
        "lights": {"ambientIntensity": 0.5, "ambientColor": "#ffffff", "sunAzimuth": 30, "sunElevation": 45, "sunIntensity": 0.8, "sunColor": "#ffffff"},
        "drawing": {"visibleLines": true, "outlineLines": true, "outlineWidth": 1.5},
        "section": case["section"],
    })
}

fn case(fixture: &Value, name: &str) -> Value {
    fixture["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap_or_else(|| panic!("case {name}")).clone()
}

fn draw(fixture: &Value, request: &Value) -> (String, Drawn) {
    let markup = render(&request.to_string(), mesh_asset(0x5345_0001, &room(fixture), 0));
    let drawn = parse(&markup);
    (markup, drawn)
}

fn paths<'a>(drawn: &'a Drawn, group: &str) -> Vec<&'a DrawnPath> {
    drawn.paths.iter().filter(|path| path.group == group).collect()
}

/// 📏️ The even-odd area of loops that do not cross: a loop inside an odd number of others is a hole.
fn area(path: &DrawnPath) -> f64 {
    fn edges(ring: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
        (0..ring.len()).map(|index| (ring[index], ring[(index + 1) % ring.len()]))
    }
    let rings: Vec<&[[f64; 2]]> = path.subpaths.iter().map(|(ring, _)| ring.as_slice()).collect();
    rings.iter().enumerate().map(|(at, ring)| {
        let [x, y] = [(ring[0][0] + ring[1][0]) / 2.0, (ring[0][1] + ring[1][1]) / 2.0];
        let depth = rings.iter().enumerate().filter(|&(other, around)| other != at && edges(around).filter(|(a, b)| (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])).count() % 2 == 1).count();
        let twice: f64 = edges(ring).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum();
        if depth % 2 == 0 { twice.abs() / 2.0 } else { -twice.abs() / 2.0 }
    }).sum()
}

#[test]
fn sections_of_the_room_match_the_shared_fixture() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let request = request(&fixture, case);
        let (markup, drawn) = draw(&fixture, &request);
        assert_eq!(draw(&fixture, &request).0, markup, "{name} is deterministic");
        let caps = paths(&drawn, "section-fills");
        let mut layers: Vec<&str> = caps.iter().map(|path| path.layer.as_str()).collect();
        layers.sort_unstable();
        layers.dedup();
        let mut expected: Vec<&str> = case["capLayers"].as_array().unwrap().iter().map(|layer| layer.as_str().unwrap()).collect();
        expected.sort_unstable();
        assert_eq!(layers, expected, "{name} cap layers");
        let cap_area: f64 = caps.iter().map(|path| area(path)).sum();
        assert!((cap_area - case["capArea"].as_f64().unwrap()).abs() < 0.5, "{name} cap area {cap_area}");
        let outline: f64 = paths(&drawn, "section-lines").into_iter().map(length).sum();
        assert!((outline - case["sectionLength"].as_f64().unwrap()).abs() < 2.0, "{name} section length {outline}");
        assert!(paths(&drawn, "section-lines").iter().all(|path| path.style.contains("stroke-width:3;")), "{name} section width");
        assert_eq!(drawn.groups.last().map(String::as_str), Some("section-lines"), "{name} order");
        let hatch: f64 = paths(&drawn, "section-hatch").into_iter().map(length).sum();
        let wanted = case["hatchLength"].as_f64().unwrap();
        assert!((hatch - wanted).abs() <= 0.03 * wanted, "{name} hatch length {hatch}");
    }
}

#[test]
fn a_cut_floor_is_filled_up_to_the_walls_and_nothing_of_the_removed_half_is_drawn() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let zoom = fixture["zoom"].as_f64().unwrap();
    for name in ["plan", "plan-hatched", "plan-crossed"] {
        let (markup, drawn) = draw(&fixture, &request(&fixture, &case(&fixture, name)));
        let floor: f64 = paths(&drawn, "fills").into_iter().map(area).sum();
        assert!(floor >= 5.4 * 3.4 * zoom * zoom - 1.0 && floor <= 6.0 * 4.0 * zoom * zoom + 1.0, "{name} floor area {floor}");
        assert!(!markup.contains("data-layer=\"roof\""), "{name}");
    }
}

#[test]
fn layers_inks_line_drawings_and_widths_follow_the_request() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let mut hidden = request(&fixture, &case(&fixture, "plan"));
    hidden["drawing"]["layerMappings"] = json!([{"source": "walls", "visible": false}]);
    let (_, drawn) = draw(&fixture, &hidden);
    assert!(paths(&drawn, "section-fills").is_empty() && paths(&drawn, "section-lines").is_empty());
    let (_, drawn) = draw(&fixture, &request(&fixture, &case(&fixture, "plan-hatched")));
    assert!(!paths(&drawn, "section-hatch").is_empty() && paths(&drawn, "section-hatch").iter().all(|path| path.style == "stroke:rgb(32,64,128)"));
    assert!(paths(&drawn, "section-fills").iter().all(|path| path.style.starts_with("fill:rgb(255,255,255);")));
    for (name, capped) in [("plan-hatched", false), ("plan", true)] {
        let mut lines = request(&fixture, &case(&fixture, name));
        lines["drawing"]["fill"] = json!(false);
        assert_eq!(!paths(&draw(&fixture, &lines).1, "section-fills").is_empty(), capped, "{name}");
    }
    let mut wide = request(&fixture, &case(&fixture, "plan"));
    wide["drawing"]["sectionWidth"] = json!(5);
    wide["resolution"] = json!(192);
    assert!(paths(&draw(&fixture, &wide).1, "section-lines").iter().all(|path| path.style.contains("stroke-width:10;")));
}

#[test]
fn section_fill_opacity_multiplies_rgba_and_preserves_ink() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let mut input = request(&fixture, &case(&fixture, "plan-hatched"));
    input["section"]["fill"] = json!("#20408080");
    input["section"]["fillOpacity"] = json!(0.5);
    let (_, drawn) = draw(&fixture, &input);
    assert!(paths(&drawn, "section-fills").iter().all(|path| path.style.contains("fill-opacity:0.25098")));
    assert!(!paths(&drawn, "section-fills").is_empty());
    assert!(!paths(&drawn, "section-hatch").is_empty());
    assert!(!paths(&drawn, "section-lines").is_empty());
    input["section"]["fillOpacity"] = json!(0.0);
    let (_, transparent) = draw(&fixture, &input);
    assert!(paths(&transparent, "section-fills").is_empty());
    assert!(!paths(&transparent, "section-hatch").is_empty());
    assert!(!paths(&transparent, "section-lines").is_empty());
}

#[test]
fn a_retained_model_is_cut_anew_only_for_another_plane_and_cancels_at_every_step() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let plan = request(&fixture, &case(&fixture, "plan"));
    let vertical = request(&fixture, &case(&fixture, "vertical"));
    let mut uncut = plan.clone();
    uncut.as_object_mut().unwrap().remove("section");
    let mut export = IconSvgExport::new(&plan.to_string(), mesh_asset(0x5345_0002, &room(&fixture), 0)).expect("export");
    let (first, steps) = drive(&mut export);
    let mut model = export.take_model().expect("model");
    retire(&mut export);
    for next in [&vertical, &uncut, &plan] {
        let mut again = IconSvgExport::with_model(&next.to_string(), model).expect("export");
        let (markup, _) = drive(&mut again);
        assert_eq!(markup, draw(&fixture, next).0);
        model = again.take_model().expect("model");
        retire(&mut again);
    }
    assert_eq!(first, draw(&fixture, &plan).0);
    for stop in 0..steps {
        let mut export = IconSvgExport::new(&plan.to_string(), mesh_asset(0x5345_0003, &room(&fixture), 0)).expect("export");
        for _ in 0..stop {
            if export.advance().expect("step") {
                break;
            }
        }
        retire(&mut export);
    }
    let mut held = IconSvgExport::with_model(&plan.to_string(), model).expect("export");
    drive(&mut held);
    retire(&mut held);
}
