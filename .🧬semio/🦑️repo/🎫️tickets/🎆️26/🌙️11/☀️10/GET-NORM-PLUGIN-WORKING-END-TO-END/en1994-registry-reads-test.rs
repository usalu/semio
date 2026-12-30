//! 🔖️ The checks take the numbers of their registry rows from the registry: no such number is a literal in a formula, and every check cites its rows.

use crate::compliance::{basis_of, evaluate};
use semio_s_artifact_norm_en1994_checks::case_catalogue;
use semio_s_artifact_norm_en1994_checks::catalogue::registry_rows as rows;
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_plugin_norm_compliance::{ndp, ndp_is_verified_for, AnnexChoice, NdpEntryAnnex, NdpValue};

const FORMULAS: &str = include_str!("../../⚖️checks/🧮️catalogue/🦀️.rs");
const CHECKS: &str = include_str!("../../⚖️checks/🦀️.rs");
const BEAMS: &str = include_str!("../../🧮️compliance/🏗️beams/🦀️.rs");
const SLABS: &str = include_str!("../../🧮️compliance/🧱️slabs/🦀️.rs");
const VEHICLE: &str = include_str!("../../⚖️checks/🧮️catalogue/🚚️fatigue-vehicle/🦀️.rs");
const FIRE: &str = include_str!("../../🧮️compliance/🔥️fire-and-bridge/🦀️.rs");

/// 🎯️ Every function that uses a row, and the literals in it that equal a row value but mean something else: the guard of a depth, seconds of a minute, a clamp to three lanes.
const READERS: &[(&str, &str, &str, &[f64])] = &[
    (rows::CONNECTION_DEGREE, FORMULAS, "eta_min", &[]),
    (rows::BAR_SPACING, FORMULAS, "max_bar_spacing_m", &[]),
    (rows::BAR_SPACING, FORMULAS, "tabulated_crack_width_m", &[]),
    (rows::BAR_SPACING, BEAMS, "crack_eval", &[]),
    (rows::VARIABLE_DEFLECTION, BEAMS, "deflection", &[]),
    (rows::COLUMN_WALL, CHECKS, "local_buckling_util", &[]),
    (rows::LTB_IMPERFECTION, FORMULAS, "chi_lt", &[]),
    (rows::STUD_STRENGTH, FORMULAS, "material_scope", &[]),
    (rows::STUD_STRENGTH, FORMULAS, "stud_strength_limit_pa", &[]),
    (rows::STUD_STRENGTH, BEAMS, "geometry", &[]),
    (rows::PATCH_RESISTANCE, FORMULAS, "patch_loading", &[]),
    (rows::PATCH_RESISTANCE, FORMULAS, "patch_interaction", &[]),
    (rows::REBAR_STRESS, FORMULAS, "rebar_stress_limit_pa", &[]),
    (rows::REBAR_STRESS, BEAMS, "crack_eval", &[]),
    (rows::REBAR_STRESS, BEAMS, "tension_stiffening", &[]),
    (rows::SHEAR_BUCKLING, CHECKS, "shear_buckling_util", &[]),
    (rows::SHEETING_DEFLECTION, SLABS, "evaluate_slab", &[]),
    (rows::SLAB_THICKNESS, SLABS, "evaluate_slab", &[0.05]),
    (rows::SLAB_TOP_REINFORCEMENT, SLABS, "evaluate_slab", &[]),
    (rows::SLAB_SHEAR, FORMULAS, "slab_vertical_shear", &[]),
    (rows::SLAB_SHEAR, FORMULAS, "slab_punching", &[]),
    (rows::STUD_SPACING, FORMULAS, "stud_spacing_maximum", &[]),
    (rows::STUD_SPACING, FORMULAS, "stud_spacing_rule", &[]),
    (rows::STUD_SPACING, CHECKS, "stud_spacing_limits_m", &[]),
    (rows::STRAINS, FORMULAS, "standard", &[]),
    (rows::CRITICAL_TEMPERATURE, FORMULAS, "critical_temperature_c", &[]),
    (rows::SLAB_INSULATION, FIRE, "evaluate_fire", &[60.0]),
    (rows::DAMAGE_EQUIVALENCE, VEHICLE, "crossing", &[]),
    (rows::DAMAGE_EQUIVALENCE, VEHICLE, "factor_spans_m", &[]),
    (rows::DAMAGE_EQUIVALENCE, VEHICLE, "traffic", &[]),
    (rows::DAMAGE_EQUIVALENCE, VEHICLE, "steel_factor", &[]),
    (rows::DAMAGE_EQUIVALENCE, VEHICLE, "stud_factor", &[]),
    (rows::DAMAGE_EQUIVALENCE, FIRE, "beyond", &[]),
    (rows::FATIGUE_DETAILS, CHECKS, "steel_detail_category_pa", &[]),
    (rows::FATIGUE_DETAILS, CHECKS, "steel_curve", &[]),
    (rows::STUD_FATIGUE, CHECKS, "stud_curve", &[]),
    (rows::TRAFFIC_LANES, FORMULAS, "lm1_lane", &[3.0]),
    (rows::TRAFFIC_LANES, FORMULAS, "notional_lanes", &[3.0]),
    (rows::TRAFFIC_LANES, FORMULAS, "lm1_simple_span_effects", &[]),
];

/// 🔖️ The check families and design cases whose verdict rests on a row; the damage equivalence factors count only for ranges that are not entered, see `the_equivalence_row_is_cited_only_where_the_vehicle_counts`.
const CITED: &[(&str, &[&str], &[&str])] = &[
    (rows::CONNECTION_DEGREE, &["6.6.1.2.etamin"], &[]),
    (rows::BAR_SPACING, &["7.4.crack"], &[]),
    (rows::VARIABLE_DEFLECTION, &["7.3.1.deflection-variable"], &[]),
    (rows::COLUMN_WALL, &["6.7.1.scope"], &[]),
    (rows::LTB_IMPERFECTION, &["6.4.ltb", "6.2.1.reversal"], &["C94-10"]),
    (rows::STUD_STRENGTH, &["3.materials", "6.6.3.1.prd", "6.6.2.perstud", "6.6.1.2.etamin", "2.6.8.3.stud"], &[]),
    (rows::PATCH_RESISTANCE, &["6.4.patch"], &["C94-02"]),
    (rows::REBAR_STRESS, &["7.4.crack", "7.4.3.tension-stiffening"], &[]),
    (rows::SHEAR_BUCKLING, &["6.2.2.vpl", "6.2.2.4.vm-sagging", "6.2.2.4.vm", "2.lm1"], &[]),
    (rows::SHEETING_DEFLECTION, &["9.3.sheeting"], &[]),
    (rows::SLAB_THICKNESS, &["9.8.sls"], &[]),
    (rows::SLAB_TOP_REINFORCEMENT, &["9.8.sls"], &[]),
    (rows::SLAB_SHEAR, &["9.7.5.vrd", "9.7.6.punching"], &[]),
    (rows::STUD_SPACING, &["6.6.5.5.spacing"], &[]),
    (rows::STRAINS, &["6.2.1.4.mkappa"], &[]),
    (rows::CRITICAL_TEMPERATURE, &["1-2.4.3.theta"], &["C94-06"]),
    (rows::SLAB_INSULATION, &["1-2.slab.insulation"], &[]),
    (rows::DAMAGE_EQUIVALENCE, &[], &[]),
    (rows::FATIGUE_DETAILS, &["2.6.8.2.delta-sigma"], &[]),
    (rows::STUD_FATIGUE, &["2.6.8.3.stud"], &[]),
    (rows::TRAFFIC_LANES, &["2.lm1"], &[]),
];

/// 📏️ The body of `fn name` between its outer braces, without the text of string literals.
fn body(source: &str, name: &str) -> String {
    let start = source.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no function {name}"));
    let open = start + source[start..].find(" {\n").unwrap_or_else(|| panic!("no body of {name}"));
    let (mut depth, mut quoted, mut escaped, mut out) = (0, false, false, String::new());
    for c in source[open..].chars() {
        match (quoted, c) {
            (true, _) if escaped => escaped = false,
            (true, '\\') => escaped = true,
            (_, '"') => quoted = !quoted,
            (true, _) => {}
            (false, _) => {
                out.push(c);
                depth += i32::from(c == '{') - i32::from(c == '}');
                if depth == 0 && c == '}' {
                    return out;
                }
            }
        }
    }
    panic!("{name} does not end")
}

/// 🔢️ The number literals of a body; tuple fields and digits inside names are none.
fn literals(body: &str) -> Vec<f64> {
    let chars: Vec<char> = body.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let (mut found, mut i) = (Vec::new(), 0);
    while i < chars.len() {
        if !digit(i) || (i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_' || (chars[i - 1] == '.' && !(i > 1 && chars[i - 2] == '.')))) {
            i += 1;
            continue;
        }
        let start = i;
        while digit(i) || (chars.get(i) == Some(&'_') && digit(i + 1)) || (chars.get(i) == Some(&'.') && digit(i + 1)) {
            i += 1;
        }
        if chars.get(i) == Some(&'e') && (digit(i + 1) || (chars.get(i + 1) == Some(&'-') && digit(i + 2))) {
            i += 2;
            while digit(i) {
                i += 1;
            }
        }
        found.push(chars[start..i].iter().filter(|c| **c != '_').collect::<String>().parse().expect("a number literal"));
    }
    found
}

/// 📚️ The numbers of a row in both annexes, in its own unit and in SI.
fn row_numbers(id: &str) -> Vec<f64> {
    [AnnexChoice::En, AnnexChoice::De]
        .into_iter()
        .flat_map(|annex| match ndp(id).expect("a registered row").value(annex) {
            NdpValue::Number(value) => vec![value],
            _ => rows::parts(id, annex).into_iter().flat_map(|(name, values)| name.parse().ok().into_iter().chain(values)).collect(),
        })
        .flat_map(|value| [value, value * 1e-3, value * 1e3, value * 1e6])
        .collect()
}

#[test]
fn every_row_holds_numbers_the_formulas_can_read_and_is_not_confirmed() {
    assert_eq!(CITED.iter().map(|(id, ..)| *id).collect::<Vec<_>>(), rows::ROWS);
    for id in rows::ROWS {
        let numbers = row_numbers(id);
        assert!(!numbers.is_empty() && numbers.iter().all(|value| value.is_finite()), "{id}: {numbers:?}");
        assert!([AnnexChoice::En, AnnexChoice::De].into_iter().all(|annex| !ndp_is_verified_for(id, annex)), "{id}");
        let entry = ndp(id).expect("a registered row");
        assert!(id == rows::TRAFFIC_LANES || entry.value(AnnexChoice::En) == entry.value(AnnexChoice::De), "{id} is read without an annex");
    }
}

#[test]
fn the_literal_scan_finds_numbers_and_skips_text_fields_and_names() {
    let source = "fn probe(x: f64) -> f64 {\n    let a_20 = \"L/300\"; w[0].1 * 1e-3 + 0.05_f64 + 240e3 - m2 * 7.5\n}\n";
    assert_eq!(literals(&body(source, "probe")), [0.0, 1e-3, 0.05, 240e3, 7.5]);
}

#[test]
fn no_number_of_a_registry_row_is_a_literal_in_a_formula() {
    assert!(rows::ROWS.iter().all(|id| READERS.iter().any(|(row, ..)| row == id)), "a row without a reader");
    for (id, source, name, meant) in READERS {
        let numbers = row_numbers(id);
        for literal in literals(&body(source, name)) {
            let structural = [0.0, 1.0, 2.0, 1e3, 1e6].contains(&literal) || meant.contains(&literal);
            assert!(structural || !numbers.iter().any(|value| (value - literal).abs() <= 1e-9 * literal.abs()), "{name} holds {literal} of {id}");
        }
    }
}

#[test]
fn every_check_cites_the_registry_rows_it_rests_on() {
    let documents = [En1994Snapshot::example(AnnexChoice::De), En1994Snapshot::example(AnnexChoice::En), En1994Snapshot::bridge_girder(), En1994Snapshot::full_showcase()];
    let checks: Vec<_> = documents.iter().flat_map(|document| evaluate(document).checks).collect();
    let demo: Vec<_> = case_catalogue::catalogue_demo_cases().iter().flat_map(|case| case_catalogue::evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(case), AnnexChoice::De)).collect();
    for (row, families, entries) in CITED {
        for family in *families {
            assert!(basis_of(&format!("en1994.{family}.probe")).contains(row), "{family} does not cite {row}");
            let prefix = format!("en1994.{family}.");
            for check in checks.iter().filter(|check| check.id.starts_with(&prefix)) {
                assert!(check.ndps().iter().any(|id| id == row), "{} does not cite {row}: {:?}", check.id, check.ndps());
            }
        }
        for entry in *entries {
            let prefix = format!("en1994.{}.", entry.to_ascii_lowercase());
            let found: Vec<_> = demo.iter().filter(|check| check.id.starts_with(&prefix)).collect();
            assert!(!found.is_empty() && found.iter().all(|check| check.ndps().iter().any(|id| id == row)), "{entry} does not cite {row}");
        }
    }
}

#[test]
fn the_equivalence_row_is_cited_only_where_the_vehicle_counts() {
    let entered = En1994Snapshot::bridge_girder();
    let mut computed = entered.clone();
    computed.beams[0].actions.iter_mut().filter(|a| a.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue).for_each(|a| (a.delta_sigma_k_pa, a.delta_tau_k_pa) = (0.0, 0.0));
    for (document, cited) in [(entered, false), (computed, true)] {
        let checks = evaluate(&document).checks;
        for id in ["en1994.2.6.8.2.delta-sigma.beam-B1", "en1994.2.6.8.3.stud.beam-B1"] {
            let check = checks.iter().find(|check| check.id == id).expect(id);
            assert_eq!(check.ndps().iter().any(|row| row == rows::DAMAGE_EQUIVALENCE), cited, "{id}: {:?}", check.ndps());
        }
    }
}
