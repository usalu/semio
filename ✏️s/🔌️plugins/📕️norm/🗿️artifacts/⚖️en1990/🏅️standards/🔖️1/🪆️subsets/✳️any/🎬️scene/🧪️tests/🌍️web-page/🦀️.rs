//! 🌍️ What a visitor of the web page sees: the three edits of the check list with their rows before and after, the parts of the 3D view that must and must not change, and the size of the largest drawing.

use super::unit::report_of;
use super::*;
use scene::tessellation::{Lod, Tessellate, Tolerance};
use scene::Annotation;
use semio_s_artifact_norm_en1990_examples as examples;
use std::collections::BTreeSet;

type Edit = (&'static str, fn(&mut En1990Snapshot));

/// ✏️ The edits of the check list in the document the page opens.
const EDITS: [Edit; 3] = [
    ("variables[id=Q-office].qk = 100000", |d| d.variables[0].qk = 100_000.0),
    ("members[id=beam-B1].span = 4", |d| d.members[0].span = 4.0),
    ("reliabilityClass = RC3", |d| d.reliability_class = model::ReliabilityClass::RC3),
];

fn opened() -> En1990Snapshot {
    En1990Snapshot::example(norm::AnnexChoice::De)
}

fn drawn(document: &En1990Snapshot) -> StructuralScene {
    live_scene_of(document, &report_of(document), &ViewOptions::default())
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

fn labels(scene: &StructuralScene) -> Vec<String> {
    scene.annotations.iter().filter_map(|a| match a { Annotation::Label { id, text, tone, .. } => Some(format!("{id} [{} / {}] {tone:?}", text.en, text.de)), _ => None }).collect()
}

fn shipped() -> Vec<(&'static str, En1990Snapshot)> {
    let mut catalogue = opened();
    catalogue.cases = checks::catalogue::catalogue_demo_cases();
    vec![
        ("new", opened()),
        ("accidental-seismic-compliant", examples::accidental_seismic_compliant::reference_snapshot()),
        ("accidental-seismic-failing", examples::accidental_seismic_failing::reference_snapshot()),
        ("fatigue-compliant", examples::fatigue_compliant::reference_snapshot()),
        ("fatigue-failing", examples::fatigue_failing::reference_snapshot()),
        ("high-consequence-office", examples::high_consequence_office::reference_snapshot()),
        ("road-bridge-compliant", examples::road_bridge_compliant::reference_snapshot()),
        ("road-bridge-failing", examples::road_bridge_failing::reference_snapshot()),
        ("full-catalogue", catalogue),
        ("road-bridge-showcase", showcase()),
    ]
}

fn showcase() -> En1990Snapshot {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚦️check-outcome/road-bridge-showcase-pass/🔣️.json")).expect("showcase")
}

/// 🏙️ The opened office with many different variable actions on many beams.
fn crowded(variables: usize, members: usize) -> En1990Snapshot {
    let mut document = opened();
    let (action, member, effects) = (document.variables[0].clone(), document.members[0].clone(), document.effects.clone());
    document.variables = (0..variables).map(|i| model::VariableAction { id: format!("Q-{i}"), qk: 1000.0 + i as f64, ..action.clone() }).collect();
    document.members = (0..members).map(|i| model::Member { id: format!("m{i}"), ..member.clone() }).collect();
    document.effects = document.members.iter().flat_map(|m| {
        let own = |action: &str, influence: f64| model::MemberEffect { member_id: m.id.clone(), action_id: action.to_owned(), influence };
        effects[..2].iter().map(|e| own(&e.action_id, e.influence)).chain((0..variables).map(|i| own(&format!("Q-{i}"), 1.0))).collect::<Vec<_>>()
    }).collect();
    document
}

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 🧨️ The showcase and the opened office with every number in turn far too large, far too small, zero and of the other sign.
fn extremes() -> Vec<(String, En1990Snapshot)> {
    let mut out = Vec::new();
    for (name, document) in [("showcase", showcase()), ("new", opened()), ("accidental", examples::accidental_seismic_compliant::reference_snapshot())] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            for number in [value * 1e4, value * 1e-4, 0.0, -value, 1.0] {
                let changed = |number: serde_json::Value| {
                    let mut tree = tree.clone();
                    *tree.pointer_mut(&at).expect("the number") = number;
                    serde_json::from_value::<En1990Snapshot>(tree).ok()
                };
                out.extend(changed(serde_json::json!(number)).or_else(|| changed(serde_json::json!(number.abs().round() as u64))).map(|document| (format!("{name}{at} = {number}"), document)));
            }
        }
    }
    out
}

fn edited(edit: usize) -> En1990Snapshot {
    let mut document = opened();
    EDITS[edit].1(&mut document);
    document
}

fn oracle_effects(document: &En1990Snapshot) -> std::collections::BTreeMap<String, f64> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🔮️oracles/⚖️compliance/🐍️.py");
    let input = serde_json::json!({ "document": document }).to_string();
    let output = norm::python_oracle::run_ok(script, &[std::ffi::OsStr::new("snapshot")], Some(input.as_bytes()));
    let rows: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the rows of the oracle");
    rows["document"].as_object().expect("rows").iter().filter_map(|(id, value)| Some((id.clone(), value.as_f64()?))).collect()
}

/// 📋️ The rows of the opened document and, per edit, every row that changes, with its titles, the effect, the utilisation and the status before and after; the independent oracle has the same effect in every row it knows.
#[test]
fn the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees() {
    let rows = |document: &En1990Snapshot| report_of(document).checks.into_iter().map(|check| (check.id.clone(), check)).collect::<std::collections::BTreeMap<_, _>>();
    let words = |check: Option<&norm::CheckResult>| check.map_or("-\t-\t-".to_owned(), |check| format!("{:.4}\t{:.4}\t{:?}", check.computed.value, check.utilization, check.status));
    let before = rows(&opened());
    let mut lines = vec!["edit\trow\ttitle_en\ttitle_de\tvalue_before\tutilisation_before\tstatus_before\tvalue_after\tutilisation_after\tstatus_after".to_owned()];
    let mut compared = 0;
    for (edit, document) in std::iter::once(("", opened())).chain((0..EDITS.len()).map(|edit| (EDITS[edit].0, edited(edit)))) {
        let after = rows(&document);
        for (id, own) in oracle_effects(&document) {
            let Some(check) = after.get(&id) else { continue };
            assert!((check.computed.value - own).abs() <= 1e-9 * own.abs().max(1.0), "{edit} {id}: {} against {own}", check.computed.value);
            compared += 1;
        }
        for id in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
            let (was, is) = (before.get(id), after.get(id));
            if edit.is_empty() || words(was) != words(is) {
                let title = &is.or(was).expect("a row").title;
                lines.push([edit, id.as_str(), &title.en, &title.de, &words(was), &words(is)].join("\t"));
            }
        }
    }
    assert!(compared >= 40, "{compared} effects compared");
    let found = lines.join("\n") + "\n";
    assert!(found == include_str!("🧫️fixtures/🌍️web-edits.tsv"), "the listed rows are not the calculated ones:\n{found}");
}

fn part<'a>(scene: &'a StructuralScene, id: &str) -> &'a scene::SceneEntity {
    scene.entities.iter().find(|entity| entity.entity.id == id).unwrap_or_else(|| panic!("{id} is drawn"))
}

fn length_of(scene: &StructuralScene) -> f64 {
    match &part(scene, "beam-B1").geometry {
        scene::Geometry::Member(scene::MemberGeometry { axis: scene::Path3::Polyline(axis), .. }) => axis.points[1].x - axis.points[0].x,
        other => panic!("{other:?}"),
    }
}

fn load_of(scene: &StructuralScene, action: &str) -> f64 {
    match &part(scene, &format!("{action}:beam-B1")).geometry {
        scene::Geometry::Load(scene::LoadGlyph::Line { profile: scene::LoadProfile::Uniform { value }, .. }) => value.value,
        scene::Geometry::Load(scene::LoadGlyph::Point { magnitude, .. }) => magnitude.value,
        other => panic!("{other:?}"),
    }
}

/// 🧊️ What each edit changes in the 3D view: the load its arrow, the span the beam, the class every factor; the failing beam turns to the failing style, and what an edit does not touch stays.
#[test]
fn the_edits_of_the_web_page_change_their_part_of_the_3d_view() {
    let failing = |scene: &StructuralScene| part(scene, "beam-B1").appearance.style == scene::StyleState::Error;
    let loads = |scene: &StructuralScene| ["G-sup", "G-inf", "Q-office", "Q-wind", "Q-snow"].map(|action| (load_of(scene, action) * 1e-3 * 1e6).round() / 1e6);
    let scenes = [drawn(&opened()), drawn(&edited(0)), drawn(&edited(1)), drawn(&edited(2))];
    assert_eq!(scenes.each_ref().map(length_of), [6.0, 6.0, 4.0, 6.0]);
    assert_eq!(scenes.each_ref().map(failing), [false, true, true, true]);
    assert_eq!(scenes.each_ref().map(loads), [[108.0, 20.0, 60.0, 18.0, 15.75], [108.0, 20.0, 150.0, 18.0, 15.75], [108.0, 20.0, 60.0, 18.0, 15.75], [118.8, 20.0, 66.0, 19.8, 17.325]]);
}

/// 🛡️ The badge names the K_FI the checks use: the value of the class, also beside a project value, which both annexes refuse.
#[test]
fn the_reliability_badge_names_the_applied_k_fi() {
    let badge = |document: &En1990Snapshot| labels(&drawn(document)).into_iter().find(|label| label.starts_with("badge:reliability ")).expect("the badge");
    assert!(badge(&opened()).contains("K_FI = 1.00") && badge(&edited(2)).contains("K_FI = 1.10"));
    let mut document = En1990Snapshot::example(norm::AnnexChoice::En);
    document.factor_overrides.push(model::FactorOverride { id: "ov-k_fi".into(), factor: model::FactorKind::KFi, target: String::new(), value: 1.05, justification: "law".into() });
    for annex in [norm::AnnexChoice::En, norm::AnnexChoice::De] {
        document.annex = annex;
        assert!(badge(&document).contains("K_FI = 1.00") && badge(&document).contains("K_FI = 1,00"), "{}", badge(&document));
    }
}

fn fields(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| if let scene::ColourChannel::Fields { fields, .. } = &entity.appearance.channel { fields.len() } else { 0 }).sum()
}

/// ✂️ Many variable actions grow neither the columns, the factor fields nor the matrix drawing beyond their bounds; the governing combination stays among the columns, the badge, the scene text and the titles say how many are shown, and a document of ordinary size says nothing.
#[test]
fn many_actions_stay_within_the_bounds_and_the_view_says_so() {
    let limit = combinations::COLUMNS_PER_EQUATION;
    for (variables, members) in [(4, 1), (limit, 1), (limit + 1, 1), (60, 2)] {
        let document = crowded(variables, members);
        let generated = combinations::generated(&document);
        let cut = variables > limit;
        for equation in [checks::Equation::E610, checks::Equation::Characteristic, checks::Equation::Frequent] {
            let of = |family| generated.columns.iter().filter(|c| c.equation() == equation && c.family == family).count();
            assert!(combinations::Family::ALL.into_iter().all(|family| of(family) <= limit), "{equation:?}");
        }
        assert_eq!(generated.note().is_some(), cut, "{variables} variables");
        let all = checks::combinations(&inferences::context_for(&document, checks::FactorSet::StrB).expect("context"), &combinations::structure_actions(&document), checks::Equation::E610).expect("combinations");
        assert_eq!(combinations::active(&generated.columns, None).map(|c| c.combination.total()), checks::governing(&all, false).map(checks::Combination::total));
        let (report, scene) = (report_of(&document), drawn(&document));
        assert!(fields(&scene) <= 65_536 + scene.entities.len(), "{} fields", fields(&scene));
        assert!(scene.annotations.iter().all(|note| note.id() != scene::projection::refusal::REFUSAL_NOTE_ID));
        assert_eq!(labels(&scene).iter().any(|label| label.starts_with("badge:combinations-shown ") && label.contains("combinations shown") && label.contains("Kombinationen gezeigt")), cut);
        assert_eq!(scene.description.en.contains("combinations shown") && scene.description.de.contains("Kombinationen gezeigt"), cut);
        let set = diagrams::diagrams(&document, &report, None, None);
        let matrix = set.iter().find(|diagram| diagram.id == "matrix:document").expect("matrix");
        let (drawn, rows) = (matrix.table_twin.rows(), matrix.table_twin.columns.len() - 1);
        assert!(drawn <= 4 * 8 + 2 && drawn * rows <= 560, "{drawn} combinations, {rows} actions");
        assert_eq!(matrix.title.en.contains(&format!("({drawn} of {} combinations shown)", generated.total)) && matrix.title.de.contains("Kombinationen gezeigt"), variables > 8, "{}", matrix.title.en);
        assert_eq!(matrix.title.en.contains(&format!("({rows} of {} actions shown", variables + 2)) && matrix.title.de.contains("Einwirkungen gezeigt"), rows < variables + 2, "{}", matrix.title.en);
        assert_eq!(set.iter().find(|diagram| diagram.id == "envelope:document").expect("envelope").title.en.contains("combinations shown"), variables > 8);
        let sweep = set.iter().find(|diagram| diagram.id == "governing-combinations:document").expect("sweep");
        assert_eq!(sweep.markers.iter().filter(|marker| marker.id.starts_with("governing-")).count(), members, "the governing combination of every member stays drawn");
    }
}

/// ➖️ No number of the shipped documents, made far too large, far too small, zero or negative, gives a utilisation below zero or one that is no number: an effect against the verified direction uses nothing.
#[test]
fn no_extreme_entry_gives_a_negative_utilisation() {
    let documents = extremes();
    assert!(documents.len() > 500, "{} documents", documents.len());
    let wrong: Vec<String> = documents.iter().flat_map(|(name, document)| report_of(document).checks.into_iter().filter(|check| !(check.utilization.is_finite() && check.utilization >= 0.0)).map(move |check| format!("{name}: {} {}", check.id, check.utilization))).collect();
    assert!(wrong.is_empty(), "{} rows: {:#?}", wrong.len(), wrong.iter().take(40).collect::<Vec<_>>());
}

/// 🧊️ What a browser tab holds: the vertices of the largest shipped document, and no number of the showcase, made ten thousand times larger or smaller, draws more.
#[test]
fn the_largest_shipped_document_and_every_extreme_one_stay_below_the_vertex_budget() {
    const LARGEST: usize = 36_831;
    const EXTREME: usize = 36_831;
    let largest = shipped().into_iter().map(|(name, document)| (vertices_of(&drawn(&document)), name)).max();
    let extreme = extremes().into_iter().map(|(name, document)| (vertices_of(&project(&SceneInput { document: &document, report: &CheckReport::default(), placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 }, combination: None, traffic_group: None })), name)).max();
    assert!(largest.as_ref().is_some_and(|(vertices, _)| *vertices == LARGEST) && extreme.as_ref().is_some_and(|(vertices, _)| *vertices <= EXTREME), "{largest:?} {extreme:?}");
}

/// 🎞️ The product of drawn loads and slider stops stays bounded, and the active combination is always among the stops.
#[test]
fn the_combination_slider_of_many_members_has_fewer_stops_and_keeps_the_active_one() {
    let document = crowded(40, 60);
    let columns = combinations::columns(&document);
    let active = columns.last();
    let scrubbed = dynamics::scrubbed(&document, &columns, active);
    assert!(scrubbed.len() < columns.len() && scrubbed.len() * (document.effects.len() + document.members.len()) <= 65_536, "{} stops", scrubbed.len());
    assert!(scrubbed.iter().any(|column| Some(&column.id) == active.map(|column| &column.id)));
    assert_eq!(dynamics::scrubbed(&opened(), &combinations::columns(&opened()), None).len(), combinations::columns(&opened()).len());
}
