use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_norm_en1991_checks::{part_1_2, part_1_4, part_2};
use semio_s_artifact_norm_en1991_examples::example_subjects::{de_accidental_variants, de_bridge_compliant, en_fire_parametric_compliant, de_office_compliant, multi_fail_noncompliant};
use semio_s_artifact_norm_en1991_inferences::evaluate;
use semio_s_artifact_norm_en1991_model::{AccidentalCase, AccidentalImpact, En1991Snapshot, FireMode, WindFace};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport, CheckStatus};

fn find<'a>(report: &'a CheckReport, id: &str) -> &'a semio_s_plugin_norm_compliance::CheckResult { report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("missing check {id}: {:?}", report.checks.iter().map(|c| &c.id).collect::<Vec<_>>())) }

#[semio_framework_async_macros::async_test]
async fn unknown_inputs_fail_with_a_remedy_instead_of_a_silent_default() {
    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.wind_zone = 0;
    doc.snow_zone = "9".into();
    doc.construction_activity = "dancing".into();
    doc.thermal_element_type = "bridge7".into();
    doc.floors[0].category = "Q9".into();
    doc.self_weight_elements[0].material = "unobtainium".into();
    let report = evaluate(&doc);
    for id in ["en1991.input.windZone", "en1991.input.snowZone", "en1991.input.constructionActivity", "en1991.input.thermalElementType", "en1991.input.floors.office-l1.category", "en1991.input.selfWeightElements.slab-rc.material"] {
        let check = find(&report, id);
        assert_eq!(check.status, CheckStatus::Fail, "{id}");
        assert!(!check.remedies.is_empty(), "{id}");
    }
    assert!(report.checks.iter().all(|c| !c.id.starts_with("en1991.1-4.wind.")), "no wind pressure from an unknown zone");
    assert!(report.checks.iter().all(|c| c.id != "en1991.1-1.imposed.office-l1"));
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn terrain_fire_curve_group_and_class_inputs_are_validated() {
    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.terrain_category = 9;
    assert_eq!(find(&evaluate(&doc), "en1991.input.terrainCategory").status, CheckStatus::Fail);
    let mut fire = en_fire_parametric_compliant();
    fire.fire_mode = FireMode::Nominal;
    fire.fire_curve = semio_s_artifact_norm_en1991_model::part_1_2::FireCurve::Parametric;
    assert_eq!(find(&evaluate(&fire), "en1991.input.fireCurve").status, CheckStatus::Fail);
    let mut bridge = de_bridge_compliant();
    bridge.bridge_load_group = String::new();
    assert_eq!(find(&evaluate(&bridge), "en1991.input.bridgeLoadGroup").status, CheckStatus::Fail);
    let mut crane = En1991Snapshot::example(AnnexChoice::De);
    crane.crane_claimed = true;
    crane.crane_class = "HC9".into();
    assert_eq!(find(&evaluate(&crane), "en1991.input.craneClass").status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn wind_suction_is_checked_with_the_signed_coefficient_and_both_internal_pressures() {
    let doc = de_office_compliant();
    let mut suction = doc.clone();
    suction.wind_faces = vec![WindFace { id: "facade-a".into(), zone: "A".into(), z: 8.0, c_pe10: -1.2, c_pe1: -1.4, c_pi: 0.2, c_s: 1.0, c_d: 1.0, loaded_area: 10.0, assumed_wp: 10_000.0 }];
    let report = evaluate(&suction);
    let check = find(&report, "en1991.1-4.wind.facade-a");
    let ze = suction.height;
    let qp = part_1_4::peak_velocity_pressure_pa(AnnexChoice::De, suction.wind_zone, suction.terrain_category, ze, 25.0, suction.air_density, suction.orography_factor, suction.mixed_terrain_upwind, suction.mixed_terrain_distance, suction.coast_or_island, suction.altitude, suction.height).expect("valid site");
    assert!((check.computed.value - qp * 1.4).abs() < 1e-6 * qp, "{} vs {}", check.computed.value, qp * 1.4);
    assert!(check.computed.value > qp * 1.2);
}

#[semio_framework_async_macros::async_test]
async fn failing_checks_exceed_one_and_warning_is_reachable() {
    let report = evaluate(&multi_fail_noncompliant());
    for check in report.checks.iter().filter(|c| c.status == CheckStatus::Fail) { assert!(!check.remedies.is_empty(), "{}", check.id); }
    for check in report.checks.iter().filter(|c| c.status == CheckStatus::Fail) { assert!(check.utilization > 1.0 || check.id.starts_with("en1991.input."), "{} has utilisation {}", check.id, check.utilization); }
    assert!(report.worst_utilization() > 1.0, "{}", report.worst_utilization());
    let mut tight = En1991Snapshot::example(AnnexChoice::De);
    let partitions = find(&evaluate(&tight), "en1991.1-1.partitions.office-l1").clone();
    assert!(partitions.utilization > 0.95 && partitions.utilization <= 1.0, "partitions are assumed exactly at the allowance");
    assert_eq!(partitions.status, CheckStatus::UnverifiedBasis, "the unverified allowance outranks the near-limit warning");
    tight.silo_claimed = true;
    tight.silo_kind = "tank".into();
    let id = "en1991.4.tank";
    tight.assumed_silo_pressure = tight.silo_bulk_density * tight.silo_height / 0.97;
    let near = evaluate(&tight);
    assert!(find(&near, id).ndps().is_empty(), "the hydrostatic pressure rests on no registry entry");
    assert_eq!(find(&near, id).status, CheckStatus::Warning, "a value that rests on no registry entry still warns near its limit");
    assert!(near.summary.warning >= 1);
}

#[semio_framework_async_macros::async_test]
async fn every_impact_and_explosion_of_a_case_is_evaluated() {
    let mut doc = de_accidental_variants();
    doc.accidental_cases = vec![AccidentalCase {
        id: "multi".into(),
        impact: vec![AccidentalImpact { vehicle_mass: 1500.0, vehicle_speed: 15.0, assumed_force: 400_000.0 }, AccidentalImpact { vehicle_mass: 30_000.0, vehicle_speed: 10.0, assumed_force: 10_000.0 }],
        explosion: vec![],
    }];
    let report = evaluate(&doc);
    assert_eq!(find(&report, "en1991.1-7.impact.multi.0").status, CheckStatus::UnverifiedBasis, "the vehicle stiffness is an unverified registry value");
    let second = find(&report, "en1991.1-7.impact.multi.1");
    assert_eq!(second.status, CheckStatus::Fail);
    assert!(!second.remedies.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_verdict_cites_the_registry_values_it_rests_on_whatever_check_ran_before_it() {
    let bridge = evaluate(&de_bridge_compliant());
    for (id, ndp) in [
        ("en1991.2.lm1-tandem", "ndp.en1991.2.alpha-q."),
        ("en1991.2.lm1-tandem-position", "ndp.en1991.2.lm1-axle-spacing"),
        ("en1991.2.lm1-udl", "ndp.en1991.2.alpha-q-udl."),
        ("en1991.2.lm2", "ndp.en1991.2.alpha-q."),
        ("en1991.2.group.selected", "ndp.en1991.2.alpha-q-udl."),
        ("en1991.2.group.selected", "ndp.en1991.2.footway-gr1a-q"),
        ("en1991.2.footway", "ndp.en1991.2.footway-q"),
        ("en1991.2.lm3", "ndp.en1991.2.lm3-axle"),
        ("en1991.2.lm4", "ndp.en1991.2.lm4-q"),
    ] {
        let check = find(&bridge, id);
        assert!(check.ndps().iter().any(|n| n.starts_with(ndp)), "{id} cites {:?}", check.ndps());
        assert_ne!(check.status, CheckStatus::Pass, "{id}");
    }
    let building = En1991Snapshot::example(AnnexChoice::De);
    let gravity = evaluate(&building);
    for (id, ndp) in [
        ("en1991.1-1.imposed.office-l1", "ndp.en1991.e11.na-table"),
        ("en1991.1-1.floor-force.office-l1", "ndp.en1991.e11.na-table"),
        ("en1991.1-1.concentrated.office-l1", "ndp.en1991.e11.na-table"),
        ("en1991.1-1.self-weight.slab-rc", "ndp.en1991.e11.density"),
        ("en1991.1-6.construction", "ndp.en1991.1-6.construction-load"),
    ] {
        let check = find(&gravity, id);
        assert!(check.ndps().iter().any(|n| n == ndp), "{id} cites {:?}", check.ndps());
        assert_ne!(check.status, CheckStatus::Pass, "{id}");
    }
    assert!(find(&gravity, "en1991.1-1.concentrated.office-l1").ndps().iter().all(|n| n == "ndp.en1991.e11.na-table"), "the concentrated load takes no area reduction");
    let fire = evaluate(&en_fire_parametric_compliant());
    let load = "ndp.en1991.1-2.combustion-factor";
    for id in ["en1991.1-2.gas-temperature", "en1991.1-2.h-net", "en1991.1-2.fire-load", "en1991.1-2.validity"] {
        assert!(find(&fire, id).ndps().iter().any(|n| n == load), "{id} rests on the design fire load: {:?}", find(&fire, id).ndps());
    }
    assert!(find(&fire, "en1991.1-2.opening-factor").ndps().is_empty(), "the opening factor follows from the geometry alone");
}

#[semio_framework_async_macros::async_test]
async fn load_group_two_is_evaluated_and_a_non_governing_group_warns() {
    let mut doc = de_bridge_compliant();
    doc.bridge_load_group = "gr2".into();
    doc.assumed_bridge_footway = 5000.0;
    let report = evaluate(&doc);
    assert!(report.checks.iter().any(|c| c.id == "en1991.2.group.selected"));
    assert!(part_2::group_members("gr2").is_some());
    let mut weak = de_bridge_compliant();
    weak.bridge_load_group = "gr3".into();
    let check = find(&evaluate(&weak), "en1991.2.group.selected").clone();
    assert_ne!(check.status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn zero_degrees_is_a_valid_temperature_input() {
    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.t_max = 15.0;
    doc.t_min = 0.0;
    doc.t_0 = 10.0;
    doc.assumed_delta_t = 10.0;
    let check = find(&evaluate(&doc), "en1991.1-5.thermal").clone();
    assert!((check.computed.value - 10.0).abs() < 1e-9, "{}", check.computed.value);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!(check.explanation.en.contains("Minimum shade air temperature T_min is 0") && check.explanation.de.contains("Minimale Außenlufttemperatur T_min ist 0"));
}

#[semio_framework_async_macros::async_test]
async fn parametric_fire_reports_validity_and_uses_the_full_curve() {
    let report = evaluate(&en_fire_parametric_compliant());
    assert!(report.checks.iter().all(|c| c.status != CheckStatus::Fail), "{:?}", report.checks.iter().filter(|c| c.status == CheckStatus::Fail).map(|c| &c.id).collect::<Vec<_>>());
    let gas = find(&report, "en1991.1-2.gas-temperature");
    assert!(gas.computed.value > 700.0 + 273.15 && gas.computed.value < 1300.0 + 273.15);
    assert!(report.checks.iter().any(|c| c.id == "en1991.1-2.validity"));
}

/// 🕳️ Without the enclosing area the parametric fire rows stay open and name the field, a too small one is an entry error, and an entered one decides the demand.
#[test]
fn the_parametric_fire_rests_on_the_entered_enclosing_area() {
    let with = |area: f64| { let mut document = en_fire_parametric_compliant(); document.fire_enclosing_area = area; evaluate(&document) };
    let missing = with(0.0);
    for id in ["en1991.1-2.gas-temperature", "en1991.1-2.h-net", "en1991.1-2.validity"] {
        let check = find(&missing, id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains("Enclosing area A_t of the fire compartment is 0") && check.explanation.de.contains("Hüllfläche A_t des Brandabschnitts ist 0"), "{id}: {}", check.explanation.en);
        assert!(check.remedies.iter().any(|remedy| remedy.target.path == "fireEnclosingArea"), "{id}");
    }
    let floor_and_ceiling = 2.0 * en_fire_parametric_compliant().fire_compartment_area;
    assert_eq!(find(&with(floor_and_ceiling), "en1991.input.fireEnclosingArea").status, CheckStatus::Fail);
    let demand = |area: f64| find(&with(area), "en1991.1-2.gas-temperature").computed.value;
    assert!(demand(320.0) > demand(640.0), "a larger enclosing area spreads the same fire load");
}

#[semio_framework_async_macros::async_test]
async fn german_parametric_fire_requires_dedicated_annex_models() {
    let mut document = en_fire_parametric_compliant();
    document.annex = AnnexChoice::De;
    let report = evaluate(&document);
    for (id, basis) in [("en1991.1-2.gas-temperature", "Annex AA"), ("en1991.1-2.fire-load", "Annex BB")] {
        let check = find(&report, id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}: entered fire data is never reported as absent");
        assert_eq!(check.clause.part, basis);
    }
    assert!(!report.complies());
}

#[semio_framework_async_macros::async_test]
async fn nominal_fire_uses_the_iso_834_curve() {
    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.fire_mode = FireMode::Nominal;
    doc.fire_duration = 3600.0;
    doc.assumed_gas_temperature = 1300.0;
    let check = find(&evaluate(&doc), "en1991.1-2.gas-temperature").clone();
    assert!((check.computed.value - (945.3 + 273.15)).abs() < 0.1, "{}", check.computed.value);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert_eq!(*check.ndps(), ["ndp.en1991.e12.firecurves"]);
    doc.assumed_gas_temperature = 1000.0;
    assert_eq!(find(&evaluate(&doc), "en1991.1-2.gas-temperature").status, CheckStatus::Fail);
}

#[semio_framework_async_macros::async_test]
async fn rail_load_models_are_checked_with_an_unverified_basis_and_the_tandem_must_stand_on_the_deck() {
    let mut doc = de_bridge_compliant();
    doc.rail_alpha = 1.21;
    let report = evaluate(&doc);
    let axle = find(&report, "en1991.2.rail.lm71-axle");
    assert!((axle.limit.value - 250_000.0).abs() < 1e-6 || (axle.computed.value - 1.21 * 250_000.0).abs() < 1e-6, "{axle:?}");
    assert_eq!(axle.status, CheckStatus::Fail);
    doc.assumed_rail_lm71 = 1.21 * 250_000.0;
    let covered = find(&evaluate(&doc), "en1991.2.rail.lm71-axle").clone();
    assert_eq!(covered.status, CheckStatus::UnverifiedBasis);
    assert!(covered.unverified_basis());
    doc.rail_alpha = 1.05;
    assert_eq!(find(&evaluate(&doc), "en1991.input.railAlpha").status, CheckStatus::Fail);
    let mut off = de_bridge_compliant();
    off.bridge_tandem_x = off.bridge_span + 5.0;
    let check = find(&evaluate(&off), "en1991.2.lm1-tandem-position").clone();
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(!check.remedies.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn crane_runway_and_silo_geometry_are_checked_with_remedies_and_flagged_unverified_values() {
    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.crane_claimed = true;
    doc.silo_claimed = true;
    let report = evaluate(&doc);
    let position = find(&report, "en1991.3.crane-position");
    assert_eq!((position.status, position.utilization), (CheckStatus::Info, 0.0), "an entered position is no verdict");
    doc.crane_x = doc.crane_runway_length - doc.crane_wheel_base / 4.0;
    let off = find(&evaluate(&doc), "en1991.3.crane-position").clone();
    assert_eq!(off.status, CheckStatus::Fail);
    assert!(!off.remedies.is_empty());
    doc.crane_x = 15.0;
    doc.crane_wheel_base = doc.crane_runway_length + 1.0;
    assert_eq!(find(&evaluate(&doc), "en1991.3.crane-position").status, CheckStatus::Fail);
    let mut silo = En1991Snapshot::example(AnnexChoice::De);
    silo.silo_claimed = true;
    assert_eq!(find(&evaluate(&silo), "en1991.4.silo-hydraulic-radius").status, CheckStatus::Info);
    assert_eq!(find(&evaluate(&silo), "en1991.4.silo-hopper").status, CheckStatus::UnverifiedBasis);
    silo.silo_diameter = 8.0;
    let mismatch = find(&evaluate(&silo), "en1991.4.silo-hydraulic-radius").clone();
    assert_eq!(mismatch.status, CheckStatus::UnverifiedBasis);
    assert!(mismatch.explanation.en.contains("silo diameter") && mismatch.explanation.de.contains("Silodurchmesser"), "{:?}", mismatch.explanation);
    assert!(!mismatch.remedies.is_empty());
    silo.silo_eccentricity = silo.silo_diameter;
    let eccentric = find(&evaluate(&silo), "en1991.4.silo-eccentricity").clone();
    assert_eq!(eccentric.status, CheckStatus::Fail);
    assert!(!eccentric.remedies.is_empty());
    silo.silo_hopper_angle_deg = 95.0;
    assert_eq!(find(&evaluate(&silo), "en1991.4.silo-hopper").status, CheckStatus::Fail);
}

/// 🚧 A calculation model outside its range gives no verdict: the rows that rest on it stay open without a comparison, however low or high the assumed value is.
#[test]
fn rows_of_a_model_outside_its_range_stay_open() {
    use semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_snapshot_json;
    let path = fixture_path!("../..").join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome/outside-models/🔣️.json");
    let low = decode_en1991_snapshot_json(&std::fs::read_to_string(path).expect("document")).expect("snapshot");
    let mut high = low.clone();
    (high.assumed_gas_temperature, high.assumed_h_net, high.assumed_silo_pressure, high.assumed_silo_patch, high.assumed_silo_wall_friction) = (5_000.0, 1.0e9, 1.0e9, 1.0e9, 1.0e9);
    high.local_fires[0].assumed_flux = 1.0e9;
    high.internal_explosions[0].assumed_pressure = 1.0e9;
    for document in [&low, &high] {
        let report = evaluate(document);
        for id in ["1-2.gas-temperature", "1-2.h-net", "1-2.validity", "1-2.local-flux.lf-wide", "1-7.gas-explosion.hall", "1-7.gas-explosion.cabinet", "4.dust-vent-area.de-strong", "4.silo-pressure", "4.silo-patch", "4.silo-wall-friction", "4.silo-discharge", "4.silo-discharge-friction"] {
            let check = find(&report, &format!("en1991.{id}"));
            assert_eq!((check.status, check.utilization), (CheckStatus::UnverifiedBasis, 0.0), "{id}");
            assert!(!check.explanation.en.is_empty() && check.explanation.en != check.explanation.de, "{id} gives its reason in both languages");
        }
        assert!(!find(&report, "en1991.1-2.validity").remedies.is_empty() && !find(&report, "en1991.4.dust-vent-area.de-strong").remedies.is_empty());
    }
}

/// 📖 Every number of these registry rows is read where it is used: the functions name no literal of the same value, and a German value would need the annex choice.
#[test]
fn limits_of_the_models_are_read_from_the_registry() {
    const PARTS: &str = include_str!("../../⚖️checks/🧱️parts/🦀️.rs");
    const FIRE: &str = include_str!("../../⚖️checks/📇️catalogue/🔥️fire/🦀️.rs");
    const SNOW: &str = include_str!("../../⚖️checks/📇️catalogue/❄️snow/🦀️.rs");
    const ACTIONS: &str = include_str!("../../⚖️checks/📇️catalogue/🌡️actions/🦀️.rs");
    let value = |id: &str| {
        let entry = semio_s_plugin_norm_compliance::ndp(&format!("ndp.en1991.{id}")).unwrap_or_else(|| panic!("{id} is registered"));
        assert!(id.starts_with("1-4.prob-") || matches!(entry.na_de, semio_s_plugin_norm_compliance::NdpValue::Unset), "{id} has a German value: read it with the annex");
        let semio_s_plugin_norm_compliance::NdpValue::Number(number) = entry.recommended else { panic!("{id} holds a number") };
        number
    };
    let parametric = ["1-2.parametric-o-min", "1-2.parametric-o-max", "1-2.parametric-qtd-min", "1-2.parametric-qtd-max", "1-2.parametric-area-max", "1-2.parametric-height-max", "1-2.parametric-b-min", "1-2.parametric-b-max"];
    let (length, wind) = (["1-3.drift-length-min", "1-3.drift-length-max"], ["1-4.prob-shape", "1-4.prob-exponent"]);
    let slenderness = ["4.slenderness-retaining-max", "4.slenderness-squat-max", "4.slenderness-slender-min"];
    let reads: [(&str, &str, &[&str]); 20] = [
        (PARTS, "parametric_bounds", &parametric),
        (include_str!("../../🦀️.rs"), "parametric_fire_ranges", &parametric),
        (FIRE, "e12_02", &parametric),
        (PARTS, "local_fire_bounds", &["1-2.local-diameter-max", "1-2.local-power-max"]),
        (include_str!("../../🧷️wave3-rows/🦀️.rs"), "check_local_fire", &["1-2.local-diameter-max", "1-2.local-power-max"]),
        (PARTS, "drift_density_n_m3", &["1-3.snow-density"]),
        (PARTS, "obstruction_mu", &["1-3.snow-density"]),
        (PARTS, "drift_mu_w_reading", &["1-3.snow-density"]),
        (PARTS, "drift_length_bounds_m", &length),
        (PARTS, "drift_length_m", &length),
        (include_str!("../../🦀️.rs"), "snow_profile_stations", &length),
        (include_str!("../../🧱️collection-checks/🦀️.rs"), "check_roof_drift", &length),
        (SNOW, "e13_06", &length),
        (PARTS, "return_period_probability_max", &["1-3.snow-probability-max"]),
        (PARTS, "return_period_factor", &["1-3.snow-probability-max"]),
        (ACTIONS, "e16_01", &["1-3.snow-probability-max"]),
        (PARTS, "c_prob_parameters", &wind),
        (PARTS, "c_prob", &wind),
        (PARTS, "is_retaining", &["4.slenderness-retaining-max"]),
        (PARTS, "slenderness_class", &slenderness),
    ];
    for (source, function, ids) in reads {
        let start = source.find(&format!("fn {function}(")).unwrap_or_else(|| panic!("{function} exists"));
        let body = &source[start..];
        let end = ["\n\n", "\n    ///", "\n///"].iter().filter_map(|mark| body.find(mark)).min().unwrap_or(body.len());
        let code: String = body[..end].split('"').step_by(2).collect::<Vec<_>>().join(" ");
        let literals: Vec<f64> = code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).filter(|word| word.starts_with(|c: char| c.is_ascii_digit())).map(|word| word.trim_end_matches("_f64").replace('_', "")).filter_map(|word| word.parse().ok()).collect();
        for id in ids {
            assert!(!literals.contains(&value(id)), "{function} names the number of {id} as a literal: {literals:?}");
        }
    }
    let curve = semio_s_plugin_norm_compliance::ndp(part_1_2::PARAMETRIC_CURVE_NDP).expect("curve row");
    let semio_s_plugin_norm_compliance::NdpValue::Text(formula) = curve.recommended else { panic!("the curve row holds its formula as text") };
    for number in ["1325", "0.324", "0.2t", "0.204", "1.7t", "0.472", "19t", "0.2e-3", "625", "250"] {
        assert!(formula.contains(number), "the formula of the registry holds {number}");
    }
}

/// 🔖 Every row a registry limit decides cites that limit, whether the model applies or not.
#[test]
fn rows_cite_the_registry_limits_of_their_model() {
    use semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_snapshot_json;
    let report = |name: &str| {
        let path = fixture_path!("../..").join(format!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome/{name}/🔣️.json"));
        evaluate(&decode_en1991_snapshot_json(&std::fs::read_to_string(path).expect("document")).expect("snapshot"))
    };
    let ranges = ["1-2.parametric-o-min", "1-2.parametric-o-max", "1-2.parametric-qtd-min", "1-2.parametric-qtd-max", "1-2.parametric-area-max", "1-2.parametric-height-max", "1-2.parametric-b-min", "1-2.parametric-b-max"];
    let curve = [&ranges[..], &["1-2.parametric-curve"]].concat();
    let local = ["1-2.local-diameter-max", "1-2.local-power-max"];
    let drift = ["1-3.snow-density", "1-3.drift-length-min", "1-3.drift-length-max"];
    let wind = ["1-4.prob-shape", "1-4.prob-exponent"];
    let retaining = ["4.slenderness-retaining-max"];
    let janssen: Vec<(&str, &[&str])> = ["4.silo-pressure", "4.silo-patch", "4.silo-wall-friction", "4.silo-discharge", "4.silo-discharge-friction", "4.silo-class"].map(|row| (row, &retaining[..])).to_vec();
    let fire: Vec<(&str, &[&str])> = vec![("1-2.gas-temperature", &curve[..]), ("1-2.h-net", &curve[..]), ("1-2.validity", &ranges[..])];
    let families: Vec<(&str, &[&str])> = vec![("1-2.local-flux.fire-1", &local[..]), ("1-3.snow.roof-main", &drift[..]), ("1-3.snow-guard.guard-1", &drift[..1]), ("1-3.roof-step-drift.rs-2", &drift[..]), ("1-3.roof-parapet-drift.rs-2", &drift[..]), ("1-6.stage-wind.short", &wind[..]), ("1-6.stage-wind.long", &wind[..])];
    for (name, rows) in [("families-pass", [families, janssen.clone()].concat()), ("parametric-fire-pass", fire.clone()), ("outside-models", [fire, janssen, vec![("1-2.local-flux.lf-wide", &local[..])]].concat())] {
        let report = report(name);
        for (row, ids) in rows {
            let check = find(&report, &format!("en1991.{row}"));
            for id in ids {
                assert!(check.ndps().iter().any(|cited| *cited == format!("ndp.en1991.{id}")), "{name}: {row} cites {id}: {:?}", check.ndps());
            }
        }
        let tank = report.checks.iter().find(|check| check.id == "en1991.4.tank");
        assert!(tank.is_none_or(|check| check.ndps().is_empty()), "a tank rests on no slenderness");
    }
}

/// 🕳️ Changes the full showcase under the recommended values, whose collections all hold rows, with an office category of their table and a roof surface on a face of its roof, and returns the reports before and after with `*` in the ids replaced by the changed row.
fn emptied(change: impl Fn(&mut En1991Snapshot) -> String, input: &str, demand: &str) -> (CheckReport, CheckReport, String, String) {
    let mut document = En1991Snapshot::full_showcase();
    document.annex = AnnexChoice::En;
    document.floors[0].category = "B".into();
    document.wind_faces.push(WindFace { id: format!("{}-f", document.roofs[0].id), zone: "F".into(), ..document.wind_faces[0].clone() });
    document.roof_surfaces[0].face = document.wind_faces.last().expect("a face").id.clone();
    let before = evaluate(&document);
    let row = change(&mut document);
    (before, evaluate(&document), format!("en1991.input.{}", input.replace('*', &row)), format!("en1991.{}", demand.replace('*', &row)))
}

macro_rules! an_empty_input_is_refused {
    ($($name:ident: $change:expr, $input:literal, $demand:literal;)*) => {$(
        #[test]
        fn $name() {
            let (before, after, input, demand) = emptied($change, $input, $demand);
            assert!(before.checks.iter().all(|c| c.id != input), "{input} is raised by a valid document");
            assert!(before.checks.iter().any(|c| c.id == demand), "{demand} is not part of the valid report");
            let refused = find(&after, &input);
            assert_eq!(refused.status, CheckStatus::Fail);
            let text = &refused.remedies.first().expect("a remedy").action;
            assert!(!text.en.is_empty() && !text.de.is_empty() && text.en != text.de, "{input} needs a remedy in both languages");
            assert!(after.checks.iter().all(|c| c.id != demand), "{demand} is still assessed without its input");
        }
    )*};
}

an_empty_input_is_refused! {
    refuses_a_zero_bridge_span: |d| { d.bridge_span = 0.0; String::new() }, "bridgeSpan", "2.lm1-tandem";
    refuses_a_zero_carriageway_width: |d| { d.bridge_lane_width = 0.0; String::new() }, "bridgeLaneWidth", "2.notional-lanes";
    refuses_a_zero_rail_group_span: |d| { d.bridge_span = 0.0; d.rail_load_groups[0].id.clone() }, "railLoadGroups.*.bridgeSpan", "2.rail-group-longitudinal.*";
    refuses_a_zero_footbridge_frequency: |d| { d.footbridges[0].natural_frequency = 0.0; d.footbridges[0].id.clone() }, "footbridges.*.naturalFrequency", "2.footbridge-walking.*";
    refuses_a_zero_lane_width: |d| { d.bridge_lanes[0].width = 0.0; d.bridge_lanes[0].id.clone() }, "bridgeLanes.*.width", "2.lane-width.*";
    refuses_a_zero_floor_area: |d| { d.floors[0].area = 0.0; d.floors[0].id.clone() }, "floors.*.area", "1-1.floor-force.*";
    refuses_a_zero_layer_thickness: |d| { d.self_weight_elements[0].thickness = 0.0; d.self_weight_elements[0].id.clone() }, "selfWeightElements.*.thickness", "1-1.self-weight.*";
    refuses_a_zero_ground_snow_load: |d| { d.en_sk = 0.0; d.roofs[0].id.clone() }, "enSk", "1-3.snow.*";
    refuses_a_zero_roof_exposure: |d| { d.roofs[0].c_e = 0.0; d.roofs[0].id.clone() }, "roofs.*.cE", "1-3.snow.*";
    refuses_a_zero_roof_thermal_coefficient: |d| { d.roofs[0].c_t = 0.0; d.roofs[0].id.clone() }, "roofs.*.cT", "1-3.snow.*";
    refuses_a_zero_snow_guard_roof: |d| { let roof = d.snow_guards[0].roof_id.clone(); d.roofs.iter_mut().filter(|r| r.id == roof).for_each(|r| r.c_e = 0.0); d.snow_guards[0].id.clone() }, "snowGuards.*.cE", "1-3.snow-guard.*";
    refuses_a_zero_roof_surface_extent: |d| { d.roof_surfaces[0].extent = 0.0; d.roof_surfaces[0].id.clone() }, "roofSurfaces.*.extent", "1-4.roof-surface-extent.*";
    refuses_a_zero_air_density: |d| { d.air_density = 0.0; d.wind_faces[0].id.clone() }, "airDensity", "1-4.wind.*";
    refuses_a_zero_basic_wind_velocity: |d| { d.en_vb = 0.0; d.wind_faces[0].id.clone() }, "enVb", "1-4.wind.*";
    refuses_a_zero_building_height: |d| { d.height = 0.0; d.wind_faces[0].id.clone() }, "height", "1-4.wind.*";
    refuses_a_zero_size_factor: |d| { d.wind_faces[0].c_s = 0.0; d.wind_faces[0].id.clone() }, "windFaces.*.cS", "1-4.wind.*";
    refuses_a_zero_dynamic_factor: |d| { d.wind_faces[0].c_d = 0.0; d.wind_faces[0].id.clone() }, "windFaces.*.cD", "1-4.wind.*";
    refuses_a_zero_bridge_wind_site: |d| { d.air_density = 0.0; d.wind_bridges[0].id.clone() }, "windBridges.*.airDensity", "1-4.bridge-wind.*";
    refuses_a_zero_bridge_wind_terrain: |d| { d.terrain_category = 9; d.wind_bridges[0].id.clone() }, "windBridges.*.terrainCategory", "1-4.bridge-wind.*";
    refuses_a_zero_dynamic_element_site: |d| { d.en_vb = 0.0; d.dynamic_elements[0].id.clone() }, "dynamicElements.*.enVb", "1-4.dyn-cscd.*";
    refuses_a_zero_temperature_range: |d| { d.t_max = d.t_min; String::new() }, "tMax", "1-5.thermal";
    refuses_a_zero_thermal_section_range: |d| { d.t_max = d.t_min; d.thermal_sections[0].id.clone() }, "thermalSections.*.tMax", "1-5.section-range.*";
    refuses_a_zero_nominal_fire_duration: |d| { d.fire_mode = FireMode::Nominal; d.fire_curve = semio_s_artifact_norm_en1991_model::part_1_2::FireCurve::Standard; d.fire_duration = 0.0; String::new() }, "fireDuration", "1-2.gas-temperature";
    refuses_a_zero_parametric_fire_duration: |d| { d.fire_mode = FireMode::Parametric; d.fire_duration = 0.0; String::new() }, "fireDuration", "1-2.gas-temperature";
    refuses_a_zero_fire_compartment_area: |d| { d.fire_compartment_area = 0.0; String::new() }, "fireCompartmentArea", "1-2.fire-load";
    refuses_a_zero_fire_compartment_height: |d| { d.fire_mode = FireMode::Parametric; d.fire_compartment_height = 0.0; String::new() }, "fireCompartmentHeight", "1-2.gas-temperature";
    refuses_a_zero_fire_absorptivity: |d| { d.fire_mode = FireMode::Parametric; d.fire_thermal_inertia = 0.0; String::new() }, "fireThermalInertia", "1-2.gas-temperature";
    refuses_a_zero_opening_factor: |d| { d.fire_mode = FireMode::Parametric; d.fire_opening_factor = 0.0; String::new() }, "fireOpeningFactor", "1-2.gas-temperature";
    refuses_a_zero_crane_wheel_base: |d| { d.crane_wheel_base = 0.0; String::new() }, "craneWheelBase", "3.crane-runway";
    refuses_a_zero_hoisting_speed: |d| { d.hoisting_speed = 0.0; String::new() }, "hoistingSpeed", "3.crane-vertical";
    refuses_a_zero_silo_unit_weight: |d| { d.silo_bulk_density = 0.0; String::new() }, "siloBulkDensity", "4.silo-pressure";
    refuses_a_zero_silo_height: |d| { d.silo_height = 0.0; String::new() }, "siloHeight", "4.silo-pressure";
    refuses_a_zero_silo_hydraulic_radius: |d| { d.silo_hydraulic_radius = 0.0; String::new() }, "siloHydraulicRadius", "4.silo-pressure";
    refuses_a_zero_silo_wall_friction: |d| { d.silo_mu = 0.0; String::new() }, "siloMu", "4.silo-wall-friction";
    refuses_a_zero_silo_pressure_ratio: |d| { d.silo_k = 0.0; String::new() }, "siloK", "4.silo-pressure";
    refuses_a_zero_construction_load: |d| { d.construction_loads[0].magnitude = 0.0; d.construction_loads[0].id.clone() }, "constructionLoads.*.magnitude", "1-6.stage-combination.short";
    refuses_a_zero_stage_return_period: |d| { d.construction_stages[0].return_years = 0.0; d.construction_stages[0].id.clone() }, "constructionStages.*.returnYears", "1-6.stage-wind.*";
    refuses_a_zero_imperfection_load: |d| { d.execution_imperfections[0].vertical_load = 0.0; d.execution_imperfections[0].id.clone() }, "executionImperfections.*.verticalLoad", "1-6.execution-imperfection.*";
    refuses_a_zero_imperfection_tolerance: |d| { d.execution_imperfections[0].tolerance = 0.0; d.execution_imperfections[0].id.clone() }, "executionImperfections.*.tolerance", "1-6.execution-imperfection.*";
    refuses_a_zero_ship_stiffness: |d| { d.impact_actions[0].kind = 1; d.impact_actions[0].stiffness = 0.0; d.impact_actions[0].id.clone() }, "impactActions.*.stiffness", "1-7.impact-force.*";
    refuses_a_zero_vehicle_mass: |d| { let case = d.accidental_cases.iter_mut().find(|c| !c.impact.is_empty()).expect("a case"); case.impact[0].vehicle_mass = 0.0; case.id.clone() }, "accidentalCases.*.impact.0.vehicleMass", "1-7.impact.*.0";
    refuses_a_zero_vehicle_speed: |d| { let case = d.accidental_cases.iter_mut().find(|c| !c.impact.is_empty()).expect("a case"); case.impact[0].vehicle_speed = 0.0; case.id.clone() }, "accidentalCases.*.impact.0.vehicleSpeed", "1-7.impact.*.0";
    refuses_a_zero_explosive_mass: |d| { let case = d.accidental_cases.iter_mut().find(|c| !c.explosion.is_empty()).expect("a case"); case.explosion[0].explosion_mass = 0.0; case.id.clone() }, "accidentalCases.*.explosion.0.explosionMass", "1-7.explosion.*.0";
    refuses_a_zero_explosion_stand_off: |d| { let case = d.accidental_cases.iter_mut().find(|c| !c.explosion.is_empty()).expect("a case"); case.explosion[0].standoff = 0.0; case.id.clone() }, "accidentalCases.*.explosion.0.standoff", "1-7.explosion.*.0";
}

/// 🕳️ An entry of 0 that lowers a demand never makes a row pass: the row stays open and names the field in both languages with a remedy on it, and a row that fails without the entry stays failing.
#[test]
fn a_forgotten_entry_leaves_the_row_open_and_hides_no_proven_failure() {
    use semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_snapshot_json;
    let path = fixture_path!("../..").join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome/forgotten-entries/🔣️.json");
    let document = decode_en1991_snapshot_json(&std::fs::read_to_string(path).expect("document")).expect("snapshot");
    let report = evaluate(&document);
    let names = |id: &str, field: &str| {
        let check = find(&report, &format!("en1991.{id}"));
        let remedy = check.remedies.iter().find(|remedy| remedy.target.path.ends_with(field) && remedy.action.en != remedy.action.de).unwrap_or_else(|| panic!("{id}: no remedy on {field}"));
        let label = &remedy.target.label;
        for (text, label, is) in [(&check.explanation.en, &label.en, "is"), (&check.explanation.de, &label.de, "ist")] {
            let row = &remedy.target.entity_id;
            let named = if row.is_empty() { label.clone() } else { format!("{label} ({row})") };
            assert!(text.contains(&format!("{named} {is} 0")), "{id}: {text}");
        }
        check.status
    };
    for (id, field) in [("1-4.wind.facade-d", "z"), ("1-4.wind.facade-d", "orographyFactor"), ("1-4.wind.roof-main-f", "orographyFactor"), ("1-4.bridge-wind.wb-1", "parapetHeight"), ("1-4.vortex-shedding.tower", "orographyFactor"), ("1-5.thermal", "tMin"), ("1-5.thermal", "t0"), ("1-5.section-range.deck", "tMin"), ("4.silo-hopper", "siloHopperAngleDeg"), ("1-7.tie-force.tie-dead", "deadLoad"), ("1-7.tie-force.tie-imposed", "imposedLoad"), ("1-7.tie-force.tie-psi", "psi"), ("1-6.falling-load.drop", "dropHeight"), ("1-7.gas-explosion.room", "ventPressure"), ("3.machine-force.rm-1", "eccentricity"), ("1-2.local-flux.fire-1", "ceilingHeight"), ("1-3.snow-guard.guard-1", "pitchDeg"), ("2.derail-offset.derail-axis", "offset"), ("2.rail-group-axle.group-zero", "factorVertical"), ("2.rail-group-udl.group-zero", "factorVertical"), ("2.rail-group-longitudinal.group-zero", "factorLongitudinal"), ("2.rail-group-lateral.group-zero", "factorLateral")] {
        assert_eq!(names(id, field), CheckStatus::UnverifiedBasis, "{id}");
    }
    assert_eq!(names("1-7.tie-force.tie-short", "deadLoad"), CheckStatus::Fail);
    let mut warm = document.clone();
    (warm.t_max, warm.t_min) = (0.0, -24.0);
    assert!(find(&evaluate(&warm), "en1991.1-5.thermal").explanation.en.contains("Maximum shade air temperature T_max is 0"));
}

/// ⛰️ A negative orography factor is refused under its field name and no wind row is calculated with it; one below 1 lowers neither the wind pressure nor the onset velocity of vortex shedding.
#[test]
fn an_orography_factor_below_zero_is_refused_and_one_below_one_lowers_no_wind() {
    use semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_snapshot_json;
    let path = fixture_path!("../..").join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome/families-pass/🔣️.json");
    let mut document = decode_en1991_snapshot_json(&std::fs::read_to_string(path).expect("document")).expect("snapshot");
    document.orography_factor = -1.0;
    let refused = evaluate(&document);
    for id in ["en1991.input.orographyFactor", "en1991.input.dynamicElements.tower.orographyFactor", "en1991.input.windBridges.wb-1.orographyFactor"] {
        let check = find(&refused, id);
        assert_eq!(check.status, CheckStatus::Fail, "{id}");
        assert!(check.remedies.iter().any(|remedy| remedy.target.path == "orographyFactor"), "{id}");
    }
    let wind = |id: &str| ["en1991.1-4.wind.", "en1991.1-4.bridge-wind", "en1991.1-4.vortex-"].iter().any(|stem| id.starts_with(stem));
    assert!(refused.checks.iter().all(|check| !wind(&check.id)));
    let rows = |factor: f64| {
        let mut site = document.clone();
        site.orography_factor = factor;
        evaluate(&site).checks.into_iter().filter(|check| wind(&check.id)).collect::<Vec<_>>()
    };
    assert!(rows(1.0).iter().any(|check| check.id == "en1991.1-4.vortex-shedding.tower"));
    assert_eq!(rows(0.5), rows(1.0));
}

/// 🕳️ An assumed or provided value of 0 covers nothing: its row stays in the report and fails; the falling load, for which EN 1991-1-6, 4.12 sets no value, stays open and asks for the force.
#[test]
fn an_assumed_value_of_zero_fails_its_row() {
    let cases: [(fn(&mut En1991Snapshot) -> String, &str); 10] = [
        (|d| { d.floors[0].assumed_qk = 0.0; d.floors[0].id.clone() }, "1-1.imposed.*"),
        (|d| { d.floors[0].assumed_partitions = 0.0; d.floors[0].id.clone() }, "1-1.partitions.*"),
        (|d| { d.self_weight_elements[0].assumed_gk = 0.0; d.self_weight_elements[0].id.clone() }, "1-1.self-weight.*"),
        (|d| { d.roofs[0].assumed_sk = 0.0; d.roofs[0].id.clone() }, "1-3.snow.*"),
        (|d| { d.wind_faces[0].assumed_wp = 0.0; d.wind_faces[0].id.clone() }, "1-4.wind.*"),
        (|d| { d.dynamic_elements[0].assumed_cscd = 0.0; d.dynamic_elements[0].id.clone() }, "1-4.dyn-cscd.*"),
        (|d| { d.assumed_delta_t = 0.0; String::new() }, "1-5.thermal"),
        (|d| { d.tie_runs[0].provided_force = 0.0; d.tie_runs[0].id.clone() }, "1-7.tie-force.*"),
        (|d| { d.helicopter_landings[0].assumed_force = 0.0; d.helicopter_landings[0].id.clone() }, "1-7.helicopter-force.*"),
        (|d| { d.derailment_cases[0].assumed_force = 0.0; d.derailment_cases[0].id.clone() }, "1-7.derailment-force.*"),
    ];
    for (change, row) in cases {
        let (_, after, _, demand) = emptied(change, "", row);
        assert_eq!(find(&after, &demand).status, CheckStatus::Fail, "{demand}");
    }
    let (_, after, _, demand) = emptied(|d| { d.falling_loads[0].assumed_force = 0.0; d.falling_loads[0].id.clone() }, "", "1-6.falling-load.*");
    let falling = find(&after, &demand);
    assert_eq!(falling.status, CheckStatus::UnverifiedBasis);
    assert!(falling.remedies.iter().any(|remedy| remedy.target.path.ends_with("assumedForce")), "{:?}", falling.remedies);
}

/// ➖️ A negative entry that would lower a demand is refused under its field name, once, and no row is calculated with it.
#[test]
fn a_negative_entry_is_refused_and_lowers_no_demand() {
    let cases: [(fn(&mut En1991Snapshot), &str, &str, &[&str]); 14] = [
        (|d| d.rail_alpha = -1.0, "railLoadGroups.gr-1.railAlpha", "railAlpha", &["2.rail-group-axle.gr-1", "2.rail-group-udl.gr-1", "2.rail-group-longitudinal.gr-1", "2.rail-group-lateral.gr-1", "2.rail-group-combination.gr-1"]),
        (|d| d.rail_alpha = -1.0, "railDerailments.dr-1.railAlpha", "railAlpha", &["2.derail-line-load.dr-1"]),
        (|d| d.construction_loads[1].magnitude = -5000.0, "constructionLoads.q-cb.magnitude", "magnitude", &["1-6.stage-combination.short"]),
        (|d| d.tie_runs[0].dead_load = -5000.0, "tieRuns.tie-peripheral.deadLoad", "deadLoad", &["1-7.tie-force.tie-peripheral"]),
        (|d| d.tie_runs[0].imposed_load = -5000.0, "tieRuns.tie-peripheral.imposedLoad", "imposedLoad", &["1-7.tie-force.tie-peripheral"]),
        (|d| d.internal_explosions[0].vent_pressure = -5000.0, "internalExplosions.room.ventPressure", "ventPressure", &["1-7.gas-explosion.room"]),
        (|d| d.wind_bridges[0].parapet_height = -1.0, "windBridges.wb-1.parapetHeight", "parapetHeight", &["1-4.bridge-wind.wb-1", "1-4.bridge-wind-reaction.wb-1"]),
        (|d| d.mixed_terrain_distance = -1.0, "windBridges.wb-1.mixedTerrainDistance", "mixedTerrainDistance", &["1-4.wind.facade-d", "1-4.bridge-wind.wb-1"]),
        (|d| d.wind_faces[0].z = -1.0, "windFaces.facade-d.z", "z", &["1-4.wind.facade-d"]),
        (|d| d.roofs[0].pitch_deg = -1.0, "roofs.roof-main.pitchDeg", "pitchDeg", &["1-3.snow.roof-main", "1-3.snow-guard.guard-1"]),
        (|d| d.roofs[0].pitch_deg = -1.0, "snowGuards.guard-1.pitchDeg", "pitchDeg", &["1-3.snow-guard.guard-1"]),
        (|d| d.roofs[0].drift_obstruction_height = -1.0, "roofs.roof-main.driftObstructionHeight", "driftObstructionHeight", &["1-3.snow.roof-main"]),
        (|d| d.silo_eccentricity = -1.0, "siloEccentricity", "siloEccentricity", &["4.silo-eccentricity", "4.silo-patch"]),
        (|d| d.silo_hopper_angle_deg = -1.0, "siloHopperAngleDeg", "siloHopperAngleDeg", &["4.silo-hopper"]),
    ];
    let mut valid = En1991Snapshot::full_showcase();
    valid.silo_claimed = true;
    let before = evaluate(&valid);
    for (change, input, field, rows) in cases {
        let mut document = valid.clone();
        change(&mut document);
        let after = evaluate(&document);
        let input = format!("en1991.input.{input}");
        assert!(before.checks.iter().all(|check| check.id != input), "{input} is raised by a valid document");
        assert_eq!(after.checks.iter().filter(|check| check.id == input).count(), 1, "{input}");
        let refused = find(&after, &input);
        assert_eq!(refused.status, CheckStatus::Fail, "{input}");
        assert!(refused.remedies.iter().any(|remedy| remedy.target.path.ends_with(field) && remedy.action.en != remedy.action.de), "{input}: no remedy on {field}");
        for row in rows {
            let row = format!("en1991.{row}");
            assert!(before.checks.iter().any(|check| check.id == row), "{row} is not part of the valid report");
            assert!(after.checks.iter().all(|check| check.id != row), "{row} is calculated with {field} below 0");
        }
    }
}

/// 🔎️ Every decimal number of a JSON tree, replaced.
fn with_numbers(tree: &mut serde_json::Value, value: f64) {
    match tree {
        serde_json::Value::Number(number) if number.is_f64() => *tree = serde_json::json!(value),
        serde_json::Value::Array(items) => items.iter_mut().for_each(|item| with_numbers(item, value)),
        serde_json::Value::Object(fields) => fields.values_mut().for_each(|field| with_numbers(field, value)),
        _ => {}
    }
}

/// 🔎️ Every key of a JSON tree.
fn keys_of(tree: &serde_json::Value, found: &mut std::collections::BTreeSet<String>) {
    match tree {
        serde_json::Value::Array(items) => items.iter().for_each(|item| keys_of(item, found)),
        serde_json::Value::Object(fields) => fields.iter().for_each(|(key, field)| { found.insert(key.clone()); keys_of(field, found); }),
        _ => {}
    }
}

/// 🙈️ Titles, explanations, remedies and labels call a list, a field or an input of a design case as the editor does, in both languages, and show neither a document path nor the id of a registry value. Read are the descriptions of the catalogue panel, and the stored documents and the full catalogue as they are, with links that point nowhere, with every row twice, with every number 0 or -1 and with empty design cases, in both annexes.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    use semio_s_artifact_norm_en1991_checks::catalogue::{case_inputs::VOCABULARY, catalogue_demo_cases};
    use semio_s_artifact_norm_en1991_io::text::snapshot::decode_en1991_snapshot_json;
    let folder = fixture_path!("../..").join("🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome");
    let mut documents: Vec<En1991Snapshot> = std::fs::read_dir(&folder).expect("fixtures").map(|entry| entry.expect("entry").path().join("🔣️.json")).filter(|path| path.is_file()).map(|path| decode_en1991_snapshot_json(&std::fs::read_to_string(path).expect("fixture")).expect("document")).collect();
    assert!(documents.len() >= 24, "{} stored documents", documents.len());
    documents.extend([En1991Snapshot::full_showcase(), En1991Snapshot { cases: catalogue_demo_cases(), ..En1991Snapshot::example(AnnexChoice::De) }]);
    let trees: Vec<serde_json::Value> = documents.iter().map(|document| serde_json::to_value(document).expect("json")).collect();
    let mut names = std::collections::BTreeSet::new();
    trees.iter().for_each(|tree| keys_of(tree, &mut names));
    names.retain(|name| name.contains(char::is_uppercase));
    names.extend(VOCABULARY.iter().map(|row| row.key).filter(|key| key.split('_').count() > 1 && key.split('_').next().is_some_and(|first| first.len() > 1) && key.split('_').any(|part| part.len() > 3)).map(str::to_owned));
    assert!(names.len() > 180, "{}", names.len());
    let internal = |text: &str| text.contains("[id=") || text.contains("[]") || text.contains("ndp.") || text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| names.contains(word));
    assert!(internal("Enter psi (tieRuns[id=t].psi).") && internal("Orography factor c_o (orographyFactor) is 0") && internal("Duplicate floors[] id") && internal("(tMin) is 0") && !internal("w = q_p (c_pe,10 − c_pi) c_s c_d for wind-1"));
    let mut found = std::collections::BTreeSet::new();
    let trace = &semio_s_artifact_norm_en1991_checks::spec_trace::TABLE;
    found.extend(trace.items.iter().flat_map(|item| [item.description.en, item.description.de]).filter(|text| internal(text)).map(str::to_owned));
    for tree in &trees {
        let mut changed = vec![tree.clone(); 6];
        let rows = |tree: &mut serde_json::Value, change: &dyn Fn(&mut Vec<serde_json::Value>)| tree.as_object_mut().expect("document").values_mut().filter_map(serde_json::Value::as_array_mut).for_each(change);
        rows(&mut changed[1], &|rows| rows.iter_mut().filter_map(serde_json::Value::as_object_mut).flat_map(|row| row.iter_mut()).filter(|(name, value)| ["face", "roofId", "stage"].contains(&name.as_str()) && value.is_string()).for_each(|(_, value)| *value = "gone".into()));
        rows(&mut changed[2], &|rows| rows.extend(rows.clone()));
        with_numbers(&mut changed[3], 0.0);
        with_numbers(&mut changed[4], -1.0);
        rows(&mut changed[5], &|rows| rows.iter_mut().filter_map(|row| row.get_mut("numbers")).filter_map(serde_json::Value::as_array_mut).for_each(Vec::clear));
        for (at, tree) in changed.into_iter().enumerate() {
            let mut document: En1991Snapshot = serde_json::from_value(tree).unwrap_or_else(|error| panic!("change {at}: {error}"));
            for annex in [AnnexChoice::En, AnnexChoice::De] {
                document.annex = annex;
                for check in evaluate(&document).checks {
                    let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
                    found.extend(copies.flat_map(|copy| [&copy.en, &copy.de]).filter(|text| internal(text)).map(|text| format!("{}: {text}", check.id)));
                }
            }
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
