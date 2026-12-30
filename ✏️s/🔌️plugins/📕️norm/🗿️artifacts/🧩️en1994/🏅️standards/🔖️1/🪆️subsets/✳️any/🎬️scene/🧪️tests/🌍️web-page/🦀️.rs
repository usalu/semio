//! 🌍️ What a visitor of the web page sees: the three edits of the check list with their rows before and after, the parts of the 3D view that must and must not change, the names on the drawings and the size of the largest one.

use super::unit::report_of;
use super::*;
use scene::tessellation::{Tessellate, Tolerance};
use scene::{canonical_json, StyleState};
use semio_s_artifact_norm_en1994_examples::{composite_bridge_girder, composite_floor_beam, composite_floor_beam_failing};
use std::collections::BTreeSet;

const OWNERS: [&str; 4] = ["beam-B1", "col-C1", "slab-S1", "case-frequency"];

type Edit = (&'static str, fn(&mut En1994Snapshot));

/// ✏️ The edits of the check list in the example the page opens.
const EDITS: [Edit; 3] = [
    ("beams[id=beam-B1].spanM = 11", |d| d.beams[0].span_m = 11.0),
    ("insulationThicknessM = 0.01", |d| d.insulation_thickness_m = 0.01),
    ("slabs[id=slab-S1].spanM = 5", |d| d.slabs[0].span_m = 5.0),
];

fn decoded(text: &str) -> En1994Snapshot {
    semio_s_artifact_norm_en1994_io::text::snapshot::decode_en1994_dsl(text).expect("a committed example decodes")
}

fn opened() -> En1994Snapshot {
    decoded(composite_floor_beam::PRIMARY_TEXT)
}

fn edited(edit: usize) -> En1994Snapshot {
    let mut document = opened();
    EDITS[edit].1(&mut document);
    document
}

fn drawn(document: &En1994Snapshot) -> StructuralScene {
    live_scene_of(document, &report_of(document))
}

fn part<'a>(scene: &'a StructuralScene, id: &str) -> &'a scene::SceneEntity {
    scene.entities.iter().find(|entity| entity.entity.id == id).unwrap_or_else(|| panic!("{id} is drawn"))
}

fn failing(scene: &StructuralScene, id: &str) -> bool {
    part(scene, id).appearance.style == StyleState::Error
}

/// 🧩️ Everything drawn for the document row `owner`, as text to compare.
fn parts_of(scene: &StructuralScene, owner: &str) -> Vec<String> {
    scene.entities.iter().filter(|entity| projection_kit::base_id(&entity.entity.id) == owner).map(canonical_json).collect()
}

/// 🚦️ The document rows whose drawing is another one after an edit.
fn redrawn(before: &StructuralScene, after: &StructuralScene) -> Vec<&'static str> {
    OWNERS.into_iter().filter(|owner| parts_of(before, owner) != parts_of(after, owner)).collect()
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

/// 📏️ The steel section or the slab of `row` along the beam axis x, in metres to the millimetre.
fn span_of(scene: &StructuralScene, row: &str) -> f64 {
    let xs: Vec<f64> = part(scene, row).geometry.mesh(Tolerance::default(), Lod::Lod2).positions.iter().map(|point| f64::from(point[0])).collect();
    let (low, high) = xs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), x| (low.min(*x), high.max(*x)));
    ((high - low) * 1e3).round() / 1e3
}

/// 📋️ The rows of the opened example and, per edit, every row that changes, with its titles, the utilisation before and after and the status; the Python oracle gives the same utilisations.
#[test]
fn the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees() {
    let rows = |document: &En1994Snapshot| report_of(document).checks.into_iter().map(|check| (check.id.clone(), check)).collect::<BTreeMap<_, _>>();
    let number = |check: Option<&norm::CheckResult>| check.map_or("-".to_owned(), |check| format!("{:.4}", check.utilization));
    let status = |check: Option<&norm::CheckResult>| check.map_or("-".to_owned(), |check| format!("{:?}", check.status));
    let before = rows(&opened());
    let mut lines = vec!["edit\trow\ttitle_en\ttitle_de\tbefore\tafter\tstatus_before\tstatus_after".to_owned()];
    let mut only_here = BTreeSet::new();
    let mut documents = vec![("", opened())];
    documents.extend((0..EDITS.len()).map(|edit| (EDITS[edit].0, edited(edit))));
    for (edit, document) in &documents {
        let (after, oracle) = (rows(document), oracle_rows(document));
        for id in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
            let (was, is) = (before.get(id), after.get(id));
            if let Some(is) = is.filter(|check| check.rated_utilisation().is_some()) {
                match oracle.get(id) {
                    Some(own) => assert!((own - is.utilization).abs() <= 1e-3 * own.abs().max(1.0), "{edit} {id}: {} against {own}", is.utilization),
                    None => {
                        only_here.insert(id.clone());
                    }
                }
            }
            if edit.is_empty() || number(was) != number(is) || status(was) != status(is) {
                let title = &is.or(was).expect("a row").title;
                lines.push([edit, id.as_str(), &title.en, &title.de, &number(was), &number(is), &status(was), &status(is)].join("\t"));
            }
        }
    }
    let found = lines.join("\n") + "\n";
    assert!(found == include_str!("🧫️fixtures/🌍️web-edits.tsv"), "the listed rows are not the calculated ones:\n{found}");
    assert_eq!(only_here.iter().map(String::as_str).collect::<Vec<_>>(), WITHOUT_ORACLE, "rows the oracle does not calculate");
}

/// 🔮️ Rated rows of the example that the document oracle does not calculate.
const WITHOUT_ORACLE: &[&str] = &[
    "en1994.1-2.4.2.insulation.beam-B1",
    "en1994.1-2.4.3.mfi.beam-B1",
    "en1994.1-2.4.3.theta.beam-B1",
    "en1994.3.materials.beam-B1",
    "en1994.6.2.1.3.linear.beam-B1",
    "en1994.6.2.1.4.mkappa.beam-B1",
    "en1994.6.7.1.scope.col-C1",
    "en1994.7.4.crack.beam-B1",
    "en1994.c94-09.frequency.case-frequency",
];

fn oracle_rows(document: &En1994Snapshot) -> BTreeMap<String, f64> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../🔮️oracles/🚦️check-outcome/🐍️.py");
    let input = serde_json::to_vec(document).expect("JSON");
    let output = norm::python_oracle::run_ok(script, &[], Some(&input));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report of the oracle");
    report["checks"].as_array().expect("rows").iter().map(|row| (row["id"].as_str().expect("id").to_owned(), row["utilization"].as_f64().expect("a number"))).collect()
}

/// 📏️ A longer span draws a longer beam in the failing style; the studs, the column, the slab and the design case stay as they are.
#[test]
fn a_longer_span_changes_the_beam_and_nothing_else() {
    let (before, after) = (drawn(&opened()), drawn(&edited(0)));
    assert_eq!((span_of(&before, "beam-B1"), span_of(&after, "beam-B1")), (8.0, 11.0));
    assert_eq!((failing(&before, "beam-B1"), failing(&after, "beam-B1")), (false, true));
    assert_eq!(redrawn(&before, &after), ["beam-B1"]);
    let studs = |scene: &StructuralScene| scene.entities.iter().filter(|entity| entity.entity.id.starts_with("beam-B1:stud-")).map(|entity| canonical_json(&entity.geometry)).collect::<Vec<_>>();
    assert!(!studs(&before).is_empty() && studs(&before) == studs(&after));
}

/// 🔥️ A thinner board leaves every shape alone: only the beam turns to the failing style and its fire fields get hotter.
#[test]
fn a_thinner_board_colours_the_beam_and_moves_nothing() {
    let (before, after) = (drawn(&opened()), drawn(&edited(1)));
    let shapes = |scene: &StructuralScene| scene.entities.iter().map(|entity| (entity.entity.id.clone(), canonical_json(&entity.geometry))).collect::<Vec<_>>();
    assert_eq!(shapes(&before), shapes(&after));
    assert_eq!((failing(&before, "beam-B1"), failing(&after, "beam-B1")), (false, true));
    assert_eq!(redrawn(&before, &after), ["beam-B1"]);
}

/// 🧱️ A longer slab strip is drawn longer in the failing style; the beam, the column and the design case stay as they are.
#[test]
fn a_longer_slab_changes_the_slab_and_nothing_else() {
    let (before, after) = (drawn(&opened()), drawn(&edited(2)));
    assert_eq!((span_of(&before, "slab-S1"), span_of(&after, "slab-S1")), (3.0, 5.0));
    assert_eq!((failing(&before, "slab-S1"), failing(&after, "slab-S1")), (false, true));
    assert_eq!(redrawn(&before, &after), ["slab-S1"]);
}

/// 🏷️ No name, label or title of the opened example shows the id of a member; the design case is named by the shared case forms.
#[test]
fn no_drawing_shows_the_id_of_a_member() {
    let document = opened();
    let report = report_of(&document);
    let scene = live_scene_of(&document, &report);
    let labels = scene.annotations.iter().filter_map(|note| if let scene::Annotation::Label { text, .. } = note { Some((text.en.clone(), text.de.clone())) } else { None });
    let titles = diagrams(&document, &report, None).into_iter().map(|diagram| (diagram.title.en, diagram.title.de));
    let names = scene.entities.iter().map(|entity| (entity.accessible_name.en.clone(), entity.accessible_name.de.clone()));
    let subjects = report.checks.iter().map(|check| (check.subject.label.en.clone(), check.subject.label.de.clone()));
    let grips = handles(&document, &[], &entities_of(&document)).into_iter().map(|handle| (handle.accessible_name.en, handle.accessible_name.de));
    let texts: Vec<(String, String)> = labels.chain(grips).chain(titles).chain(names).chain(subjects).collect();
    let shown: Vec<_> = texts.iter().filter(|(en, de)| ["beam-", "col-C", "slab-"].iter().any(|id| en.contains(id) || de.contains(id))).collect();
    assert!(shown.is_empty(), "{shown:#?}");
    assert!(texts.contains(&("Beam B1, HEB300".to_owned(), "Träger B1, HEB300".to_owned())));
}

/// 📦️ The largest drawing that ships, and documents with extreme entries: neither a length, a spacing nor a number of studs or lanes lets a drawing grow beyond its limit, and a drawing that leaves studs out says so.
#[test]
fn the_largest_drawings_keep_their_size() {
    let shipped = [("floor", opened()), ("failing", decoded(composite_floor_beam_failing::PRIMARY_TEXT)), ("bridge", decoded(composite_bridge_girder::PRIMARY_TEXT)), ("showcase", En1994Snapshot::full_showcase())];
    let sizes = shipped.map(|(name, document)| (name, vertices_of(&drawn(&document))));
    assert_eq!(sizes, [("floor", 56_077), ("failing", 47_330), ("bridge", 61_811), ("showcase", 376_449)]);
    let mut extreme = opened();
    extreme.studs = model::Stud::typical_row("beam-B1", 500.0, 0.15, 5_000);
    let beam = &mut extreme.beams[0];
    beam.support = model::SupportCondition::Continuous2Span;
    (beam.span_m, beam.spacing_m, beam.bar_spacing_m, beam.bridge_lanes) = (1e3, 1e6, 1e-4, u32::MAX);
    (extreme.slabs[0].span_m, extreme.columns[0].length_m, extreme.columns[0].outer_size_m) = (1e3, 1e3, 5.0);
    for kind in [model::StructureKind::Building, model::StructureKind::Bridge] {
        extreme.structure_kind = kind;
        let report = report_of(&extreme);
        let scene = live_scene_of(&extreme, &report);
        assert!(vertices_of(&scene) <= 400_000, "{}", vertices_of(&scene));
        let drawings = diagrams(&extreme, &report, None);
        assert!(drawings.iter().all(|diagram| diagram.markers.len() <= 2_000 && diagram.table_twin.columns.iter().all(|column| column.values.len() <= 2_000)));
        let layout = drawings.iter().find(|diagram| diagram.id == "stud-layout:beam-B1").expect("the stud layout");
        assert!(layout.title.en.ends_with(", shows 2000 of 5000") && layout.title.de.ends_with(", zeigt 2000 von 5000"), "{:?}", layout.title);
        let size = canonical_json(&scene).len() + drawings.iter().map(|diagram| canonical_json(diagram).len()).sum::<usize>();
        assert!(size <= 8_000_000, "{size}");
    }
}
