//! 🎚️ The range of the entered numbers and counts: every open number is listed, a refused one is named and never used, and no value stalls or crashes the evaluation.

use crate::schema_compliance::{family_any_dir, find};
use semio_s_artifact_norm_en1998_inferences as inferences;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_artifact_norm_en1998_schema::inputs::model_range::{camel, numbers, usable, LARGEST};
use semio_s_artifact_norm_en1998_schema::inputs::names::field;
use semio_s_artifact_norm_en1998_schema::{bridge, part_1};
use semio_s_plugin_norm_compliance::CheckStatus;
use std::collections::{BTreeMap, BTreeSet};

fn read(path: &str) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(family_any_dir().join(path)).expect("committed file")).expect("JSON")
}

fn documents() -> Vec<En1998Snapshot> {
    ["isolation-fail", "seismic-forgotten-entries"].into_iter().map(|name| serde_json::from_value(read(&format!("🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"))).expect("snapshot")).collect()
}

type Roster = BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>;

fn names(rule: &serde_json::Value) -> BTreeSet<String> {
    rule.as_array().expect("names").iter().map(|name| name.as_str().expect("name").to_owned()).collect()
}

#[test]
fn every_number_the_schema_leaves_open_has_a_sign_in_the_shared_roster_and_in_the_code() {
    let roster: Roster = read("🧬️schema/🧪️tests/🧫️fixtures/🎚️number-ranges/🔣️.json").as_object().expect("definitions").iter().map(|(name, rule)| (name.clone(), (names(&rule["notNegative"]), names(&rule["signed"])))).collect();
    let mut code = Roster::new();
    for mut document in documents() {
        numbers(&mut document, &mut |n| {
            let (unsigned, signed) = code.entry(n.definition.to_owned()).or_default();
            if n.signed { signed } else { unsigned }.insert(camel(n.field));
        });
    }
    assert_eq!(code, roster);
    let bounds = ["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"];
    let schema = read("🧬️schema/📸️snapshot/🔣️.json");
    let open: BTreeMap<String, BTreeSet<String>> = schema["$defs"]
        .as_object()
        .expect("definitions")
        .iter()
        .filter(|(name, _)| name.starts_with("En1998"))
        .map(|(name, body)| (name.clone(), body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number" && bounds.iter().all(|b| rule[*b].is_null())).map(|(field, _)| field.clone()).collect::<BTreeSet<_>>()))
        .filter(|(_, fields)| !fields.is_empty())
        .collect();
    assert_eq!(roster.into_iter().map(|(name, (unsigned, signed))| (name, unsigned.into_iter().chain(signed).collect())).collect::<BTreeMap<_, BTreeSet<_>>>(), open);
}

#[test]
fn a_refused_number_is_named_with_its_row_and_stands_at_zero() {
    for document in documents() {
        assert!(usable(&document).1.is_empty(), "the example is within the range");
        for (value, unsigned, signed) in [(-1.0, Some(CheckStatus::Fail), None), (f64::NAN, Some(CheckStatus::Fail), Some(CheckStatus::Fail)), (10.0 * LARGEST, Some(CheckStatus::UnverifiedBasis), Some(CheckStatus::UnverifiedBasis)), (f64::INFINITY, Some(CheckStatus::UnverifiedBasis), Some(CheckStatus::UnverifiedBasis)), (0.0, None, None)] {
            let (mut changed, mut expected) = (document.clone(), Vec::new());
            numbers(&mut changed, &mut |n| {
                *n.value = value;
                expected.extend((if n.signed { signed } else { unsigned }).map(|status| ((n.row)(), camel(n.field), status)));
            });
            let (mut used, refused) = usable(&changed);
            let numeric: Vec<_> = refused.iter().filter(|r| r.field != "xM" || r.status != CheckStatus::Fail || value.is_nan()).map(|r| (r.row.clone(), r.field.clone(), r.status)).collect();
            assert_eq!(numeric, expected, "{value}");
            assert!(refused.iter().all(|r| {
                let name = field(&format!("{}.{}", r.row, r.field));
                r.reason.en.contains(&name.en) && r.reason.de.contains(&name.de) && r.instruction.en.contains(&name.en) && r.instruction.de.contains(&name.de) && r.reason.en != r.reason.de
            }));
            if unsigned.is_some() && signed.is_some() {
                numbers(&mut used, &mut |n| assert_eq!(*n.value, 0.0, "{}.{}", (n.row)(), n.field));
            }
        }
    }
}

#[test]
fn no_entered_value_stalls_or_crashes_the_evaluation_and_a_refused_one_never_passes() {
    for document in documents() {
        let mut definitions = BTreeSet::new();
        numbers(&mut document.clone(), &mut |n| _ = definitions.insert(n.definition));
        for definition in definitions {
            for value in [0.0, -1.0, 1.0, 1.0e9, f64::MAX] {
                let mut changed = document.clone();
                numbers(&mut changed, &mut |n| if n.definition == definition { *n.value = value });
                let refused = usable(&changed).1;
                let report = inferences::evaluate(&changed);
                for entry in &refused {
                    let check = find(&report, &format!("en1998.integrity.range.{}.{}", entry.row, entry.field));
                    assert_eq!(check.status, entry.status, "{definition} {value}");
                    assert!(check.remedies.iter().any(|r| r.target.path == format!("{}.{}", entry.row, entry.field)), "{definition} {value}");
                }
            }
        }
    }
}

#[test]
fn a_building_or_bridge_with_too_many_rows_is_open_and_not_calculated() {
    let mut document = documents().remove(0);
    let storey = document.buildings[0].storeys[0].clone();
    document.buildings[0].storeys = (0..3000).map(|i| semio_s_artifact_norm_en1998_model::En1998Storey { id: format!("s{i}"), ..storey.clone() }).collect();
    let refused = usable(&document).1;
    assert_eq!(refused.iter().map(|r| (r.field.as_str(), r.status)).collect::<Vec<_>>(), [("storeys", CheckStatus::UnverifiedBasis)]);
    assert!(refused[0].reason.en.contains("3000") && refused[0].reason.de.contains("3000"));
    assert_eq!(part_1::shear_building_modes(&vec![1.0; 3000], &vec![1.0; 3000]), (Vec::new(), Vec::new()));
    assert_eq!(part_1::shear_building_modes(&vec![1.0; part_1::MOST_STOREYS], &vec![1.0; part_1::MOST_STOREYS]).0.len(), part_1::MOST_STOREYS);
}

#[test]
fn a_support_beside_the_deck_is_an_input_error_and_gives_no_deck_model() {
    let mut document = documents().remove(0);
    document.bridges[0].deck_length_m = 10.0;
    let id = document.bridges[0].id.clone();
    document.piers.iter_mut().filter(|p| p.bridge_id == id).for_each(|p| p.x_m = 1.0e9);
    let refused = usable(&document).1;
    assert!(refused.iter().any(|r| r.row.starts_with("piers") && r.field == "xM" && r.status == CheckStatus::Fail), "{refused:?}");
    document.bearings.iter_mut().filter(|b| !b.pier_id.is_empty()).for_each(|b| b.x_m = 1.0e9);
    assert_eq!(usable(&document).1.len(), refused.len(), "a bearing on a pier stands where its pier stands");
    let run = |length: f64, xs: &[f64]| bridge::analyse(bridge::Direction::Transverse, 9.0e5, length, 5.0e11, xs, &vec![1.0e8; xs.len()], &|_| 1.0, &|_| 1.0);
    assert!(run(10.0, &[0.0, 1.0e9]).is_none());
    assert!(run(10.0, &vec![5.0; bridge::MOST_SUPPORTS + 1]).is_none());
    let (at_origin, shifted) = (run(0.0, &[0.0, 40.0]).expect("deck"), run(0.0, &[100.0, 140.0]).expect("deck"));
    assert!((at_origin.periods_s[0] / shifted.periods_s[0] - 1.0).abs() < 1.0e-6, "a deck without a length spans its supports wherever they stand");
}

#[test]
fn a_bridge_importance_class_is_1_2_or_3_and_never_rounded_to_one() {
    let mut document = documents().into_iter().find(|d| !d.bridges.is_empty()).expect("a document with a bridge");
    let path = format!("bridges[id={}].importanceClass", document.bridges[0].id);
    for class in [1.0, 2.0, 3.0] {
        document.bridges[0].importance_class = class;
        assert!(usable(&document).1.iter().all(|entry| entry.field != "importanceClass"), "{class}");
    }
    for entered in [0.6, 1.4, 2.4, 2.9, 3.4, 7.0, -1.0, 1.0e300, f64::NAN] {
        document.bridges[0].importance_class = entered;
        let report = inferences::evaluate(&document);
        let row = find(&report, &format!("en1998.integrity.range.{path}"));
        assert_eq!((row.status, row.remedies[0].target.path.as_str()), (CheckStatus::Fail, path.as_str()), "{entered}");
        assert_eq!(find(&report, ".action.importance").status, CheckStatus::Fail, "{entered}");
    }
    document.bridges[0].importance_class = 0.0;
    assert!(usable(&document).1.iter().all(|entry| entry.field != "importanceClass"), "0 means not entered");
    assert_eq!(find(&inferences::evaluate(&document), ".action.importance").status, CheckStatus::Fail, "a missing class fails and is never taken as class I");
}
