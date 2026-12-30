//! ➖️ Extreme numbers: no entry gives a row with a negative or endless utilisation, and an entry that cannot be negative is refused by name and calculates nothing. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_checks::En1999Units;
use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
use semio_s_plugin_norm_compliance::CheckResult;

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 📐️ The values a number is tried with. A zero becomes one above and one below; an outline size of a section is changed less, because each new outline is one finite-element solution.
fn trials(at: &str, value: f64) -> Vec<f64> {
    let factors: &[f64] = if at.starts_with("/outlineVertices/") { &[-1.0, 0.5, 10.0] } else if at.starts_with("/sections/") && !at.contains("/elements/") { &[-1.0, 0.0, 0.5] } else { &[-1.0, 0.0, 1e4, 0.1, 1e-4] };
    if value == 0.0 { vec![-1.0, 1.0] } else { factors.iter().map(|factor| value * factor).collect() }
}

/// 🧮️ The rows of every unit that reads the changed number, for each number of `document` and each of its [`trials`], the documents in parallel; returns the edits tried and the rows `faulty` finds.
fn search(document: &En1999Snapshot, faulty: impl Fn(&CheckResult) -> bool + Sync) -> (usize, Vec<String>) {
    let tree = serde_json::to_value(document).expect("JSON");
    let mut leaves = Vec::new();
    numbers("", &tree, &mut leaves);
    let edits: Vec<(String, f64)> = leaves.iter().flat_map(|(at, value)| trials(at, *value).into_iter().map(|trial| (at.clone(), trial))).collect();
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let units = En1999Units::units(document);
        let (mut tried, mut found) = (0, Vec::new());
        while let Some((at, value)) = edits.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let mut changed = tree.clone();
            let leaf = changed.pointer_mut(at).expect("the number");
            *leaf = if leaf.is_u64() && *value >= 0.0 { serde_json::json!(value.round() as u64) } else { serde_json::json!(value) };
            let Ok(changed) = serde_json::from_value::<En1999Snapshot>(changed) else { continue };
            tried += 1;
            let path = at[1..].replace('/', ".");
            let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
            found.extend(rows.filter(|check| faulty(check)).map(|check| format!("{path} = {value}: {} {} {:?}", check.id, check.utilization, check.status)));
        }
        (tried, found)
    };
    std::thread::scope(|scope| {
        let running: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        running.into_iter().map(|worker| worker.join().expect("a worker")).fold((0, Vec::new()), |(tried, mut found), (more, rows)| {
            found.extend(rows);
            (tried + more, found)
        })
    })
}

#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let (tried, found) = search(&En1999Snapshot::full_showcase(), |check| !check.utilization.is_finite() || check.utilization < 0.0 || check.stations.iter().any(|station| !station.utilization.is_finite() || station.utilization < 0.0));
    assert!(tried > 800, "{tried} documents");
    assert!(found.is_empty(), "{} rows in {tried} documents:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

/// 🚫️ Each entry that cannot be negative takes the place of the checks that read it: one failing row per part names the entry as the editor does, in both languages, and the incremental and the full evaluation agree.
#[test]
fn a_negative_entry_is_refused_by_name_and_nothing_is_calculated() {
    let base = En1999Snapshot::compliant_roof_purlin();
    let edit = |path: &str, value: f64| {
        let mut tree = serde_json::to_value(&base).expect("JSON");
        set_number_at_path(&mut tree, path, value).expect("the field");
        serde_json::from_value::<En1999Snapshot>(tree).expect("the edited document")
    };
    for (path, name, name_de, refused) in [
        ("connections[id=support-weld].bolts.pitch", "Bolt pitch p_1", "Schraubenabstand p_1", vec!["connections.support-weld"]),
        ("connections[id=support-weld].bolts.diameter", "Bolt diameter d", "Schraubendurchmesser d", vec!["connections.support-weld"]),
        ("connections[id=support-weld].bolts.edgeDistance", "Edge distance e_1", "Randabstand e_1", vec!["connections.support-weld"]),
        ("connections[id=support-weld].bolts.plateThickness", "Connection plate thickness", "Anschlussblechdicke", vec!["connections.support-weld"]),
        ("sections[id=sec-i120].elements[id=web].width", "Plate width b (web)", "Blechbreite b (web)", vec!["members.purlin-1", "fireScenarios.fire-1", "sectionOutlines.sec-i120"]),
        ("coldFormed[id=sheet-pass].width", "Flat width b", "Flachbreite b", vec!["coldFormed.sheet-pass"]),
        ("fatigueDetails[id=fat-1].nCycles", "Number of cycles N", "Lastwechselzahl N", vec!["fatigueDetails.fat-1"]),
    ] {
        let document = edit(path, -0.05);
        let report = evaluate_structure(&document);
        let rows: Vec<&CheckResult> = report.checks.iter().filter(|check| check.id.starts_with("en1999.ref.input.negative-")).collect();
        let ids: Vec<String> = refused.iter().map(|row| format!("en1999.ref.input.negative-{row}")).collect();
        assert_eq!(rows.iter().map(|check| check.id.as_str()).collect::<std::collections::BTreeSet<_>>(), ids.iter().map(String::as_str).collect(), "{path}");
        for row in rows {
            assert_eq!((row.status, row.subject.path.as_str()), (CheckStatus::Fail, path));
            assert!(row.explanation.en.contains(&format!("'{name}' of ")) && row.explanation.en.contains("-0.05") && row.explanation.de.contains(&format!("'{name_de}' von ")) && row.explanation.de.contains("-0,05"), "{:?}", row.explanation);
            assert!(row.remedies.iter().all(|remedy| !remedy.applicable) && !row.remedies.is_empty());
            let others: Vec<&str> = report.checks.iter().filter(|check| check.subject.entity_id == row.subject.entity_id && check.id != row.id && check.rated_utilisation().is_some() && !check.id.starts_with("en1999.ref.")).map(|check| check.id.as_str()).collect();
            assert!(others.is_empty(), "{path}: still calculated {others:?}");
        }
        let by_units: Vec<CheckResult> = En1999Units::units(&document).iter().flat_map(|unit| unit.execute(&document)).collect();
        assert_eq!(by_units, report.checks, "{path}");
    }
}

/// 📏️ A buckling length of zero or below still stands for the system length, as its schema says, and a negative force keeps its sign.
#[test]
fn a_negative_buckling_length_or_force_is_no_refusal() {
    let mut document = En1999Snapshot::compliant_roof_purlin();
    document.members[0].buckling_length_y = -1.0;
    document.members[0].actions[0].n_k = -2000.0;
    assert!(evaluate_structure(&document).checks.iter().all(|check| !check.id.starts_with("en1999.ref.input.negative-")));
}
