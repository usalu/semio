//! 🧪️ The shared scene fixture: figures, overlap, picking, fit and the canvas layers.

use semio_s_artifact_nest_2d_v1 as artifact;
use artifact::schema::snapshot::*;
use artifact::inferences::conversion::problem;
use artifact::scene::paint::{layers, Marks};
use artifact::scene::*;
use semio_s_plugin_nest_engine::planar::ViolationKind;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("scene fixture")
}

fn document() -> Nest2dSnapshot {
    semio_framework_pack_json::from_json_str(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

#[test]
fn sheet_extents_match_the_drawn_stock_ring() {
    let mut document = document();
    document.stock.truncate(1);
    document.placements.clear();
    document.stock[0].quantity = 1;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-display-bounds.json")).unwrap();
    for case in fixture["rectangles"].as_array().unwrap() {
        document.stock[0].outline = Nest2dStockOutline::Rectangle(Nest2dRectangle { width: case[0].as_f64().unwrap(), height: case[1].as_f64().unwrap() });
        assert_eq!(sheets(&document)[0].local, bounds(&stock_ring(&document.stock[0])));
    }
    let mut segments = vec![Nest2dSegment::Arc(Nest2dArcSegment { to: [30.0, 0.0], bulge: 1.0 }), Nest2dSegment::Line(Nest2dLineSegment { to: [30.0, 20.0] })];
    segments.extend(std::iter::repeat_n(Nest2dSegment::Cubic(Nest2dCubicSegment { control1: [25.0, 22.0], control2: [35.0, 22.0], to: [30.0, 20.0] }), 200));
    segments.extend([[10.0, 20.0], [10.0, 0.0]].map(|to| Nest2dSegment::Line(Nest2dLineSegment { to })));
    document.stock[0].outline = Nest2dStockOutline::Contour(Nest2dContour { start: [10.0, 0.0], segments });
    assert_eq!(sheets(&document)[0].local, bounds(&stock_ring(&document.stock[0])));
}

#[test]
fn shared_canvas_surface_matches_direct_payload() {
    let document = document();
    for (id, locale, camera) in [("nest2d-view-layout", semio_ui_locale::Locale::En, [0.0, 0.0, 1.0]), ("nest2d-layout", semio_ui_locale::Locale::De, [12.0, -3.0, 2.0])] {
        let scene = semio_plugin::Canvas2dScene::base(camera[0], camera[1], camera[2], layers(&document, &Marks::default(), locale));
        let name = semio_plugin::surface_name(locale, "Nesting layout", "Verschachtelung");
        let shared = artifact::scene::paint::canvas_surface(id, &scene, name).unwrap();
        let direct = semio_plugin::scene_surface(id, semio_ui_contract::SurfaceKind::Canvas2d, &scene, name, None).unwrap();
        assert_eq!(serde_json::to_value(shared).unwrap(), serde_json::to_value(direct).unwrap());
    }
}

#[test]
fn hovered_stock_is_highlighted() {
    let marks = Marks { hovered: ["stock:board".to_string()].into(), ..Marks::default() };
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&layers(&document(), &marks, semio_ui_locale::Locale::En)).unwrap();
    let stock = parsed.iter().find(|layer| layer["id"] == "stock:board:0").unwrap();
    assert_eq!(stock["stroke"]["ink"]["role"], "accent");
}


#[test]
fn overlapping_copy_pick_prefers_smallest_material_and_keeps_first_tie() {
    fn rectangle([left, bottom, right, top]: [f64; 4]) -> Nest2dContour {
        Nest2dContour { start: [left, bottom], segments: [[right, bottom], [right, top], [left, top]].into_iter().map(|to| Nest2dSegment::Line(Nest2dLineSegment { to })).collect() }
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/overlap-pick.json")).unwrap();
    let mut document = document();
    let part = document.parts[0].clone();
    let placement = document.placements[0].clone();
    document.parts.clear();
    document.placements.clear();
    for kind in fixture["kinds"].as_array().unwrap() {
        let id = kind["id"].as_str().unwrap();
        let size = kind["size"].as_f64().unwrap();
        let quantity = kind["count"].as_u64().unwrap() as u32;
        let holes = kind["hole"].as_array().map(|bounds| rectangle(std::array::from_fn(|i| bounds[i].as_f64().unwrap()))).into_iter().collect();
        document.parts.push(Nest2dPart { id: id.into(), outline: rectangle([0.0, 0.0, size, size]), holes, quantity, ..part.clone() });
        document.placements.extend((0..quantity).map(|copy| Nest2dPlacement {
            part_id: id.into(), copy, pose: Nest2dPose { x: 0.0, y: 0.0, angle: 0.0, mirrored: false }, ..placement.clone()
        }));
    }
    let sheets = sheets(&document);
    let offset = sheets[0].offset;
    for case in fixture["cases"].as_array().unwrap() {
        let at = std::array::from_fn(|axis| offset[axis] + case["point"][axis].as_f64().unwrap());
        let selected = hit_placement(&document, &sheets, &document.placements, at);
        assert_eq!(selected.map(|row| row.part_id.as_str()), case["part"].as_str());
        assert_eq!(selected.map(|row| u64::from(row.copy)), case["copy"].as_u64());
    }
}

#[test]
fn figures_match_the_fixture() {
    let document = document();
    let found = figures(&document);
    let expected = &fixture()["figures"];
    assert_eq!(found.placed, expected["placed"].as_u64().unwrap() as usize);
    assert_eq!(found.unplaced, expected["unplaced"].as_array().unwrap().len());
    assert_eq!(found.used_stock, expected["usedStock"].as_u64().unwrap() as usize);
    assert!((found.utilisation - expected["utilisation"].as_f64().unwrap()).abs() < 1e-9);
    assert!((found.used_length - expected["usedLength"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(serde_json::json!(unplaced(&document).iter().map(ToString::to_string).collect::<Vec<_>>()), expected["unplaced"]);
}

#[test]
fn overlaps_are_reported_between_the_fixture_copies() {
    let found: Vec<Vec<String>> = violations(&document()).into_iter().filter(|violation| violation.kind == ViolationKind::Overlap).map(|violation| violation.keys.iter().map(ToString::to_string).collect()).collect();
    assert_eq!(serde_json::json!(found), fixture()["overlapping"]);
}

#[test]
fn picking_finds_the_smallest_copy_under_the_point() {
    let shapes = shapes(&document());
    for case in fixture()["hits"].as_array().unwrap() {
        let point = [case["point"][0].as_f64().unwrap(), case["point"][1].as_f64().unwrap()];
        assert_eq!(hit(&shapes, point).map(|key| key.to_string()), case["key"].as_str().map(str::to_string), "{point:?}");
    }
}

#[test]
fn the_canvas_fit_round_trips() {
    let fit = project(&document(), &[]).fit;
    let back = fit.layout(fit.canvas([12.0, 7.0]));
    assert!((back[0] - 12.0).abs() < 1e-9 && (back[1] - 7.0).abs() < 1e-9);
    let left = fit.canvas([0.0, 0.0]);
    let right = fit.canvas([100.0, 50.0]);
    assert!((right[0] - left[0] - 520.0).abs() < 1e-9);
    assert!((left[1] - right[1] - 260.0).abs() < 1e-9);
}

#[test]
fn layers_are_json_and_name_every_state_without_colour() {
    let document = document();
    let selected: std::collections::BTreeSet<_> = [Nest2dInstanceKey { part_id: "a".into(), copy: 1 }].into();
    let marks = Marks { selected: selected.clone(), held: selected, labels: true, measure: vec![[0.0, 0.0], [3.0, 4.0]], ..Marks::default() };
    let text = layers(&document, &marks, semio_ui_locale::Locale::De);
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).expect("layers are valid JSON");
    let ids: Vec<&str> = parsed.iter().map(|layer| layer["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), ids.iter().collect::<std::collections::BTreeSet<_>>().len(), "layer ids are unique");
    for expected in ["part-instance:a#1:pin", "part-instance:a#1:handle:0", "part-instance:a#0:broken", "measure:label"] {
        assert!(ids.contains(&expected), "{expected} missing from {ids:?}");
    }
    assert!(text.contains("A 2 [P] [H]"), "{text}");
    assert!(text.contains("5.0 mm"));
}

#[test]
fn preview_renders_holes_and_reported_conflicts() {
    let fixture = fixture();
    let mut document = document();
    let hole = semio_framework_pack_json::from_json_str(&fixture["preview"]["hole"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    document.parts[0].holes.push(hole);
    let key = document.placements[0].key();
    let marks = Marks { preview: vec![document.placements[0].clone()], preview_faulty: [key].into(), ..Marks::default() };
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    let preview = parsed.iter().find(|layer| layer["id"] == format!("preview:{}", fixture["preview"]["key"].as_str().unwrap())).unwrap();
    assert_eq!(preview["segments"].as_array().unwrap().iter().filter(|segment| segment["kind"] == "move").count(), fixture["preview"]["rings"].as_u64().unwrap() as usize);
    let hole_start = project(&document, &[]).fit.canvas(point(&fixture["preview"]["holeStart"]));
    let move_to = preview["segments"].as_array().unwrap().iter().filter(|segment| segment["kind"] == "move").nth(1).unwrap();
    assert!((move_to["to"][0].as_f64().unwrap() - hole_start[0]).abs() < 0.001 && (move_to["to"][1].as_f64().unwrap() - hole_start[1]).abs() < 0.001);
    assert_eq!(preview["stroke"]["ink"]["role"], "danger");
    let label = parsed.iter().find(|layer| layer["id"] == "preview:a#0:broken").unwrap();
    assert_eq!(label["text"]["content"], fixture["preview"]["faultLabel"]);
}

#[test]
fn the_bundled_examples_convert_and_paint() {
    for document in artifact::examples::documents() {
        assert_eq!(problem(&document).parts.len(), document.parts.len());
        serde_json::from_str::<Vec<serde_json::Value>>(&layers(&document, &Marks::default(), semio_ui_locale::Locale::En)).expect("layers are valid JSON");
    }
}

fn point(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()]
}

#[test]
fn a_selection_has_a_rotate_handle_above_its_bounds() {
    let document = document();
    let handle = &fixture()["handle"];
    let selected = handle["selected"].as_array().unwrap().iter().filter_map(|id| id.as_str().unwrap().rsplit_once('#').and_then(|(part, copy)| Some(Nest2dInstanceKey { part_id: part.to_string(), copy: copy.parse().ok()? }))).collect();
    let scale = project(&document, &[]).fit.scale;
    let found = rotate_handle(&shapes(&document), &selected, scale).expect("a handle");
    assert_eq!((found.pivot, found.top), (point(&handle["pivot"]), point(&handle["top"])));
    assert!((found.knob[1] - found.top[1] - handle["knobRiseCanvas"].as_f64().unwrap() / scale).abs() < 1e-9);
    let none = std::collections::BTreeSet::new();
    assert!(rotate_handle(&shapes(&document), &none, scale).is_none());
}

#[test]
fn turn_angles_match_the_fixture() {
    for case in fixture()["turns"].as_array().unwrap() {
        let found = turn_degrees(point(&case["pivot"]), point(&case["from"]), point(&case["to"]));
        assert!((found - case["degrees"].as_f64().unwrap()).abs() < 1e-9, "{case}");
    }
}

#[test]
fn candidate_stock_stays_visible_and_a_gesture_keeps_its_projection() {
    let fixture = fixture();
    let expected = &fixture["projection"];
    let mut document = document();
    document.stock[0].id = "a".into();
    document.stock[0].quantity = 3;
    let mut second = document.stock[0].clone();
    second.id = "b".into();
    second.quantity = 1;
    let Nest2dStockOutline::Rectangle(rect) = &mut second.outline else { panic!("rectangular stock fixture") };
    rect.width = 60.0;
    rect.height = 40.0;
    document.stock.push(second);
    for row in &mut document.placements {
        row.stock_id = "a".into();
    }
    document.placements[1].stock_id = "b".into();
    let mut candidate = document.placements[0].clone();
    candidate.stock_copy = 1;
    let projection = project(&document, &[candidate.clone()]);
    let rows = projection.sheets.iter().map(|sheet| serde_json::json!({"stockId": document.stock[sheet.stock].id, "copy": sheet.copy, "x": sheet.world()[0] as i64, "width": (sheet.local[2] - sheet.local[0]) as i64, "height": (sheet.local[3] - sheet.local[1]) as i64})).collect::<Vec<_>>();
    assert_eq!(serde_json::json!(rows), expected["sheets"]);
    let marks = Marks { preview: vec![candidate.clone()], ..Marks::default() };
    let painted: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    assert!(painted.iter().any(|layer| layer["id"] == "stock:a:1"));
    assert!(painted.iter().any(|layer| layer["id"] == "preview:a#0"));
    let canvas = projection.fit.canvas(point(&expected["dropWorld"]));
    let stocks = projection.sheets.iter().map(|sheet| document.stock[sheet.stock].id.clone()).collect::<Vec<_>>();
    let copies = projection.sheets.iter().map(|sheet| sheet.copy).collect::<Vec<_>>();
    let [x, y] = projection.fit.offset;
    let fit = [projection.fit.scale, x, y];
    let offsets = projection.sheets.iter().flat_map(|sheet| sheet.offset).collect::<Vec<_>>();
    let Nest2dStockOutline::Rectangle(rect) = &mut document.stock[1].outline else { panic!("rectangular stock fixture") };
    rect.width = expected["peerWidth"].as_f64().unwrap();
    let frozen = restore_projection(&document, &stocks, &copies, &fit, &offsets).unwrap();
    assert_eq!(frozen.sheets[1].local[2], expected["peerWidth"].as_f64().unwrap());
    assert_eq!(frozen.sheets[2].offset, projection.sheets[2].offset);
    assert!(restore_projection(&document, &["a".into(), "a".into()], &[0, 0], &fit, &[0.0; 4]).is_none());
    assert!(restore_projection(&document, &stocks, &copies, &fit, &offsets[..4]).is_none());
    let mut peer_removed = document.clone();
    peer_removed.stock.remove(1);
    let remaining = restore_projection(&peer_removed, &stocks, &copies, &fit, &offsets).unwrap();
    assert_eq!(remaining.sheets.len(), 2);
    assert_eq!(remaining.sheets[1], frozen.sheets[2]);
    candidate.stock_copy = 2;
    assert!(project(&document, &[candidate]).sheets.iter().any(|sheet| sheet.copy == 2));
    let at = frozen.fit.layout(canvas);
    let sheet = sheet_at(&frozen.sheets, at).unwrap();
    assert_eq!(sheet_hit(&document, &frozen.sheets, at), Some(sheet));
    assert_eq!((document.stock[sheet.stock].id.as_str(), sheet.copy), ("a", 1));
    let local = point(&expected["dropLocal"]);
    assert!((at[0] - sheet.offset[0] - local[0]).abs() < 1e-9 && (at[1] - sheet.offset[1] - local[1]).abs() < 1e-9);

    document.stock[0].quantity = u32::MAX;
    let mut sparse = document.placements[0].clone();
    sparse.stock_copy = u32::MAX - 1;
    assert_eq!(project(&document, &[sparse.clone()]).sheets.len(), 3);
    document.placements[0] = sparse;
    assert_eq!(sheets(&document).len(), 3);
}

#[test]
fn linear_target_and_rigid_elements_are_visible_without_stock() {
    let mut document = Nest2dSnapshot::default();
    document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 6.0]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0.0, 0.0], end: [3.0, 0.0], pinned_distance: None }], gap: 0.0 });
    let fit = project(&document, &[]).fit;
    assert!((fit.canvas([4.0, 6.0])[1] - fit.canvas([0.0, 0.0])[1]).abs() > 0.0);
    let plan = document.rules.linear.as_ref().unwrap();
    let result = artifact::inferences::linear::preview(plan).unwrap();
    let marks = Marks { linear: Some(LinearPreview::Borrowed(&result)), ..Marks::default() };
    let text = layers(&document, &marks, semio_ui_locale::Locale::En);
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
    let ids: Vec<_> = parsed.iter().filter_map(|layer| layer["id"].as_str()).collect();
    assert!(ids.contains(&"linear:target"));
    assert!(ids.contains(&"linear:copy:beam#0"));
    assert_eq!(linear_hit(&document, Some(&result), [1.0, 0.1], 0.2).as_deref(), Some("linear:copy:beam#0"));
    assert_eq!(linear_hit(&document, Some(&result), [4.1, 4.0], 0.2).as_deref(), Some("linear:target"));
    assert_eq!(linear_hit(&document, Some(&result), [8.0, 4.0], 0.2), None);
}

#[test]
fn idle_linear_frame_reuses_cached_rows() {
    let mut document = Nest2dSnapshot::default();
    document.rules.linear = Some(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0., 0.], [10., 0.]], elements: vec![Nest2dLinearElement { part_id: "beam".into(), copy: 0, start: [0., 0.], end: [2., 0.], pinned_distance: None }], gap: 0. });
    let first = linear_preview(&document, None).unwrap();
    let second = linear_preview(&document, None).unwrap();
    let (LinearPreview::Shared(first), LinearPreview::Shared(second)) = (first, second) else { panic!("expected cached frames") };
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    assert_eq!(first.placements[0].distance, 1.);
}

#[test]
fn linear_layers_use_the_local_plan_on_the_frozen_projection() {
    let source = include_str!("../../../✏️editor/🧪️tests/🧫️fixtures/linear-target-drag.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let point = |xy: &serde_json::Value| [xy[0].as_f64().unwrap(), xy[1].as_f64().unwrap()];
    let curve = |key| fixture[key].as_array().unwrap().iter().map(point).collect();
    let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: curve("curve"), elements: Vec::new(), gap: 0.0 };
    let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan.clone()), ..Default::default() }, ..Default::default() };
    let draft = Nest2dLinearSnapshot { curve: curve("expectedCurve"), ..plan };
    let projection = project(&document, &[]);
    let marks = Marks { projection: Some(projection.clone()), linear_plan: Some(&draft), ..Marks::default() };
    let layers: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    let target = layers.iter().find(|row| row["id"] == "linear:target").unwrap();
    let index = fixture["vertex"].as_u64().unwrap() as usize;
    let [x, y] = projection.fit.canvas(draft.curve[index]);
    assert!((target["segments"][index]["to"][0].as_f64().unwrap() - x).abs() <= 0.001);
    assert!((target["segments"][index]["to"][1].as_f64().unwrap() - y).abs() <= 0.001);
    assert_eq!(document.rules.linear.as_ref().unwrap().curve, curve("curve"));
}

#[test]
fn shared_shapes_keep_sheet_identity_and_rings_in_shuffled_layouts() {
    let source = include_str!("../🧫️fixtures/🔣️shuffled-projection.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    document.stock.push(document.stock[0].clone());
    document.stock[1].id = "spare".into();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let contour = |name: &str| {
        let points = fixture[name].as_array().unwrap();
        Nest2dContour { start: point(&points[0]), segments: points[1..].iter().map(|value| Nest2dSegment::Line(Nest2dLineSegment { to: point(value) })).collect() }
    };
    document.parts[0].outline = contour("outline");
    document.parts[0].holes = vec![contour("hole")];
    let row_index = |row: &serde_json::Value, key: &str| row[key].as_u64().unwrap() as usize;
    let sheets: Vec<_> = fixture["sheets"].as_array().unwrap().iter().map(|row| Sheet {
        stock: row_index(row, "stock"),
        copy: row_index(row, "copy") as u32,
        offset: point(&row["offset"]),
        local: [0.0, 0.0, 100.0, 50.0],
    }).collect();
    document.placements = fixture["placements"].as_array().unwrap().iter().map(|row| Nest2dPlacement {
        part_id: document.parts[0].id.clone(),
        copy: row_index(row, "copy") as u32,
        stock_id: document.stock[row_index(row, "stock")].id.clone(),
        stock_copy: row_index(row, "sheet") as u32,
        pose: Nest2dPose { x: row["pose"][0].as_f64().unwrap(), y: row["pose"][1].as_f64().unwrap(), angle: row["pose"][2].as_f64().unwrap(), mirrored: row["mirrored"].as_bool().unwrap() },
        pinned: row["pinned"].as_bool().unwrap(),
    }).collect();
    let batched = shapes_in(&document, &sheets);
    let single: Vec<_> = document.placements.iter().filter_map(|row| shape_of(&document, row, sheet_of(&document, &sheets, row)?.offset)).collect();
    assert_eq!(batched, single);
    let expected = fixture["expectedBounds"].as_array().unwrap();
    assert_eq!(batched.len(), expected.len());
    for (shape, expected) in batched.iter().zip(expected) {
        assert_eq!(shape.holes.len(), 1);
        for (actual, edge) in bounds(&shape.outline).into_iter().zip(expected.as_array().unwrap()) {
            assert!((actual - edge.as_f64().unwrap()).abs() < 1e-9);
        }
    }
}


#[test]
fn stock_is_picked_only_inside_material() {
    let source = include_str!("../🧫️fixtures/🔣️stock-hit.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let contour = |name: &str| {
        let vertices = fixture[name].as_array().unwrap();
        Nest2dContour { start: point(&vertices[0]), segments: vertices[1..].iter().map(|value| Nest2dSegment::Line(Nest2dLineSegment { to: point(value) })).collect() }
    };
    document.stock[0].outline = Nest2dStockOutline::Contour(contour("outline"));
    document.stock[0].holes = vec![contour("hole")];
    let sheets = [Sheet { stock: 0, copy: 0, offset: [100.0, 30.0], local: [0.0, 0.0, 20.0, 20.0] }];
    for case in fixture["cases"].as_array().unwrap() {
        let local = point(&case["point"]);
        let world = [local[0] + sheets[0].offset[0], local[1] + sheets[0].offset[1]];
        assert_eq!(sheet_hit(&document, &sheets, world).is_some(), case["hit"].as_bool().unwrap());
        assert_eq!(sheet_at(&sheets, world), Some(&sheets[0]));
    }
    let projection = Projection { fit: Fit { scale: 1.0, offset: [0.0; 2] }, sheets: sheets.to_vec() };
    let shift = point(&fixture["copyOffset"]);
    let mut artwork = projection.clone();
    artwork.sheets.push(Sheet { copy: 1, offset: [sheets[0].offset[0] + shift[0], sheets[0].offset[1] + shift[1]], ..sheets[0].clone() });
    let painted: Vec<serde_json::Value> = serde_json::from_str(&layers(
        &document, &Marks { projection: Some(artwork.clone()), ..Default::default() }, semio_ui_locale::Locale::En,
    )).unwrap();
    let stock_id = &document.stock[0].id;
    for suffix in ["", ":hole:0"] {
        let paths = [0, 1].map(|copy| painted.iter().find(|row| row["id"] == format!("stock:{stock_id}:{copy}{suffix}")).unwrap());
        for (a, b) in paths[0]["segments"].as_array().unwrap().iter().zip(paths[1]["segments"].as_array().unwrap()) {
            if a["kind"] == "close" { assert_eq!(a, b); continue; }
            let a = point(&a["to"]);
            let b = point(&b["to"]);
            assert_eq!([b[0] - a[0], a[1] - b[1]], shift);
        }
    }
    document.parts[0].outline = contour("outline");
    document.parts[0].holes = vec![contour("hole")];
    let placement = Nest2dPlacement {
        part_id: document.parts[0].id.clone(), copy: 0, stock_id: stock_id.clone(), stock_copy: 1, pinned: false,
        pose: semio_framework_pack_json::from_json_str(&fixture["copyPose"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(),
    };
    let displayed = [placement];
    for case in fixture["cases"].as_array().unwrap() {
        let local = point(&case["point"]);
        let at = posed(&[local], &displayed[0].pose)[0];
        let [dx, dy] = artwork.sheets[1].offset;
        let picked = hit_placement(&document, &artwork.sheets, &displayed, [at[0] + dx, at[1] + dy]);
        assert_eq!(picked.is_some(), case["hit"].as_bool().unwrap(), "{case}");
    }
    let stock = format!("stock:{}", document.stock[0].id);
    for case in fixture["headingCases"].as_array().unwrap() {
        let local = point(&case["local"]);
        let world = [local[0] + sheets[0].offset[0], local[1] + sheets[0].offset[1]];
        assert_eq!(stock_heading_hit(&document, &projection, world).as_deref(), case["hit"].as_bool().unwrap().then_some(stock.as_str()));
    }

}


#[test]
fn preview_keeps_held_positions_and_filters_removed_inventory() {
    let source = include_str!("../🧫️fixtures/🔣️stock-hit.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    document.parts[0].quantity = 2;
    document.stock[0].quantity = 1;
    let mut held = document.placements[0].clone();
    held.copy = 0;
    held.stock_copy = 0;
    held.pose.x = 10.0;
    document.placements = vec![held.clone()];
    let preview: Vec<_> = fixture["previewCases"].as_array().unwrap().iter().map(|row| Nest2dPlacement {
        copy: row["copy"].as_u64().unwrap() as u32,
        stock_copy: row["stockCopy"].as_u64().unwrap() as u32,
        pose: Nest2dPose { x: row["x"].as_f64().unwrap(), ..held.pose.clone() },
        ..held.clone()
    }).collect();
    let displayed = with_preview(&document, &preview, &[held.key()].into());
    let positions: Vec<_> = displayed.placements.iter().map(|row| (row.copy, row.pose.x as i64)).collect();
    assert_eq!(serde_json::json!(positions), fixture["keptPoses"]);
    assert_eq!(project(&document, &preview).sheets.len(), 1);
}


#[test]
fn the_idle_report_counts_large_catalogues_without_expanding_copies() {
    let source = include_str!("../🧫️fixtures/🔣️stock-hit.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    document.parts.truncate(1);
    document.placements.clear();
    document.parts[0].quantity = fixture["largeInventory"]["quantity"].as_u64().unwrap() as u32;
    assert_eq!(figures(&document).unplaced, fixture["largeInventory"]["expectedUnplaced"].as_u64().unwrap() as usize);
}

#[test]
fn report_distinguishes_unplaced_elements_from_unprocessed_elements() {
    let source = include_str!("../🧫️fixtures/linear-report-frames.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let plan = semio_framework_pack_json::from_json_str(&fixture["plan"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for frame in fixture["frames"].as_array().unwrap() {
        let result = semio_framework_pack_json::from_json_str(&frame["result"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let actual: std::collections::BTreeMap<_, _> = tables::linear_report_rows(&plan, Some(&result), semio_ui_locale::Locale::En)
            .into_iter().map(|(key, cells)| (key, cells[1].clone())).collect();
        let expected: std::collections::BTreeMap<_, _> = serde_json::from_value(frame["expected"].clone()).unwrap();
        assert_eq!(actual, expected, "{}", frame["name"]);
    }
}

#[test]
fn projection_borrows_authored_geometry_until_an_admitted_copy_moves() {
    use std::borrow::Cow;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/preview-held-projection.json")).unwrap();
    let mut document = document();
    document.stock[0].quantity = fixture["stockQuantity"].as_u64().unwrap() as u32;
    let source = document.placements.iter().find(|row| row.key().to_string() == fixture["heldKey"].as_str().unwrap()).unwrap();
    let copy = fixture["extraCopy"].as_u64().unwrap() as u32;
    let moved = Nest2dPlacement { stock_copy: copy, ..source.clone() };
    let invalid = Nest2dPlacement { stock_copy: document.stock[0].quantity, ..source.clone() };
    let held = [source.key()].into();
    assert!(matches!(with_preview(&document, &[source.clone(), invalid], &Default::default()), Cow::Borrowed(_)));
    assert!(matches!(with_preview(&document, std::slice::from_ref(&moved), &held), Cow::Borrowed(_)));
    let view = with_preview(&document, &[moved], &Default::default());
    assert!(matches!(&view, Cow::Owned(_)));
    assert_eq!(view.placements.iter().find(|row| row.key() == source.key()).unwrap().stock_copy, copy);
    assert_ne!(source.stock_copy, copy);
}

#[test]
fn rotation_handle_follows_the_held_dragged_shape() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/drag-handle.json")).unwrap();
    let document = document();
    let key = Nest2dInstanceKey { part_id: fixture["part"].as_str().unwrap().into(), copy: fixture["copy"].as_u64().unwrap() as u32 };
    let delta = [fixture["delta"][0].as_f64().unwrap(), fixture["delta"][1].as_f64().unwrap()];
    let selected = [key].into();
    let marks = Marks { selected, handle: true, ..Marks::default() };
    let original: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    let moved = Marks { held: marks.selected.clone(), drag: Some(delta), ..marks };
    let dragged: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &moved, semio_ui_locale::Locale::En)).unwrap();
    let stem = |layers: &[serde_json::Value]| { let row = layers.iter().find(|row| row["id"] == "rotate-handle:stem").unwrap(); [row["segments"][0]["to"][0].as_f64().unwrap(), row["segments"][0]["to"][1].as_f64().unwrap()] };
    let (before, after) = (stem(&original), stem(&dragged));
    let scale = project(&document, &[]).fit.scale;
    assert!((after[0] - before[0] - delta[0] * scale).abs() < 0.002);
    assert!((after[1] - before[1] + delta[1] * scale).abs() < 0.002);
}

#[test]
fn stale_preview_cannot_show_a_reserved_copy_or_move_a_peer_pin() {
    let mut document = document();
    let mut stale = document.placements[0].clone();
    stale.pose.x += 50.0;
    document.placements[0].pinned = true;
    let displayed = preview_placements(&document, &[stale.clone()], &Default::default(), &Default::default());
    assert!(matches!(displayed, std::borrow::Cow::Borrowed(rows) if std::ptr::eq(rows, document.placements.as_slice())));
    let displayed = with_preview(&document, &[stale.clone()], &Default::default());
    assert_eq!(displayed.placements[0], document.placements[0]);
    let key = stale.key();
    document.placements.retain(|row| row.key() != key);
    document.waiting_reservations.push(key.clone());
    let displayed = with_preview(&document, &[stale.clone()], &Default::default());
    assert!(displayed.placements.iter().all(|row| row.key() != key));
    let held = [key.clone()].into();
    let rows = preview_placements(&document, &[stale.clone()], &Default::default(), &held);
    assert!(rows.iter().any(|row| row.key() == key && row.pinned));
    let displayed = with_preview_reserved(&document, &[stale.clone()], &Default::default(), &held);
    assert_eq!(rows.as_ref(), displayed.placements.as_slice());
    let hidden = Marks { preview: vec![stale.clone()], ..Marks::default() };
    assert!(!layers(&document, &hidden, semio_ui_locale::Locale::En).contains(&format!("preview:{key}")));
    let shown = Marks { held_reservations: [key.clone()].into(), ..hidden };
    assert!(layers(&document, &shown, semio_ui_locale::Locale::En).contains(&format!("preview:{key}")));
}

#[test]
fn linear_staging_is_bounded_pickable_and_keeps_held_reveals() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-staging.json")).unwrap();
    let value = |key| fixture[key].as_u64().unwrap() as u32;
    let elements = (0..value("copies")).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [2.0, 0.0], pinned_distance: (copy == value("pinned")).then_some(10.0) }).collect();
    let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [100.0, 0.0]], elements, gap: 0.0 };
    let id = interaction::linear_id("beam", value("selected"));
    let selected = [id.clone()].into();
    let mut result = Nest2dLinearResult::default();
    result.unplaced.push(Nest2dInstanceKey { part_id: "beam".into(), copy: value("unplaced") });
    let markers = staging::markers(&plan, Some(&result), &selected, None);
    assert_eq!(markers.len(), 17);
    let revealed = markers.iter().find(|row| row.id == id).unwrap();
    assert_eq!(staging::hit(&markers, revealed.center, 0.0), Some(id.clone()));
    assert!(markers.iter().any(|row| row.status == staging::Status::Unplaced));
    assert!(markers.iter().any(|row| row.status == staging::Status::Pinned));
    result.placements.push(Nest2dLinearPlacement { instance: Nest2dInstanceKey { part_id: "beam".into(), copy: value("selected") }, distance: 50.0, translation: [49.0, 0.0], angle: 0.0 });
    assert!(!staging::markers(&plan, Some(&result), &selected, None).iter().any(|row| row.id == id));
    assert!(staging::markers(&plan, Some(&result), &Default::default(), Some(&id)).iter().any(|row| row.id == id));
    let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan), ..Default::default() }, ..Default::default() };
    let marks = Marks { linear: Some(LinearPreview::Borrowed(&result)), selected_ids: selected, linear_staged: Some(id.clone()), linear_staged_origin: Some([10.0, -10.0]), drag: Some([5.0, 2.0]), ..Marks::default() };
    let layers: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(layers.iter().filter(|row| row["id"] == id).count(), 1);
}


#[test]
fn translated_curve_renders_old_and_reissued_frames_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-target-frame.json")).unwrap();
    let point = |v: &serde_json::Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
    let rows = fixture["elements"].as_array().unwrap();
    let elements = rows.iter().map(|row| Nest2dLinearElement {
        part_id: row["part"].as_str().unwrap().into(), copy: row["copy"].as_u64().unwrap() as u32,
        start: point(&row["start"]), end: point(&row["end"]), pinned_distance: row["pin"].as_f64(),
    }).collect();
    let plan = Nest2dLinearSnapshot { priority: Default::default(), curve: fixture["curve"].as_array().unwrap().iter().map(point).collect(), elements, gap: 0.0 };
    let document = Nest2dSnapshot { rules: Nest2dRules { linear: Some(plan.clone()), ..Default::default() }, ..Default::default() };
    let mut draft = plan.clone();
    let delta = point(&fixture["delta"]);
    for position in &mut draft.curve { position[0] += delta[0]; position[1] += delta[1]; }
    let frame = |translation: &str| Nest2dLinearResult {
        placements: rows.iter().map(|row| Nest2dLinearPlacement {
            instance: Nest2dInstanceKey { part_id: row["part"].as_str().unwrap().into(), copy: row["copy"].as_u64().unwrap() as u32 },
            distance: row["distance"].as_f64().unwrap(), angle: row["angle"].as_f64().unwrap(), translation: point(&row[translation]),
        }).collect(), unplaced: Vec::new(),
    };
    let old = frame("oldTranslation");
    let reissued = frame("newTranslation");
    let projection = project(&document, &[]);
    for frame in [&old, &reissued] {
        let marks = Marks { linear: Some(LinearPreview::Borrowed(frame)), linear_plan: Some(&draft), projection: Some(projection.clone()), ..Marks::default() };
        let rendered: Vec<serde_json::Value> = serde_json::from_str(&layers(&document, &marks, semio_ui_locale::Locale::En)).unwrap();
        for row in rows {
            let id = format!("linear:copy:{}#{}", row["part"].as_str().unwrap(), row["copy"].as_u64().unwrap());
            let layer = rendered.iter().find(|layer| layer["id"] == id).unwrap();
            for (segment, expected) in layer["segments"].as_array().unwrap().iter().zip(row["expected"].as_array().unwrap()) {
                let expected = projection.fit.canvas(point(expected));
                let actual = point(&segment["to"]);
                assert!((actual[0] - expected[0]).abs() <= 0.001 && (actual[1] - expected[1]).abs() <= 0.001, "{id}: {actual:?} != {expected:?}");
            }
            assert_eq!(layer["segments"].as_array().unwrap().len(), 2);
        }
    }
}
