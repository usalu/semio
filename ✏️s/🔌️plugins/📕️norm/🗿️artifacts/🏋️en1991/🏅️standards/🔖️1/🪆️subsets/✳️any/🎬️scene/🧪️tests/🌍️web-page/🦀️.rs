//! 🌍️ What a visitor of the web page sees: the three edits of the check list with their rows before and after, the parts of the 3D view that must and must not change, and the size of the largest drawing. See [`super`].

use super::unit::{length_leaves, schema, subjects, write_leaf};
use super::*;
use inferences::En1991Units;
use norm::incremental_evaluation::{evaluate_units, UnitSource};
use norm::CheckStatus;
use scene::tessellation::{Lod, Tessellate, Tolerance};
use scene::Annotation;
use std::collections::BTreeSet;

extern crate semio_s_artifact_norm_en1991_inferences as inferences;

/// ✏️ One edit: how it changes the opened example, the rows with computed value, limit and status after it, the labels in both languages after it, and every drawn part that must change.
struct Edit {
    name: &'static str,
    apply: fn(&mut En1991Snapshot),
    rows: &'static [(&'static str, f64, f64, CheckStatus)],
    labels: &'static [(&'static str, &'static str, &'static str)],
    changes: &'static [&'static str],
}

const EDITS: [Edit; 3] = [
    Edit {
        name: "floors[id=office-l1].category = C3",
        apply: |d| d.floors[0].category = "C3".into(),
        rows: &[("en1991.1-1.imposed.office-l1", 3708.333, 2500.0, CheckStatus::Fail), ("en1991.1-1.floor-force.office-l1", 890_000.0, 600_000.0, CheckStatus::Fail), ("en1991.1-1.concentrated.office-l1", 4000.0, 20_000.0, CheckStatus::UnverifiedBasis)],
        labels: &[("office-l1:label", "Category C3", "Kategorie C3")],
        changes: &["office-l1", "office-l1:load"],
    },
    Edit {
        name: "altitude = 600",
        apply: |d| d.altitude = 600.0,
        rows: &[("en1991.1-3.snow.roof-main", 1648.637, 1000.0, CheckStatus::Fail), ("en1991.1-4.wind.facade-d", 827.871, 1200.0, CheckStatus::UnverifiedBasis)],
        labels: &[("roof-main:left:mu", "μ₁ = 0.80, s = 1.65 kN/m²", "μ₁ = 0,80, s = 1,65 kN/m²"), ("roof-main:sk", "s_k = 2.06 kN/m² (zone 2)", "s_k = 2,06 kN/m² (Zone 2)")],
        changes: &["building:snow-beam", "roof-main:alt1-left", "roof-main:alt1-right", "roof-main:alt2-left", "roof-main:alt2-right", "roof-main:body", "roof-main:left", "roof-main:profile", "roof-main:right"],
    },
    Edit {
        name: "selfWeightElements[id=slab-rc].thickness = 0.3",
        apply: |d| d.self_weight_elements[0].thickness = 0.3,
        rows: &[("en1991.1-1.self-weight.slab-rc", 7500.0, 6000.0, CheckStatus::Fail)],
        labels: &[],
        changes: &["slab-rc", "slab-rc:load"],
    },
];

/// 📂️ The example the page opens, `de-office-compliant`.
fn opened() -> En1991Snapshot {
    subjects::de_office_compliant()
}

fn shown(document: &En1991Snapshot) -> (CheckReport, StructuralScene) {
    let report = evaluate_units::<En1991Units>(document);
    let scene = live_scene_of(document, &report);
    (report, scene)
}

fn hashes(scene: &StructuralScene) -> BTreeMap<String, String> {
    scene.entities.iter().map(|e| (e.entity.id.clone(), e.content_hash.to_string())).collect()
}

fn vertices_of(scene: &StructuralScene) -> usize {
    scene.entities.iter().map(|entity| entity.geometry.mesh(Tolerance::default(), Lod::Lod2).positions.len()).sum()
}

/// ✏️ Every edit of `web-check-en1991.md` gives the numbers stated there and changes exactly the parts of the 3D view stated there; no row of the opened example fails.
#[test]
fn the_edits_of_the_web_page_give_these_numbers() {
    let (before, drawn) = shown(&opened());
    assert!(before.checks.iter().all(|check| check.status != CheckStatus::Fail));
    let old = hashes(&drawn);
    for edit in &EDITS {
        let mut document = opened();
        (edit.apply)(&mut document);
        let (report, scene) = shown(&document);
        for (id, computed, limit, status) in edit.rows {
            let check = report.checks.iter().find(|check| check.id == *id).unwrap_or_else(|| panic!("{}: no row {id}", edit.name));
            assert!((check.computed.value - computed).abs() < 1e-3 * computed && (check.limit.value - limit).abs() < 1e-6 * limit && check.status == *status, "{}: {id} {} / {} {:?}", edit.name, check.computed.value, check.limit.value, check.status);
        }
        let failing: BTreeSet<&str> = report.checks.iter().filter(|check| check.status == CheckStatus::Fail).map(|check| check.id.as_str()).collect();
        assert_eq!(failing, edit.rows.iter().filter(|row| row.3 == CheckStatus::Fail).map(|row| row.0).collect(), "{}", edit.name);
        for (wanted, en, de) in edit.labels {
            let text = scene.annotations.iter().find_map(|a| match a { Annotation::Label { id, text, .. } if id == wanted => Some((text.en.as_str(), text.de.as_str())), _ => None });
            assert_eq!(text, Some((*en, *de)), "{}: {wanted}", edit.name);
        }
        let new = hashes(&scene);
        let changed: BTreeSet<&str> = new.iter().filter(|(id, hash)| old.get(*id) != Some(hash)).map(|(id, _)| id.as_str()).collect();
        assert_eq!((new.len(), changed), (old.len(), edit.changes.iter().copied().collect()), "{}", edit.name);
    }
}

/// 🔢️ The description counts one part in the singular, in both languages.
#[test]
fn one_part_is_counted_in_the_singular() {
    let text = shown(&opened()).1.description;
    assert!(text.en.contains("1 floor, 1 roof, 1 wind face and 0 accidental cases") && text.de.contains("1 Geschossfläche, 1 Dach, 1 Windfläche und 0 außergewöhnlichen Fällen"), "{text:?}");
}

/// 🧊️ What a browser tab holds: the vertices of the opened example, of the showcase and of the showcase with every length far too large stay below the bounds stated in `web-check-en1991.md`.
#[test]
fn the_scene_stays_within_its_vertices_whatever_length_is_entered() {
    let stretched = |value: f64| {
        let mut json = serde_json::to_value(En1991Snapshot::full_showcase()).expect("document");
        length_leaves(&schema(), &schema(), "").iter().for_each(|(path, ..)| { write_leaf(&mut json, path, value); });
        serde_json::from_value(json).expect("document")
    };
    for (name, document, bound) in [("office", opened(), 240_000), ("showcase", En1991Snapshot::full_showcase(), 520_000), ("10 km", stretched(1.0e4), 520_000), ("a million km", stretched(1.0e9), 520_000)] {
        let scene = shown(&document).1;
        let (vertices, bytes) = (vertices_of(&scene), scene::canonical_json(&scene).len());
        assert!(vertices <= bound && bytes <= 600_000, "{name}: {vertices} vertices, {bytes} bytes");
    }
}

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// ➖️ No number of the showcase, of the opened example, of the design cases or of the parametric fire, made far too large or small, 0 or negative, gives a negative or endless utilisation: such a row would count as met.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let catalogue = En1991Snapshot { cases: checks::catalogue::catalogue_demo_cases(), ..En1991Snapshot::example(norm::AnnexChoice::De) };
    let (mut tried, mut found) = (0, Vec::new());
    for document in [En1991Snapshot::full_showcase(), opened(), catalogue, subjects::en_fire_parametric_compliant()] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let units = En1991Units::units(&document);
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for number in [value * 1e4, value * 10.0, value * 0.1, value * 1e-4, 0.0, -value, 1.0] {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() { serde_json::json!(number.abs().round() as u64) } else { serde_json::json!(number) };
                let Ok(changed) = serde_json::from_value::<En1991Snapshot>(changed) else { continue };
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !(check.utilization.is_finite() && check.utilization >= 0.0)).map(|check| format!("{path} = {number}: {} {} {:?}", check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 6000 && found.is_empty(), "{} of {tried}: {found:#?}", found.len());
}
