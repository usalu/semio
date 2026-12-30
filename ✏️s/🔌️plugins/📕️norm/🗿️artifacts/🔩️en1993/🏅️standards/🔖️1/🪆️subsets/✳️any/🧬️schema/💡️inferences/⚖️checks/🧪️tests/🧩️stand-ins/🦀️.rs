//! 🧩️ Stand-in vectors: every case empties one field a check rests on; the check names the field in both languages and stays open unless the stand-in is cautious. Every offered choice reaches a result of its own. The cases are language-neutral in `🔣️.json` and replayed by the outcome oracle.

use crate::clauses::joints;
use crate::{check_full_steel_structure, stand_ins};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef};
use serde_json::Value;

const VECTORS: &str = include_str!("🔣️.json");
const SCHEMA: &str = include_str!("../../../../📸️snapshot/🔣️.json");

fn vectors() -> Value {
    serde_json::from_str(VECTORS).expect("vectors")
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().unwrap_or_else(|| panic!("{key} of {case}"))
}

fn decode(tree: Value) -> En1993Snapshot {
    serde_json::from_value(tree).expect("the edited document decodes")
}

fn edited(case: &Value) -> CheckReport {
    let mut tree = serde_json::to_value(full_showcase()).expect("showcase");
    for edit in case["edits"].as_array().expect("edits") {
        let row = tree[text(edit, "collection")].as_array_mut().and_then(|rows| rows.iter_mut().find(|r| r["id"] == edit["row"])).unwrap_or_else(|| panic!("row of {case}"));
        for (leaf, value) in edit["set"].as_object().expect("set") {
            match value.as_object() {
                Some(fields) => fields.iter().for_each(|(field, value)| row[leaf][field] = value.clone()),
                None => row[leaf] = value.clone(),
            }
        }
    }
    check_full_steel_structure(&decode(tree))
}

/// 🏷️ The words before the list of fields a check computes around or cannot do without, in English and German.
const LISTS: [(&str, &str); 3] = [("without a source counts: ", "Programms ohne Quelle: "), ("no rule of its own in the program: ", "keine eigene Regel: "), ("because this is not entered: ", "weil nicht eingegeben: ")];

/// 🏷️ Whether a check lists the field called `en` and `de`.
fn names(check: &CheckResult, (en, de): (&str, &str)) -> bool {
    let listed = |text: &str, start: &str, name: &str| text.split_once(start).is_some_and(|(_, list)| list.contains(name));
    LISTS.iter().any(|(before_en, before_de)| listed(&check.explanation.en, before_en, en) && listed(&check.explanation.de, before_de, de))
}

fn label(case: &Value) -> (&str, &str) {
    (text(&case["label"], "en"), text(&case["label"], "de"))
}

fn asks(check: &CheckResult, path: &str) -> bool {
    check.remedies.iter().any(|r| r.target.path == path && !r.action.en.is_empty() && !r.action.de.is_empty())
}

#[test]
fn every_check_names_the_empty_field_it_computes_around_and_stays_open_when_that_is_favourable() {
    let vectors = vectors();
    let mut wrong = Vec::new();
    for case in vectors["fields"].as_array().expect("fields") {
        let (report, path, favourable) = (edited(case), text(case, "path"), case["favourable"] == true);
        for id in case["checks"].as_array().expect("checks").iter().map(|id| id.as_str().expect("id")) {
            let Some(check) = report.checks.iter().find(|c| c.id == id) else {
                wrong.push(format!("{}: {id} is missing", text(case, "name")));
                continue;
            };
            let open = matches!(check.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis | CheckStatus::Info);
            if !names(check, label(case)) || favourable && !(open && asks(check, path)) {
                wrong.push(format!("{}: {id} is {:?} with {:?}", text(case, "name"), check.status, check.explanation.en));
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn only_a_standard_diameter_takes_its_tabulated_stress_area() {
    for row in vectors()["boltAreas"].as_array().expect("bolt areas") {
        let (d, area) = (row["diameter"].as_f64().expect("diameter"), row["area"].as_f64().expect("area"));
        assert!((joints::bolt_as(d) - area).abs() < 1e-9 * area, "{row}: {}", joints::bolt_as(d));
        assert_eq!(Some(joints::known_bolt_size(d)), row["standard"].as_bool(), "{row}");
        assert_eq!(Some(joints::known_bolt_size(d / 1e3 * 1e3)), row["standard"].as_bool(), "{row}");
    }
}

#[test]
fn a_zero_ratio_or_height_opens_a_check_that_does_not_hold_with_the_unfavourable_value() {
    let vectors = vectors();
    let mut wrong = Vec::new();
    for case in vectors["cautious"].as_array().expect("cautious") {
        let (report, path) = (edited(case), text(case, "path"));
        let opened = report.checks.iter().filter(|c| c.id.starts_with(text(case, "family")) && c.subject.entity_id == text(case, "entity")).any(|c| c.status == CheckStatus::UnverifiedBasis && c.utilization <= 1.0 && names(c, label(case)) && asks(c, path));
        if !opened {
            wrong.push(text(case, "name").to_owned());
        }
    }
    let untouched = check_full_steel_structure(&full_showcase());
    assert!(untouched.checks.iter().all(|c| [("end moment ratio ψ", "Randmomentenverhältnis ψ"), ("height z_g of the load", "Höhe z_g der Last"), ("radiation loss ΔT_r", "Strahlungsverlust ΔT_r")].into_iter().all(|name| !names(c, name))), "checks that also hold with the unfavourable value stay as they are");
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn the_summary_counts_the_checks_after_their_stand_ins_opened_them() {
    for document in [full_showcase(), En1993Snapshot::compliant_heb240_frame()] {
        let report = check_full_steel_structure(&document);
        let mut counted = CheckReport::default();
        counted.extend(report.checks.clone());
        assert_eq!(report, counted);
    }
}

#[test]
fn a_favourable_stand_in_opens_a_pass_and_never_hides_a_failure() {
    let check = |demand: f64| {
        CheckResult::assess("en1993.test", "EN 1993", ClauseId::new("EN 1993", "1", "1"), SubjectRef::whole(LocalizedCopy::new("Test", "Test")), LocalizedCopy::new("Test", "Test"))
            .annex(AnnexChoice::En)
            .utilization(Quantity::new(QuantityKind::Dimensionless, demand), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .build()
    };
    let stand_in = stand_ins::stress_ratio("cf-1");
    for (demand, cautious, status) in [(0.5, false, CheckStatus::UnverifiedBasis), (0.5, true, CheckStatus::Pass), (1.5, false, CheckStatus::Fail), (1.5, true, CheckStatus::Fail)] {
        let mut row = check(demand);
        stand_ins::disclose(&mut row, &[if cautious { stand_in.clone().cautious() } else { stand_in.clone() }]);
        assert_eq!(row.status, status, "{demand} {cautious}");
        assert!(names(&row, ("stress ratio ψ of the plate", "Spannungsverhältnis ψ der Platte")));
        assert_eq!(asks(&row, "coldFormedMembers[id=cf-1].psi"), !cautious);
    }
}

fn enumerations() -> Vec<(String, Option<String>, Vec<Value>)> {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let resolve = |node: &Value| node["$ref"].as_str().map_or_else(|| node.clone(), |r| schema["$defs"][r.rsplit('/').next().expect("name")].clone());
    let mut out = Vec::new();
    for (name, node) in schema["properties"].as_object().expect("properties") {
        if let Some(values) = resolve(node)["enum"].as_array() {
            out.push((name.clone(), None, values.clone()));
        }
        if node["type"] == "array" && name != "cases" {
            for (leaf, field) in resolve(&node["items"])["properties"].as_object().into_iter().flatten() {
                if let Some(values) = resolve(field)["enum"].as_array() {
                    out.push((name.clone(), Some(leaf.clone()), values.clone()));
                }
            }
        }
    }
    for (path, values) in vectors()["words"].as_object().expect("words") {
        let (name, leaf) = path.split_once('.').expect("collection and field");
        out.push((name.to_owned(), Some(leaf.to_owned()), values.as_array().expect("values").clone()));
    }
    out
}

#[test]
fn every_offered_choice_reaches_a_result_of_its_own() {
    let vectors = vectors();
    let documents: Vec<Value> = [(full_showcase(), AnnexChoice::De), (full_showcase(), AnnexChoice::En), (En1993Snapshot::frame_cases_showcase(), AnnexChoice::En)].into_iter().map(|(document, annex)| serde_json::to_value(En1993Snapshot { annex, ..document }).expect("document")).collect();
    let mut wrong = Vec::new();
    for (name, leaf, values) in enumerations() {
        let field = leaf.as_ref().map_or_else(|| name.clone(), |leaf| format!("{name}.{leaf}"));
        let alike = |a: &Value, b: &Value| vectors["alike"].as_array().into_iter().flatten().any(|case| case["field"] == field.as_str() && [a, b].iter().all(|v| case["values"].as_array().is_some_and(|values| values.contains(v))));
        let mut pairs: Vec<(usize, usize)> = (0..values.len()).flat_map(|a| (a + 1..values.len()).map(move |b| (a, b))).filter(|(a, b)| !alike(&values[*a], &values[*b])).collect();
        for document in &documents {
            if pairs.is_empty() {
                break;
            }
            let reports: Vec<Vec<CheckResult>> = values
                .iter()
                .map(|value| {
                    let mut tree = document.clone();
                    match &leaf {
                        None => tree[&name] = value.clone(),
                        Some(leaf) => tree[&name].as_array_mut().into_iter().flatten().for_each(|row| row[leaf] = value.clone()),
                    }
                    check_full_steel_structure(&decode(tree)).checks
                })
                .collect();
            pairs.retain(|(a, b)| reports[*a] == reports[*b]);
        }
        wrong.extend(pairs.into_iter().map(|(a, b)| format!("{field}: {} and {} give the same result", values[a], values[b])));
    }
    assert_eq!(wrong, Vec::<String>::new());
}

const Y: (&str, &str) = ("buckling length L_cr,y", "Knicklänge L_cr,y");
const Z: (&str, &str) = ("buckling length L_cr,z", "Knicklänge L_cr,z");
const LTB: (&str, &str) = ("distance of the lateral restraints", "Abstand der seitlichen Halterungen");

/// 📏️ The rows named after their load combination: without a buckling or restraint length each one names the field and never passes, and an overloaded member still fails.
#[test]
fn a_missing_buckling_length_opens_every_stability_row_and_never_hides_a_failure() {
    let cases = [("bucklingLengthY", Y, ["6.3.1.nb.", "6.3.3.int"]), ("bucklingLengthZ", Z, ["6.3.1.nb.", "6.3.3.int"]), ("ltbLength", LTB, ["6.3.2.mb.", "6.3.3.int"])];
    for (leaf, name, families) in cases {
        for (mut document, overloaded) in [(En1993Snapshot::compliant_heb240_frame(), false), (En1993Snapshot::noncompliant_overloaded_frame(), true)] {
            let member = &mut document.members[0];
            match leaf {
                "bucklingLengthY" => member.buckling_length_y = 0.0,
                "bucklingLengthZ" => member.buckling_length_z = 0.0,
                _ => (member.ltb_length, member.ltb_restraint_spacing) = (0.0, 0.0),
            }
            let path = format!("members[id={}].{leaf}", member.id);
            let report = check_full_steel_structure(&document);
            for family in families {
                let prefix = format!("en1993.{family}");
                let rows: Vec<&CheckResult> = report.checks.iter().filter(|c| c.id.starts_with(&prefix)).collect();
                assert!(overloaded || !rows.is_empty(), "{leaf}: {family}");
                for row in &rows {
                    assert!(names(row, name) && asks(row, &path), "{leaf}: {} {:?}", row.id, row.explanation.en);
                    assert_eq!(row.status, if row.utilization > 1.0 { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, "{leaf}: {}", row.id);
                }
                assert!(!overloaded || family != "6.3.2.mb." || rows.iter().any(|row| row.status == CheckStatus::Fail), "{leaf}: the overload stays a failure");
            }
        }
    }
}

/// 🕳️ Without a buckling or restraint length no row that needs it shows a number: it names the length and stays open; only a failure, which already holds with the most favourable value, and the rows that take the real length of the bar keep theirs.
#[test]
fn a_row_without_its_buckling_length_shows_no_number() {
    let with_the_bar = ["en1993.1-1.5.2.member.", "en1993.1-1.5.2.second-order.", "en1993.1-1.6.4.chord."];
    let cases: [((&str, &str), fn(&mut semio_s_artifact_norm_en1993_model::SteelMember), &[&str]); 3] = [
        (Y, |m| m.buckling_length_y = 0.0, &["6.3.1.nb.", "6.3.3.inta.", "6.3.3.intb.", "1-2.nfi.", "1-2.4.2.3.int."]),
        (Z, |m| m.buckling_length_z = 0.0, &["6.3.1.nb.", "6.3.1.tf.", "6.3.3.inta.", "6.3.3.intb.", "1-2.nfi.", "1-2.4.2.3.int."]),
        (LTB, |m| (m.ltb_length, m.ltb_restraint_spacing) = (0.0, 0.0), &["6.3.2.mb.", "6.3.2.3.rolled.", "6.3.2.4.cf.", "6.3.3.inta.", "6.3.3.intb.", "1-2.4.2.3.ltb.", "1-2.4.2.3.int."]),
    ];
    for (name, clear, families) in cases {
        for mut document in [En1993Snapshot::compliant_heb240_frame(), full_showcase()] {
            document.members.iter_mut().for_each(clear);
            let report = check_full_steel_structure(&document);
            for family in families {
                let rows: Vec<&CheckResult> = report.checks.iter().filter(|c| c.id.starts_with(&format!("en1993.{family}"))).collect();
                let named = rows.iter().filter(|row| names(row, name)).count();
                assert!(named > 0 && (named == rows.len() || document.members.len() > 1), "{name:?}: {family} {named} of {}", rows.len());
            }
            for row in report.checks.iter().filter(|c| !c.id.starts_with("en1993.input.") && names(c, name) && c.status != CheckStatus::Fail && !with_the_bar.iter().any(|family| c.id.starts_with(family))) {
                assert!(row.status == CheckStatus::UnverifiedBasis && row.rated_utilisation().is_none(), "{name:?}: {} {:?} {}", row.id, row.status, row.utilization);
                assert!(row.explanation.en.starts_with("Not calculated") && row.explanation.de.starts_with("Nicht berechnet"), "{name:?}: {} {}", row.id, row.explanation.en);
            }
        }
    }
}
