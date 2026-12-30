/// 🌊️ Laws of the variable actions of a load case, a pile and an uplift case (EN 1990 eq. 6.10 and 6.14b) and of the two groundwater tables of a slope.

fn acting(id: &str, category: semio_s_artifact_norm_en1997_model::VariableActionCategory, vertical: f64, horizontal: f64, moment: f64) -> semio_s_artifact_norm_en1997_model::VariableAction {
    semio_s_artifact_norm_en1997_model::VariableAction { id: id.into(), category, vertical, horizontal, moment, horizontal_lengthwise: None, moment_lengthwise: None }
}

/// 🌊️ The compliant document with one load case that holds `actions` beside 400 kN, 20 kN and 30 kNm of permanent load.
fn acted_on(actions: Vec<semio_s_artifact_norm_en1997_model::VariableAction>) -> En1997Snapshot {
    let mut doc = compliant_demo();
    doc.footings.truncate(1);
    doc.footings[0].load_cases.truncate(1);
    doc.footings[0].load_cases[0].variable_actions = actions;
    doc
}

fn footing_verdicts(doc: &En1997Snapshot) -> Vec<(String, CheckStatus, i64)> {
    check_project(doc).checks.into_iter().filter(|c| c.subject.entity_id == doc.footings[0].id).map(|c| (c.id, c.status, (c.utilization * 1e9).round() as i64)).collect()
}

/// 🧮️ Hand values: office (ψ0 0.7) 40 kN and wind (ψ0 0.6) 60 kN lead once each, `60 + 0.7·40 = 88` against `40 + 0.6·60 = 76`; a relieving snow load stays out of the maximum and enters the minimum.
#[test]
fn every_variable_action_leads_once_and_the_others_accompany_it() {
    use semio_s_artifact_norm_en1997_checks::{combined_variable, led_range, variable_shares};
    use semio_s_artifact_norm_en1997_model::VariableActionCategory::{Office, Snow, Wind};
    let doc = acted_on(vec![acting("live", Office, 0.0, 40e3, 0.0), acting("wind", Wind, 0.0, 60e3, 0.0), acting("snow", Snow, 0.0, -10e3, 0.0)]);
    let shares = variable_shares(&doc.footings[0].load_cases[0], AnnexChoice::En);
    assert_eq!(shares.iter().map(|s| s.psi_0).collect::<Vec<_>>(), vec![0.7, 0.6, 0.5]);
    assert!((combined_variable(&shares, |s| s.horizontal) - 88e3).abs() < 1e-6);
    assert!((combined_variable(&shares, |s| -s.horizontal) - 10e3).abs() < 1e-6);
    let (relieving, adverse) = led_range(&shares, 0, |s| s.horizontal);
    assert!((relieving + 5e3).abs() < 1e-6 && (adverse - 76e3).abs() < 1e-6);
}

/// 🛑️ A second variable action raises the sliding demand to `1.35·20 + 1.5·(60 + 0.7·40)` = 159 kN, and the check cites the combination values it used; one action alone reads none.
#[test]
fn a_second_variable_action_enters_the_sliding_check_with_its_combination_value() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory::{Office, Wind};
    let sliding = |doc: &En1997Snapshot| check_project(doc).checks.into_iter().find(|c| c.id.starts_with("en1997.6.5.3.sliding.")).expect("sliding");
    let cites = |check: &semio_s_plugin_norm_compliance::CheckResult| check.ndps().iter().filter(|row| format!("{row:?}").contains("ndp.en1990.psi.")).count();
    let live = acting("live", Office, 150e3, 40e3, 50e3);
    let alone = sliding(&acted_on(vec![live.clone()]));
    let both = sliding(&acted_on(vec![live, acting("wind", Wind, 0.0, 60e3, 0.0)]));
    assert!((alone.computed.value - 87e3).abs() < 1e-3, "{}", alone.computed.value);
    assert!((both.computed.value - 159e3).abs() < 1e-3, "{}", both.computed.value);
    assert_eq!((cites(&alone), cites(&both)), (0, 2));
}

/// ↕️ An action along the length alone accompanies the others as well: `√(87² + (1.5·60)²)` = 125.2 kN without a second action across, and the check cites both combination values.
#[test]
fn a_variable_action_along_the_length_alone_is_combined_and_cited() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory::{Office, Wind};
    let mut wind = acting("wind", Wind, 0.0, 0.0, 0.0);
    wind.horizontal_lengthwise = Some(60e3);
    let doc = acted_on(vec![acting("live", Office, 150e3, 40e3, 50e3), wind]);
    let sliding = check_project(&doc).checks.into_iter().find(|c| c.id.starts_with("en1997.6.5.3.sliding.")).expect("sliding");
    assert!((sliding.computed.value - 87e3_f64.hypot(90e3)).abs() < 1e-3, "{}", sliding.computed.value);
    assert_eq!(sliding.ndps().iter().filter(|row| format!("{row:?}").contains("ndp.en1990.psi.")).count(), 2);
}

/// 🔀️ The order of the variable actions and an action without effect do not change a verdict.
#[test]
fn the_order_of_the_variable_actions_does_not_change_a_verdict() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory::{Office, Snow, Wind};
    let actions = vec![acting("live", Office, 150e3, 40e3, 50e3), acting("wind", Wind, -30e3, 60e3, 80e3), acting("snow", Snow, 60e3, 0.0, -5e3)];
    let reversed = actions.iter().rev().cloned().collect();
    assert_eq!(footing_verdicts(&acted_on(actions)), footing_verdicts(&acted_on(reversed)));
    let live = acting("live", Office, 150e3, 40e3, 50e3);
    assert_eq!(footing_verdicts(&acted_on(vec![live.clone()])), footing_verdicts(&acted_on(vec![live, acting("idle", Wind, 0.0, 0.0, 0.0)])));
}

/// 🧭️ The pruned `(H, M)` pairs keep every extreme of the full enumeration: for eight directions the largest `a·H + b·M` over all present or absent actions is reached.
#[test]
fn the_pruned_pairs_reach_every_extreme_of_the_full_enumeration() {
    use semio_s_artifact_norm_en1997_checks::{variable_pairs, VariableShare};
    let share = |horizontal: f64, moment: f64, psi_0: f64| VariableShare { vertical: 0.0, horizontal, moment, horizontal_l: 0.0, moment_l: 0.0, psi_0 };
    let shares = [share(40.0, -50.0, 0.7), share(-60.0, 20.0, 0.6), share(15.0, 35.0, 0.5), share(5.0, -5.0, 1.0)];
    for lead in 0..shares.len() {
        let pairs = variable_pairs(&shares, lead);
        for (a, b) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 0.0), (0.0, -1.0), (-1.0, 1.0), (-2.0, -0.3)] {
            let value = |(h, m): (f64, f64)| a * h + b * m;
            let full = (0..1usize << shares.len()).map(|set| shares.iter().enumerate().filter(|(at, _)| set >> at & 1 == 1).fold((0.0, 0.0), |(h, m), (at, s)| {
                let factor = if at == lead { 1.0 } else { s.psi_0 };
                (h + factor * s.horizontal, m + factor * s.moment)
            })).map(value).fold(f64::NEG_INFINITY, f64::max);
            let kept = pairs.iter().copied().map(value).fold(f64::NEG_INFINITY, f64::max);
            assert!((full - kept).abs() < 1e-9, "lead {lead}, direction ({a}, {b}): {kept} instead of {full}");
        }
    }
}

/// 🪵️ Hand values of the fixtures `axial-combination-*`: wind leads the office load in compression, `1.35·500 + 1.5·(350 + 0.7·400)` = 1620 kN, and the temperature in tension, `1.35·100 + 1.5·(300 + 0.6·100)` = 675 kN; both checks cite the three combination values.
#[test]
fn a_pile_combines_its_variable_actions_in_compression_and_tension() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/axial-combination-de/🔣️.json")).expect("fixture");
    let checks = check_project(&doc).checks;
    for (id, demand, utilisation) in [("en1997.7.6.2.compression.pile-P1", 1_620e3, 0.993_643), ("en1997.7.6.3.tension.pile-P1", 675e3, 0.653_672)] {
        let check = checks.iter().find(|c| c.id == id).expect(id);
        assert!((check.computed.value - demand).abs() < 1e-3, "{id}: {}", check.computed.value);
        assert!((check.utilization - utilisation).abs() < 1e-5, "{id}: {}", check.utilization);
        assert_eq!(check.ndps().iter().filter(|row| format!("{row:?}").contains("ndp.en1990.psi.")).count(), 3, "{id}");
    }
}

/// 💧️ Hand value of an uplift case: wind leads the office load and the relieving snow stays out, `1.0·500 + 1.5·(250 + 0.7·150)` = 1032.5 kN against `0.9·900` = 810 kN.
#[test]
fn an_uplift_case_combines_its_variable_actions() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/axial-combination-de/🔣️.json")).expect("fixture");
    let check = check_project(&doc).checks.into_iter().find(|c| c.id == "en1997.10.upl.upl-U1").expect("uplift");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!((check.utilization - 1_032.5 / 810.0).abs() < 1e-9, "{}", check.utilization);
}

/// 🎚️ The tension remedy lowers the largest variable action to the value that uses the resistance up with the others still acting.
#[test]
fn the_tension_remedy_of_a_pile_keeps_the_other_actions() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let mut doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/axial-combination-de/🔣️.json")).expect("fixture");
    doc.piles[0].variable_actions[1].tension = 600e3;
    let tension = |doc: &En1997Snapshot| check_project(doc).checks.into_iter().find(|c| c.id == "en1997.7.6.3.tension.pile-P1").expect("tension");
    let check = tension(&doc);
    assert_eq!(check.status, CheckStatus::Fail);
    let remedy = check.remedies.iter().find(|r| r.target.path.contains("variableActions[id=wind].tension")).expect("remedy");
    doc.piles[0].variable_actions[1].tension = remedy.required.value;
    assert!((tension(&doc).utilization - 1.0).abs() < 1e-9, "{}", tension(&doc).utilization);
}

/// 🎚️ The admissible value of one action uses the limit up exactly, and `None` tells that the other actions exceed it without this one.
#[test]
fn the_admissible_share_uses_the_limit_up() {
    use semio_s_artifact_norm_en1997_checks::{admissible_share, combined_variable, VariableShare};
    let share = |horizontal: f64, psi_0: f64| VariableShare { vertical: 0.0, horizontal, moment: 0.0, horizontal_l: 0.0, moment_l: 0.0, psi_0 };
    let mut shares = [share(90.0, 0.7), share(60.0, 0.6)];
    let bound = admissible_share(&shares, 0, 100.0, |s| s.horizontal).expect("room");
    shares[0].horizontal = bound;
    assert!((combined_variable(&shares, |s| s.horizontal) - 100.0).abs() < 1e-9, "{bound}");
    assert_eq!(admissible_share(&shares, 0, 50.0, |s| s.horizontal), None);
}

/// 🪪️ Two variable actions with one id in the same load case fail the integrity check.
#[test]
fn duplicate_variable_action_ids_fail_the_integrity_check() {
    use semio_s_artifact_norm_en1997_model::VariableActionCategory::{Office, Wind};
    let report = check_project(&acted_on(vec![acting("live", Office, 150e3, 40e3, 50e3), acting("live", Wind, 0.0, 60e3, 0.0)]));
    let found = report.checks.iter().find(|c| c.id.contains("integrity.duplicate.variableActions.")).expect("duplicate check");
    assert_eq!(found.status, CheckStatus::Fail);
}

/// 🪪️ Two variable actions with one id on the same pile or in the same uplift case fail the integrity check.
#[test]
fn duplicate_action_ids_of_piles_and_uplift_cases_fail_the_integrity_check() {
    let failures = |doc: &En1997Snapshot| check_project(doc).checks.iter().filter(|c| c.id.contains("integrity.duplicate.variableActions.") && c.status == CheckStatus::Fail).count();
    let mut doc = compliant_demo();
    assert_eq!(failures(&doc), 0);
    let twin = doc.piles[0].variable_actions[0].clone();
    doc.piles[0].variable_actions.push(twin);
    assert_eq!(failures(&doc), 1);
    let twin = doc.uplift_cases[0].variable_actions[0].clone();
    doc.uplift_cases[0].variable_actions.push(twin);
    assert_eq!(failures(&doc), 2);
}

/// 🏷️ Every action category reads a registered combination value between 0 and 1 for both annexes.
#[test]
fn every_action_category_has_a_registered_combination_value() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🔣️.json")).expect("schema");
    let names = schema["$defs"]["VariableActionCategory"]["enum"].as_array().expect("categories").clone();
    assert_eq!(names.len(), 18);
    for name in names {
        let category: semio_s_artifact_norm_en1997_model::VariableActionCategory = serde_json::from_value(name.clone()).expect("category");
        assert_eq!(category.as_str(), name.as_str().expect("text"));
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let psi = semio_s_plugin_norm_compliance::ndp_number(category.psi_0_entry(), annex);
            assert!((0.0..=1.0).contains(&psi), "{name}: {psi}");
        }
    }
}

/// 💧️ The slope check takes the less favourable of the two water tables and names it in both languages: with the level 2 m above the toe of a 6 m slope the horizontal one governs.
#[test]
fn the_less_favourable_water_table_governs_the_slope_and_is_named() {
    use semio_s_artifact_norm_en1997_checks::{catalogue::slopes::WaterTable, governing_water, water_table_words};
    let mut doc = compliant_demo();
    doc.slopes[0].height = 6.0;
    let slope = |doc: &En1997Snapshot| check_project(doc).checks.into_iter().find(|c| c.id == "en1997.11.bishop.slope-S1").expect("slope");
    let governed = slope(&doc);
    assert_eq!(governing_water(&doc, &doc.slopes[0]), WaterTable::Horizontal);
    let (horizontal, parallel) = (water_table_words(WaterTable::Horizontal), water_table_words(WaterTable::Parallel));
    let after = |text: &str, mark: &str| text.split(mark).nth(1).map(str::to_owned).unwrap_or_default();
    assert!(after(&governed.explanation.en, "Governing water table: ").starts_with(&horizontal.en), "{}", governed.explanation.en);
    assert!(after(&governed.explanation.de, "Maßgebender Wasserspiegel: ").starts_with(&horizontal.de), "{}", governed.explanation.de);
    assert!(governed.explanation.en.contains(&parallel.en) && governed.explanation.de.contains(&parallel.de));
    assert_eq!(governed.status, CheckStatus::Fail);
    doc.groundwater_level = 100.0;
    let dry = slope(&doc);
    assert!(dry.computed.value > governed.computed.value, "a dry slope is safer: {} against {}", dry.computed.value, governed.computed.value);
}

/// 🍰️ The slices with standing water equal those of the shared mechanics, and without water all three tables give the same slices.
#[test]
fn the_slices_agree_with_the_shared_mechanics() {
    use semio_s_artifact_norm_en1997_checks::catalogue::slopes::{slices, Circle, WaterTable};
    use semio_s_plugin_norm_mechanics::geotechnics::slope as mechanics;
    let circle = |water, gwl_level| Circle { h: 6.0, beta_deg: 30.0, xc: 6.0, yc: 10.0, r: 11.0, gamma: 18e3, gamma_sat: 20e3, gwl_level, water, ru: 0.0, q: 10e3 };
    let shared = |gwl_level| mechanics::slices(&mechanics::Circle { h: 6.0, beta_deg: 30.0, xc: 6.0, yc: 10.0, r: 11.0, gamma: 18e3, gamma_sat: 20e3, gwl_level, ru: 0.0, q: 10e3 }, 60).expect("slices");
    for (water, level) in [(WaterTable::Standing, 1.5), (WaterTable::Standing, -1e3), (WaterTable::Horizontal, -1e3), (WaterTable::Parallel, -1e3)] {
        let own = slices(&circle(water, level), 60).expect("slices");
        for (ours, theirs) in own.iter().zip(shared(level)) {
            assert!((ours.w - theirs.w).abs() < 1e-6 && (ours.u - theirs.u).abs() < 1e-6 && (ours.thrust, ours.thrust_y) == (theirs.thrust, theirs.thrust_y), "{water:?} at {level}: {ours:?} against {theirs:?}");
        }
    }
}
