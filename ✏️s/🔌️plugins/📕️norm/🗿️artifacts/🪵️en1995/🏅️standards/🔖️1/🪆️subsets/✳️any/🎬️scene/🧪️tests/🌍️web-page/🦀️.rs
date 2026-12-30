//! 🌍️ What a visitor of the web page sees: the three edits of the check list with their rows before and after, the parts of the 3D view that must and must not change, and the size of the largest drawing.

use super::unit::report_of;
use super::*;
use scene::{Geometry, Pattern, SolidShape, StyleState};

const BEAM: &str = "beam-B1";
const JOINT: &str = "conn-C1";

type Edit = (&'static str, fn(&mut En1995Snapshot));

/// ✏️ The edits of the check list in the example the page opens.
const EDITS: [Edit; 3] = [
    ("members[id=beam-B1].spanM = 10", |d| d.members[0].span_m = 10.0),
    ("connections[id=conn-C1].number = 4", |d| d.connections[0].number = 4),
    ("members[id=beam-B1].fireDurationS = 5400", |d| d.members[0].fire_duration_s = 5400.0),
];

fn opened() -> En1995Snapshot {
    En1995Snapshot::compliant_building_beam()
}

fn edited(edit: usize) -> En1995Snapshot {
    let mut document = opened();
    EDITS[edit].1(&mut document);
    document
}

fn drawn(document: &En1995Snapshot) -> StructuralScene {
    live_scene_of(document, &report_of(document))
}

fn part<'a>(scene: &'a StructuralScene, id: &str) -> &'a scene::SceneEntity {
    scene.entities.iter().find(|entity| entity.entity.id == id).unwrap_or_else(|| panic!("{id} is drawn"))
}

/// 🧩️ Everything drawn for the document row `owner`, as text to compare.
fn parts_of(scene: &StructuralScene, owner: &str) -> Vec<String> {
    scene.entities.iter().filter(|entity| scene::projection_kit::base_id(&entity.entity.id) == owner).map(scene::canonical_json).collect()
}

fn parts_with(scene: &StructuralScene, start: &str) -> usize {
    scene.entities.iter().filter(|entity| entity.entity.id.starts_with(start)).count()
}

/// 📋️ The rows of the opened example and, per edit, every row that changes, with its titles, the utilisation before and after and the status after.
#[test]
fn the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees() {
    let rows = |document: &En1995Snapshot| report_of(document).checks.into_iter().map(|check| (check.id.clone(), check)).collect::<BTreeMap<_, _>>();
    let number = |check: Option<&norm::CheckResult>| check.map_or("-".to_owned(), |check| format!("{:.4}", check.utilization));
    let status = |check: Option<&norm::CheckResult>| check.map_or("-".to_owned(), |check| format!("{:?}", check.status));
    let before = rows(&opened());
    let mut lines = vec!["edit\trow\ttitle_en\ttitle_de\tbefore\tafter\tstatus_before\tstatus_after".to_owned()];
    let mut documents = vec![("", opened())];
    documents.extend((0..EDITS.len()).map(|edit| (EDITS[edit].0, edited(edit))));
    for (edit, document) in &documents {
        let after = rows(document);
        let oracle = oracle_rows(document);
        let ids: std::collections::BTreeSet<&String> = before.keys().chain(after.keys()).collect();
        for id in ids {
            let (was, is) = (before.get(id), after.get(id));
            if let Some(is) = is.filter(|check| check.rated_utilisation().is_some()) {
                let own = oracle.get(id).unwrap_or_else(|| panic!("{edit}: the oracle has no row {id}"));
                assert!((own - is.utilization).abs() <= 1e-6 * own.abs().max(1.0), "{edit} {id}: {} against {own}", is.utilization);
            }
            if edit.is_empty() || number(was) != number(is) || status(was) != status(is) {
                let title = &is.or(was).expect("a row").title;
                lines.push([edit, id.as_str(), &title.en, &title.de, &number(was), &number(is), &status(was), &status(is)].join("\t"));
            }
        }
    }
    let found = lines.join("\n") + "\n";
    assert!(found == include_str!("🧫️fixtures/🌍️web-edits.tsv"), "the listed rows are not the calculated ones:\n{found}");
}

fn oracle_rows(document: &En1995Snapshot) -> BTreeMap<String, f64> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🔮️oracles/🚦️check-outcome/🐍️.py");
    let input = serde_json::to_vec(document).expect("JSON");
    let output = norm::python_oracle::run_ok(script, &[], Some(&input));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report of the oracle");
    report["checks"].as_array().expect("rows").iter().map(|row| (row["id"].as_str().expect("id").to_owned(), row["utilization"].as_f64().expect("a number"))).collect()
}

/// 📏️ A beam of twice the span is drawn twice as long, in the failing style and with twice the restraints; the connection and the design case stay as they are.
#[test]
fn a_longer_span_changes_the_beam_and_nothing_else() {
    let (before, after) = (drawn(&opened()), drawn(&edited(0)));
    let length = |scene: &StructuralScene| match &part(scene, BEAM).geometry {
        Geometry::Member(scene::MemberGeometry { axis: scene::Path3::Polyline(axis), .. }) => axis.points[1].x - axis.points[0].x,
        other => panic!("{other:?}"),
    };
    assert!((length(&before) - 5.0).abs() < 1e-9 && (length(&after) - 10.0).abs() < 1e-9);
    assert_eq!((parts_with(&before, "beam-B1:restraint-"), parts_with(&after, "beam-B1:restraint-")), (3, 6));
    assert_eq!((failing(&before, BEAM), failing(&after, BEAM)), (false, true));
    assert!(["conn-C1", "case-kser"].iter().all(|owner| !parts_of(&before, owner).is_empty() && parts_of(&before, owner) == parts_of(&after, owner)));
}

fn failing(scene: &StructuralScene, id: &str) -> bool {
    part(scene, id).appearance.style == StyleState::Error
}

fn fasteners(scene: &StructuralScene) -> u32 {
    match &part(scene, "conn-C1:fasteners").geometry {
        Geometry::Fastener(fastener) => match &fastener.pattern {
            Some(Pattern::Grid { nx, ny, .. }) => nx * ny,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// 🔩️ Half the bolts leave four of eight in the picture, a shorter joint and the failing style; the beam and the design case stay as they are.
#[test]
fn fewer_bolts_change_the_connection_and_nothing_else() {
    let (before, after) = (drawn(&opened()), drawn(&edited(1)));
    let length = |scene: &StructuralScene| match &part(scene, "conn-C1:layer-0").geometry {
        Geometry::Solid(solid) => match &solid.shape {
            SolidShape::Box { size, .. } => size.x,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    assert_eq!((fasteners(&before), fasteners(&after)), (8, 4));
    assert!((length(&before) - 0.462).abs() < 1e-9 && (length(&after) - 0.282).abs() < 1e-9);
    assert_eq!((failing(&before, "conn-C1:fasteners"), failing(&after, "conn-C1:fasteners")), (false, true));
    assert_eq!(parts_of(&before, BEAM), parts_of(&after, BEAM));
}

/// 🔥️ Ninety minutes of fire shrink the drawn section to 60 × 260 mm inside a char layer and add the fire track; the connection stays as it is.
#[test]
fn a_fire_duration_shrinks_the_section_and_adds_the_char_layer() {
    let (before, after) = (drawn(&opened()), drawn(&edited(2)));
    let area = |scene: &StructuralScene| match &part(scene, BEAM).geometry {
        Geometry::Member(member) => member.section.area().expect("area"),
        other => panic!("{other:?}"),
    };
    assert!((area(&before) - 0.08).abs() < 1e-9 && (area(&after) - 0.06 * 0.26).abs() < 1e-9, "{} {}", area(&before), area(&after));
    assert_eq!((parts_with(&before, "beam-B1:char"), parts_with(&after, "beam-B1:char")), (0, 9));
    assert!(before.tracks.iter().all(|track| track.id != "fire") && after.tracks.iter().any(|track| track.id == "fire"));
    assert_eq!((failing(&before, BEAM), failing(&after, BEAM)), (false, true));
    assert_eq!(parts_of(&before, JOINT), parts_of(&after, JOINT));
}

/// 📐️ The fastener window and the 3D view draw the same connection: the same number of fasteners at the same a₂, also where the number does not fill the rows, and none where none is entered.
#[test]
fn the_plan_of_the_fasteners_and_the_3d_view_show_the_same_connection() {
    for (number, rows, shown) in [(8, 2, 8), (9, 2, 8), (7, 3, 6), (1, 1, 1), (0, 2, 0)] {
        let mut document = opened();
        (document.connections[0].number, document.connections[0].rows) = (number, rows);
        let (points, _, a2, _, _) = handcrafted::fastener_points(&document, &document.connections[0]);
        assert_eq!(points.len(), shown, "{number} in {rows}");
        let scene = drawn(&document);
        if number > 0 {
            assert_eq!(fasteners(&scene) as usize, shown, "{number} in {rows}");
            assert!((a2 - facts::grid(&document.connections[0]).a2 * 1e3).abs() < 1e-9);
        }
        let plan = handcrafted::fastener_plan(&document, &document.connections[0]).description;
        assert_eq!(number as usize != shown, plan.en.contains("do not fill the rows") && plan.de.contains("füllen die Reihen nicht"), "{plan:?}");
    }
}

/// 🔥️ The charred section stands in the middle of the original one: the same char depth on all four sides, like the check and the 3D view.
#[test]
fn the_charred_section_is_drawn_with_the_same_depth_on_every_side() {
    let document = edited(2);
    let drawing = handcrafted::char_section(&document, &document.members[0]).expect("a class of the catalogue");
    let ring = drawing.series.iter().find_map(|series| if let scene::Series::Polygon { id, ring, .. } = series { (id == "residual").then_some(ring) } else { None }).expect("the residual section");
    let corners: Vec<(i64, i64)> = ring.iter().map(|point| (point.x.round() as i64, point.y.round() as i64)).collect();
    assert_eq!(corners, [(70, 70), (130, 70), (130, 330), (70, 330)]);
}

/// 🧮️ The vertices of a scene; `known` keeps those of a geometry already meshed, so a sweep only meshes what an edit changes.
fn vertices_of(scene: &StructuralScene, known: &mut BTreeMap<String, usize>) -> usize {
    use scene::tessellation::{Lod, Tessellate, Tolerance};
    scene.entities.iter().map(|entity| *known.entry(scene::canonical_json(&entity.geometry)).or_insert_with(|| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len())).sum()
}

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 🧊️ What a browser tab holds: no number of the showcase, made ten thousand times larger or smaller, draws more than the budget; the largest is a connection of 80,000 bolts, of which 2,000 are drawn, with 85,573 vertices.
#[test]
fn every_shipped_and_extreme_document_stays_below_the_vertex_budget() {
    const VERTICES: usize = 90_000;
    let showcase = En1995Snapshot::full_showcase();
    let report = report_of(&showcase);
    let mut known = BTreeMap::new();
    let mut size = |document: &En1995Snapshot| {
        let scene = project(&SceneInput { document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 } });
        (vertices_of(&scene, &mut known), scene.entities.len())
    };
    let tree = serde_json::to_value(&showcase).expect("JSON");
    let mut leaves = Vec::new();
    numbers("", &tree, &mut leaves);
    let mut sizes = vec![("new".to_owned(), size(&opened())), ("fire".to_owned(), size(&edited(2))), ("showcase".to_owned(), size(&showcase))];
    for (at, value) in leaves {
        for factor in [1e4, 1e-4] {
            let changed = |number: serde_json::Value| {
                let mut tree = tree.clone();
                *tree.pointer_mut(&at).expect("the number") = number;
                serde_json::from_value::<En1995Snapshot>(tree).ok()
            };
            let Some(document) = changed(serde_json::json!(value * factor)).or_else(|| changed(serde_json::json!((value * factor).round() as u64))) else { continue };
            sizes.push((format!("{at} = {}", value * factor), size(&document)));
        }
    }
    sizes.sort_by_key(|(_, size)| std::cmp::Reverse(size.0));
    assert!(sizes.len() > 400, "{} documents", sizes.len());
    assert!(sizes[0].1 .0 <= VERTICES, "{:#?} {:?}", &sizes[..12], sizes.iter().filter(|(name, _)| !name.starts_with('/')).collect::<Vec<_>>());
}
