//! 🧪️ Construction thresholds against their shared neutral fixture.
use semio_s_artifact_norm_din4108_checks::part_3::construction_cases::*;
use semio_s_plugin_norm_compliance::ndp_common;

#[path = "../../../🧪️tests/📎️registry-rows/🦀️.rs"]
mod registry_rows;

#[path = "../../../🧪️tests/🔽️offered-choices/🦀️.rs"]
mod offered_choices;

#[test]
fn drying_reserve_balance_reaches_design_catalogue() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINA-10").unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/💧reserve/balance.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let mut case = Din4108Cases::new_document_case(&entry, row["id"].as_str().unwrap());
        for (key, value) in [("method", "balance"), ("element", "wall"), ("justification", "documented calculation")] { case.values.texts.insert(format!("reserve_{key}"), value.into()); }
        for key in ["panel", "condensation", "basis", "plane"] { case.values.texts.insert(format!("reserve_{key}"), row[key].as_str().unwrap().into()); }
        for key in ["mc", "mev"] { case.values.numbers.insert(format!("reserve_{key}"), row[key].as_f64().unwrap()); }
        let expected = match row["expected"].as_str().unwrap() { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, expected, "{row}");
    }
}

#[test]
fn a_met_limit_that_only_the_program_knows_stays_open() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::{seed, CaseCatalogue};
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let mut opened = 0;
    for entry in Din4108Cases::entries() {
        let case = seed::<Din4108Cases>(&entry, "seeded");
        let compared = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        let judged = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(compared.len(), judged.len(), "{}", entry.id);
        for (before, after) in compared.iter().zip(&judged) {
            if before.status == CheckStatus::Pass && !Din4108Cases::rests_on_a_known_limit(entry.id) {
                opened += 1;
                assert_eq!(after.status, CheckStatus::UnverifiedBasis, "{}", entry.id);
                for text in [&after.explanation.en, &after.explanation.de] {
                    assert!(text.contains(entry.clause) || (!after.ndps().is_empty() && after.ndps().iter().all(|id| text.contains(id.as_str()))), "{}: {text}", entry.id);
                }
            } else {
                assert_eq!((before.status, before.utilization, &before.explanation), (after.status, after.utilization, &after.explanation), "{}", entry.id);
            }
        }
    }
    assert!(opened > 0, "no seeded case meets a limit");
}

#[test]
fn masonry_cladding_case_matches_neutral_boundaries() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINA-28").unwrap();
    for row in include_str!("../../📇️catalogue/masonry-cladding.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, fields[0]);
        for (index, key) in [(1, "route"), (2, "basis"), (3, "evidence")] { case.values.texts.insert(format!("masonry_cladding_{key}"), fields[index].into()); }
        for (index, key) in [(4, "joint"), (5, "opening")] { if let Ok(value) = fields[index].parse() { case.values.numbers.insert(format!("masonry_cladding_{key}"), value); } }
        let expected = match fields[6] { "true" => CheckStatus::Pass, "false" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, expected, "{row}");
    }
}

#[test]
fn roof_diffusion_exception_is_available_in_the_case_catalogue() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let catalogue = Din4108Cases::entries();
    let entry = catalogue.iter().find(|entry| entry.id == "DINA-11").expect("D-40 design case");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/💧roof-diffusion/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut case = Din4108Cases::new_document_case(entry, "roof");
        for key in ["element", "figure", "basis", "route", "water"] {
            if let Some(value) = row[key].as_str() {
                case.values.texts.insert(format!("diffusion_{key}"), value.to_owned());
            }
        }
        for key in ["layer3", "layer4"] {
            if let Some(value) = row[key].as_f64() {
                case.values.numbers.insert(format!("diffusion_{key}_sd"), value);
            }
        }
        let result = Din4108Cases::compared(entry, AnnexChoice::De, &case);
        assert_eq!(result.len(), 1, "{row}");
        let expected = if row["expected"] == true { CheckStatus::Info } else { CheckStatus::UnverifiedBasis };
        assert_eq!(result[0].status, expected, "{row}");
    }
}

#[test]
fn construction_thresholds_match_neutral_fixtures() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/📐annex-a-constructions/🔣️.json")).unwrap();
    for case in cases["attic"].as_array().unwrap() {
        let [area, openings, upper, insulation, air_seal, fraction] = serde_json::from_value::<[f64; 6]>(case["inputs"].clone()).unwrap();
        let outcome = attic_ceiling_limits(ndp_common, AtticCeiling {
            attic_area_m2: area,
            ventilation_openings_m2: openings,
            upper_sd_m: upper,
            insulation_sd_m: insulation,
            airtight_layer_sd_m: air_seal,
            room_side_resistance_fraction: fraction,
        }).map(|limits| limits.meets_limits);
        assert_eq!(outcome, case["outcome"].as_bool(), "{case}");
    }
    for case in cases["perimeter"].as_array().unwrap() {
        assert_eq!(perimeter_slab_limit(ndp_common, case[0].as_f64().unwrap()), case[1].as_bool(), "{case}");
    }
    for case in cases["wall"].as_array().unwrap() {
        let sd = case[1].as_f64().unwrap_or(f64::NAN);
        assert_eq!(interior_wall_limit(ndp_common, case[0].as_f64().unwrap(), sd), case[2].as_bool(), "{case}");
    }
    for case in cases["roof_table3"].as_array().unwrap() {
        let [outboard, inboard, fraction] = serde_json::from_value::<[f64; 3]>(case["inputs"].clone()).unwrap();
        assert_eq!(unventilated_roof_limit(ndp_common, outboard, inboard, fraction), case["outcome"].as_bool(), "{case}");
    }
    for row in cases["slab"].as_array().unwrap() {
        assert_eq!(internal_slab_sd_recommendation(ndp_common, row[0].as_f64().unwrap()), row[1].as_bool(), "{row}");
    }
}

#[test]
fn variable_vapour_control_roofs_have_independent_evidence_results() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-12").unwrap();
    let status = |key: &str| match key { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
    for row in include_str!("../variable-roof-sd.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        case.values.texts.insert("variable_roof_figure".into(), c[0].into());
        case.values.texts.insert("variable_roof_basis".into(), "confirmed".into());
        for (index, key) in ["wet_rh", "wet_sd", "dry_rh", "dry_sd", "room_r", "total_r"].into_iter().enumerate() {
            if let Ok(value) = c[index + 1].parse() { case.values.numbers.insert(format!("variable_roof_{key}"), value); }
        }
        let without_report = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert!(without_report.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
        case.values.texts.insert("variable_roof_report".into(), "Roof design and lab test".into());
        let results = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        let expected = c[7..].iter().filter(|value| **value != "-").map(|value| status(*value)).collect::<Vec<_>>();
        assert_eq!(results.iter().map(|result| result.status).collect::<Vec<_>>(), expected, "{row}");
    }
}

#[test]
fn inverted_roof_resistance_is_scoped_to_documented_light_construction() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-13").unwrap();
    for row in include_str!("../inverted-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        case.values.texts.insert("inverted_roof_basis".into(), "confirmed".into());
        for (index, key) in ["inverted_roof_mass", "inverted_roof_resistance"].into_iter().enumerate() {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(key.into(), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("inverted_roof_record".into(), "Roof assembly evidence".into());
        let expected = match c[2] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            "not-applicable" => CheckStatus::NotApplicable,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[test]
fn figure14_height_and_cavity_share_remain_separate() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-14").unwrap();
    let status = |key: &str| match key {
        "pass" => CheckStatus::Pass,
        "fail" => CheckStatus::Fail,
        _ => CheckStatus::UnverifiedBasis,
    };
    for row in include_str!("../joist-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        case.values.texts.insert("joist_roof_basis".into(), "confirmed".into());
        case.values.texts.insert("joist_roof_cover".into(), c[2].into());
        for (index, key) in [(0, "joist_roof_height"), (1, "joist_roof_share"), (3, "joist_roof_absorptance"), (4, "joist_roof_layer2_sd"), (5, "joist_roof_layer4_sd"), (6, "joist_roof_layer3_sd")] {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(key.into(), value); }
        }
        case.values.texts.insert("joist_roof_layer3_record".into(), c[7].into());
        let without_record = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert!(without_record.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
        case.values.texts.insert("joist_roof_record".into(), "Roof assembly evidence".into());
        let assessments = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert_eq!(assessments.iter().map(|result| result.status).collect::<Vec<_>>(), [status(c[8]), status(c[9]), status(c[10]), status(c[11])], "{row}");
    }
}

#[test]
fn figure12_roof_limits_require_assembly_evidence() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-15").unwrap();
    for row in include_str!("../under-rafter-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        case.values.texts.insert("under_rafter_basis".into(), "confirmed".into());
        for (index, key) in ["under_rafter_outboard_sd", "under_rafter_insulation_sd", "under_rafter_room_share"].into_iter().enumerate() {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(key.into(), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("under_rafter_record".into(), "Roof assembly evidence".into());
        let expected = match c[3] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[test]
fn figure11_fixed_layer_and_cover_limits_require_documented_retrofit() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-16").unwrap();
    for row in include_str!("../retrofit-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        case.values.texts.insert("retrofit_roof_basis".into(), "confirmed".into());
        case.values.texts.insert("retrofit_roof_cover".into(), c[4].into());
        case.values.texts.insert("retrofit_roof_above_material".into(), c[5].into());
        case.values.texts.insert("retrofit_roof_compression".into(), c[7].into());
        if let Ok(value) = c[6].parse() { case.values.numbers.insert("retrofit_roof_above_thickness".into(), value); }
        for (index, key) in ["underlay_sd", "boards", "wool", "rafters"].into_iter().enumerate() {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(format!("retrofit_roof_{key}"), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("retrofit_roof_record".into(), "Roof assembly evidence".into());
        let expected = match c[8] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[test]
fn figure13_above_structure_criteria_and_vapour_routes() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-17").unwrap();
    let status = |key: &str| match key { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail,
        "warning" => CheckStatus::Warning,
        "not-applicable" => CheckStatus::NotApplicable, _ => CheckStatus::UnverifiedBasis };
    for row in include_str!("../above-structure-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        for (key, value) in [("basis", "confirmed"), ("route", c[0]), ("timber", c[3]), ("cover", c[5])] {
            case.values.texts.insert(format!("above_roof_{key}"), value.into());
        }
        for (index, key) in [(1, "sd"), (2, "insulation_sd"), (4, "share"), (6, "waterproofing_sd")] {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(format!("above_roof_{key}"), value); }
        }
        let without_record = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert!(without_record.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
        case.values.texts.insert("above_roof_record".into(), "Roof assembly evidence".into());
        let assessments = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert_eq!(assessments.iter().map(|result| result.status).collect::<Vec<_>>(), [status(c[7]), status(c[8]), status(c[9]), status(c[10])], "{row}");
    }
}

#[test]
fn fibre_rafter_figures_have_distinct_documented_limits() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-18").unwrap();
    for row in include_str!("../fibre-rafter-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        for (key, value) in [("basis", "confirmed"), ("figure", c[0]), ("underlay", c[1]), ("cover", c[8])] {
            case.values.texts.insert(format!("fibre_roof_{key}"), value.into());
        }
        for (index, key) in ["underlay_sd", "above_r", "airtight_sd", "cavity", "inside_r", "inside_sd"].into_iter().enumerate() {
            if let Ok(value) = c[index + 2].parse() { case.values.numbers.insert(format!("fibre_roof_{key}"), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("fibre_roof_record".into(), "Roof assembly evidence".into());
        let expected = match c[9] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[test]
fn rigid_foam_figures_apply_material_and_roof_colour_branches() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-19").unwrap();
    let status = |key: &str| match key { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
    for row in include_str!("../foam-rafter-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        for (key, value) in [("basis", "confirmed"), ("figure", c[0]), ("cavity_material", c[1]), ("cover", c[7]), ("rafter_visibility", c[8])] {
            case.values.texts.insert(format!("foam_roof_{key}"), value.into());
        }
        for (index, key) in ["exterior_sd", "foam_sd", "thickness", "cavity_r", "cavity_share"].into_iter().enumerate() {
            if let Ok(value) = c[index + 2].parse() { case.values.numbers.insert(format!("foam_roof_{key}"), value); }
        }
        let without_record = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert!(without_record.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
        case.values.texts.insert("foam_roof_record".into(), "Roof assembly evidence".into());
        let assessments = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert_eq!(assessments.iter().map(|result| result.status).collect::<Vec<_>>(), [status(c[9]), status(c[10]), status(c[11]), status(c[12])], "{row}");
    }
}

#[test]
fn rigid_foam_diffusion_distinguishes_variable_layer_and_room_share() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-20").unwrap();
    let status = |key: &str| match key {
        "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, "info" => CheckStatus::Info, _ => CheckStatus::UnverifiedBasis,
    };
    for row in include_str!("../foam-roof-diffusion.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        for (key, value) in [("basis", "confirmed"), ("figure", c[0]), ("mode", c[1])] {
            case.values.texts.insert(format!("foam_diffusion_{key}"), value.into());
        }
        for (index, key) in ["air_sd", "lining_sd", "room_share"].into_iter().enumerate() {
            if let Ok(value) = c[index + 2].parse() { case.values.numbers.insert(format!("foam_diffusion_{key}"), value); }
        }
        let without_record = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        assert!(without_record.iter().all(|result| result.status == CheckStatus::UnverifiedBasis));
        case.values.texts.insert("foam_diffusion_record".into(), "Roof assembly evidence".into());
        let results = Din4108Cases::compared(&entry, AnnexChoice::De, &case);
        let expected = c[5..].iter().filter(|value| **value != "-").map(|value| status(*value)).collect::<Vec<_>>();
        assert_eq!(results.iter().map(|result| result.status).collect::<Vec<_>>(), expected, "{row}");
    }
}

#[test]
fn timber_frame_wall_routes_require_documented_matching_layers() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-24").unwrap();
    for row in include_str!("../timber-frame-wall.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "wall");
        for (index, key) in ["route", "airtight", "rain_excluded", "flow_blocked"].into_iter().enumerate() {
            case.values.texts.insert(format!("timber_wall_{key}"), c[index].into());
        }
        for (index, key) in [(4, "r"), (5, "sd")] {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(format!("timber_wall_{key}"), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("timber_wall_evidence".into(), "Wall construction evidence".into());
        let expected = match c[6] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[path = "../../🌧️rain/🧪️tests/🦀️.rs"]
mod rain_cases;

#[test]
fn aerated_concrete_roof_lists_only_the_documented_assembly() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-25").unwrap();
    for row in include_str!("../aerated-concrete-roof.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "roof");
        for (index, key) in ["build_up", "waterproofing", "no_vapour", "no_insulation"].into_iter().enumerate() {
            case.values.texts.insert(format!("aac_roof_{key}"), c[index].into());
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("aac_roof_record".into(), "Aerated-concrete roof assessment".into());
        let expected = match c[4] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}

#[test]
fn timber_wall_cladding_and_etics_routes_preserve_distinct_layer_limits() {
    use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-27").unwrap();
    for row in include_str!("../timber-wall-layers.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "wall");
        for (index, key) in [(0, "route"), (1, "outboard_basis"), (5, "joints")] {
            case.values.texts.insert(format!("timber_layers_{key}"), c[index].into());
        }
        for (index, key) in ["inboard_sd", "outboard_sd", "protection_sd"].into_iter().enumerate() {
            if let Ok(value) = c[index + 2].parse() { case.values.numbers.insert(format!("timber_layers_{key}"), value); }
        }
        let status = |case: &semio_s_plugin_norm_compliance::design_case::DesignCase| Din4108Cases::compared(&entry, AnnexChoice::De, case)[0].status;
        assert_eq!(status(&case), CheckStatus::UnverifiedBasis);
        case.values.texts.insert("timber_layers_evidence".into(), "Wall construction evidence".into());
        let expected = match c[6] {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(status(&case), expected, "{row}");
    }
}
