/// 🔀️ Every offered choice of a picker reaches its own branch of the calculation; pairs that share one on purpose are named here with their reason.

/// ⚖️ Asserts that two of `values` have the same `branch` exactly when `shared` names the pair in the order of the picker.
fn assert_separate_branches(field: &str, values: &[&str], shared: &[(&str, &str)], branch: impl Fn(&str) -> String) {
    let branches: Vec<(&str, String)> = values.iter().map(|value| (*value, branch(value))).collect();
    for (at, (value, own)) in branches.iter().enumerate() {
        for (other, reached) in &branches[at + 1..] {
            assert_eq!(own == reached, shared.contains(&(*value, *other)), "{field}: {value} and {other} reach {own} and {reached}");
        }
    }
}

/// 🔤️ The typed value of an offered word, read like the document reads it.
macro_rules! word {
    ($kind:ty, $value:expr) => {
        serde_json::from_value::<$kind>(serde_json::json!($value)).unwrap_or_else(|reason| panic!("offered word {} is not read: {reason}", $value))
    };
}

/// ⚖️ The partial factors of an approach and a situation in both annexes.
fn factors_of(approach: &str, situation: &str) -> String {
    use semio_s_artifact_norm_en1997_checks::resolve_upl_params;
    format!("{:?}", [AnnexChoice::En, AnnexChoice::De].map(|annex| (resolve_params(parse_design_approach(approach), annex, situation), resolve_upl_params(annex, situation))))
}

/// 🚦️ Id, status and utilisation of every check of the showcase document after `change`; explanations are left out, because they repeat the chosen word.
fn verdicts_after(change: impl Fn(&mut serde_json::Value)) -> String {
    let mut doc = semio_s_artifact_norm_en1997_model::showcase_demo();
    doc.cases.clear();
    let mut value = serde_json::to_value(&doc).expect("document");
    change(&mut value);
    let doc: En1997Snapshot = serde_json::from_value(value).expect("changed document");
    let mut rows: Vec<String> = check_project(&doc).checks.iter().map(|check| format!("{} {:?} {:.9}", check.id, check.status, check.utilization)).collect();
    rows.sort_unstable();
    rows.join("\n")
}

/// 🔎️ Takes the friction angle of the first layer from the first sounding alone, so its kind and the basis of the value reach the checks.
fn friction_from_the_first_sounding(doc: &mut serde_json::Value) {
    let layer = doc["layers"][0]["id"].clone();
    doc["characteristicBases"] = serde_json::json!([{ "id": "basis", "layerId": layer, "parameter": "frictionAngle", "basis": "derived" }]);
    doc["investigations"].as_array_mut().expect("investigations").truncate(1);
}

/// 🏷️ DA2 and DA2* have the same partial factors and differ only in where they are applied, which the checks do not do yet; a rigid and a propped wall need the same earth pressure (DIN 4085).
#[test]
fn every_document_choice_reaches_its_own_branch() {
    use semio_s_artifact_norm_en1997_checks::field_table;
    use semio_s_artifact_norm_en1997_model::{ApproachChoice, PileConcreteClass, PileType, SituationChoice, VariableActionCategory};
    let mut pickers = 0;
    for (path, spec) in field_table() {
        let Some(choices) = spec.choices() else { continue };
        let values: Vec<&str> = choices.iter().map(|choice| choice.value).collect();
        let first = |list: &'static str, field: &'static str, more: &'static [(&'static str, f64)]| {
            move |value: &str| {
                verdicts_after(|doc| {
                    doc[list][0][field] = serde_json::json!(value);
                    for (key, number) in more {
                        doc[list][0][*key] = serde_json::json!(number);
                    }
                })
            }
        };
        match *path {
            "designApproach" => assert_separate_branches(path, &values, &[("da2", "da2Star")], |value| factors_of(word!(ApproachChoice, value).as_str(), "persistent")),
            "designSituation" | "footings[].loadCases[].designSituation" => assert_separate_branches(path, &values, &[], |value| factors_of("da2", word!(SituationChoice, value).as_str())),
            "annex" => assert_separate_branches(path, &values, &[], |value| {
                let annex = word!(AnnexChoice, value);
                format!("{:?}", (resolve_params(DesignApproach::Da2, annex, "persistent"), semio_s_artifact_norm_en1997_checks::resolve_upl_params(annex, "persistent")))
            }),
            "footings[].loadCases[].variableActions[].category" | "piles[].variableActions[].category" | "upliftCases[].variableActions[].category" => assert_separate_branches(path, &values, &[], |value| word!(VariableActionCategory, value).psi_0_entry().to_owned()),
            "piles[].pileType" => assert_separate_branches(path, &values, &[], |value| format!("{:?}", part_1::pile_type_factors(word!(PileType, value).as_str(), 1, &resolve_params(DesignApproach::Da1Geo, AnnexChoice::En, "persistent"), DesignApproach::Da1Geo))),
            "piles[].concreteClass" => assert_separate_branches(path, &values, &[], |value| format!("{:?}", word!(PileConcreteClass, value).designation())),
            "layers[].soilType" => assert_separate_branches(path, &values, &[], |value| {
                verdicts_after(|doc| {
                    doc["geotechnicalCategory"] = serde_json::json!(1);
                    doc["layers"].as_array_mut().expect("layers").iter_mut().for_each(|layer| layer["soilType"] = serde_json::json!(value));
                })
            }),
            "footings[].loadCases[].precautionConclusion" => assert_separate_branches(path, &values, &[], |value| {
                verdicts_after(|doc| {
                    let width = doc["footings"][0]["width"].as_f64().expect("width");
                    let case = doc["footings"][0]["loadCases"][0].as_object_mut().expect("load case");
                    let moment = 0.4 * width * case["verticalPermanent"].as_f64().expect("load");
                    case.insert("momentPermanent".into(), serde_json::json!(moment));
                    case.insert("precautionReference".into(), serde_json::json!("report"));
                    case.insert("precautionAssessment".into(), serde_json::json!("assessed"));
                    case.remove("precautionConclusion");
                    if value != "notAssessed" {
                        case.insert("precautionConclusion".into(), serde_json::json!(value));
                    }
                })
            }),
            "retainingWalls[].earthPressureMode" => assert_separate_branches(path, &values, &[], first("retainingWalls", "earthPressureMode", &[])),
            "retainingWalls[].wallMovement" => assert_separate_branches(path, &values, &[("rigid", "propped")], first("retainingWalls", "wallMovement", &[])),
            "anchors[].tendon" => assert_separate_branches(path, &values, &[], first("anchors", "tendon", &[("minFreeLength", 0.5)])),
            "embeddedWalls[].kind" => assert_separate_branches(path, &values, &[], first("embeddedWalls", "kind", &[])),
            "labTests[].kind" => assert_separate_branches(path, &values, &[], first("labTests", "kind", &[])),
            "investigations[].kind" | "characteristicBases[].basis" | "characteristicBases[].parameter" => {
                let (list, field) = path.split_once("[].").expect("a field of a row");
                assert_separate_branches(path, &values, &[], |value| {
                    verdicts_after(|doc| {
                        friction_from_the_first_sounding(doc);
                        doc[list][0][field] = serde_json::json!(value);
                    })
                })
            }
            other => panic!("{other} offers choices without a branch in this test"),
        }
        pickers += 1;
    }
    assert!(pickers >= 18, "only {pickers} pickers");
}

/// 🗂️ A design case may ask for other inputs after another choice; they are filled in from the stored cases of the entry. A pair is separate when one stored case tells it apart.
#[test]
fn every_design_case_choice_reaches_its_own_branch() {
    use semio_s_artifact_norm_en1997_checks::catalogue::{evaluate_case, registry, Case, En1997Cases};
    use semio_s_plugin_norm_compliance::design_case::spec;
    let fixture = catalogue_fixture();
    let mut pickers = 0;
    for entry in registry() {
        let stored: Vec<Case> = fixture["cases"].as_array().expect("cases").iter().filter(|row| row["entry"].as_str() == Some(entry.id)).map(catalogue_case).collect();
        for key in entry.inputs {
            let choices = spec::<En1997Cases>(entry.id, key).map_or(&[][..], |row| row.choices);
            if choices.is_empty() {
                continue;
            }
            let values: Vec<&str> = choices.iter().map(|choice| choice.value).collect();
            pickers += 1;
            match *key {
                "approach" => {
                    assert_separate_branches(entry.id, &values, &[("da2", "da2star")], |value| factors_of(value, "bsP"));
                    continue;
                }
                "situation" => {
                    assert_separate_branches(entry.id, &values, &[], |value| factors_of("da2", value));
                    continue;
                }
                _ => {}
            }
            let reached = |base: &Case, value: &str| {
                let mut case = base.clone().with_s(key, value);
                match *key {
                    "concrete_class" => {
                        case.num.remove("ea");
                    }
                    "tendon" => {
                        case.num.insert("l_min".into(), 0.0);
                    }
                    "precaution_conclusion" => {
                        let moment = 0.4 * case.n("b").expect("b") * case.n("v_d").expect("v_d");
                        case = case.with_n("mb_d", moment).with_s("precaution_reference", "report").with_s("precaution_assessment", "assessed");
                    }
                    _ => {}
                }
                for _ in 0..40 {
                    let Some(missing) = outcome_rows(entry.id, &case).err().filter(|refusal| refusal.code == "input.missing").and_then(|refusal| refusal.fields.into_iter().next()) else { break };
                    let donor = stored.iter().find(|other| other.num.contains_key(&missing) || other.text.contains_key(&missing));
                    if let Some(text) = donor.and_then(|other| other.text.get(&missing)) {
                        case.text.insert(missing, text.clone());
                    } else {
                        let number = donor.and_then(|other| other.num.get(&missing)).copied().unwrap_or(2.0);
                        case.num.insert(missing, number);
                    }
                }
                let rows = outcome_rows(entry.id, &case);
                if let Err(reason) = &rows {
                    assert!(reason.code != "input.not-offered" || !reason.fields.iter().any(|field| field == key), "{} offers {key} {value} and refuses it: {reason}", entry.id);
                }
                format!("{rows:?} {:?}", evaluate_case(entry.id, &case).iter().map(|check| check.status).collect::<Vec<_>>())
            };
            for (at, value) in values.iter().enumerate() {
                for other in &values[at + 1..] {
                    assert!(stored.iter().any(|base| reached(base, value) != reached(base, other)), "{}: {key} {value} and {other} give the same result in every stored case", entry.id);
                }
            }
        }
    }
    assert!(pickers > 60, "only {pickers} pickers");
}

/// ⚓️ Fixed earth support of RW-07 is Blum's equivalent beam of RW-12 in dry ground and needs a longer embedment than free earth support.
#[test]
fn a_fixed_earth_wall_is_not_solved_as_free_earth_support() {
    use semio_s_artifact_norm_en1997_checks::catalogue::Case;
    let wall = |kind: &str| Case::new("wall", AnnexChoice::De).with_s("kind", kind).with_s("approach", "da2").with_s("situation", "bsP").with_n("h", 4.0).with_n("gamma", 18_000.0).with_n("phi_deg", 32.5).with_n("delta_a_deg", 10.0).with_n("delta_p_deg", 0.0).with_n("q", 5_000.0).with_n("prop_depth", 0.5);
    let (free, fixed) = (wall("free_earth"), wall("fixed_earth"));
    assert!((value_of("RW-07", &free, "t_design") - 2.155).abs() < 5e-3 && (value_of("RW-07", &fixed, "t_design") - 3.896).abs() < 5e-3);
    let sections = fixed.with_s("water_table", "none");
    assert_eq!(value_of("RW-07", &sections, "t_design"), value_of("RW-12", &sections, "t_required"));
    let provided = sections.with_n("t_provided", 10.0);
    for entry in ["RW-07", "RW-12"] {
        for check in semio_s_artifact_norm_en1997_checks::catalogue::evaluate_case(entry, &provided) {
            assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("Blum's rule") && check.explanation.de.contains("Regel von Blum"), "{entry}: a rule not read in a standard proves nothing: {check:?}");
        }
    }
}

/// 🪨️ Fill has no presumptive bearing pressure in category 1: its bearing follows from the entered strength and no presumptive row is cited.
#[test]
fn fill_has_no_presumptive_bearing_pressure() {
    use semio_s_artifact_norm_en1997_model::SoilType;
    assert_eq!(part_1::presumptive_bearing_pa(SoilType::Fill, 1.0), None);
    let bearing = |category: u8| {
        let mut doc = compliant_demo();
        doc.geotechnical_category = category;
        doc.layers.iter_mut().for_each(|layer| layer.soil_type = SoilType::Fill);
        check_project(&doc).checks.into_iter().find(|check| check.id.starts_with("en1997.6.5.bearing.") && !check.id.contains("undrained")).expect("bearing")
    };
    let (first, second) = (bearing(1), bearing(2));
    assert_eq!(first.utilization, second.utilization);
    assert!(!format!("{:?}", first.ndps()).contains("presumptive"));
    assert!(first.explanation.en.contains("no presumptive value for fill") && first.explanation.de.contains("keinen Tabellenwert"));
}
