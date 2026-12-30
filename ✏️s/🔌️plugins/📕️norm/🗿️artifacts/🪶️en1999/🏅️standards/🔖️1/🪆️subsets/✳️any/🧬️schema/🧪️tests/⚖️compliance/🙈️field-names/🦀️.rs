//! 🙈️ No text of a check shows a reader the stored name of a field, a document path or a name in program quotes. The ids of registry rows that the shared builder adds are not judged here. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_checks::{field_name, FIELD_NAMES};
use semio_s_artifact_norm_en1999_model::{ActionCategory, ActionKind, ConnectionKind, SupportCondition};
use serde_json::Value;
use std::collections::BTreeSet;

/// 🏷️ The names of the fields and lists below `value`, compound ones also as the program spells them.
fn stored_names(value: &Value, names: &mut BTreeSet<String>) {
    match value {
        Value::Object(entries) => entries.iter().for_each(|(name, inner)| {
            let spelled = name.chars().fold(String::new(), |out, letter| if letter.is_uppercase() { format!("{out}_{}", letter.to_lowercase()) } else { format!("{out}{letter}") });
            if spelled.find('_').is_some_and(|at| at > 1) { names.insert(spelled); }
            names.insert(name.clone());
            stored_names(inner, names);
        }),
        Value::Array(rows) => rows.iter().for_each(|row| stored_names(row, names)),
        _ => {}
    }
}

/// 🔎️ What `text` shows of the inside of the document: a path, program quotes, a compound name as a word, or any name of `names` in quotation marks.
fn internal_in(text: &str, names: &BTreeSet<String>) -> Vec<String> {
    let compound = |word: &str| (word.contains('_') || word.contains(char::is_uppercase)) && names.contains(word);
    let words = text.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|word| compound(word));
    let quoted = text.split('\'').skip(1).step_by(2).filter(|inner| !inner.contains(' ') && inner.rsplit('.').next().is_some_and(|last| names.contains(last)));
    let marks = ["[id=", "[]", "`"].into_iter().filter(|mark| text.contains(mark));
    words.chain(quoted).chain(marks).map(str::to_owned).collect()
}

/// 🔢️ `document` with every decimal number set to `number`; counts keep their value.
fn with_every_number(document: &En1999Snapshot, number: f64) -> En1999Snapshot {
    fn set(value: &mut Value, number: f64) {
        match value {
            Value::Number(held) if held.is_f64() => *value = Value::from(number),
            Value::Object(entries) => entries.values_mut().for_each(|inner| set(inner, number)),
            Value::Array(rows) => rows.iter_mut().for_each(|row| set(row, number)),
            _ => {}
        }
    }
    let mut tree = serde_json::to_value(document).expect("JSON");
    set(&mut tree, number);
    serde_json::from_value(tree).expect("the changed document decodes")
}

/// 🔗️ The document with every link pointing nowhere.
fn unlinked(document: &En1999Snapshot) -> En1999Snapshot {
    let mut tree = serde_json::to_value(document).expect("JSON");
    let rows = tree.as_object_mut().expect("document").values_mut().filter_map(Value::as_array_mut).flatten().filter_map(Value::as_object_mut);
    rows.for_each(|row| row.iter_mut().filter(|(name, value)| name.ends_with("Id") && value.is_string()).for_each(|(_, value)| *value = Value::from("gone")));
    serde_json::from_value(tree).expect("the document without links decodes")
}

/// 👯️ The document with every row of every list twice.
fn doubled(document: &En1999Snapshot) -> En1999Snapshot {
    let mut tree = serde_json::to_value(document).expect("JSON");
    tree.as_object_mut().expect("document").values_mut().filter_map(Value::as_array_mut).for_each(|rows| rows.extend(rows.clone()));
    serde_json::from_value(tree).expect("the doubled document decodes")
}

/// ❔ Entries that are missing, forgotten, too large for the model or read by no check.
fn incomplete() -> Vec<En1999Snapshot> {
    let changed = |change: &dyn Fn(&mut En1999Snapshot)| { let mut document = En1999Snapshot::full_showcase(); change(&mut document); document };
    vec![
        changed(&|d| for m in &mut d.members {
            (m.support, m.buckling_length_y, m.buckling_length_z, m.buckling_length_t, m.ltb_length) = (SupportCondition::Continuous, 0.0, 0.0, 0.0, 0.0);
            (m.transverse_weld, m.transverse_weld_offset) = (true, 0.0);
            m.actions.iter_mut().for_each(|a| a.n_k = -a.n_k.abs());
            let mut empty = m.actions[0].clone();
            empty.id = "forgotten".into();
            (empty.g_k_line, empty.q_k_line, empty.n_k, empty.v_y_k, empty.v_z_k, empty.m_y_k, empty.m_z_k, empty.torsion_k, empty.local_load_k) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            m.actions.push(empty);
        }),
        changed(&|d| {
            for c in &mut d.connections { (c.kind, c.load_eccentricity) = (ConnectionKind::Pinned, 0.02); }
            let owned = d.connections.iter_mut().flat_map(|c| &mut c.actions).chain(d.cold_formed.iter_mut().flat_map(|s| &mut s.actions)).chain(d.shells.iter_mut().flat_map(|s| &mut s.actions));
            owned.for_each(|a| (a.torsion_k, a.local_load_k, a.m_z_k) = (100.0, 200.0, 300.0));
        }),
        changed(&|d| {
            for c in &mut d.connections { (c.kind, c.bolts.rows, c.bolts.bolts_per_row) = (ConnectionKind::Bolted, 1_000, 1_000); }
            d.fire_scenarios.iter_mut().for_each(|f| (f.duration_s, f.theta_a) = (1.0e9, 0.0));
            d.fatigue_details.iter_mut().for_each(|f| f.m2 = 0.0);
            d.fatigue_categories.iter_mut().for_each(|f| f.m2 = 0.0);
            d.patch_loads.iter_mut().for_each(|p| (p.load, p.corner_radius) = (0.0, 0.0));
            d.weld_runs.iter_mut().for_each(|r| r.start = 0.0);
        }),
        changed(&|d| { d.sections.iter_mut().for_each(|s| s.elements.clear()); d.outline_vertices.clear(); }),
        changed(&|d| { d.outline_vertices.truncate(2); d.members.iter_mut().for_each(|m| m.actions.clear()); }),
        changed(&|d| d.members.iter_mut().flat_map(|m| &mut m.actions).for_each(|a| a.category = if a.kind == ActionKind::Permanent { ActionCategory::Office } else { ActionCategory::SelfWeight })),
    ]
}

#[test]
fn no_text_of_a_check_names_an_internal_field() {
    let showcase = En1999Snapshot::full_showcase();
    let mut names = BTreeSet::new();
    stored_names(&serde_json::to_value(&showcase).expect("JSON"), &mut names);
    assert!(names.iter().filter(|name| name.contains(char::is_uppercase)).count() > 60, "{} names", names.len());
    for (text, found) in [("'length' of 'm' is 0", vec!["length"]), ("the bucklingLengthY", vec!["bucklingLengthY"]), ("web_thickness", vec!["web_thickness"]), ("members[id=m]", vec!["[id="]), ("'bolts.rows' is", vec!["bolts.rows"]), ("'Bolt rows' of 'c' is 0, b_haz = 3, L_cr,y", vec![])] {
        assert_eq!(internal_in(text, &names), found, "{text}");
    }
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    let stored = std::fs::read_dir(&folder).expect("the outcome fixtures are readable").map(|entry| std::fs::read_to_string(entry.expect("directory entry").path().join("🔣️.json")).expect("the document is readable"));
    let mut documents: Vec<En1999Snapshot> = stored.map(|text| semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json(&text).expect("the document decodes")).collect();
    documents.extend([En1999Snapshot::compliant_roof_purlin(), En1999Snapshot::noncompliant_multi_fail(), En1999Snapshot { annex: AnnexChoice::En, ..showcase.clone() }, unlinked(&showcase), doubled(&showcase)]);
    documents.extend([0.0, -1.0, 1.0e7].map(|number| with_every_number(&showcase, number)));
    documents.extend(incomplete());
    documents.push(showcase);
    let mut wrong = BTreeSet::new();
    for check in documents.iter().flat_map(|document| evaluate_structure(document).checks) {
        let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
        for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
            wrong.extend(internal_in(text, &names).into_iter().map(|name| format!("{}: {name} in {text}", check.id)));
        }
    }
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

/// 🏷️ Every entry that a missing, negative or oversized number refuses has a name of its own.
#[test]
fn every_refused_entry_has_a_name() {
    assert_eq!(field_name("sections[id=s.1].elements[id=web].width"), ("Plate width b (web)".to_owned(), "Blechbreite b (web)".to_owned()));
    assert_eq!(field_name("connections[id=c].bolts.rows").1, "Schraubenreihen");
    assert_eq!(FIELD_NAMES.iter().map(|name| name.0).collect::<BTreeSet<_>>().len(), FIELD_NAMES.len());
    let mut refused = 0;
    for number in [0.0, -1.0, 1.0e7] {
        for check in evaluate_structure(&with_every_number(&En1999Snapshot::full_showcase(), number)).checks.iter().filter(|check| check.id.starts_with("en1999.ref.input.")) {
            refused += 1;
            assert!(!check.explanation.en.contains("'Entry") && !check.explanation.de.contains("'Eingabe"), "{}: {}", check.id, check.explanation.en);
        }
    }
    assert!(refused > 20, "{refused} refused entries");
}
