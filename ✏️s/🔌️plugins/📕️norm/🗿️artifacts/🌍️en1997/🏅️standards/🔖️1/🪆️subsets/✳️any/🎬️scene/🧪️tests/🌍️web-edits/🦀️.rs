//! 🌍️ What a visitor of the web page sees: the example it opens, three edits with the numbers of the report, the 3D view and the diagrams before and after, one number for one thing, and the bounds of everything that grows with an input. See [`super`].

use super::kit::{thinned, DRAWN_READINGS};
use super::mechanics as mech;
use super::model::{compliant_demo, noncompliant_demo, opened_demo, showcase_demo, En1997Snapshot, InvestigationReading, Placement, SpreadFoundation};
use super::*;
use norm::{CheckResult, CheckStatus};
use scene::tessellation::{Lod, Tessellate, Tolerance};
use scene::{canonical_json, Annotation};

fn shown(document: &En1997Snapshot) -> (CheckReport, StructuralScene) {
    let report = norm::incremental_evaluation::evaluate_units::<checks::En1997Units>(document);
    let scene = live_scene_of(document, &report);
    (report, scene)
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

fn row<'a>(report: &'a CheckReport, id: &str) -> &'a CheckResult {
    report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no row {id}"))
}

fn label(scene: &StructuralScene, wanted: &str) -> (String, String) {
    scene.annotations.iter().find_map(|a| match a { Annotation::Label { id, text, .. } if id == wanted => Some((text.en.clone(), text.de.clone())), _ => None }).unwrap_or_else(|| panic!("no label {wanted}"))
}

fn hashes(scene: &StructuralScene) -> BTreeMap<String, String> {
    scene.entities.iter().map(|e| (e.entity.id.clone(), e.content_hash.clone())).collect()
}

/// ✏️ One edit: how it changes the document, the rows with the utilisation before and after it and the status after it, the labels in both languages after it, and an entity that must and one that must not change.
struct Edit {
    name: &'static str,
    apply: fn(&mut En1997Snapshot),
    rows: &'static [(&'static str, f64, f64, CheckStatus)],
    labels: &'static [(&'static str, &'static str, &'static str)],
    changes: &'static str,
    stays: &'static str,
}

const EDITS: &[Edit] = &[
    Edit {
        name: "footing width 2.5 m to 1.0 m",
        apply: |d| d.footings[0].width = 1.0,
        rows: &[("en1997.6.5.bearing.footing-F1.lc-bsP", 0.1742, 1.0416, CheckStatus::Fail), ("en1997.6.6.settlement.footing-F1", 0.1767, 0.2957, CheckStatus::UnverifiedBasis), ("en1997.6.5.3.sliding.footing-F1.lc-bsP", 0.3829, 0.3829, CheckStatus::UnverifiedBasis)],
        labels: &[("footing-F1:fos", "FoS 0.96 (utilisation 1.04)", "Sicherheit 0,96 (Ausnutzung 1,04)"), ("footing-F1:settlement", "s = 7.4 mm (limit 25.0 mm)", "s = 7,4 mm (Grenzwert 25,0 mm)")],
        changes: "footing-F1",
        stays: "wall-W1",
    },
    Edit {
        name: "slope angle 25 to 35 degrees",
        apply: |d| d.slopes[0].angle_deg = 35.0,
        rows: &[("en1997.11.bishop.slope-S1", 0.9263, 1.3803, CheckStatus::Fail), ("en1997.6.5.bearing.footing-F1.lc-bsP", 0.1742, 0.1742, CheckStatus::UnverifiedBasis)],
        labels: &[("slope-S1:fos", "FoS 0.72 (utilisation 1.38)", "Sicherheit 0,72 (Ausnutzung 1,38)"), ("slope-S1:factor", "F_s (Bishop, characteristic) = 0.91, design F_d = 0.72", "F_s (Bishop, charakteristisch) = 0,91, Bemessungswert F_d = 0,72")],
        changes: "slope-S1:slip-circle",
        stays: "footing-F1",
    },
    Edit {
        name: "embedment of the excavation wall 6 m to 4 m",
        apply: |d| d.embedded_walls[0].embedment = 4.0,
        rows: &[("en1997.rw-12.embedment.ewall-E1", 0.8544, 1.2816, CheckStatus::Fail), ("en1997.hyd-03.heave_prism.ewall-E1", 0.2188, 0.3334, CheckStatus::UnverifiedBasis), ("en1997.11.bishop.slope-S1", 0.9263, 0.9263, CheckStatus::UnverifiedBasis)],
        labels: &[("ewall-E1:fos", "FoS 0.78 (utilisation 1.28)", "Sicherheit 0,78 (Ausnutzung 1,28)"), ("ewall-E1:label", "ewall-E1 t = 4.00 m", "ewall-E1 t = 4,00 m")],
        changes: "ewall-E1",
        stays: "slope-S1:slip-circle",
    },
];

/// ✏️ Every edit of `web-check-en1997.md` gives the numbers stated there, changes the part of the 3D view stated there, and undoing it restores the picture byte for byte.
#[test]
fn the_edits_of_the_web_page_give_these_numbers() {
    let (rows_before, before) = shown(&opened_demo());
    for edit in EDITS {
        let mut document = opened_demo();
        (edit.apply)(&mut document);
        let (report, scene) = shown(&document);
        for (id, earlier, utilisation, status) in edit.rows {
            let opened = row(&rows_before, id).utilization;
            assert!((opened - earlier).abs() < 5e-4, "opened: {id} {opened}");
            let check = row(&report, id);
            assert!((check.utilization - utilisation).abs() < 5e-4 && check.status == *status, "{}: {id} {} {:?}", edit.name, check.utilization, check.status);
        }
        for (id, en, de) in edit.labels {
            assert_eq!(label(&scene, id), ((*en).to_owned(), (*de).to_owned()), "{}: {id}", edit.name);
        }
        let (old, new) = (hashes(&before), hashes(&scene));
        assert!(old.get(edit.changes) != new.get(edit.changes) && old.get(edit.stays) == new.get(edit.stays), "{}", edit.name);
        let whole = project(&SceneInput { document: &document, report: &report, placements: &[], revision: SceneRevision { document_seq: 0, report_seq: 0 } });
        assert_eq!(new, hashes(&whole), "{}: the retained scene is the full one", edit.name);
    }
    assert_eq!(hashes(&before), hashes(&shown(&opened_demo()).1));
}

/// 🟰 One quantity has one number: the settlement, the slip circle, the earth pressure and the critical gradient of the drawings are those of the report, for the opened example and after each edit.
#[test]
fn the_drawings_show_the_numbers_of_the_report() {
    let close = |what: &str, a: f64, b: f64| assert!((a - b).abs() <= 2e-3 * b.abs(), "{what}: {a} against {b}");
    let nothing: fn(&mut En1997Snapshot) = |_| {};
    for apply in EDITS.iter().map(|edit| edit.apply).chain([nothing]) {
        let mut document = opened_demo();
        apply(&mut document);
        let (report, scene) = shown(&document);
        let list = diagrams(&document, &report, None);
        let marker = |diagram: &str, suffix: &str| list.iter().find(|d| d.id == diagram).and_then(|d| d.markers.iter().find(|m| m.id.ends_with(suffix))).map(|m| m.at.clone()).unwrap_or_else(|| panic!("no marker {suffix} in {diagram}"));
        let settlement = row(&report, "en1997.6.6.settlement.footing-F1").computed.value * 1000.0;
        assert!(label(&scene, "footing-F1:settlement").0.starts_with(&format!("s = {settlement:.1} mm")), "{:?} against {settlement}", label(&scene, "footing-F1:settlement"));
        close("working point", marker("load-settlement:footing-F1", ":work").y, settlement);
        close("elastic trough", -marker("settlement-profile:footing-F1", ":centre").y, row(&report, "en1997.6.6.elastic.footing-F1").computed.value * 1000.0);
        let design = row(&report, "en1997.11.bishop.slope-S1").computed.value;
        assert!(label(&scene, "slope-S1:factor").0.ends_with(&format!("design F_d = {design:.2}")), "{:?}", label(&scene, "slope-S1:factor"));
        close("characteristic circle", marker("slip-centre:slope-S1", ":circle").y, 1.25 * design);
        close("catalogue circle", row(&report, "en1997.slope-01.f.slope-S1").computed.value, design);
        let thrust = mech::driving_resultant(&document.retaining_walls[0]).0;
        close("earth pressure", thrust, row(&report, "en1997.rw-01.e_a.wall-W1").computed.value);
        let critical = list.iter().find(|d| d.id == "seepage-gradient:ewall-E1").map(|d| d.table_twin.columns[2].values[0]).expect("gradient diagram");
        close("critical gradient", critical, row(&report, "en1997.hyd-02.i_crit.ewall-E1").computed.value);
    }
}

fn footings(count: usize) -> En1997Snapshot {
    let mut document = opened_demo();
    let footing = document.footings[0].clone();
    document.footings = (0..count).map(|i| SpreadFoundation { id: format!("f{i}"), width: 2.0 + 0.02 * i as f64, ..footing.clone() }).collect();
    document.placements = (0..count).map(|i| Placement { id: format!("f{i}"), x: 8.0 * (i % 8) as f64, y: 8.0 * (i / 8) as f64, z: 0.0, yaw: 0.0 }).collect();
    document
}

fn sounded(count: usize) -> En1997Snapshot {
    let mut document = opened_demo();
    let mut sounding = showcase_demo().investigations[0].clone();
    sounding.readings = (0..count).map(|i| InvestigationReading { id: format!("r{i}"), depth: 20.0 * i as f64 / count as f64, measurement: 1e6 + (i * 7919 % count) as f64 * 1e3 }).collect();
    document.investigations = vec![sounding];
    document
}

/// 🧊️ What a browser tab holds: the vertices of every shipped document and of the largest inputs stay below the bounds stated in `web-check-en1997.md`, and no single number makes the scene data grow.
#[test]
fn the_scene_stays_within_its_vertices_whatever_is_entered() {
    let with = |edit: fn(&mut En1997Snapshot)| { let mut d = opened_demo(); edit(&mut d); d };
    let documents = [
        ("opened example", opened_demo()),
        ("compliant", compliant_demo()),
        ("not compliant", noncompliant_demo()),
        ("showcase", showcase_demo()),
        ("every pile", with(|d| d.piles[0].count = u32::MAX)),
        ("400 piles", with(|d| d.piles[0].count = 400)),
        ("group of 20 x 20", with(|d| (d.pile_groups[0].rows, d.pile_groups[0].columns) = (20, 20))),
        ("huge group", with(|d| (d.pile_groups[0].rows, d.pile_groups[0].columns) = (60_000, 60_000))),
        ("dense reinforcement", with(|d| d.retaining_walls[0].reinforcement_spacing = 1e-4)),
        ("embedment of 2 cm", with(|d| d.embedded_walls[0].embedment = 0.02)),
        ("embedment of 1000 km", with(|d| d.embedded_walls[0].embedment = 1e6)),
        ("slope of 10 km", with(|d| d.slopes[0].height = 1e4)),
        ("5000 readings", sounded(5000)),
    ];
    for (name, document) in documents {
        let (vertices, bytes) = { let scene = shown(&document).1; (vertices_of(&scene), canonical_json(&scene).len()) };
        assert!(vertices <= 90_000 && bytes <= 1_000_000, "{name}: {vertices} vertices, {bytes} bytes");
    }
}

/// 🤝 The rows and labels of the footing pairs grow with the footings and not with their square, and the largest distortion is always among them.
#[test]
fn the_pair_rows_grow_with_the_footings_and_keep_the_worst_pair() {
    let pairs = |count: usize| {
        let report = checks::check_project(&footings(count));
        let values: Vec<f64> = report.checks.iter().filter(|c| c.id.starts_with("en1997.6.6.angular.oed.")).map(|c| c.computed.value).collect();
        (values.len(), values.into_iter().fold(0.0, f64::max), report)
    };
    assert_eq!(pairs(11).0, 55);
    let (listed, worst, report) = pairs(24);
    assert!(listed <= 48, "{listed}");
    let document = footings(24);
    let placed: Vec<_> = document.footings.iter().zip(&document.placements).collect();
    let settlements = checks::settlements_with_interaction(&document, &placed, document.groundwater_level);
    let steepest = (0..24).flat_map(|i| (i + 1..24).map(move |j| (i, j))).map(|(i, j)| (settlements[i].0 - settlements[j].0).abs() / (placed[i].1.x - placed[j].1.x).hypot(placed[i].1.y - placed[j].1.y)).fold(0.0, f64::max);
    assert!((worst - steepest).abs() <= 1e-9 * steepest, "{worst} against {steepest}");
    let scene = live_scene_of(&document, &report);
    assert!(scene.annotations.iter().filter(|a| a.id().ends_with(":angular")).count() <= settlement::DRAWN_PAIRS);
}

/// ✂️ A long sounding is drawn with at most [`DRAWN_READINGS`] readings that keep its smallest and largest value, and the picture says so; a short one is drawn whole and says nothing.
#[test]
fn a_long_sounding_keeps_its_extremes_and_says_that_it_is_thinned() {
    let values: Vec<f64> = (0..5000).map(|i| f64::from(i * 7919 % 5000)).collect();
    let kept = thinned(&values, |v| *v);
    assert!(kept.len() <= DRAWN_READINGS && kept.contains(&0.0) && kept.contains(&4999.0));
    assert_eq!(thinned(&values[..DRAWN_READINGS], |v| *v), values[..DRAWN_READINGS]);
    let said = |count: usize| { let (report, scene) = shown(&sounded(count)); (label(&scene, "cpt-1:label"), diagrams(&sounded(count), &report, None).into_iter().find(|d| d.id == "ground-profile:qc").expect("profile").title) };
    let (text, title) = said(5000);
    assert!(text.0.contains("of 5000 readings drawn") && text.1.contains("von 5000 Messwerten gezeichnet") && title.en.contains("of 5000 readings drawn"), "{text:?} {title:?}");
    let (text, title) = said(11);
    assert!(!text.0.contains("readings") && !title.en.contains("readings"), "{text:?} {title:?}");
}

fn number_leaves(value: &serde_json::Value, path: &str, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Number(_) => out.push(path.to_owned()),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(i, item)| number_leaves(item, &format!("{path}/{i}"), out)),
        serde_json::Value::Object(fields) => fields.iter().for_each(|(key, item)| number_leaves(item, &format!("{path}/{key}"), out)),
        _ => {}
    }
}

/// ➖ No utilisation is negative or without a number, whatever single number is entered: 0, a hundredth, the hundredfold and the negative value of every number of the example, each with the rows of its own collection and the ground.
#[test]
fn no_entered_number_gives_a_negative_or_undefined_utilisation() {
    let whole = serde_json::to_value(opened_demo()).expect("json");
    let mut leaves = Vec::new();
    number_leaves(&whole, "", &mut leaves);
    let mut faults = Vec::new();
    for path in &leaves {
        let own = path.split('/').nth(1).unwrap_or_default();
        let mut base = whole.clone();
        for (key, value) in base.as_object_mut().expect("document") {
            let kept = key == own || key == "layers" || (own == "pileGroups" && key == "piles") || (own == "anchors" && key == "embeddedWalls");
            if let (false, Some(rows)) = (kept, value.as_array_mut()) {
                rows.clear();
            }
        }
        let old = whole.pointer(path).and_then(serde_json::Value::as_f64).expect("number");
        for new in [0.0, old * 0.01, old * 100.0, -old] {
            let mut edited = base.clone();
            *edited.pointer_mut(path).expect("leaf") = serde_json::json!(new);
            let Ok(document) = serde_json::from_value::<En1997Snapshot>(edited) else { continue };
            for check in checks::check_project(&document).checks {
                if !check.utilization.is_finite() || check.utilization < 0.0 || check.computed.value.is_nan() || check.limit.value.is_nan() {
                    faults.push(format!("{path} = {new}: {} {} from {} / {}", check.id, check.utilization, check.computed.value, check.limit.value));
                }
            }
        }
    }
    assert!(leaves.len() > 100 && faults.is_empty(), "{} numbers, {faults:#?}", leaves.len());
}
