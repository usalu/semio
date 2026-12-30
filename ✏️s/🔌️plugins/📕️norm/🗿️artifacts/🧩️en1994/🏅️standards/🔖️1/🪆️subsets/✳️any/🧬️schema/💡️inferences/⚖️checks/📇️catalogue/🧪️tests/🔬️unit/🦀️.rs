use super::*;
use design_case::CaseCatalogue;

fn run(id: &str) {
    let entry = design_case::entry::<En1994Cases>(id).expect("catalogue entry");
    let case = design_case::seed::<En1994Cases>(&entry, "case-test");
    assert!(design_case::issues::<En1994Cases>(&entry, &case.values).is_empty(), "{id}: the example values are valid vocabulary rows");
    assert_eq!(design_case::declared::<En1994Cases>(&entry).len(), entry.inputs.len(), "{id}: every declared input has a vocabulary row");
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert!(!results.is_empty(), "{id}: no result");
    for result in results.iter().filter(|result| result.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable) {
        assert!(!result.clause.section.is_empty() && result.clause.family == entry.part, "{id}: clause link");
        assert!(result.utilization.is_finite() && result.utilization > 0.0, "{id}: utilisation {}", result.utilization);
        assert!(result.subject.path == format!("cases[id={}]", case.id), "{id}: addressed to the case row");
        assert!(!result.id.contains(".input."), "{id}: input issue {}", result.id);
    }
}

/// 🟢️ A row that holds: within its limit, and a pass exactly when every registry row it cites is confirmed.
fn holds(check: &CheckResult) -> bool {
    let confirmed = check.ndps().iter().all(|id| semio_s_plugin_norm_compliance::ndp_is_verified_for(id, check.annex));
    check.utilization <= 1.0 && check.status == if confirmed { CheckStatus::Pass } else { CheckStatus::UnverifiedBasis }
}

/// 🔖️ Every comparison cites what it rests on, and a refused case, which compares nothing, stays open and names its input; only a deflection or frequency against an entered project limit rests on confirmed values alone.
#[test]
fn only_project_limits_on_confirmed_values_pass() {
    for entry in En1994Cases::entries() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            for check in evaluate_design_case(&design_case::seed::<En1994Cases>(&entry, "basis"), annex) {
                if check.status == CheckStatus::NotApplicable {
                    continue;
                }
                if check.id.contains(".input.") {
                    assert!(check.status == CheckStatus::UnverifiedBasis && !check.remedies.is_empty(), "{} is refused without naming its input", check.id);
                    continue;
                }
                assert!(!check.ndps().is_empty(), "{} cites nothing", check.id);
                assert!(check.status != CheckStatus::Pass || matches!(entry.id, "C94-04" | "C94-05" | "C94-09"), "{} passes on {:?}", check.id, check.ndps());
            }
        }
    }
}

macro_rules! entry_tests {
    ($($name:ident => $id:literal),* $(,)?) => { $(#[test] fn $name() { run($id); })* };
}

entry_tests! {
    stud_with_profiled_sheeting => "C94-01",
    patch_loading_with_bending => "C94-02",
    column_load_introduction => "C94-03",
    deflection_simple_span => "C94-04",
    deflection_two_span => "C94-05",
    steel_strength_in_fire => "C94-06",
    sagging_plastic_moment => "C94-07",
    hogging_plastic_moment => "C94-08",
    floor_vibration => "C94-09",
    continuous_beam_ltb => "C94-10",
    creep_and_shrinkage_deflection => "C94-11",
    protected_steel_in_fire => "C94-12",
    partially_encased_columns_by_table_4_6 => "C94-13",
    concrete_filled_columns_by_table_4_7 => "C94-14",
    fully_encased_columns_by_table_4_4 => "C94-15",
}

#[test]
fn the_steel_strength_in_fire_never_passes_on_the_unverified_reduction_table() {
    use semio_s_plugin_norm_compliance::{ndp_is_verified_for, CheckStatus};

    let entry = design_case::entry::<En1994Cases>("C94-06").expect("entry");
    let mut case = design_case::seed::<En1994Cases>(&entry, "steel-in-fire");
    case.values = case.values.with_number("theta_a", 500.0).with_number("sigma_ed", 1e6);
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        let results = evaluate_design_case(&case, annex);
        let ids = crate::catalogue::beam_fire::steel_reduction_ndp_ids();
        assert_eq!(results.len(), 1);
        assert!(ids.iter().all(|id| results[0].ndps().contains(id)), "{:?}", results[0].ndps());
        let expected = if ids.iter().all(|id| ndp_is_verified_for(id, annex)) { CheckStatus::Pass } else { CheckStatus::UnverifiedBasis };
        assert_eq!(results[0].status, expected);
    }
}

/// 🕳️ A load or factor of 0 leaves the case open and names the input; a failure the entered values prove stays, and a zero the label explains changes nothing.
#[test]
fn a_forgotten_load_leaves_a_design_case_open_and_hides_no_failure() {
    use semio_s_plugin_norm_compliance::CheckStatus;

    let assess = |id: &str, set: &[(&str, f64)]| {
        let entry = design_case::entry::<En1994Cases>(id).expect("entry");
        let mut case = design_case::seed::<En1994Cases>(&entry, "forgotten");
        for (key, value) in set {
            case.values = case.values.with_number(key, *value);
        }
        evaluate_design_case(&case, AnnexChoice::De)
    };
    for (id, key) in [("C94-01", "p_ed"), ("C94-02", "f_ed"), ("C94-03", "n_intro"), ("C94-04", "q_line"), ("C94-06", "sigma_ed"), ("C94-07", "m_ed"), ("C94-08", "y_r"), ("C94-09", "psi_vib"), ("C94-10", "m_ed"), ("C94-11", "eps_cs")] {
        let path = format!("cases[id=forgotten].numbers[id={key}].value");
        let checks: Vec<_> = assess(id, &[(key, 0.0)]).into_iter().filter(|c| c.status != CheckStatus::NotApplicable).collect();
        assert!(!checks.is_empty(), "{id}");
        assert!(checks.iter().all(|c| c.status == CheckStatus::Fail || c.status == CheckStatus::UnverifiedBasis && c.remedies.iter().any(|r| r.target.path == path)), "{id} {key}");
    }
    assert!(assess("C94-04", &[("g_line", 0.0), ("q_line", 1.0e6)]).iter().any(|c| c.status == CheckStatus::Fail));
    assert!(assess("C94-01", &[("h_p", 0.0)]).iter().all(|c| c.remedies.iter().all(|r| !r.target.path.contains("h_p"))));
}

#[test]
fn table_4_6_distinguishes_dimension_failure_from_unavailable_classification() {
    use semio_s_plugin_norm_compliance::CheckStatus;

    let entry = design_case::entry::<En1994Cases>("C94-13").unwrap();
    let demo = design_case::seed::<En1994Cases>(&entry, "table-case");
    let assess = |case: &DesignCase| evaluate_design_case(case, AnnexChoice::De);
    assert!(assess(&demo).iter().all(holds));

    let mut narrow = demo.clone();
    narrow.values = narrow.values.with_number("fire_col_width", 0.25);
    assert_eq!(assess(&narrow)[0].status, CheckStatus::Fail);

    let mut insufficient_cover = demo.clone();
    insufficient_cover.values = insufficient_cover.values.with_number("fire_col_ambient_axis", 0.07);
    assert_eq!(assess(&insufficient_cover)[1].status, CheckStatus::Fail);

    let mut unsupported = demo;
    unsupported.values = unsupported.values.with_text("fire_col_rating", "R120");
    assert_eq!(assess(&unsupported)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn table_4_7_handles_unreinforced_tubes_and_unsupported_loads() {
    use semio_s_plugin_norm_compliance::CheckStatus;

    let entry = design_case::entry::<En1994Cases>("C94-14").unwrap();
    let demo = design_case::seed::<En1994Cases>(&entry, "filled-tube");
    let assess = |case: &DesignCase| evaluate_design_case(case, AnnexChoice::De);
    assert_eq!(assess(&demo).len(), 2);
    assert!(assess(&demo).iter().all(holds));

    let mut unreinforced = demo.clone();
    unreinforced.values = unreinforced.values.with_text("fire_col_ext_rating", "R30")
        .with_text("fire_fill_shape", "circular").with_text("fire_fill_rebar", "none")
        .with_number("fire_col_depth", 0.35).with_number("fire_fill_ratio", 0.0)
        .with_number("fire_fill_axis", 0.0).with_number("fire_col_ambient_axis", 0.0)
        .with_number("fire_fill_wall", 0.014);
    assert_eq!(assess(&unreinforced).len(), 1);
    assert!(holds(&assess(&unreinforced)[0]));

    let mut unsupported = demo;
    unsupported.values = unsupported.values.with_text("fire_col_ext_rating", "R180").with_number("fire_col_load_level", 0.60);
    assert_eq!(assess(&unsupported)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn table_4_4_keeps_each_set_of_minimum_dimensions_together() {
    use semio_s_plugin_norm_compliance::CheckStatus;

    let entry = design_case::entry::<En1994Cases>("C94-15").unwrap();
    let mut case = design_case::seed::<En1994Cases>(&entry, "encased-column");
    let assess = |case: &DesignCase| evaluate_design_case(case, AnnexChoice::De);
    assert_eq!(assess(&case).len(), 3);
    assert!(assess(&case).iter().all(holds));

    case.values = case.values.with_text("fire_col_ext_rating", "R120").with_number("fire_enc_steel_cover", 0.05);
    assert!(holds(&assess(&case)[0]));
    case.values = case.values.with_number("fire_col_width", 0.30);
    assert_eq!(assess(&case)[0].status, CheckStatus::Fail);
    case.values = case.values.with_number("fire_enc_bar_diameter", 0.010);
    assert_eq!(assess(&case)[2].status, CheckStatus::Fail);
}

#[test]
fn a_missing_input_is_a_single_open_result() {
    let entry = design_case::entry::<En1994Cases>("C94-01").expect("entry");
    let mut case = design_case::seed::<En1994Cases>(&entry, "case-gap");
    case.values.numbers.remove("p_ed");
    let results = evaluate_design_case(&case, AnnexChoice::En);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
}

/// ⏱️ A fire longer than our time stepping follows is refused with its field and costs no time.
#[test]
fn a_fire_beyond_the_model_is_refused_without_stepping_through_it() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1994Cases>("C94-12").expect("entry");
    let with = |seconds: f64| {
        let mut case = design_case::seed::<En1994Cases>(&entry, "case-long");
        case.values.numbers.insert("t_fire".into(), seconds);
        evaluate_design_case(&case, AnnexChoice::De)
    };
    for seconds in [1e9, f64::MAX] {
        let results = with(seconds);
        assert_eq!(results.len(), 1, "{results:?}");
        assert!(results[0].status == CheckStatus::Fail && results[0].id.ends_with(".t_fire") && results[0].explanation.de.contains("nicht berechnet"), "{results:?}");
    }
    assert!(!with(0.0).is_empty() && !with(1.0).is_empty());
    assert_eq!(crate::catalogue::protected_steel_history_c(f64::MAX, 100.0, 0.02, 0.2, 1000.0, 300.0).len(), 14_401);
}

/// 🔢️ A fraction of a stud or a bar is refused with its field: rounding 1.4 studs per rib to 1 would raise the resistance.
#[test]
fn a_fractional_count_is_refused_and_names_its_input() {
    for (id, key, whole, fraction) in [("C94-01", "n_r", 2.0, [1.4, 1.6]), ("C94-15", "fire_enc_bar_count", 8.0, [4.5, 7.999])] {
        let entry = design_case::entry::<En1994Cases>(id).expect("entry");
        let assess = |value: f64| {
            let mut case = design_case::seed::<En1994Cases>(&entry, "pieces");
            case.values = case.values.with_number(key, value);
            evaluate_design_case(&case, AnnexChoice::De)
        };
        assert!(assess(whole).iter().all(|check| !check.id.contains(".input.")), "{id}");
        for value in fraction {
            let checks = assess(value);
            assert_eq!(checks.len(), 1, "{id} {value}");
            assert!(checks[0].status == CheckStatus::Fail && checks[0].id.starts_with("case.") && checks[0].explanation.de.contains("ganze Zahl"), "{:?} {:?}", checks[0].status, checks[0].explanation);
            assert!(checks[0].remedies.iter().any(|remedy| remedy.target.path == format!("cases[id=pieces].numbers[id={key}].value")), "{id} {value}");
        }
    }
}

/// 🗣️ Whatever single input a case lacks or gets wrong, its refusal reads in both languages and names an input to correct.
#[test]
fn every_refusal_is_bilingual_and_names_an_input() {
    semio_s_plugin_norm_compliance::refusal::law::assert_refusals_are_bilingual_and_name_an_input::<En1994Cases>();
}

#[test]
fn the_demo_cases_cover_every_entry_once() {
    let rows = catalogue_demo_cases();
    let entries = En1994Cases::entries();
    assert_eq!(rows.len(), entries.len());
    assert_eq!(entries.len(), ENTRIES.len());
    for (row, entry) in rows.iter().zip(&entries) {
        assert_eq!(row.entry_id, entry.id);
        assert!(!evaluate_design_case(&DesignCase::from(row), AnnexChoice::De).is_empty());
    }
}

#[test]
fn every_geometry_key_is_a_declared_input_of_its_entry() {
    for entry in En1994Cases::entries() {
        let geometry = entry.geometry.unwrap_or_else(|| panic!("{} declares no geometry", entry.id));
        for key in geometry.keys() {
            assert!(entry.inputs.contains(&key), "{}: geometry key {key} is no input", entry.id);
        }
    }
}

fn utilisation_with(id: &str, key: &str, value: f64) -> f64 {
    let entry = design_case::entry::<En1994Cases>(id).expect("catalogue entry");
    let mut case = design_case::seed::<En1994Cases>(&entry, "case-sweep");
    case.values.numbers.insert(key.into(), value);
    evaluate_design_case(&case, AnnexChoice::En)[0].utilization
}

/// ➖️ The sign of a moment never relieves the patch loading, and bars below the steel section give no resistance over the support.
#[test]
fn no_sign_and_no_impossible_level_makes_a_case_easier() {
    let patch = |m_ed: f64| {
        let entry = design_case::entry::<En1994Cases>("C94-02").expect("entry");
        let mut case = design_case::seed::<En1994Cases>(&entry, "sign");
        case.values = case.values.with_number("m_ed", m_ed);
        evaluate_design_case(&case, AnnexChoice::De).into_iter().map(|check| (check.id, check.utilization, check.status)).collect::<Vec<_>>()
    };
    assert_eq!(patch(-1e6), patch(1e6));
    assert!(patch(-1e6).iter().any(|(_, utilisation, _)| *utilisation > 1.0));
    let entry = design_case::entry::<En1994Cases>("C94-08").expect("entry");
    let mut case = design_case::seed::<En1994Cases>(&entry, "low-bars");
    case.values = case.values.with_number("y_r", 0.3);
    let checks = evaluate_design_case(&case, AnnexChoice::De);
    assert!(checks.len() == 1 && checks[0].id.contains(".input.") && !matches!(checks[0].status, CheckStatus::Pass | CheckStatus::Warning), "{checks:?}");
}

#[test]
fn a_stiffer_floor_beam_lowers_the_vibration_utilisation() {
    assert!(utilisation_with("C94-09", "i_short", 1.2e-3) < utilisation_with("C94-09", "i_short", 6e-4));
}

#[test]
fn a_stiffer_slab_restraint_raises_the_buckling_resistance() {
    assert!(utilisation_with("C94-10", "i2_slab", 2e-4) < utilisation_with("C94-10", "i2_slab", 1e-5));
}

#[test]
fn creep_and_shrinkage_raise_the_deflection() {
    assert!(utilisation_with("C94-11", "phi_t", 3.5) > utilisation_with("C94-11", "phi_t", 0.0));
    assert!(utilisation_with("C94-11", "eps_cs", 5e-4) > utilisation_with("C94-11", "eps_cs", 0.0));
}

#[test]
fn a_thicker_protection_lowers_the_steel_temperature_ratio() {
    assert!(utilisation_with("C94-12", "d_p", 0.04) < utilisation_with("C94-12", "d_p", 0.01));
}

/// 🌡️ The design case stores both temperatures in kelvin and its worked steps name the same temperatures in °C.
#[test]
fn the_protected_steel_case_stores_kelvin_and_reads_degrees_celsius() {
    use semio_s_plugin_norm_compliance::{QuantityKind, UnitId};
    let entry = design_case::entry::<En1994Cases>("C94-12").expect("entry");
    let result = &evaluate_design_case(&design_case::seed::<En1994Cases>(&entry, "case-kelvin"), AnnexChoice::En)[0];
    for quantity in [result.computed, result.limit] {
        assert_eq!(quantity.kind, QuantityKind::Temperature);
        let celsius = format!("= {:.1} °C", UnitId::Celsius.from_si(quantity.value));
        assert!(result.explanation.en.contains(&celsius) && result.explanation.de.contains(&semio_s_plugin_norm_compliance::german_number(&celsius)), "{celsius}: {} | {}", result.explanation.en, result.explanation.de);
    }
    let [steel, critical] = [result.computed, result.limit].map(|quantity| UnitId::Celsius.from_si(quantity.value));
    assert!((result.utilization - (steel / critical).max(if result.status == semio_s_plugin_norm_compliance::CheckStatus::Fail { 1.0 } else { 0.0 })).abs() < 1e-9, "{}", result.utilization);
}

/// 🇩🇪️ The worked steps of every design case write the decimal comma in German and the decimal point in English; the number of a table, figure, equation or clause keeps its point.
#[test]
fn worked_steps_write_the_decimal_comma_in_german() {
    let numbers = |text: &str, mark: char| {
        let words: Vec<&str> = std::iter::once("").chain(text.split_whitespace()).collect();
        let quantity = |pair: &[&str]| {
            let number = pair[1].trim_matches(|c: char| !c.is_ascii_digit());
            let cited = mark == '.' && ["Tabelle", "Tabellen", "Bild", "Gl.", "Abs.", "Abschnitt"].contains(&pair[0].trim_start_matches('('));
            !cited && number.contains(mark) && number.replace(mark, ".").parse::<f64>().is_ok()
        };
        words.windows(2).filter(|pair| quantity(pair)).count()
    };
    let mut written = 0;
    for entry in En1994Cases::entries() {
        for result in evaluate_design_case(&design_case::seed::<En1994Cases>(&entry, "case-comma"), AnnexChoice::En) {
            let (en, de) = (&result.explanation.en, &result.explanation.de);
            assert_eq!((numbers(de, '.'), numbers(en, ',')), (0, 0), "{}: {en} | {de}", result.id);
            written += numbers(de, ',');
        }
    }
    assert!(written > 0);
}

#[test]
fn the_floor_acceleration_is_reported_as_not_modelled_next_to_the_frequency() {
    let entry = design_case::entry::<En1994Cases>("C94-09").expect("entry");
    let results = evaluate_design_case(&design_case::seed::<En1994Cases>(&entry, "case-accel"), AnnexChoice::En);
    let gap = results.iter().find(|result| result.id.contains(".acceleration.")).expect("the acceleration gap is listed");
    assert_eq!(gap.status, semio_s_plugin_norm_compliance::CheckStatus::NotApplicable);
    assert_ne!(results[0].status, semio_s_plugin_norm_compliance::CheckStatus::NotApplicable);
    assert_eq!(results.len(), 2);
}

#[test]
fn insulating_encasement_matches_published_cover_and_mesh_boundaries() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    for line in include_str!("insulating-encasement.tsv").lines().skip(1) {
        let [id, rating, basis, cover, mesh, spacing, diameter, min_cover, max_cover, expected] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let entry = design_case::entry::<En1994Cases>(id).unwrap();
        let mut demo = design_case::seed::<En1994Cases>(&entry, "insulation");
        demo.values = demo.values.with_text("fire_col_ext_rating", rating)
            .with_text(if id == "C94-16" { "fire_ins_beam_basis" } else { "fire_ins_column_basis" }, basis)
            .with_text("fire_ins_mesh", mesh);
        for (key, value) in [
            ("fire_ins_cover", cover), ("fire_ins_spacing", spacing), ("fire_ins_diameter", diameter),
            ("fire_ins_mesh_cover_min", min_cover), ("fire_ins_mesh_cover_max", max_cover),
        ] {
            demo.values = demo.values.with_number(key, value.parse().unwrap());
        }
        let results = evaluate_design_case(&demo, AnnexChoice::De);
        assert!(results.iter().all(|result| !result.id.contains(".input.") || (matches!(result.status, CheckStatus::NotApplicable | CheckStatus::UnverifiedBasis) && result.utilization == 0.0)), "{line}");
        let actual = if results.iter().any(|result| result.id.contains(".input.") || result.status == CheckStatus::NotApplicable) {
            "unavailable"
        } else if results.iter().any(|result| result.status == CheckStatus::Fail) {
            "fail"
        } else if !results.is_empty() && results.iter().all(holds) {
            "pass"
        } else {
            panic!("Unexpected assessment for {line}");
        };
        assert_eq!(actual, expected, "{line}");
    }
}

#[test]
fn beam_fire_tables_require_valid_geometry_deck_and_bar_cover() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let entry = design_case::entry::<En1994Cases>("C94-18").unwrap();
    let mut demo = design_case::seed::<En1994Cases>(&entry, "beam-fire");
    demo.values = demo.values.with_text("fire_beam_basis", "verified").with_text("fire_col_ext_rating", "R90");
    let assess = |case: &DesignCase| evaluate_design_case(case, AnnexChoice::De);
    let checks = assess(&demo);
    assert_eq!(checks.len(), 2);
    assert!(checks.iter().all(holds));

    let mut sample = demo.clone();
    sample.values = sample.values.with_number("fire_beam_ambient_u1", 0.07);
    assert_eq!(assess(&sample)[1].status, CheckStatus::Fail);
    sample = demo.clone();
    sample.values = sample.values.with_number("fire_beam_fy", 460e6);
    assert_eq!(assess(&sample)[0].status, CheckStatus::Fail);
    sample = demo.clone();
    sample.values = sample.values.with_number("fire_beam_as", 0.0);
    assert_eq!(assess(&sample)[0].status, CheckStatus::Fail);
    sample = demo.clone();
    sample.values = sample.values.with_text("fire_beam_deck", "profiled").with_number("fire_beam_deck_coverage", 0.849);
    assert_eq!(assess(&sample)[0].status, CheckStatus::UnverifiedBasis);
    sample.values = sample.values.with_text("fire_beam_deck", "closed_voids");
    assert!(assess(&sample).iter().all(holds));
    sample = demo.clone();
    sample.values = sample.values.with_number("fire_beam_slab", 0.119);
    assert_eq!(assess(&sample)[0].status, CheckStatus::UnverifiedBasis);
    sample = demo;
    sample.values = sample.values.with_number("fire_beam_width", 0.16).with_number("fire_beam_web", 0.01);
    assert_eq!(assess(&sample)[0].status, CheckStatus::UnverifiedBasis);
}

/// 🧱️ A protection that stores too much heat for the formula of the steel temperature is refused at its thickness, and not calculated as cold steel.
#[test]
fn a_protection_beyond_the_formula_is_refused() {
    let entry = design_case::entry::<En1994Cases>("C94-12").expect("entry");
    let mut sample = design_case::seed::<En1994Cases>(&entry, "case-heavy");
    sample.values = sample.values.with_number("am_v", 300.0).with_number("d_p", 0.1).with_number("rho_p", 2300.0);
    let results = evaluate_design_case(&sample, AnnexChoice::En);
    assert!(results.len() == 1 && results[0].status == semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis && results[0].evidence_only && results[0].id == "en1994.c94-12.input.case-heavy", "{results:?}");
    assert!(results[0].remedies.iter().any(|remedy| remedy.target.path == "cases[id=case-heavy].numbers[id=d_p].value") && results[0].explanation.en.contains("at most 0.02") && results[0].explanation.de.contains("höchstens 0,02"), "{results:?}");
}
