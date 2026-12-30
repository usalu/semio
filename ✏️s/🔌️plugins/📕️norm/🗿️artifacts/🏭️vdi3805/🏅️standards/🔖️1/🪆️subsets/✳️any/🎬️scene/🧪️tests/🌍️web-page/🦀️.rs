//! 🌍️ What a visitor of the web page sees: the three edits of the check list with their rows before and after, the parts of the 3D view that must and must not change, and the size of the largest drawing.

use super::*;
use model::sync_typed_attributes_into_records;
use scene::{canonical_json, Geometry, SolidShape, StyleState};
use std::collections::BTreeMap;

const VALVE: &str = "VLV-50-001";
const ACTUATOR: &str = "ACT-01";
const BODY: &str = "geom-valve-50";

type Edit = (&'static str, fn(&mut Vdi3805Snapshot));

/// ✏️ The edits of the check list in the example the page opens; an edit of an attribute rewrites record 210 with it, as the editor does.
const EDITS: [Edit; 3] = [
    ("authorityMin = 0.8", |document| valve(document, |attributes| attributes.authority_min = 0.8)),
    ("kvsM3S = 0.00175", |document| valve(document, |attributes| attributes.kvs_m3_s = 0.00175)),
    ("bbox.maxX = 0.3", |document| document.geometry.get_mut(BODY).expect("the body").bbox.max_x = 0.3),
];

fn valve(document: &mut Vdi3805Snapshot, change: fn(&mut model::ValveHeatingAttributes)) {
    let product = &mut document.catalog.products[0];
    let model::SheetAttributes::ValveHeating(attributes) = &mut product.configuration.attributes else { panic!("a valve") };
    change(attributes);
    sync_typed_attributes_into_records(product);
}

fn edited(edit: usize) -> Vdi3805Snapshot {
    let mut document = Vdi3805Snapshot::default();
    EDITS[edit].1(&mut document);
    document
}

fn drawn(document: &Vdi3805Snapshot) -> StructuralScene {
    live_scene_of(document, &inferences::evaluate(document))
}

fn part<'a>(scene: &'a StructuralScene, id: &str) -> &'a scene::SceneEntity {
    scene.entities.iter().find(|entity| entity.entity.id == id).unwrap_or_else(|| panic!("{id} is drawn"))
}

/// 📏️ The place along the row, the width and whether the part is drawn in the failing style.
fn seen(scene: &StructuralScene, id: &str) -> (f64, f64, bool) {
    let drawn = part(scene, id);
    let Geometry::Solid(solid) = &drawn.geometry else { panic!("{id} is a solid") };
    let SolidShape::Box { frame, size } = &solid.shape else { panic!("{id} is a box") };
    let rounded = |value: f64| (value * 1e6).round() / 1e6;
    (rounded(frame.origin.x - size.x / 2.0), rounded(size.x), drawn.appearance.style == StyleState::Error)
}

fn outcomes(document: &Vdi3805Snapshot) -> BTreeMap<String, (String, f64)> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🔮️oracles/🚦️check-outcome/🐍️.py");
    let output = norm::python_oracle::run_ok(script, &[], Some(canonical_json(document).as_bytes()));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report of the oracle");
    report["checks"].as_array().expect("rows").iter().map(|row| (row["id"].as_str().expect("id").to_owned(), (row["status"].as_str().expect("status").to_owned(), row["utilization"].as_f64().unwrap_or(0.0)))).collect()
}

/// 📋️ Every row an edit changes, with its titles, value and limit, utilisation and status before and after; the independent oracle gives the same status and utilisation for every row it knows.
#[test]
fn the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees() {
    let rows = |document: &Vdi3805Snapshot| inferences::evaluate(document).checks.into_iter().map(|check| (check.id.clone(), check)).collect::<BTreeMap<_, _>>();
    let shown = |check: Option<&norm::CheckResult>| check.map_or("-".to_owned(), |check| format!("{:.6}/{:.6} {:.4} {:?}", check.computed.value, check.limit.value, check.utilization, check.status));
    let before = rows(&Vdi3805Snapshot::default());
    let mut lines = vec!["edit\trow\ttitle_en\ttitle_de\tbefore\tafter".to_owned()];
    let (mut compared, mut faults) = (0, Vec::new());
    let edits = std::iter::once(("", Vdi3805Snapshot::default())).chain((0..EDITS.len()).map(|edit| (EDITS[edit].0, edited(edit))));
    for (edit, document) in edits {
        let after = rows(&document);
        for (id, (status, utilization)) in outcomes(&document) {
            let Some(row) = after.get(&id) else { continue };
            compared += 1;
            let own = format!("{:?}", row.status).to_lowercase();
            if own != status.replace(['_', '-'], "").to_lowercase() || (row.utilization - utilization).abs() > 1e-9 * utilization.abs().max(1.0) {
                faults.push(format!("{edit} {id}: {own} {} against {status} {utilization}", row.utilization));
            }
        }
        for id in before.keys().chain(after.keys()).collect::<std::collections::BTreeSet<_>>() {
            let (was, is) = (before.get(id), after.get(id));
            if shown(was) != shown(is) {
                let title = &is.or(was).expect("a row").title;
                lines.push([edit, id.as_str(), &title.en, &title.de, &shown(was), &shown(is)].join("\t"));
            }
        }
    }
    assert!(compared >= 20 && faults.is_empty(), "{compared} compared {faults:#?}");
    let found = lines.join("\n") + "\n";
    assert!(found == include_str!("🧫️fixtures/🌍️web-edits.tsv"), "the listed rows are not the calculated ones:\n{found}");
}

/// 🎚️ A minimum authority above the maximum turns the valve to the failing style; nothing moves and the other parts stay as they are.
#[test]
fn a_reversed_authority_colours_the_valve_and_moves_nothing() {
    let (before, after) = (drawn(&Vdi3805Snapshot::default()), drawn(&edited(0)));
    assert_eq!((seen(&before, VALVE), seen(&after, VALVE)), ((0.0, 0.15, false), (0.0, 0.15, true)));
    for id in [ACTUATOR, BODY] {
        assert_eq!(canonical_json(part(&before, id)), canonical_json(part(&after, id)), "{id}");
    }
}

/// 💧️ A larger kvs keeps every body and colour; the pressure drop curve ends at 1.2 times the new kvs.
#[test]
fn a_larger_kvs_changes_the_diagram_and_no_body() {
    let (old, new) = (Vdi3805Snapshot::default(), edited(1));
    let (before, after) = (drawn(&old), drawn(&new));
    for id in [VALVE, ACTUATOR, BODY] {
        assert_eq!(seen(&before, id), seen(&after, id), "{id}");
    }
    assert_ne!(part(&before, VALVE).accessible_detail, part(&after, VALVE).accessible_detail);
    let end = |document: &Vdi3805Snapshot| {
        let all = diagrams(document, &inferences::evaluate(document), Some(VALVE));
        let drop = all.iter().find(|diagram| diagram.id == format!("drop:{VALVE}")).expect("the pressure drop");
        *drop.table_twin.columns[0].values.last().expect("a point")
    };
    assert!((end(&old) - 5.4).abs() < 1e-9 && (end(&new) - 7.56).abs() < 1e-9);
}

/// 📐️ A wider body widens the valve with its geometry and pushes the actuator along the row.
#[test]
fn a_wider_body_widens_the_valve_and_moves_the_actuator() {
    let (before, after) = (drawn(&Vdi3805Snapshot::default()), drawn(&edited(2)));
    let all = |scene: &StructuralScene| [VALVE, BODY, ACTUATOR].map(|id| seen(scene, id));
    assert_eq!(all(&before), [(0.0, 0.15, false), (0.0, 0.15, false), (0.55, 0.15, false)]);
    assert_eq!(all(&after), [(0.0, 0.3, false), (0.0, 0.3, false), (0.7, 0.15, false)]);
}

fn vertices_of(scene: &StructuralScene) -> usize {
    use scene::tessellation::{Lod, Tessellate, Tolerance};
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

/// 🏗️ The largest catalogue the scene and the diagrams can meet: more pumps, geometries, connections and curve points than are drawn, each of the largest size.
fn heaviest() -> Vdi3805Snapshot {
    let mut document = model::conforming_pump_dataset();
    let row = document.catalog.products[0].clone();
    let key = document.curves.keys().next().expect("a curve").clone();
    document.curves.get_mut(&key).expect("a curve").points = (0..diagrams::MOST_POINTS + 1).map(|index| model::CurvePoint { x: index as f64, y: 1.0 }).collect();
    document.catalog.products = (0..layout::MOST_DRAWN + 1)
        .map(|index| {
            let mut row = row.clone();
            (row.id, row.configuration.geometry_ref) = (format!("P{index}"), None);
            if let model::SheetAttributes::PumpHeating(attributes) = &mut row.configuration.attributes {
                attributes.dn_discharge = 60_000;
            }
            row
        })
        .collect();
    let mut body = Vdi3805Snapshot::default().geometry.get(BODY).expect("the body").clone();
    let connection = body.connections[0].clone();
    body.bbox.max_x = 1e6;
    body.connections = (0..products::MOST_PORTS + 1).map(|index| model::ConnectionPoint { id: format!("c{index}"), ..connection.clone() }).collect();
    for index in 0..layout::MOST_DRAWN + 1 {
        document.geometry.cold_insert(format!("g{index}"), model::ParametricGeometry { id: format!("g{index}"), ..body.clone() });
    }
    document
}

/// 🧊️ What a browser tab holds: the vertices of the new document and of the largest shipped dataset, then the vertices, labels and MiB of text of the scene and of the diagrams of the largest drawing.
#[test]
fn every_shipped_and_extreme_document_stays_below_the_drawing_budget() {
    let shipped = [2, 3, 4, 5, 6, 7, 8, 16, 19, 22, 53, 60].into_iter().flat_map(|sheet| [model::conforming_blatt_dataset(sheet), model::nonconforming_blatt_dataset(sheet)]);
    let most = shipped.map(|document| vertices_of(&drawn(&document))).max();
    let document = heaviest();
    let report = CheckReport::default();
    let scene = live_scene_of(&document, &report);
    let labels = scene.annotations.len();
    let text = [canonical_json(&scene).len(), diagrams(&document, &report, None).iter().map(|diagram| canonical_json(diagram).len()).sum()];
    let found = (vertices_of(&drawn(&Vdi3805Snapshot::default())), most, vertices_of(&scene), labels, text.map(|bytes| bytes >> 20));
    assert_eq!(found, (96, Some(186), 77_000, 26_500, [7, 17]));
}
