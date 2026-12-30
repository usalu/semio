/// 🧮️ Design approach, resistance, settlement, pile and remedy laws.

#[test]
fn annex_d_n_factors_phi30() {
    let n_q = part_1::bearing_factor_n_q(30.0);
    let n_c = part_1::bearing_factor_n_c(30.0);
    let n_g = part_1::bearing_factor_n_gamma(30.0);
    assert!((n_q - 18.401).abs() < 0.05, "N_q={n_q}");
    assert!((n_c - 30.140).abs() < 0.1, "N_c={n_c}");
    assert!((n_g - 20.093).abs() < 0.15, "N_γ={n_g}");
}

#[test]
fn da2_de_resistance_factors_follow_din_1054_per_situation() {
    for (sit, expected) in [("bsP", 1.40), ("bsT", 1.30), ("bsA", 1.20)] {
        let de = resolve_params(DesignApproach::Da2, AnnexChoice::De, sit);
        assert!((de.gamma_r_v - expected).abs() < 1e-12 && (de.gamma_r_e - expected).abs() < 1e-12, "{sit}");
        assert!((de.gamma_r_h - 1.10).abs() < 1e-12 && (de.gamma_b - 1.10).abs() < 1e-12 && (de.gamma_st - 1.15).abs() < 1e-12);
    }
    let en = DesignApproach::Da2.annex_params(AnnexChoice::En);
    assert!((en.gamma_r_v - 1.4).abs() < 1e-12 && (en.gamma_r_h - 1.1).abs() < 1e-12, "EN R2");
    let de_t = resolve_params(DesignApproach::Da2, AnnexChoice::De, "bsT");
    let en_t = resolve_params(DesignApproach::Da2, AnnexChoice::En, "bsT");
    assert!(de_t.gamma_r_v < en_t.gamma_r_v, "DE BS-T 1.30 below EN 1.40");
    let a = resolve_params(DesignApproach::Da2, AnnexChoice::De, "bsA");
    assert!((a.gamma_g - 1.10).abs() < 1e-12 && (a.gamma_q - 1.15).abs() < 1e-12);
}

#[test]
fn da2_star_uses_characteristic_soil_and_resistance_factors() {
    let p = resolve_params(DesignApproach::Da2, AnnexChoice::De, "bsP");
    assert!((p.gamma_c - 1.0).abs() < 1e-12, "DA2* keeps characteristic c′");
    assert!((p.gamma_phi - 1.0).abs() < 1e-12, "DA2* keeps characteristic φ′");
    assert!((p.gamma_g - 1.35).abs() < 1e-12);
    assert!((p.gamma_q - 1.50).abs() < 1e-12);
    assert!((p.gamma_r_v - 1.40).abs() < 1e-12);
    let da1 = resolve_params(DesignApproach::Da1Geo, AnnexChoice::De, "bsP");
    assert!(da1.gamma_c > 1.0 + 1e-9, "DA1-C2 factors soil (M2) — not used for DA2*");
}

#[test]
fn da1_combinations_are_a1_m1_r1_and_a2_m2_r1() {
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        let c1 = DesignApproach::Da1Str.annex_params(annex);
        assert!((c1.gamma_g - 1.35).abs() < 1e-12 && (c1.gamma_q - 1.5).abs() < 1e-12, "A1");
        assert!((c1.gamma_phi - 1.0).abs() < 1e-12 && (c1.gamma_c - 1.0).abs() < 1e-12 && (c1.gamma_cu - 1.0).abs() < 1e-12, "M1");
        assert!((c1.gamma_r_v - 1.0).abs() < 1e-12 && (c1.gamma_r_h - 1.0).abs() < 1e-12, "R1");
        let c2 = DesignApproach::Da1Geo.annex_params(annex);
        assert!((c2.gamma_g - 1.0).abs() < 1e-12 && (c2.gamma_q - 1.3).abs() < 1e-12, "A2");
        assert!((c2.gamma_phi - 1.25).abs() < 1e-12 && (c2.gamma_c - 1.25).abs() < 1e-12 && (c2.gamma_cu - 1.4).abs() < 1e-12, "M2");
        assert!((c2.gamma_r_v - 1.0).abs() < 1e-12, "R1");
    }
    let da3 = DesignApproach::Da3.annex_params(AnnexChoice::En);
    assert!((da3.gamma_g - 1.35).abs() < 1e-12 && (da3.gamma_phi - 1.25).abs() < 1e-12 && (da3.gamma_b - 1.0).abs() < 1e-12, "A1 + M2 + R3");
}

#[test]
fn bs_p_vs_bs_t_changes_bearing_utilization() {
    let mut doc = compliant_demo();
    doc.annex = AnnexChoice::De;
    doc.design_approach = semio_s_artifact_norm_en1997_model::ApproachChoice::Da2;
    doc.design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Persistent;
    if let Some(lc) = doc.footings[0].load_cases.first_mut() {
        lc.design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Persistent;
        lc.vertical_permanent = 900_000.0;
        lc.variable_actions[0].vertical = 400_000.0;
    }
    let u_p = check_project(&doc)
        .checks
        .iter()
        .find(|c| c.id.contains("bearing"))
        .map(|c| c.utilization)
        .expect("bearing");
    doc.design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Transient;
    if let Some(lc) = doc.footings[0].load_cases.first_mut() {
        lc.design_situation = semio_s_artifact_norm_en1997_model::SituationChoice::Transient;
    }
    let u_t = check_project(&doc)
        .checks
        .iter()
        .find(|c| c.id.contains("bearing"))
        .map(|c| c.utilization)
        .expect("bearing");
    assert!(
        (u_p - u_t).abs() > 0.02,
        "BS-P vs BS-T must change utilization; u_p={u_p} u_t={u_t}"
    );
    let p_p = resolve_params(DesignApproach::Da2, AnnexChoice::De, "bsP");
    let p_t = resolve_params(DesignApproach::Da2, AnnexChoice::De, "bsT");
    assert!(p_p.gamma_g > p_t.gamma_g);
    assert!(p_p.gamma_q > p_t.gamma_q);
    assert!(u_p > u_t, "higher γ under BS-P ⇒ higher utilization");
}

#[test]
fn embedded_footing_does_not_credit_unverified_passive_resistance() {
    let mut doc = compliant_demo();
    doc.annex = AnnexChoice::De;
    doc.design_approach = semio_s_artifact_norm_en1997_model::ApproachChoice::Da2;
    {
        let footing = doc.footings.first_mut().expect("footing");
        footing.width = 2.0;
        footing.length = 2.0;
        footing.embedment = 2.5;
        if let Some(lc) = footing.load_cases.first_mut() {
            lc.vertical_permanent = 300_000.0;
            lc.variable_actions[0].vertical = 50_000.0;
            lc.horizontal_permanent = 160_000.0;
            lc.variable_actions[0].horizontal = 20_000.0;
            lc.moment_permanent = 10_000.0;
            lc.variable_actions[0].moment = 0.0;
        }
    }
    let layer = doc.layers.first().cloned().expect("layer");
    let approach = parse_design_approach(doc.design_approach.as_str());
    let p = resolve_params(approach, doc.annex, doc.design_situation.as_str());
    let (footing, v_k) = (&doc.footings[0], doc.footings[0].load_cases[0].vertical_permanent);
    let r_base = part_1::sliding_resistance_with_params(layer.phi_prime_deg, 0.0, v_k, footing.width * footing.length, &p, 0.0, 0.0, layer.gamma, false);
    let r_pass = part_1::sliding_resistance_with_params(layer.phi_prime_deg, 0.0, v_k, footing.width * footing.length, &p, footing.embedment, footing.length, layer.gamma, true);
    assert!(r_pass > r_base + 1.0, "passive must increase R_h; base={r_base} pass={r_pass}");
    let h_target = 0.5 * (r_base + r_pass);
    {
        let lc = &mut doc.footings[0].load_cases[0];
        lc.horizontal_permanent = h_target / p.gamma_g;
        lc.variable_actions[0].horizontal = 0.0;
    }
    let h_d = p.gamma_g * doc.footings[0].load_cases[0].horizontal_permanent;
    assert!(h_d > r_base, "without passive should be over-utilized; H={h_d} R={r_base}");
    assert!(h_d <= r_pass, "with the secured share of E_p,k it should pass; H={h_d} R={r_pass}");
    let report = check_project(&doc);
    let sliding = report.checks.iter().find(|c| c.id.contains("sliding") && c.id.contains("footing")).expect("sliding");
    assert_eq!(sliding.status, CheckStatus::UnverifiedBasis, "drained interface friction requires evidence; u={}", sliding.utilization);
    assert!(sliding.utilization > 1.0, "project estimate must not credit unsupported passive resistance");
}

#[test]
fn settlement_oedometric_has_no_hardcoded_influence() {
    let layers = compliant_demo().layers;
    let (s, gov) = part_1::settlement_oedometric_m(&layers, 2.5, 2.5, 1.5, 88_000.0);
    assert!(s > 0.0 && s < 0.05, "s={s}");
    assert!(!gov.is_empty());
    let s2 = part_1::settlement_m(&layers, 2.5, 88_000.0, 0.3);
    assert!(s2 > 0.0);
}

#[test]
fn pile_shaft_worked_example() {
    let r_s = part_1::shaft_resistance_n(0.7, 0.6, 80_000.0, 12.0);
    assert!((r_s / 1000.0 - 1266.69).abs() < 0.1, "R_s={}", r_s / 1000.0);
}

#[test]
fn pile_correlation_n2() {
    assert_eq!(part_1::pile_correlation_factors(2), (1.35, 1.27));
}

#[test]
fn investigation_depth_rule() {
    use semio_s_artifact_norm_en1997_checks::part_2::min_investigation_depth_m;
    assert!((min_investigation_depth_m(1.5) - 6.0).abs() < 1e-9, "z_a = max(6 m, 3 b_F)");
    assert!((min_investigation_depth_m(4.0) - 12.0).abs() < 1e-9);
}

#[test]
fn compliant_demo_passes() {
    assert_compliant_up_to_the_basis(&check_project(&compliant_demo()));
}

#[test]
fn noncompliant_demo_has_failures_with_remedies() {
    let report = check_project(&noncompliant_demo());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.len() >= 4, "expected multiple fails, got {}", fails.len());
    for f in &fails {
        assert!(!f.remedies.is_empty(), "fail {} missing remedies", f.id);
    }
}

#[test]
fn remedy_law_footing_width_clears_bearing_or_improves() {
    let mut doc = noncompliant_demo();
    let before = check_project(&doc);
    let fail = before.failing().find(|c| c.id.contains("bearing")).expect("bearing fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("width")).expect("width remedy");
    apply_remedy_required(&mut doc, &remedy.target.path, remedy.required.value);
    let after = check_project(&doc);
    let after_check = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert_verdict_up_to_the_basis(after_check, CheckStatus::Pass);
}

#[test]
fn remedy_law_investigation_depth_clears() {
    let mut doc = noncompliant_demo();
    let before = check_project(&doc);
    let fail = before.failing().find(|c| c.id.contains("investigation")).expect("investigation fail");
    let remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("investigationDepth")).expect("depth remedy");
    apply_remedy_required(&mut doc, &remedy.target.path, remedy.required.value);
    let after = check_project(&doc);
    let after_check = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert_verdict_up_to_the_basis(after_check, CheckStatus::Pass);
}

#[test]
fn remedy_law_pile_length_clears_compression() {
    let mut doc = noncompliant_demo();
    if let Some(p) = doc.piles.first_mut() {
        p.test_profiles.clear();
        p.alpha_s = 0.7;
        p.diameter = 0.6;
        p.unit_shaft_resistance = 80_000.0;
        p.unit_base_resistance = 2_000_000.0;
        p.length = 6.0;
        p.count = 1;
        p.compression_permanent = 1_200_000.0;
        p.variable_actions[0].compression = 400_000.0;
    }
    let before = check_project(&doc);
    let fail = before.failing().find(|c| c.id.contains("compression")).expect("pile compression fail");
    let length_remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("length"));
    let count_remedy = fail.remedies.iter().find(|r| r.applicable && r.target.path.contains("count"));
    if let Some(r) = length_remedy {
        apply_remedy_required(&mut doc, &r.target.path, r.required.value);
    }
    let mid = check_project(&doc);
    if !mid.checks.iter().find(|c| c.id == fail.id).is_some_and(clears_up_to_the_basis) {
        let fail2 = mid.failing().find(|c| c.id == fail.id).or_else(|| mid.failing().find(|c| c.id.contains("compression"))).expect("still failing");
        let r = fail2.remedies.iter().find(|r| r.applicable && r.target.path.contains("count")).or(count_remedy).expect("count remedy");
        apply_remedy_required(&mut doc, &r.target.path, r.required.value);
    }
    let after = check_project(&doc);
    let after_check = after.checks.iter().find(|c| c.id == fail.id).expect("same check");
    assert!(clears_up_to_the_basis(after_check), "pile compression must Pass; u={}", after_check.utilization);
    assert_verdict_up_to_the_basis(after_check, CheckStatus::Pass);
}

#[test]
fn settlement_remedy_targets_governing_layer_id_path() {
    let report = check_project(&noncompliant_demo());
    let fail = report.failing().find(|c| c.id.contains("settlement")).expect("settlement fail");
    assert!(
        fail.remedies.iter().any(|r| r.target.path.contains("layers[id=") && r.target.path.contains("oedometricModulus")),
        "expected layers[id=…].oedometricModulus remedy, got {:?}",
        fail.remedies.iter().map(|r| r.target.path.clone()).collect::<Vec<_>>()
    );
}

#[test]
fn field_meta_enum_choices_are_localized() {
    use semio_s_artifact_norm_en1997_checks::lookup_field_meta;
    let meta = lookup_field_meta("designSituation").expect("meta");
    let choices = meta.choices().expect("choices");
    assert!(choices.iter().any(|c| c.value == "persistent" && c.label_en == "Persistent (BS-P)" && c.label_de == "Ständig (BS-P)"));
    assert!(lookup_field_meta("piles[].testProfiles[].shaftResistance").is_some());
    assert!(lookup_field_meta("retainingWalls[].stemThickness").is_some());
    assert!(lookup_field_meta("slopes[].governingLayerId").is_some());
    assert!(lookup_field_meta("upliftCases[].variableActions[].destabilizing").is_some());
    assert!(lookup_field_meta("piles[].variableActions[].category").is_some_and(|meta| meta.choices().is_some_and(|choices| choices.len() == 18)));
    assert!(lookup_field_meta("footings[].loadCases[].designSituation").is_some());
}

#[test]
fn empty_collections_are_not_applicable() {
    let mut doc = En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.footings.clear();
    doc.piles.clear();
    doc.retaining_walls.clear();
    doc.slopes.clear();
    doc.uplift_cases.clear();
    let report = check_project(&doc);
    assert!(report.checks.iter().any(|c| c.status == CheckStatus::NotApplicable));
}

/// 🧮️ The combination of EN 1997 against the shared EN 1990 vectors (`📇️registry/🧮️combination-vectors`), with the factors of the vectors. All variable loads of a case form one load case with the ψ0 of the vectors, an accidental load is one more action with the ψ0 of the category `other`; the targets this cannot reach are listed with the value it gives in the fixture `🧮️combination-vectors`, the same list the Python oracle reads.
#[test]
fn the_combination_agrees_with_the_shared_vectors() {
    use semio_s_artifact_norm_en1997_checks::{combine_footing, combined_variable, design_maximum, equilibrium_effects, pile_axial_actions, resolve_upl_params, uplift_variable, AnnexParams, FootingActions, UplParams, VariableShare};
    use semio_s_artifact_norm_en1997_model::{PileVariableAction, UpliftVariableAction, VariableActionCategory};
    use std::collections::{BTreeMap, BTreeSet};
    type Target = (String, String, String, &'static str);
    let shared: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../📇️registry/🧮️combination-vectors/🧫️fixtures/🔣️.json")).expect("vectors");
    let limits: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️combination-vectors/🔣️.json")).expect("limits");
    let rows = |value: &serde_json::Value| value.as_array().expect("list").clone();
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_owned();
    let number = |value: &serde_json::Value| value.as_f64().expect("number");
    let side = |name: &str| ["max", "min", "utilisation"].into_iter().find(|side| *side == name).expect("side");
    let skipped: Vec<String> = rows(&limits["situations"]).iter().map(|row| text(&row["situation"])).collect();
    let listed: BTreeMap<Target, f64> = rows(&limits["targets"]).iter().map(|row| ((text(&row["case"]), text(&row["situation"]), text(&row["target"]), side(&text(&row["side"]))), number(&row["own"]))).collect();
    let (ultimate, equal) = (&shared["factors"]["fundamental"], &shared["factors"]["equilibrium"]);
    let base = resolve_params(DesignApproach::Da2, AnnexChoice::En, "bsP");
    let equ = UplParams { gamma_equ_dst: number(&equal["permanentSup"]), gamma_equ_stb: number(&equal["permanentInf"]), gamma_equ_q: number(&equal["variable"]), ..resolve_upl_params(AnnexChoice::En, "bsP") };
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🔣️.json")).expect("schema");
    let categories: Vec<VariableActionCategory> = rows(&schema["$defs"]["VariableActionCategory"]["enum"]).into_iter().map(|name| serde_json::from_value(name).expect("category")).collect();
    let category = |psi: f64| *categories.iter().find(|category| semio_s_plugin_norm_compliance::ndp_number(category.psi_0_entry(), AnnexChoice::En) == psi).expect("category with this value");
    let demo = compliant_demo();
    let (mut met, mut compared, mut axial_cases) = (BTreeSet::new(), 0usize, 0usize);
    for case in rows(&shared["cases"]) {
        let of_class = |class: &str| rows(&case["loads"]).iter().filter(|load| load["class"] == class).map(|load| text(&load["id"])).collect::<Vec<String>>();
        let (fixed, variable) = (of_class("permanent"), of_class("variable"));
        let share = |effect: &str, load: &str| number(&rows(&case["effects"]).iter().find(|row| row["id"] == effect).expect("effect")["characteristic"][load]);
        for expected in rows(&case["situations"]) {
            let situation = text(&expected["situation"]);
            if skipped.contains(&situation) {
                continue;
            }
            let (gamma_g, gamma_q) = if situation == "fundamental" { (number(&ultimate["permanentSup"]), number(&ultimate["variable"])) } else { (1.0, 1.0) };
            let p = AnnexParams { gamma_g, gamma_q, ..base };
            let acting: Vec<&serde_json::Value> = case["loads"].as_array().expect("loads").iter().filter(|load| load["class"] == "variable" || (situation == "accidental" && load["class"] == "accidental")).collect();
            let other = semio_s_plugin_norm_compliance::ndp_number("ndp.en1990.psi.variable_other.0", AnnexChoice::En);
            let shares = |vertical: Option<&str>, moment: Option<&str>| {
                let effect = |name: Option<&str>, load: &serde_json::Value| name.map_or(0.0, |name| share(name, &text(&load["id"])));
                acting.iter().map(|load| VariableShare { vertical: effect(vertical, load), horizontal: 0.0, moment: effect(moment, load), horizontal_l: 0.0, moment_l: 0.0, psi_0: load["psi"][0].as_f64().unwrap_or(other) }).collect::<Vec<_>>()
            };
            let permanent = |name: &str| fixed.iter().map(|id| share(name, id)).sum::<f64>();
            let mut found: BTreeMap<(String, &'static str), f64> = BTreeMap::new();
            for name in rows(&case["effects"]).iter().map(|row| text(&row["id"])) {
                for (side, sign) in [("max", 1.0), ("min", -1.0)] {
                    let value = if situation == "equilibrium" {
                        let signed = |ids: &[String]| ids.iter().map(|id| sign * share(&name, id)).collect::<Vec<f64>>();
                        let (against, holding) = equilibrium_effects(&equ, &signed(&fixed), &signed(&variable));
                        against - holding
                    } else {
                        design_maximum(&p, sign * permanent(&name), combined_variable(&shares(Some(&name), None), |share| sign * share.vertical))
                    };
                    found.insert((name.clone(), side), sign * value);
                }
                if situation != "equilibrium" {
                    let parts = shares(Some(&name), None);
                    let mut pile = demo.piles[0].clone();
                    (pile.compression_permanent, pile.tension_permanent) = (permanent(&name), 0.0);
                    pile.variable_actions = parts.iter().enumerate().map(|(at, share)| PileVariableAction { id: format!("a{at}"), category: category(share.psi_0), compression: share.vertical, tension: 0.0 }).collect();
                    let (compression, tension) = pile_axial_actions(&p, &pile, AnnexChoice::En);
                    assert!((compression - found[&(name.clone(), "max")].max(0.0)).abs() < 1e-9 && (tension + found[&(name.clone(), "min")].min(0.0)).abs() < 1e-9, "pile {name}: {compression}, {tension}");
                    let mut uplift = demo.uplift_cases[0].clone();
                    uplift.variable_actions = parts.iter().enumerate().map(|(at, share)| UpliftVariableAction { id: format!("a{at}"), category: category(share.psi_0), destabilizing: share.vertical }).collect();
                    assert!((uplift_variable(&uplift, AnnexChoice::En) - combined_variable(&parts, |share| share.vertical)).abs() < 1e-9, "uplift {name}");
                    axial_cases += 1;
                }
            }
            for item in rows(&case["interactions"]) {
                let (axial, bending) = (number(&item["weights"]["N-base"]), number(&item["weights"]["M-base"]));
                let signed = FootingActions { v: permanent("N-base"), h: 0.0, m: permanent("M-base"), hl: 0.0, ml: 0.0 };
                let governing = combine_footing(&p, &signed, &shares(Some("N-base"), Some("M-base"))).iter().map(|actions| axial * actions.v + bending * actions.m).fold(f64::NEG_INFINITY, f64::max);
                found.insert((text(&item["id"]), "max"), governing);
            }
            for (name, resistance) in expected["resistances"].as_object().expect("resistances") {
                let of = |side: &'static str| found[&(name.clone(), side)];
                let utilisation = (of("max") / number(&resistance["positive"])).max(-of("min") / number(&resistance["negative"]));
                found.insert((name.clone(), "utilisation"), utilisation);
            }
            for ((name, side), value) in found {
                let right = number(match side {
                    "utilisation" => &expected["utilisations"][&name],
                    _ if expected["effects"].get(&name).is_some() => &expected["effects"][&name][side]["value"],
                    _ => &expected["interactions"][&name]["value"],
                });
                let target = (text(&case["id"]), situation.clone(), name, side);
                let known = listed.get(&target).copied();
                assert!((value - known.unwrap_or(right)).abs() < 1e-9, "{target:?}: {value} instead of {right}");
                assert!(known.is_none() || (value - right).abs() > 1e-3, "{target:?} is reached: remove it from the list");
                if known.is_some() {
                    met.insert(target);
                } else {
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(met.len(), listed.len(), "every listed target exists");
    assert_eq!(compared, 54);
    assert_eq!(axial_cases, 22);
}
