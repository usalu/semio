//! ⚖️ DIN V 18599 / GEG compliance numeric + remedy tests.

use semio_s_plugin_norm_app_surface::{get_value_at_path, parse_path, set_value_at_path};
use semio_framework_value::ToValue;

use semio_s_plugin_norm_compliance::{CheckReport, CheckStatus, LocalizedCopy, Quantity};
use crate::{cooling_utilization, derive_balance, effective_thermal_bridge_surcharge, heating_utilization, evaluate_document, geg_ht_prime_limit, h_t_prime, primary_energy_factor, required_u_for_ht_prime, transmission_loss_coefficient, usage_profile_row, ventilation_loss_coefficient, zone_balances};
use semio_s_artifact_norm_din18599_examples as examples;
use crate::{internal_gains_w_m2, residential_daily_gain_wh_m2, residential_dhw_profile_kwh_a, zone_heating_months};
use semio_s_artifact_norm_din18599_model::{Adjacency, Attachment, AutomationClass, BuildingCategory, CalculationMethod, ConstructionState, Din18599Snapshot, ElementKind, ThermalMassClass, UsageProfile, UseClass};

#[test]
fn cogeneration_evidence_reports_and_clears() {
    use semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence;
    let mut doc=Din18599Snapshot::default();
    doc.renewables.heat_led_cogeneration=Some(HeatLedCogenerationEvidence{heat_led:true,annual_delivered_heat_kwh:12000.0,network_efficiency:0.9,cogeneration_heat_share:0.6,electricity_to_heat_ratio:0.45,cogeneration_total_efficiency:0.85,peak_heat_efficiency:0.9,reference:"Project CHP evidence A-1".into()});
    assert!(evaluate_document(&doc).checks.iter().any(|row|row.id=="din18599.9.cogeneration.annual"&&row.status==CheckStatus::Info));
    doc.renewables.heat_led_cogeneration=None;
    assert!(!evaluate_document(&doc).checks.iter().any(|row|row.id=="din18599.9.cogeneration.annual"));
}

#[test]
fn occupancy_profile_reports_and_clears() {
    use semio_s_artifact_norm_din18599_model::OccupancyProfile;
    let mut doc = Din18599Snapshot::default();
    doc.zones[0].occupancy_profile = Some(OccupancyProfile::LectureHallAuditorium2018);
    assert!(evaluate_document(&doc).checks.iter().any(|row| row.id.starts_with("din18599.10.occupancy.") && row.status == CheckStatus::UnverifiedBasis));
    doc.building_category = BuildingCategory::NonResidential;
    assert_eq!(crate::occupancy_hours(OccupancyProfile::LectureHallAuditorium2018), (8, 18, 150, 1500));
    assert!(evaluate_document(&doc).checks.iter().any(|row| row.id.starts_with("din18599.10.occupancy.") && row.status == CheckStatus::Info));
    doc.zones[0].occupancy_profile = None;
    assert!(!evaluate_document(&doc).checks.iter().any(|row| row.id.starts_with("din18599.10.occupancy.")));
}

#[test]
fn lighting_evidence_reports_and_clears_independently() {
    use semio_s_artifact_norm_din18599_model::{FacadeDaylightEvidence, LightingRoomIndexEvidence};
    let mut doc=Din18599Snapshot::default();
    let zone=&mut doc.zones[0];
    zone.area_m2=40.0;
    zone.facade_daylight=Some(FacadeDaylightEvidence{room_depth_m:6.0,room_width_m:4.2,opening_width_m:2.0,lintel_height_m:2.2,work_plane_height_m:0.8,allow_extended_depth:false,reference:"Drawing A".into()});
    zone.lighting_room_index=Some(LightingRoomIndexEvidence{room_length_m:2.0,room_width_m:2.0,luminaire_height_m:2.8,work_plane_height_m:0.8,reference:"Plan L".into()});
    let report=evaluate_document(&doc);
    for prefix in ["din18599.4.facade-daylight.","din18599.4.lighting-room-index."] {assert!(report.checks.iter().any(|row|row.id.starts_with(prefix)&&row.status==CheckStatus::Info));}
    doc.zones[0].facade_daylight=None;
    let report=evaluate_document(&doc);
    assert!(!report.checks.iter().any(|row|row.id.starts_with("din18599.4.facade-daylight.")));
    assert!(report.checks.iter().any(|row|row.id.starts_with("din18599.4.lighting-room-index.")));
}

#[test]
fn wind_evidence_is_reported_and_clear_removes_results() {
    use semio_s_artifact_norm_din18599_model::{WindPowerClass, WindProductionEvidence};
    let mut doc = Din18599Snapshot::default();
    doc.renewables.wind_production = Some(WindProductionEvidence {
        near_building: true, hub_height_m: 10.0, height_exponent: 0.14, rated_power_kw: 1.0,
        wind_speed_at_10m_mps: [5.0; 12], wind_source: "Weather".into(), power_source: "Curve".into(),
        power_classes: vec![WindPowerClass { upper_mps: Some(3.0), net_power_kw: 1.0 }, WindPowerClass { upper_mps: None, net_power_kw: 1.0 }],
    });
    let report = evaluate_document(&doc);
    assert_eq!(report.checks.iter().filter(|row| row.id.starts_with("din18599.9.wind.month.")).count(), 12);
    assert!(report.checks.iter().any(|row| row.id == "din18599.9.wind.annual" && row.status == CheckStatus::Info));
    doc.renewables.wind_production = None;
    assert!(!evaluate_document(&doc).checks.iter().any(|row| row.id.starts_with("din18599.9.wind.")));
}

/// 🔖️ Whether only the registry holds the pass back: the row keeps its limit, and it passes as soon as every cited value is verified.
fn within_cited_limit(check: &semio_s_plugin_norm_compliance::CheckResult) -> bool {
    let open = check.ndps().iter().any(|id| !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, check.annex));
    let elsewhere = check.ndps().iter().any(|id| id.starts_with("ndp.din18599.f-x.")) || check.explanation.en.contains("Document the thermal bridges");
    check.utilization <= 1.0 + 1e-6 && !check.ndps().is_empty() && !elsewhere && if open { check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("Unverified basis, not a compliant verdict: ") } else { check.status == CheckStatus::Pass }
}

fn apply_path_f64(doc: &mut semio_s_artifact_norm_din18599_model::Din18599Snapshot, path: &str, value: f64) {
    if path == "deltaUWbWM2k" {
        doc.delta_u_wb_w_m2k = value;
        return;
    }
    if path == "renewables.pvAreaM2" {
        doc.renewables.pv_area_m2 = value;
        return;
    }
    if path == "dhw.storageLossKwhA" {
        doc.dhw.storage_loss_kwh_a = semio_s_plugin_norm_compliance::UnitId::KilowattHour.from_si(value);
        return;
    }
    if path == "dhw.distributionLossKwhA" {
        doc.dhw.distribution_loss_kwh_a = semio_s_plugin_norm_compliance::UnitId::KilowattHour.from_si(value);
        return;
    }
    if path == "dhw.specificDemandKwhPersonA" {
        doc.dhw.specific_demand_kwh_person_a = semio_s_plugin_norm_compliance::UnitId::KilowattHourPerPersonYear.from_si(value);
        return;
    }
    if path == "lighting.controlFactor" {
        doc.lighting.control_factor = value;
        return;
    }
    if path == "heatedVolumeM3" {
        doc.heated_volume_m3 = value;
        return;
    }
    if path == "ventilation.heatRecoveryEta" {
        doc.ventilation.heat_recovery_eta = value;
        return;
    }
    if path == "heating.generationEfficiency" {
        doc.heating.generation_efficiency = value;
        return;
    }
    if let Some(rest) = path.strip_prefix("elements[id=") {
        let (id, field) = rest.split_once("].").expect("elements[id=…].field");
        if let Some(el) = doc.elements.iter_mut().find(|e| e.id == id) {
            match field {
                "uValueWM2k" => el.u_value_w_m2k = value,
                "gValue" => el.g_value = value,
                _ => panic!("unsupported element field {field}"),
            }
            return;
        }
    }
    if let Some(rest) = path.strip_prefix("zones[id=") {
        let (id, field) = rest.split_once("].").expect("zones[id=…].field");
        if let Some(z) = doc.zones.iter_mut().find(|z| z.id == id) {
            match field {
                "lightingPowerWM2" => z.lighting_power_w_m2 = value,
                "volumeM3" => z.volume_m3 = value,
                "areaM2" => z.area_m2 = value,
                "internalGainsWM2" => z.internal_gains_w_m2 = value,
                "thetaIHeatC" => z.theta_i_heat_c = value,
                "thetaICoolC" => z.theta_i_cool_c = value,
                _ => panic!("unsupported zone field {field}"),
            }
            return;
        }
    }
}

#[test]
fn ventilation_hv_matches_hand_derivation() {
    for line in include_str!("🧫️fixtures/🌬️ventilation-shares.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let number = |at: usize| c[at].parse::<f64>().unwrap();
        assert!((crate::ventilation_hv(number(1), number(2), number(3), number(4)) - number(5)).abs() < 1e-9, "{}", c[0]);
        let mut doc = Din18599Snapshot::default();
        doc.zones[0].volume_m3 = number(2) / usage_profile_row(doc.zones[0].usage_profile).outdoor_air_change_1_h;
        doc.heated_volume_m3 = number(3) / 0.2;
        doc.ventilation.airflow_m3_h = number(1);
        doc.ventilation.heat_recovery_eta = number(4);
        assert!((ventilation_loss_coefficient(&doc) - number(5)).abs() < 1e-9, "{}", c[0]);
    }
}

#[test]
fn residential_reference_ventilation_uses_its_own_annex_1_basis() {
    let mut doc = Din18599Snapshot::default();
    doc.ventilation.airflow_m3_h = 120.0;
    let mut original_reference = None;
    for line in include_str!("🧫️fixtures/residential-reference-ventilation.tsv").lines().skip(1) {
        let [name, net, gross, eta, expected, status]: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        doc.heated_volume_m3 = gross.parse().unwrap();
        doc.zones[0].volume_m3 = net.parse().unwrap();
        doc.ventilation.heat_recovery_eta = eta.parse().unwrap();
        let hv = crate::residential_reference_ventilation_hv(doc.zones[0].volume_m3, doc.heated_volume_m3);
        assert!((hv - expected.parse::<f64>().unwrap()).abs() < 1e-9, "{name}");
        let balance = derive_balance(&doc);
        if gross == "300" {
            assert_eq!(balance.q_h_ref_kwh, *original_reference.get_or_insert(balance.q_h_ref_kwh), "{name}");
        }
        assert!(balance.h_v.is_finite(), "{name}");
        let report = evaluate_document(&doc);
        let check = report.checks.iter().find(|row| row.id == "din18599.6.heat-recovery").unwrap();
        assert_eq!(check.status, if status == "info" { CheckStatus::Info } else { CheckStatus::UnverifiedBasis }, "{name}");
        assert!(check.remedies.is_empty(), "{name}");
    }
}

#[test]
fn residential_reference_systems_ignore_actual_cooling_carrier_and_automation() {
    let mut doc = Din18599Snapshot::default();
    let before = derive_balance(&doc);
    doc.automation_class = AutomationClass::A;
    doc.dhw.energy_carrier = "electricity".into();
    doc.cooling.plant = Some(semio_s_artifact_norm_din18599_model::CoolingPlant { eer: 2.5, energy_carrier: "electricity".into() });
    let after = derive_balance(&doc);
    assert_eq!(before.q_p_ref_kwh, after.q_p_ref_kwh);
    assert_ne!(before.q_p_kwh, after.q_p_kwh);
    let report = evaluate_document(&doc);
    let primary = report.checks.iter().find(|row| row.id == "din18599.geg.qp").unwrap();
    assert_eq!(primary.status, CheckStatus::UnverifiedBasis);
}

#[test]
fn potsdam_compliant_house_passes_geg_gates() {
    let doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let report = evaluate_document(&doc);
    assert!(!report.complies());
    assert!(report.failing().next().is_none());
    assert!(report.unverified().any(|c| c.id == "din18599.2.transparent-area-basis"));
    let ht = h_t_prime(&doc);
    let limit = geg_ht_prime_limit(&doc).expect("positive envelope area");
    assert!(ht <= limit, "H'T={ht} limit={limit}");
    let d = derive_balance(&doc);
    assert!(d.q_p_kwh <= d.q_p_limit_kwh, "Q_P={} limit={}", d.q_p_kwh, d.q_p_limit_kwh);
}

#[test]
fn noncompliant_house_fails_ht_and_qp_with_remedies() {
    let doc = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    let report = evaluate_document(&doc);
    assert!(!report.complies());
    let fails: Vec<_> = report.failing().collect();
    assert!(fails.iter().any(|c| c.id.contains("ht-prime") || c.id.contains("qp")));
    for fail in fails.iter().filter(|c| c.remedies.iter().any(|r| r.applicable)) {
        assert!(!fail.remedies.is_empty());
        for remedy in fail.remedies.iter().filter(|r| r.applicable) {
            assert!(!remedy.target.path.contains("elements[0]") && !remedy.target.path.contains("elements[1]"), "positional path {}", remedy.target.path);
            if remedy.target.path.starts_with("elements[") {
                assert!(remedy.target.path.contains("[id="), "{}", remedy.target.path);
                assert!(!remedy.target.entity_id.is_empty(), "entity_id for {}", remedy.target.path);
            }
        }
    }
}

#[test]
fn remedy_lowering_worst_u_improves_ht_prime() {
    let doc = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    let limit = geg_ht_prime_limit(&doc).expect("positive envelope area");
    assert!(h_t_prime(&doc) > limit);
    let mut fixed = doc.clone();
    for el in &mut fixed.elements {
        el.u_value_w_m2k = crate::reference_u(el);
    }
    fixed.delta_u_wb_w_m2k = 0.05;
    assert!(h_t_prime(&fixed) <= limit + 1e-6, "after reference envelope H'T={} limit={}", h_t_prime(&fixed), limit);
    let (_, u_req) = required_u_for_ht_prime(&doc, limit).expect("worst element");
    assert!(u_req < doc.elements.iter().map(|e| e.u_value_w_m2k).fold(0.0, f64::max));
}

#[test]
fn remedy_law_apply_required_u_makes_ht_check_pass() {
    let doc = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    let report = evaluate_document(&doc);
    let ht = report.checks.iter().find(|c| c.id == "din18599.geg.ht-prime").expect("ht check");
    assert_eq!(ht.status, CheckStatus::Fail);
    let mut fixed = doc.clone();
    for remedy in ht.remedies.iter().filter(|r| r.applicable) {
        apply_path_f64(&mut fixed, &remedy.target.path, remedy.required.value);
    }
    let again = evaluate_document(&fixed);
    let ht2 = again.checks.iter().find(|c| c.id == "din18599.geg.ht-prime").unwrap();
    assert!(ht2.utilization <= 1.0 + 1e-6, "u={}", ht2.utilization);
}

#[test]
fn renewable_electricity_credit_is_bounded_month_by_month() {
    let vectors = include_str!("../../../🧪️tests/🧫️fixtures/☀️monthly-renewable-credit/🔣️.tsv");
    for row in vectors.lines().skip(1) {
        let columns: Vec<_> = row.split('\t').collect();
        let expected = columns[3].parse::<f64>().ok();
        assert_eq!(crate::monthly_renewable_electricity_credit_kwh(
            columns[1].parse().unwrap(), columns[2].parse().unwrap(),
        ), expected, "{}", columns[0]);
    }
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    doc.renewables.pv_area_m2 = 10000.0;
    doc.renewables.pv_efficiency = 0.18;
    let balance = derive_balance(&doc);
    assert!(balance.renewable_electricity_months.iter().all(|row| row.credit_kwh <= row.eligible_electricity_kwh));
    assert!(balance.renewable_electricity_months.iter().any(|row| row.credit_kwh < row.generation_kwh));
    assert_eq!(balance.q_f_light_kwh, 0.0);
    let before = balance.q_p_kwh;
    doc.renewables.solar_thermal_kwh_a += 5000.0;
    assert_eq!(derive_balance(&doc).q_p_kwh, before);
    let report = evaluate_document(&doc);
    let renewable = report.checks.iter().find(|c| c.id == "din18599.geg.renewable-electricity").expect("renewable credit");
    assert_eq!(renewable.status, CheckStatus::UnverifiedBasis);
    assert_eq!(renewable.computed.value, Quantity::energy_kwh(balance.q_pv_kwh).value);
}

#[test]
fn automation_class_is_informative_and_does_not_impose_an_upgrade() {
    let rows = include_str!("../../../🧪️tests/🧫️fixtures/🤖️automation/🔣️.tsv");
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    for row in rows.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        doc.automation_class = match cells[0] { "A" => AutomationClass::A, "B" => AutomationClass::B, "C" => AutomationClass::C, "D" => AutomationClass::D, _ => panic!("unknown class") };
        let report = evaluate_document(&doc);
        let check = report.checks.iter().find(|c| c.id == "din18599.11.automation").unwrap();
        assert_eq!(check.status, CheckStatus::Info, "{}", cells[0]);
        assert_eq!(check.computed.value, cells[1].parse::<f64>().unwrap(), "{}", cells[0]);
        assert!(check.remedies.is_empty(), "{}", cells[0]);
        assert!(check.explanation.en.contains(cells[0]), "{}", cells[0]);
    }
}

#[test]
fn primary_energy_factor_table_geg_annex4() {
    let fixture = include_str!("../../../🧪️tests/🧫️fixtures/💡primary-energy-factors/🔣️.tsv");
    let rows = crate::geg_anlage4_primary_energy_factors::ROWS;
    let mut cases = fixture.lines().skip(1);
    for (index, factor) in rows.iter().enumerate() {
        let mut cells = cases.next().unwrap().split('\t');
        assert_eq!(cells.next().unwrap().parse::<usize>().unwrap(), index + 1);
        assert_eq!(cells.next().unwrap(), factor.carrier);
        let expected = cells.next().unwrap().parse::<f64>().ok();
        assert_eq!(expected, factor.factor);
        if let Some(value) = expected {
            assert_eq!(primary_energy_factor(factor.carrier), value);
        }
        assert_eq!(crate::has_direct_primary_energy_factor(factor.carrier), index < 9);
    }
    assert!(cases.next().is_none());
    assert!(!crate::has_direct_primary_energy_factor("district_heating"));
    assert!(!crate::has_direct_primary_energy_factor("unnamed"));
    assert!(crate::uses_grid_electricity("heat_pump_electric"));
}

#[test]
fn energy_reports_unverified_carrier_when_a_supply_factor_is_needed() {
    let mut doc = Din18599Snapshot::default();
    doc.dhw.energy_carrier = "district_heating".into();
    let report = evaluate_document(&doc);
    let basis = report.checks.iter().find(|check| check.id == "din18599.geg.primary-energy-factor-basis").unwrap();
    assert_eq!(basis.subject.path, "dhw.energyCarrier");
    assert_eq!(basis.status, CheckStatus::UnverifiedBasis);
    let primary = report.checks.iter().find(|check| check.id == "din18599.geg.qp").unwrap();
    assert_eq!(primary.status, CheckStatus::UnverifiedBasis);
}

#[test]
fn transmission_ht_increases_with_u() {
    let good = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let bad = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    assert!(transmission_loss_coefficient(&bad) > transmission_loss_coefficient(&good));
}

#[test]
fn q_p_ref_changes_with_geometry() {
    let small = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let mut large = small.clone();
    large.net_floor_area_m2 *= 2.0;
    large.heated_volume_m3 *= 2.0;
    for zone in &mut large.zones {
        zone.area_m2 *= 2.0;
        zone.volume_m3 *= 2.0;
    }
    for el in &mut large.elements {
        el.area_m2 *= 2.0;
    }
    let q_small = derive_balance(&small).q_p_ref_kwh;
    let q_large = derive_balance(&large).q_p_ref_kwh;
    assert!(q_small > 0.0);
    assert!((q_large - q_small).abs() > 1.0, "small={q_small} large={q_large}");
    assert!(q_large > q_small);
}

#[test]
fn q_p_ref_changes_when_only_wall_area_grows() {
    let base = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let mut wider = base.clone();
    for el in &mut wider.elements {
        if el.kind == ElementKind::Wall {
            el.area_m2 *= 1.5;
        }
    }
    let q_base = derive_balance(&base).q_p_ref_kwh;
    let q_wider = derive_balance(&wider).q_p_ref_kwh;
    assert!(q_base > 0.0);
    assert!((q_wider - q_base).abs() > 0.5, "wall-only geometry must move Q_P,Ref (base={q_base}, wider={q_wider})");
    assert!(q_wider > q_base);
}

#[test]
fn example_assets_decode_and_match_claimed_verdict() {
    for (id, text, complies) in [
        ("demo", examples::demo::PRIMARY_TEXT, false),
        ("compliant-detached", examples::compliant_detached::PRIMARY_TEXT, false),
        ("noncompliant-detached", examples::noncompliant_detached::PRIMARY_TEXT, false),
        ("compliant-two-zone", examples::compliant_two_zone::PRIMARY_TEXT, false),
        ("cooled-office", examples::cooled_office::PRIMARY_TEXT, false),
    ] {
        let doc = <semio_s_artifact_norm_din18599_model::Din18599Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).unwrap_or_else(|e| panic!("{id} parse: {e}"));
        let report = evaluate_document(&doc);
        assert_eq!(report.complies(), complies, "{id}: failed {:?}, unverified {:?}", report.failing().map(|check| &check.id).collect::<Vec<_>>(), report.unverified().map(|check| &check.id).collect::<Vec<_>>());
        if id == "demo" {
            assert!(report.failing().next().is_none(), "{id}: the renewable-credit example is indicative");
        } else if id == "cooled-office" {
            assert_eq!(report.failing().map(|check| check.id.rsplit_once('.').unwrap().0).collect::<Vec<_>>(), ["din18599.geg.mean-u.1", "din18599.geg.mean-u.2"]);
        } else if id == "noncompliant-detached" {
            assert_eq!(report.failing().map(|check| check.id.as_str()).collect::<Vec<_>>(), ["din18599.geg.ht-prime"]);
        } else {
            assert!(report.failing().next().is_none(), "{id}");
            assert!(report.unverified().any(|check| check.id == "din18599.2.transparent-area-basis"));
        }
    }
}

/// 🌉️ A low surcharge without evidence cannot carry a pass on its own, never turns into a failure, and leaves clear verdicts alone.
#[test]
fn a_low_bridge_surcharge_without_evidence_never_carries_a_pass() {
    use semio_s_artifact_norm_din18599_model::subjects::{compliant_detached_house, noncompliant_detached_house};
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence};
    let status = |doc: &Din18599Snapshot, id: &str| row(&evaluate_document(doc), id).status;
    let mut reference = compliant_detached_house();
    for element in &mut reference.elements {
        element.u_value_w_m2k = crate::reference_u(element);
    }
    let verdicts: Vec<_> = [0.0, 0.05, 0.10].into_iter().map(|surcharge| {
        reference.delta_u_wb_w_m2k = surcharge;
        status(&reference, "din18599.geg.ht-prime")
    }).collect();
    assert_eq!(verdicts, [CheckStatus::UnverifiedBasis, CheckStatus::UnverifiedBasis, CheckStatus::Fail]);
    reference.delta_u_wb_w_m2k = 0.05;
    let told = row(&evaluate_document(&reference), "din18599.geg.ht-prime").explanation.clone();
    assert!(told.en.contains("flat value 0.10") && told.de.contains("Pauschalwert 0,10"));
    reference.thermal_bridge_correction = Some(ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: Vec::new() });
    for passing in [&reference, &compliant_detached_house()] {
        assert!(within_cited_limit(row(&evaluate_document(passing), "din18599.geg.ht-prime")));
    }
    assert_eq!(status(&noncompliant_detached_house(), "din18599.geg.ht-prime"), CheckStatus::Fail);

    let mut home = with_transparent_ratio(compliant_detached_house());
    home.automation_class = AutomationClass::D;
    home.delta_u_wb_w_m2k = 0.0;
    let low = derive_balance(&home).q_p_kwh;
    let strict = derive_balance(&Din18599Snapshot { delta_u_wb_w_m2k: 0.10, ..home.clone() }).q_p_kwh;
    let reference_demand = derive_balance(&home).q_p_ref_kwh;
    let energy = |doc: &Din18599Snapshot| {
        let report = evaluate_document(doc);
        assert_eq!(row(&report, "din18599.geg.qp").status, CheckStatus::UnverifiedBasis);
        row(&report, "din18599.geg.qp").explanation.en.clone()
    };
    assert!(energy(&home).contains("the comparison does not decide"));
    home.geg_qp_factor = (low + strict) / 2.0 / reference_demand;
    assert!(energy(&home).contains("flat value 0.10"));
    home.geg_qp_factor = low / 2.0 / reference_demand;
    assert!(energy(&home).contains("the comparison does not decide"));
}

/// ⚖️ A recorded factor above the statutory one never raises the limit of the primary energy; a stricter one lowers it.
#[test]
fn a_recorded_primary_energy_factor_never_relaxes_the_statutory_limit() {
    let with_factor = |factor: f64| {
        let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
        doc.geg_qp_factor = factor;
        let report = evaluate_document(&doc);
        let check = row(&report, "din18599.geg.qp");
        (check.status, check.limit.value, check.explanation.clone())
    };
    let (status, statutory, plain) = with_factor(0.55);
    assert_eq!(status, CheckStatus::UnverifiedBasis);
    assert!(!plain.en.contains("would relax"));
    let (status, relaxed, told) = with_factor(100.0);
    assert_eq!((status, relaxed), (CheckStatus::UnverifiedBasis, statutory));
    assert!(told.en.contains("The recorded factor 100 would relax the statutory 0.55") && told.de.contains("gesetzlichen Wert 0,55"));
    let (_, stricter, _) = with_factor(0.4);
    assert!((stricter / statutory - 0.4 / 0.55).abs() < 1e-9);
}

/// 🔟️ Whether both languages of a text carry a decimal number, each only with its own decimal mark.
fn decimals_follow_the_language(text: &LocalizedCopy) -> bool {
    let between_digits = |text: &str, mark: u8| text.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == mark && w[2].is_ascii_digit());
    between_digits(&text.en, b'.') && !between_digits(&text.en, b',') && between_digits(&text.de, b',') && !between_digits(&text.de, b'.')
}

/// 🌍️ The edits a visitor of the web page makes in the `demo` example change exactly the numbers of the neutral vectors, which the independent oracle reproduces.
#[test]
fn the_edits_of_the_web_page_give_the_neutral_numbers() {
    let kwh = |quantity: &Quantity| semio_s_plugin_norm_compliance::UnitId::KilowattHour.from_si(quantity.value).round();
    for row_text in include_str!("🧫️fixtures/🌍️web-edits.tsv").lines().skip(1) {
        let cells: Vec<_> = row_text.split('\t').collect();
        let mut doc = <Din18599Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(examples::demo::PRIMARY_TEXT).expect("demo");
        match cells[0] {
            "" => {}
            "heating.energyCarrier" => doc.heating.energy_carrier = cells[1].into(),
            path => apply_path_f64(&mut doc, path, cells[1].parse().unwrap()),
        }
        let report = evaluate_document(&doc);
        let (transmission, energy, floor) = (row(&report, "din18599.geg.ht-prime"), row(&report, "din18599.geg.qp"), row(&report, "din18599.1.net-floor-area"));
        let balance = derive_balance(&doc);
        let found = [
            format!("{:.3}", transmission.computed.value), format!("{:.3}", transmission.limit.value), format!("{:?}", transmission.status),
            kwh(&energy.computed).to_string(), kwh(&energy.limit).to_string(), format!("{:?}", energy.status),
            format!("{:.0}", balance.q_h_nd_kwh), format!("{:.0}", balance.q_c_nd_kwh), format!("{:?}", floor.status),
            format!("{:.1}", floor.computed.value), format!("{:.1}", floor.limit.value),
        ];
        assert_eq!(found.each_ref().map(String::as_str), cells[2..], "{row_text}");
        assert!(energy.explanation.en.contains(cells[5]) && energy.explanation.de.contains(cells[5]), "{row_text}: {:?}", energy.explanation);
    }
}

#[test]
fn an_existing_building_never_fails_by_a_new_building_limit() {
    for row_text in include_str!("🧫️fixtures/🏚️existing-building.tsv").lines().skip(1) {
        let cells: Vec<_> = row_text.split('\t').collect();
        let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
        doc.construction_state = if cells[0] == "NewBuilding" { ConstructionState::NewBuilding } else { ConstructionState::ExistingBuilding };
        doc.geg_qp_factor = cells[1].parse().unwrap();
        let report = evaluate_document(&doc);
        let (energy, transmission) = (row(&report, "din18599.geg.qp"), row(&report, "din18599.geg.ht-prime"));
        assert_eq!((energy.status, energy.utilization > 1.0), (CheckStatus::UnverifiedBasis, cells[2] == "true"), "{row_text}");
        assert_eq!(format!("{:?}", transmission.status), cells[3], "{row_text}");
        assert_eq!(transmission.remedies.is_empty(), cells[3] != "Fail", "{row_text}");
        assert!(decimals_follow_the_language(&transmission.explanation), "{:?}", transmission.explanation);
    }
}

#[test]
fn an_existing_building_within_the_new_building_limits_keeps_its_verdicts() {
    let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house());
    let new = evaluate_document(&doc);
    doc.construction_state = ConstructionState::ExistingBuilding;
    let existing = evaluate_document(&doc);
    for id in ["din18599.geg.qp", "din18599.geg.ht-prime"] {
        assert_eq!(row(&existing, id).status, row(&new, id).status, "{id}");
    }
}

#[test]
fn an_existing_office_never_fails_by_the_annex_3_means() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    doc.building_category = BuildingCategory::NonResidential;
    let means = |doc: &Din18599Snapshot| evaluate_document(doc).checks.into_iter().filter(|check| check.id.starts_with("din18599.geg.mean-u.") && check.utilization > 1.0).collect::<Vec<_>>();
    let new = means(&doc);
    assert!(!new.is_empty() && new.iter().all(|check| check.status == CheckStatus::Fail));
    doc.construction_state = ConstructionState::ExistingBuilding;
    let existing = means(&doc);
    assert_eq!(existing.len(), new.len());
    assert!(existing.iter().all(|check| check.status == CheckStatus::UnverifiedBasis && check.remedies.is_empty() && decimals_follow_the_language(&check.explanation)));
}

#[test]
fn residential_hot_water_matches_table_4_fixtures() {
    let cases = include_str!("../../../🧪️tests/🧫️fixtures/🚿residential-hot-water/🔣️.tsv");
    for row in cases.lines().skip(1) {
        let mut cells = row.split('\t');
        let area = cells.next().unwrap().parse().unwrap();
        let dwellings = cells.next().unwrap().parse().unwrap();
        let expected = cells.next().unwrap();
        let estimate = crate::residential_dhw_useful_kwh_a(area, dwellings);
        if expected == "scope" {
            assert_eq!(estimate, None, "{row}");
        } else {
            let expected = expected.parse::<f64>().unwrap();
            assert!((estimate.unwrap() - expected).abs() < 1e-9, "{row}");
        }
    }
}

#[test]
fn residential_hot_water_uses_geometry_in_live_balance() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    doc.net_floor_area_m2 = 140.0;
    doc.dhw.dwelling_count = 1;
    doc.dhw.specific_demand_kwh_person_a = 900.0;
    doc.zones[0].occupants = 12;
    assert_eq!(crate::derive_balance(&doc).q_w_useful_kwh, 1330.0);
    doc.dhw.dwelling_count = 2;
    assert_eq!(crate::derive_balance(&doc).q_w_useful_kwh, 1820.0);
    doc.dhw.dwelling_count = 0;
    let report = evaluate_document(&doc);
    for id in ["din18599.10.residential-dhw", "din18599.8.dhw", "din18599.geg.qp"] {
        let result = report.checks.iter().find(|result| result.id == id).unwrap();
        assert_eq!(result.status, CheckStatus::UnverifiedBasis, "{id}");
    }
}

#[test]
fn own_comparison_values_inform_and_never_decide() {
    use crate::{own_dhw_loss_allowances as allowance, own_lighting_power_density as lighting, OWN_COOLING_TO_HEATING_RATIO, OWN_HEATING_SYSTEM_EFFICIENCY};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧭️own-comparison-values/🔣️.json")).unwrap();
    let (light, water) = (&fixture["lightingPowerWM2"], &fixture["hotWater"]);
    for (constant, expected, id) in [
        (lighting::RESIDENTIAL, &light["WFH"], "ndp.din18599.comparison.lighting.wfh"),
        (lighting::OFFICE, &light["Office"], "ndp.din18599.comparison.lighting.office"),
        (lighting::SCHOOL, &light["School"], "ndp.din18599.comparison.lighting.school"),
        (OWN_HEATING_SYSTEM_EFFICIENCY, &fixture["heatingSystemEfficiency"], "ndp.din18599.comparison.heating-efficiency"),
        (OWN_COOLING_TO_HEATING_RATIO, &fixture["coolingToHeatingRatio"], "ndp.din18599.comparison.cooling-to-heating"),
        (allowance::STORAGE_OF_USEFUL, &water["storageOfUseful"], "ndp.din18599.comparison.dhw.storage"),
        (allowance::DISTRIBUTION_OF_USEFUL, &water["distributionOfUseful"], "ndp.din18599.comparison.dhw.distribution"),
        (allowance::STORAGE_FLOOR_KWH_A, &water["storageFloorKwhA"], "ndp.din18599.comparison.dhw.storage-floor"),
        (allowance::DISTRIBUTION_FLOOR_KWH_A, &water["distributionFloorKwhA"], "ndp.din18599.comparison.dhw.distribution-floor"),
    ] {
        assert_eq!(constant, expected.as_f64().unwrap());
        assert_eq!(semio_s_plugin_norm_compliance::ndp(id).map(|entry| entry.recommended), Some(semio_s_plugin_norm_compliance::NdpValue::Number(constant)), "{id}");
    }
    let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house());
    doc.net_floor_area_m2 = 140.0;
    doc.zones[0].lighting_power_w_m2 = 40.0;
    doc.heating.generation_efficiency = 0.4;
    (doc.heating.distribution_efficiency, doc.heating.storage_efficiency, doc.heating.transfer_efficiency) = (1.0, 1.0, 1.0);
    (doc.dhw.dwelling_count, doc.dhw.storage_loss_kwh_a, doc.dhw.distribution_loss_kwh_a) = (1, 800.0, 400.0);
    doc.cooling.plant = Some(semio_s_artifact_norm_din18599_model::CoolingPlant { eer: 3.0, energy_carrier: "electricity".into() });
    let report = evaluate_document(&doc);
    let balance = derive_balance(&doc);
    let informs = |check: &semio_s_plugin_norm_compliance::CheckResult, name: &str| {
        assert_eq!((check.status, check.utilization), (CheckStatus::Info, 0.0), "{name}");
        assert!(check.remedies.is_empty(), "{name}");
        assert!(check.explanation.en.contains("this model's own comparison value") && check.explanation.de.contains("eigener Vergleichswert dieses Modells"), "{name}");
    };
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let check = report.checks.iter().find(|check| check.id.starts_with(case["check"].as_str().unwrap())).unwrap();
        let expected = |plain: &str, energy: &str| case[plain].as_f64().unwrap_or_else(|| Quantity::energy_kwh(case[energy].as_f64().unwrap()).value);
        for (found, wanted) in [(check.computed.value, expected("computed", "computedKwh")), (check.limit.value, expected("comparison", "comparisonKwh"))] {
            assert!((found - wanted).abs() <= 1e-9 * wanted, "{name}: {found} against {wanted}");
        }
        informs(check, name);
    }
    let cooling = row(&report, "din18599.7.cooling");
    informs(cooling, "cooling");
    assert_eq!((cooling.computed.value, cooling.limit.value), (Quantity::energy_kwh(balance.q_c_nd_kwh).value, Quantity::energy_kwh(balance.q_h_nd_kwh * 0.5).value));
}

#[test]
fn norm_table_rows_match_cited_sources() {
    use crate::{
        din_v_18599_10_dhw_specific, din_v_18599_10_fan_hours, din_v_18599_10_zone_defaults, din_v_18599_11_automation_factor, din_v_18599_2_adjacency_fx, DIN_V_18599_1_DAYS_PER_MONTH, DIN_V_18599_1_RHO_CA, din_v_18599_2_c_wirk_wh_m2k, zone_heat_capacity_wh_k, DIN_V_18599_2_UTILIZATION_A0, DIN_V_18599_2_UTILIZATION_TAU0_H, DIN_V_18599_5_ETA_SYS_FLOOR, geg_anlage1_tabelle1_heating_eta, GEG_SECTION_16_HT_PRIME_RATIO, geg_anlage1_reference_u, geg_anlage4_primary_energy_factors, GEG_ANLAGE1_DELTA_U_WB_REF, GEG_ANLAGE1_REFERENCE_OUTDOOR_AIR_CHANGE_1_H, GEG_ANLAGE1_WINDOW_G_REF, GEG_SECTION10_QP_FACTOR_DEFAULT,
    };
    assert!((geg_anlage4_primary_energy_factors::NATURAL_GAS - 1.1).abs() < 1e-12);
    assert!((geg_anlage4_primary_energy_factors::ELECTRICITY_GRID - 1.8).abs() < 1e-12);
    assert!((geg_anlage4_primary_energy_factors::BIOMASS - 0.2).abs() < 1e-12);
    assert!((geg_anlage1_reference_u::WALL_AND_FLOOR_TO_OUTDOORS - 0.28).abs() < 1e-12);
    assert!((GEG_ANLAGE1_REFERENCE_OUTDOOR_AIR_CHANGE_1_H - 0.50).abs() < 1e-12);
    assert!((GEG_ANLAGE1_DELTA_U_WB_REF - 0.05).abs() < 1e-12);
    assert!((geg_anlage1_tabelle1_heating_eta::GENERATION - 0.95).abs() < 1e-12);
    assert!((GEG_ANLAGE1_WINDOW_G_REF - 0.60).abs() < 1e-12);
    assert!((din_v_18599_10_fan_hours::RESIDENTIAL_WFH - 5000.0).abs() < 1e-12);
    assert!((din_v_18599_10_dhw_specific::RESIDENTIAL - 500.0).abs() < 1e-12);
    assert!((GEG_SECTION_16_HT_PRIME_RATIO - 1.0).abs() < 1e-12);
    assert!((din_v_18599_11_automation_factor::CLASS_A - 0.88).abs() < 1e-12);
    assert!((din_v_18599_2_adjacency_fx::GROUND - 0.6).abs() < 1e-12);
    assert!((din_v_18599_10_zone_defaults::THETA_I_HEAT_C - 20.0).abs() < 1e-12);
    assert!((din_v_18599_10_zone_defaults::THETA_I_COOL_RESIDENTIAL_C - 25.0).abs() < 1e-12);
    assert!((din_v_18599_10_zone_defaults::THETA_I_COOL_NON_RESIDENTIAL_C - 24.0).abs() < 1e-12);
    assert!((DIN_V_18599_2_UTILIZATION_A0 - 1.0).abs() < 1e-12);
    assert!((DIN_V_18599_2_UTILIZATION_TAU0_H - 16.0).abs() < 1e-12);
    assert!((din_v_18599_2_c_wirk_wh_m2k::LIGHT - 50.0).abs() < 1e-12);
    assert!((din_v_18599_2_c_wirk_wh_m2k::MEDIUM - 90.0).abs() < 1e-12);
    assert!((din_v_18599_2_c_wirk_wh_m2k::HEAVY - 130.0).abs() < 1e-12);
    assert!((DIN_V_18599_1_RHO_CA - 0.34).abs() < 1e-12);
    assert!((DIN_V_18599_1_DAYS_PER_MONTH.iter().sum::<f64>() - 365.0).abs() < 1e-12);
    assert!((DIN_V_18599_5_ETA_SYS_FLOOR - 0.05).abs() < 1e-12);
    assert!((GEG_SECTION10_QP_FACTOR_DEFAULT - 0.55).abs() < 1e-12);
}

#[test]
fn remedy_law_apply_delta_u_wb_makes_ht_check_pass() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    doc.delta_u_wb_w_m2k = 0.55;
    let report = evaluate_document(&doc);
    let ht = report.checks.iter().find(|c| c.id == "din18599.geg.ht-prime").expect("ht");
    assert_eq!(ht.status, CheckStatus::Fail);
    assert_eq!(ht.subject.path, "deltaUWbWM2k");
    let remedy = ht.remedies.iter().find(|r| r.applicable && r.target.path == "deltaUWbWM2k").expect("ΔU_WB remedy on failing H′T");
    let mut tree = semio_framework_value::ToValue::to_value(&doc);
    set_value_at_path(&mut tree, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value)).expect("set deltaUWbWM2k");
    apply_path_f64(&mut doc, &remedy.target.path, remedy.required.value);
    assert!((doc.delta_u_wb_w_m2k - remedy.required.value).abs() < 1e-12);
    let again = evaluate_document(&doc);
    let ht2 = again.checks.iter().find(|c| c.id == "din18599.geg.ht-prime").unwrap();
    assert!(ht2.utilization <= 1.0 + 1e-6, "u={} after ΔU_WB remedy", ht2.utilization);
    assert!(within_cited_limit(ht2), "{}", ht2.explanation.en);
}

#[test]
fn every_emitted_path_resolves_via_get_value_at_path() {
    let doc = semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house();
    let report = evaluate_document(&doc);
    let tree = semio_framework_value::ToValue::to_value(&doc);
    let mut saw_id = false;
    let mut resolved = 0usize;
    for check in &report.checks {
        if !check.subject.path.is_empty() {
            parse_path(&check.subject.path).unwrap_or_else(|e| panic!("parse subject {}: {e}", check.subject.path));
            get_value_at_path(&tree, &check.subject.path).unwrap_or_else(|e| panic!("resolve subject {}: {e}", check.subject.path));
            resolved += 1;
            if check.subject.path.contains("[id=") {
                saw_id = true;
            }
        }
        for remedy in &check.remedies {
            if remedy.target.path.is_empty() {
                continue;
            }
            parse_path(&remedy.target.path).unwrap_or_else(|e| panic!("parse remedy {}: {e}", remedy.target.path));
            get_value_at_path(&tree, &remedy.target.path).unwrap_or_else(|e| panic!("resolve remedy {}: {e}", remedy.target.path));
            resolved += 1;
            if remedy.target.path.contains("[id=") {
                saw_id = true;
            }
            if remedy.options.is_empty() {
                let mut probe = tree.clone();
                set_value_at_path(&mut probe, &remedy.target.path, semio_framework_value::DslValue::float(remedy.required.value))
                    .unwrap_or_else(|e| panic!("set_value_at_path {}: {e}", remedy.target.path));
            }
        }
    }
    assert!(resolved >= 4, "resolved={resolved}");
    assert!(saw_id, "expected at least one [id=…] entity path");
}

#[test]
fn two_zone_moving_element_changes_zone_balances() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house();
    let before = zone_balances(&doc, &doc.elements, doc.delta_u_wb_w_m2k);
    let living_before = before.iter().find(|z| z.zone_id == "zone-living").unwrap();
    let office_before = before.iter().find(|z| z.zone_id == "zone-office").unwrap();
    if let Some(el) = doc.elements.iter_mut().find(|e| e.id == "win-s") {
        el.zone_id = "zone-office".into();
    }
    let after = zone_balances(&doc, &doc.elements, doc.delta_u_wb_w_m2k);
    let living_after = after.iter().find(|z| z.zone_id == "zone-living").unwrap();
    let office_after = after.iter().find(|z| z.zone_id == "zone-office").unwrap();
    assert!((living_before.h_t - living_after.h_t).abs() > 0.5, "living H_T {} -> {}", living_before.h_t, living_after.h_t);
    assert!((office_before.h_t - office_after.h_t).abs() > 0.5, "office H_T {} -> {}", office_before.h_t, office_after.h_t);
    assert!(
        (living_before.q_h_nd_kwh - living_after.q_h_nd_kwh).abs() > 1.0
            || (living_before.q_c_nd_kwh - living_after.q_c_nd_kwh).abs() > 1.0,
        "living demand q_h {}→{} q_c {}→{}",
        living_before.q_h_nd_kwh,
        living_after.q_h_nd_kwh,
        living_before.q_c_nd_kwh,
        living_after.q_c_nd_kwh
    );
    assert!(
        (office_before.q_h_nd_kwh - office_after.q_h_nd_kwh).abs() > 1.0
            || (office_before.q_c_nd_kwh - office_after.q_c_nd_kwh).abs() > 1.0,
        "office demand q_h {}→{} q_c {}→{}",
        office_before.q_h_nd_kwh,
        office_after.q_h_nd_kwh,
        office_before.q_c_nd_kwh,
        office_after.q_c_nd_kwh
    );
}

#[test]
fn lighting_and_fan_hours_follow_the_zone_profile() {
    let rows = include_str!("../../../🧪️tests/🧫️fixtures/🕰️profile-hours/🔣️.tsv");
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    for row in rows.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let number = |column: usize| fields[column].parse::<f64>().unwrap();
        let profile = if fields[0] == "WFH" { UsageProfile::WFH } else { UsageProfile::Office };
        doc.zones[0].usage_profile = profile;
        doc.zones[0].area_m2 = number(1);
        doc.zones[0].lighting_power_w_m2 = number(2);
        doc.lighting.control_factor = number(3);
        doc.ventilation.fan_power_w = number(5);
        let balance = derive_balance(&doc);
        assert!((balance.q_l_kwh - number(7)).abs() < 1e-9, "{row}");
        assert!((balance.q_f_aux_kwh - number(8)).abs() < 1e-9, "{row}");
    }
    doc.building_category = BuildingCategory::Residential;
    assert_eq!(derive_balance(&doc).q_l_kwh, 0.0);
}

#[test]
fn named_fan_schedules_apply_only_to_their_zone_usage() {
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;

    let rows = include_str!("../../../🧪️tests/🧫️fixtures/🕰️fan-schedules/🔣️.tsv");
    let mut document = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    document.zones.truncate(1);
    document.ventilation.fan_power_w = 100.0;
    for row in rows.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let zone = &mut document.zones[0];
        zone.usage_profile = match fields[0] {
            "Office" => UsageProfile::Office,
            "School" => UsageProfile::School,
            "WFH" => UsageProfile::WFH,
            _ => panic!("unknown zone usage in {row}"),
        };
        zone.fan_schedule = match fields[1] {
            "IndividualOffice2018" => Some(FanOperatingSchedule::IndividualOffice2018),
            "GroupOffice2018" => Some(FanOperatingSchedule::GroupOffice2018),
            "ClassroomOrKindergarten2018" => Some(FanOperatingSchedule::ClassroomOrKindergarten2018),
            "None" => None,
            _ => panic!("unknown fan schedule in {row}"),
        };
        let expected = fields[2].parse::<u16>().ok().zip(fields[3].parse::<u16>().ok());
        assert_eq!(crate::zone_fan_schedule(zone), expected, "{row}");
        let selected = zone.fan_schedule.is_some();
        let id = format!("din18599.10.fan-schedule.{}", zone.id);
        let hours = fields[5].parse::<f64>().unwrap();
        assert!((derive_balance(&document).q_f_aux_kwh - hours / 10.0).abs() < 1e-9, "{row}");
        let report = evaluate_document(&document);
        let entry = report.checks.iter().find(|check| check.id == id);
        let status = selected.then_some(if expected.is_some() { CheckStatus::Info } else { CheckStatus::UnverifiedBasis });
        assert_eq!(entry.map(|check| check.status), status, "{row}");
    }
}

#[test]
fn every_applicable_editable_leaf_influences_a_check() {
    let mut office = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    office.zones[0].thermal_mass_class = ThermalMassClass::Custom;
    let fixtures: [(&str, semio_s_artifact_norm_din18599_model::Din18599Snapshot); 3] = [
        ("cooled_office_building", office),
        ("compliant_two_zone_house", semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house()),
        ("compliant_detached_house", semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house()),
    ];
    for (fixture_name, base) in fixtures {
        assert_fixture_leaves_influence_checks(fixture_name, &base);
        assert_climate_payload_influences_checks(fixture_name, &base);
    }
}

fn check_sig(report: &CheckReport) -> Vec<(String, CheckStatus, i64, i64, i64, LocalizedCopy)> {
    report
        .checks
        .iter()
        .map(|c| {
            (
                c.id.clone(),
                c.status,
                (c.computed.value * 1e6).round() as i64,
                (c.limit.value * 1e6).round() as i64,
                (c.utilization * 1e9).round() as i64,
                c.explanation.clone(),
            )
        })
        .collect()
}

fn indexed_leaf<'a>(path: &'a str, collection: &str) -> Option<(usize, &'a str)> {
    let (index, field) = path.strip_prefix(collection)?.strip_prefix('[')?.split_once("].")?;
    Some((index.parse().ok()?, field))
}

fn leaf_applies(base: &Din18599Snapshot, path: &str) -> bool {
    let residential = base.building_category == BuildingCategory::Residential;
    let uses_dhw_profile = residential_dhw_profile_kwh_a(base).is_some();
    if let Some((index, field)) = indexed_leaf(path, "elements") {
        return !matches!(field, "fc" | "gValue" | "orientationDeg" | "tiltDeg") || base.elements[index].kind.transmits_solar_radiation();
    }
    if let Some((index, field)) = indexed_leaf(path, "zones") {
        let zone = &base.zones[index];
        return match field {
            "cWirkWhM2k" => zone.thermal_mass_class == ThermalMassClass::Custom,
            "internalGainsWM2" => zone.usage_profile != UsageProfile::WFH || residential_daily_gain_wh_m2(base).is_none(),
            "occupants" => !uses_dhw_profile,
            _ => true,
        };
    }
    match path {
        "lighting.controlFactor" => !residential,
        "dhw.dwellingCount" => residential,
        "dhw.specificDemandKwhPersonA" | "useClass" => !uses_dhw_profile,
        "renewables.pvEfficiency" => base.renewables.pv_area_m2 > 0.0,
        _ => true,
    }
}

fn assert_fixture_leaves_influence_checks(fixture_name: &str, base: &semio_s_artifact_norm_din18599_model::Din18599Snapshot) {
    let base_sig = check_sig(&evaluate_document(base));
    let value = serde_json::to_value(base).expect("json");
    let mut leaves = Vec::new();
    walk_leaves("", &value, &mut |path| {
        if path.is_empty() || path == "attachment" {
            return;
        }
        let leaf = path.rsplit(['.', '[']).next().unwrap_or(path);
        if leaf == "labelEn" || leaf == "labelDe" || leaf == "id" || leaf.starts_with("id=") {
            return;
        }
        leaves.push(path.to_string());
    });
    assert!(!leaves.is_empty(), "{fixture_name}: expected editable leaves");
    let mut mismatches = Vec::new();
    for path in &leaves {
        let mut tree = serde_json::to_value(base).unwrap();
        let cur = resolve_json_path(&tree, path).cloned();
        let Some(cur) = cur else { continue };
        match cur {
            serde_json::Value::Number(n) if n.is_u64() => {
                let count = n.as_u64().unwrap();
                *resolve_json_path_mut(&mut tree, path).unwrap() = serde_json::json!(count.saturating_mul(2).max(1));
            }
            serde_json::Value::Number(n) => {
                let v = n.as_f64().unwrap_or(0.0);
                let nv = if path.contains("orientation") {
                    v + 90.0
                } else if path.contains("tilt") {
                    if v > 60.0 {
                        20.0
                    } else if v < 30.0 {
                        70.0
                    } else {
                        5.0
                    }
                } else if path.ends_with(".fc") || path.ends_with(".gValue") {
                    if v >= 0.99 {
                        0.4
                    } else {
                        (v * 0.5).max(0.1)
                    }
                } else if path.contains("thetaI") {
                    v + 8.0
                } else if path.contains("pvArea") || path.contains("pvEfficiency") {
                    (v * 0.05).max(0.01)
                } else if v.abs() < 1e-12 {
                    1.0
                } else {
                    v * 2.0
                };
                set_json_number(&mut tree, path, nv);
            }
            serde_json::Value::Bool(b) => set_json_bool(&mut tree, path, !b),
            serde_json::Value::String(s) => {
                let ns = perturb_string(path, &s);
                set_json_string(&mut tree, path, &ns);
            }
            _ => continue,
        }
        let Ok(perturbed) = serde_json::from_value::<semio_s_artifact_norm_din18599_model::Din18599Snapshot>(tree) else {
            continue;
        };
        let sig = check_sig(&evaluate_document(&perturbed));
        let expected = leaf_applies(base, path);
        if (sig != base_sig) != expected {
            mismatches.push((path, expected));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{fixture_name}: field and expected check influence: {mismatches:?}"
    );
}

fn assert_climate_payload_influences_checks(fixture_name: &str, base: &semio_s_artifact_norm_din18599_model::Din18599Snapshot) {
    let base_sig = check_sig(&evaluate_document(base));
    let mut cold = base.clone();
    for t in &mut cold.climate.theta_e_c {
        *t -= 5.0;
    }
    cold.climate_table = semio_s_artifact_norm_din18599_model::din18599_climate_table_child(&cold.climate);
    let sig_t = check_sig(&evaluate_document(&cold));
    assert!(
        sig_t != base_sig,
        "{fixture_name}: climate θ_e payload must change Q_h/Q_c/q_p checks"
    );
    let mut bright = base.clone();
    for g in &mut bright.climate.g_h_w_m2 {
        *g = (*g * 2.0).max(50.0);
    }
    bright.climate_table = semio_s_artifact_norm_din18599_model::din18599_climate_table_child(&bright.climate);
    let sig_g = check_sig(&evaluate_document(&bright));
    assert!(
        sig_g != base_sig,
        "{fixture_name}: climate G_h payload must change Q_h/Q_c/q_p checks"
    );
}

fn perturb_string(path: &str, s: &str) -> String {
    if path == "buildingCategory" {
        return if s == "Residential" { "NonResidential".into() } else { "Residential".into() };
    }
    if path == "constructionState" {
        return if s == "NewBuilding" { "ExistingBuilding".into() } else { "NewBuilding".into() };
    }
    if path == "useClass" {
        return if s == "ResidentialUpToTwoDwellings" { "ResidentialMultifamily".into() } else { "ResidentialUpToTwoDwellings".into() };
    }
    if path.ends_with("usageProfile") || path.contains("usageProfile") {
        return if s == "WFH" { "Office".into() } else { "WFH".into() };
    }
    if path.ends_with(".thermalMassClass") {
        return if s == "Heavy" { "Medium".into() } else { "Heavy".into() };
    }
    if path.ends_with(".kind") {
        return if matches!(s, "Wall" | "Floor") { "Roof".into() } else { "Wall".into() };
    }
    if path.ends_with(".adjacency") {
        return if s == "Outdoor" { "Ground".into() } else { "Outdoor".into() };
    }
    if path.ends_with("zoneId") || path.contains(".zoneId") {
        return if s == "zone-living" { "zone-office".into() } else { "zone-living".into() };
    }
    if path.contains("childId") || path.ends_with("artifactId") {
        return format!("dangling-climate-{s}");
    }
    if path.contains("artifactKind") {
        return "s.stdio.bogus".into();
    }
    if path.ends_with("standard") && path.contains("climate") {
        return "v9".into();
    }
    if path.ends_with("subset") && path.contains("climate") {
        return "matrix".into();
    }
    if path.contains("energyCarrier") {
        return if s == "electricity" { "biomass".into() } else { "electricity".into() };
    }
    if s == "natural_gas" {
        "heating_oil".into()
    } else if s == "B" {
        "A".into()
    } else if s == "DetailedMonthly" {
        "Tabular".into()
    } else if s == "Detached" {
        "SemiDetached".into()
    } else {
        format!("{s}-x")
    }
}

fn walk_leaves(path: &str, value: &serde_json::Value, visit: &mut dyn FnMut(&str)) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let child = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                if matches!(v, serde_json::Value::Object(_) | serde_json::Value::Array(_)) {
                    walk_leaves(&child, v, visit);
                } else {
                    visit(&child);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                let child = format!("{path}[{i}]");
                walk_leaves(&child, v, visit);
            }
        }
        _ => visit(path),
    }
}

#[test]
fn duplicate_zone_id_fails_integrity() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house();
    assert!(doc.zones.len() >= 2);
    let first = doc.zones[0].id.clone();
    doc.zones[1].id = first;
    let report = evaluate_document(&doc);
    let fail = report
        .checks
        .iter()
        .find(|c| c.id.starts_with("din18599.integrity.duplicate.zones.") && c.status == CheckStatus::Fail)
        .expect("duplicate zone id Fail");
    assert!(!fail.remedies.is_empty());
    assert!(fail.remedies.iter().any(|r| r.applicable && !r.options.is_empty()));
    assert_ne!(fail.explanation.en, fail.explanation.de);
}

#[test]
fn duplicate_element_id_fails_integrity() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    assert!(doc.elements.len() >= 1);
    let dup = doc.elements[0].clone();
    doc.elements.push(dup);
    let report = evaluate_document(&doc);
    let fail = report
        .checks
        .iter()
        .find(|c| c.id.starts_with("din18599.integrity.duplicate.elements.") && c.status == CheckStatus::Fail)
        .expect("duplicate element id Fail");
    assert!(!fail.remedies.is_empty());
    assert!(fail.remedies.iter().any(|r| r.applicable && !r.options.is_empty()));
    assert_ne!(fail.explanation.en, fail.explanation.de);
}

#[test]
fn no_identical_en_de_explanations_in_committed_examples() {
    let examples = [
        semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house(),
        semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house(),
        semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house(),
        semio_s_artifact_norm_din18599_model::subjects::cooled_office_building(),
    ];
    let mut identical = Vec::new();
    for snap in examples {
        let report = evaluate_document(&snap);
        for c in &report.checks {
            if c.explanation.en == c.explanation.de && !c.explanation.en.is_empty() {
                let stripped: String = c.explanation.en.chars().filter(|ch| ch.is_alphabetic()).collect();
                if !stripped.is_empty() {
                    identical.push((c.id.clone(), c.explanation.en.clone()));
                }
            }
            for rem in &c.remedies {
                if rem.action.en == rem.action.de {
                    let stripped: String = rem.action.en.chars().filter(|ch| ch.is_alphabetic()).collect();
                    if !stripped.is_empty() {
                        identical.push((format!("{}#remedy", c.id), rem.action.en.clone()));
                    }
                }
            }
        }
    }
    assert!(identical.is_empty(), "identical en/de text: {identical:?}");
}

fn resolve_json_path<'a>(root: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut cur = root;
    for seg in path.split('.') {
        if let Some((name, rest)) = seg.split_once('[') {
            if !name.is_empty() {
                cur = cur.get(name)?;
            }
            let idx: usize = rest.trim_end_matches(']').parse().ok()?;
            cur = cur.get(idx)?;
        } else {
            cur = cur.get(seg)?;
        }
    }
    Some(cur)
}

fn set_json_number(root: &mut serde_json::Value, path: &str, value: f64) {
    if let Some(slot) = resolve_json_path_mut(root, path) {
        *slot = serde_json::json!(value);
    }
}
fn set_json_bool(root: &mut serde_json::Value, path: &str, value: bool) {
    if let Some(slot) = resolve_json_path_mut(root, path) {
        *slot = serde_json::json!(value);
    }
}
fn set_json_string(root: &mut serde_json::Value, path: &str, value: &str) {
    if let Some(slot) = resolve_json_path_mut(root, path) {
        *slot = serde_json::json!(value);
    }
}
fn resolve_json_path_mut<'a>(root: &'a mut serde_json::Value, path: &str) -> Option<&'a mut serde_json::Value> {
    let mut cur = root;
    for seg in path.split('.') {
        if let Some((name, rest)) = seg.split_once('[') {
            if !name.is_empty() {
                cur = cur.get_mut(name)?;
            }
            let idx: usize = rest.trim_end_matches(']').parse().ok()?;
            cur = cur.get_mut(idx)?;
        } else {
            cur = cur.get_mut(seg)?;
        }
    }
    Some(cur)
}

#[test]
fn the_utilisation_factors_reproduce_the_independent_mpmath_vectors() {
    let doc: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🔣️.json")).expect("cross-check vectors");
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs());
    for row in doc["utilisationFactor"].as_array().expect("rows") {
        let (a, gamma) = (row["a"].as_f64().expect("a"), row["gamma"].as_f64().expect("gamma"));
        assert!(near(heating_utilization(gamma, a), row["etaHeating"].as_f64().expect("heating")), "heating a {a} gamma {gamma}");
        assert!(near(cooling_utilization(gamma, a), row["etaCooling"].as_f64().expect("cooling")), "cooling a {a} gamma {gamma}");
    }
    assert!((heating_utilization(1e300, 60.0) - 1e-300).abs() < 1e-290);
    assert!((cooling_utilization(1e-3, 60.0) - 1e-3).abs() < 1e-12);
}

#[test]
fn the_zone_heat_capacity_follows_the_thermal_mass_class_or_the_explicit_value_of_the_oracle_vectors() {
    use crate::zone_heat_capacity_wh_k;
    use semio_s_artifact_norm_din18599_model::ThermalMassClass;
    let doc: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🔣️.json")).expect("cross-check vectors");
    let mut zone = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house().zones[0].clone();
    for row in doc["heatCapacity"].as_array().expect("rows") {
        zone.thermal_mass_class = match row["thermalMassClass"].as_str().expect("class") {
            "Light" => ThermalMassClass::Light,
            "Medium" => ThermalMassClass::Medium,
            "Heavy" => ThermalMassClass::Heavy,
            _ => ThermalMassClass::Custom,
        };
        zone.area_m2 = row["areaM2"].as_f64().expect("area");
        zone.c_wirk_wh_m2k = row["cWirkWhM2k"].as_f64().expect("c_wirk");
        let expected = row["capacityWhK"].as_f64().expect("capacity");
        assert!((zone_heat_capacity_wh_k(&zone) - expected).abs() <= 1e-12 * expected, "{row}");
    }
}

#[test]
fn residential_table_4_gains_flow_into_the_monthly_balance_and_report() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🏘️residential-gains.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut doc = Din18599Snapshot::default();
        doc.dhw.dwelling_count = serde_json::from_value(case["dwellingCount"].clone()).unwrap();
        doc.zones[0].area_m2 = fixture["netFloorAreaM2"].as_f64().unwrap();
        doc.zones[0].internal_gains_w_m2 = 100.0;
        let (_, months) = &zone_heating_months(&doc)[0];
        assert_eq!(residential_daily_gain_wh_m2(&doc), case["dailyWhM2"].as_f64());
        assert_eq!(internal_gains_w_m2(&doc, &doc.zones[0]), case["averageWM2"].as_f64().unwrap());
        assert_eq!(months[0].q_i_kwh, case["januaryKWh"].as_f64().unwrap());
        assert_eq!(months[1].q_i_kwh, case["februaryKWh"].as_f64().unwrap());
        assert_eq!(months.iter().map(|m| m.q_i_kwh).sum::<f64>(), case["annualKWh"].as_f64().unwrap());
        let report = evaluate_document(&doc);
        let check = report.checks.iter().find(|check| check.id == "din18599.10.residential-internal-gains").unwrap();
        assert_eq!(check.status, CheckStatus::Info);
        assert!(check.explanation.en.contains("Table 4"));
        assert!(check.explanation.de.contains("Tabelle 4"));
    }
}

#[test]
fn residential_table_4_rejects_unspecified_basis_and_gates_on_profile_and_method() {
    let mut doc = Din18599Snapshot::default();
    doc.dhw.dwelling_count = 0;
    let report = evaluate_document(&doc);
    let check = report.checks.iter().find(|check| check.id == "din18599.10.residential-internal-gains").unwrap();
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert_eq!(check.subject.path, "dhw.dwellingCount");
    assert!(residential_daily_gain_wh_m2(&doc).is_none());

    doc.dhw.dwelling_count = 3;
    doc.zones[0].usage_profile = UsageProfile::Office;
    assert_eq!(internal_gains_w_m2(&doc, &doc.zones[0]), doc.zones[0].internal_gains_w_m2);
    doc.zones[0].usage_profile = UsageProfile::WFH;
    doc.method = CalculationMethod::Tabular;
    assert!(residential_daily_gain_wh_m2(&doc).is_none());
    doc.method = CalculationMethod::DetailedMonthly;
    doc.building_category = BuildingCategory::NonResidential;
    assert!(residential_daily_gain_wh_m2(&doc).is_none());
}

/// 🏛️ The statutory numbers of the code, the registry and the neutral list read from the official text are the same.
#[test]
fn statutory_limits_equal_the_registry_and_the_official_text() {
    use crate::Annex3EnvelopeClass as Class;
    let mut element = Din18599Snapshot::default().elements[0].clone();
    let mut reference = |kind: ElementKind, adjacency: Adjacency| {
        (element.kind, element.adjacency) = (kind, adjacency);
        crate::reference_u(&element)
    };
    let annex3 = |class: Class, setpoint: f64| crate::annex3_limit(class, setpoint).unwrap();
    let coded = std::collections::BTreeMap::from([
        ("ndp.din18599.gmodg.section15.primary-energy-factor", crate::GEG_SECTION10_QP_FACTOR_DEFAULT),
        ("ndp.din18599.gmodg.section16.ratio", crate::GEG_SECTION_16_HT_PRIME_RATIO),
        ("ndp.din18599.gmodg.annex1.delta-u-wb", crate::GEG_ANLAGE1_DELTA_U_WB_REF),
        ("ndp.din18599.gmodg.annex1.u.wall-outdoor", reference(ElementKind::Wall, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex1.u.ground-unheated", reference(ElementKind::Floor, Adjacency::Ground)),
        ("ndp.din18599.gmodg.annex1.u.roof", reference(ElementKind::Roof, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex1.u.window", reference(ElementKind::Window, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex1.u.roof-glazing", reference(ElementKind::RoofWindow, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex1.u.roof-dome", reference(ElementKind::RoofDome, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex1.u.door", reference(ElementKind::Door, Adjacency::Outdoor)),
        ("ndp.din18599.gmodg.annex3.opaque.normal", annex3(Class::Opaque, 19.0)),
        ("ndp.din18599.gmodg.annex3.opaque.reduced", annex3(Class::Opaque, 12.0)),
        ("ndp.din18599.gmodg.annex3.transparent.normal", annex3(Class::Transparent, 19.0)),
        ("ndp.din18599.gmodg.annex3.transparent.reduced", annex3(Class::Transparent, 12.0)),
        ("ndp.din18599.gmodg.annex3.curtain-wall.normal", annex3(Class::CurtainWall, 19.0)),
        ("ndp.din18599.gmodg.annex3.curtain-wall.reduced", annex3(Class::CurtainWall, 12.0)),
        ("ndp.din18599.gmodg.annex3.roof-glazing.normal", annex3(Class::RoofGlazing, 19.0)),
        ("ndp.din18599.gmodg.annex3.roof-glazing.reduced", annex3(Class::RoofGlazing, 12.0)),
        ("ndp.din18599.gmodg.annex3.weight", 0.5),
    ]);
    let listed: std::collections::BTreeMap<&str, f64> = include_str!("🧫️fixtures/🏛️statutory-limits.tsv").lines().skip(1).map(|line| line.split('\t').collect::<Vec<_>>()).map(|cells| (cells[0], cells[1].parse().unwrap())).collect();
    assert_eq!(coded, listed);
    for (id, value) in coded.into_iter().chain([("ndp.din18599.f-x.ground", 0.6), ("ndp.din18599.f-x.unheated", 0.5), ("ndp.din18599.f-x.attic", 0.5)]) {
        assert_eq!(semio_s_plugin_norm_compliance::ndp(id).map(|entry| entry.recommended), Some(semio_s_plugin_norm_compliance::NdpValue::Number(value)), "{id}");
    }
    assert_eq!([reference(ElementKind::Wall, Adjacency::UnheatedAttic), reference(ElementKind::Floor, Adjacency::UnheatedAttic)], [0.20, 0.20], "Annex 1 item 1.3 names walls and ceilings to the attic");
}

/// 🌡️ H′T decides only where the verdict holds for every temperature factor, and never against a reference value Annex 1 does not name.
#[test]
fn a_transmission_verdict_that_rests_on_a_temperature_factor_stays_open() {
    let house = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let check = |edit: &dyn Fn(&mut Din18599Snapshot)| {
        let mut doc = house.clone();
        edit(&mut doc);
        row(&evaluate_document(&doc), "din18599.geg.ht-prime").clone()
    };
    let floor = |u: f64| check(&|doc| doc.elements.iter_mut().find(|e| e.id == "floor").unwrap().u_value_w_m2k = u);
    assert!(within_cited_limit(&floor(0.40)));
    for (u, exceeds) in [(0.42, false), (0.85, true)] {
        let open = floor(u);
        assert_eq!((open.status, open.utilization > 1.0), (CheckStatus::UnverifiedBasis, exceeds), "{u}");
        assert!(open.remedies.is_empty() && open.ndps().iter().any(|id| id == "ndp.din18599.f-x.ground"), "{u}");
        assert!(open.explanation.en.contains("temperature factors F_x") && open.explanation.de.contains("Temperaturfaktoren F_x"), "{u}");
    }
    let curtain = check(&|doc| doc.elements.iter_mut().find(|e| e.id == "win-s").unwrap().kind = ElementKind::CurtainWall);
    assert_eq!(curtain.status, CheckStatus::UnverifiedBasis);
    assert!(curtain.explanation.en.contains("curtain wall") && curtain.explanation.de.contains("Vorhangfassade"));
}

#[test]
fn residential_transmission_limit_uses_the_same_geometry_reference_envelope() {
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔮️cross-checks/🧱️residential-envelope.json")).unwrap();
    let close = |actual: f64, expected: f64| assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    for case in fixture["cases"].as_array().unwrap() {
        let mut doc = Din18599Snapshot::default();
        let wall = doc.elements[0].clone();
        doc.delta_u_wb_w_m2k = fixture["deltaUWbWM2k"].as_f64().unwrap();
        doc.elements = fixture["components"].as_array().unwrap().iter().zip(case["actualUWM2k"].as_array().unwrap()).enumerate().map(|(index, (component, actual))| {
            let mut element = wall.clone();
            element.id = format!("wall-{index}");
            element.adjacency = serde_json::from_value(component["adjacency"].clone()).unwrap();
            element.area_m2 = component["areaM2"].as_f64().unwrap();
            element.u_value_w_m2k = actual.as_f64().unwrap();
            if let Some(expected) = component["referenceUWM2k"].as_f64() {
                close(crate::reference_u(&element), expected);
            }
            element
        }).collect();
        doc.thermal_bridge_correction = case["bridgesDocumented"].as_bool().unwrap().then(|| ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::A, coverage_confirmed: true, bridges: Vec::new() });
        let expected_limit = fixture["limitWM2k"].as_f64().unwrap();
        let expected_ht = case["hTPrimeWM2k"].as_f64().unwrap();
        close(geg_ht_prime_limit(&doc).unwrap(), expected_limit);
        close(h_t_prime(&doc), expected_ht);

        doc.attachment = Attachment::MidTerrace;
        doc.net_floor_area_m2 = 400.0;
        doc.elements.extend(Din18599Snapshot::default().elements.into_iter().filter(|e| matches!(e.id.as_str(), "roof" | "floor")).map(|e| semio_s_artifact_norm_din18599_model::EnvelopeElement { adjacency: Adjacency::Heated, area_m2: 2.0 * e.area_m2, ..e }));
        let report = evaluate_document(&doc);
        let check = report.checks.iter().find(|check| check.id == "din18599.geg.ht-prime").unwrap();
        close(check.limit.value, expected_limit);
        close(check.computed.value, expected_ht);
        match case["status"].as_str().unwrap() {
            "Pass" => assert!(within_cited_limit(check), "{}", case["name"]),
            status => assert_eq!(format!("{:?}", check.status), status, "{}", case["name"]),
        }
        assert!(check.explanation.en.contains(if case["status"] == "UnverifiedBasis" { "Document the thermal bridges" } else { "Annex 1" }), "{}", check.explanation.en);
    }
}

#[test]
fn potsdam_geometry_and_monthly_irradiance_match_the_published_examples() {
    let fixture = include_str!("../../../🧪️tests/🧫️fixtures/☀️potsdam-irradiance/🔣️.tsv");
    for row in fixture.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let month = fields[0].parse::<usize>().unwrap() - 1;
        let irradiance = crate::potsdam_irradiance_w_m2(month, fields[1].parse().unwrap(), fields[2].parse().unwrap());
        if fields[3] == "scope" {
            assert_eq!(irradiance, None, "{row}");
            continue;
        }
        let expected = fields[3].parse::<f64>().unwrap();
        let value = irradiance.unwrap();
        assert!((value - expected).abs() < 1e-9, "{row}: {value}");
        if let Ok(expected_yield) = fields[4].parse::<f64>() {
            let energy = value * crate::DIN_V_18599_1_DAYS_PER_MONTH[month] * 24.0 / 1000.0
                * 602.0 * 0.166 * 0.9 * 0.75;
            assert!((energy - expected_yield).abs() <= 0.005, "{row}: {energy}");
        }
    }
}

#[test]
fn tabular_method_scopes_building_category_and_withholds_primary_energy_verdict() {
    let mut doc = Din18599Snapshot::default();
    doc.method = CalculationMethod::Tabular;
    for (category, expected) in [
        (BuildingCategory::Residential, CheckStatus::UnverifiedBasis),
        (BuildingCategory::NonResidential, CheckStatus::UnverifiedBasis),
    ] {
        doc.building_category = category;
        let report = evaluate_document(&doc);
        let tabular = report.checks.iter().find(|check| check.id == "din18599.12.tabular").unwrap();
        let primary = report.checks.iter().find(|check| check.id == "din18599.geg.qp").unwrap();
        assert_eq!(tabular.status, expected);
        assert_eq!(primary.status, CheckStatus::UnverifiedBasis);
    }
}

#[test]
fn unusable_or_missing_inputs_are_unverified_instead_of_absent() {
    use semio_s_artifact_norm_din18599_model::subjects::{compliant_detached_house, cooled_office_building};
    let status = |doc: &Din18599Snapshot, id: &str| evaluate_document(doc).checks.iter().find(|check| check.id == id).unwrap().status;
    let changed = |edit: fn(&mut Din18599Snapshot)| {
        let mut doc = compliant_detached_house();
        edit(&mut doc);
        doc
    };
    assert!(within_cited_limit(row(&evaluate_document(&compliant_detached_house()), "din18599.geg.ht-prime")));
    for doc in [changed(|doc| doc.elements[0].u_value_w_m2k = -1.0), changed(|doc| doc.elements[0].area_m2 = -1.0), changed(|doc| doc.delta_u_wb_w_m2k = -0.5)] {
        for id in ["din18599.geg.ht-prime", "din18599.2.balance-input-basis", "din18599.geg.qp"] {
            assert_eq!(status(&doc, id), CheckStatus::UnverifiedBasis, "{id}");
        }
    }
    assert_eq!(status(&changed(|doc| doc.renewables.pv_area_m2 = -1.0), "din18599.9.photovoltaic-yield.evidence"), CheckStatus::UnverifiedBasis);
    assert_eq!(status(&changed(|doc| doc.renewables.solar_thermal_kwh_a = -1.0), "din18599.geg.renewable-electricity"), CheckStatus::UnverifiedBasis);
    let mut office = cooled_office_building();
    assert!(evaluate_document(&office).checks.iter().any(|check| check.id.starts_with("din18599.geg.mean-u.1.") && check.status == CheckStatus::UnverifiedBasis));
    office.elements.clear();
    assert_eq!(status(&office, "din18599.geg.mean-u.basis"), CheckStatus::UnverifiedBasis);
    let mut supply = compliant_detached_house();
    supply.heating.energy_carrier = "district_heating".into();
    let report = evaluate_document(&supply);
    let basis = report.checks.iter().find(|check| check.id == "din18599.geg.primary-energy-factor-basis").unwrap();
    assert_eq!(basis.status, CheckStatus::UnverifiedBasis);
    assert!(basis.explanation.en.contains("assumes 0.7 for District heating") && basis.explanation.de.contains("für Fernwärme 0,7"));
}

#[test]
fn the_report_names_profiles_and_carriers_as_the_form_does() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    for (profile, en, de) in [(UsageProfile::WFH, "profile Residential is", "Profil Wohnen:"), (UsageProfile::Office, "profile Office is", "Profil Büro:"), (UsageProfile::School, "profile School is", "Profil Schule:")] {
        doc.zones[0].usage_profile = profile;
        let report = evaluate_document(&doc);
        let told = &report.checks.iter().find(|check| check.id == format!("din18599.4.lighting-power.{}", doc.zones[0].id)).unwrap().explanation;
        assert!(told.en.contains(en) && told.de.contains(de), "{told:?}");
    }
    for (code, (en, de)) in crate::CARRIER_CHOICES {
        assert_eq!(crate::carrier_name(code), LocalizedCopy::new(en, de), "{code}");
    }
    assert_eq!(crate::carrier_name("gas").de, "Erdgas");
}

#[test]
fn the_own_automation_factor_never_decides_the_primary_energy() {
    let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
    for class in [AutomationClass::A, AutomationClass::B, AutomationClass::C, AutomationClass::D] {
        doc.automation_class = class;
        assert_eq!(row(&evaluate_document(&doc), "din18599.geg.qp").status, CheckStatus::UnverifiedBasis, "{class:?}");
    }
}

#[test]
fn the_input_bounds_are_the_number_bounds_of_the_snapshot_schema() {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    use std::collections::{BTreeMap, BTreeSet};
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../📸️snapshot/🔣️.json")).unwrap();
    let mut doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house());
    doc.air_treatment_evidence = Some(AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "indicator".into(), airflow_reference: "airflow".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir });
    let listed: BTreeMap<(String, String), (f64, bool, Option<f64>)> = crate::input_bounds(&doc).into_iter().map(|b| ((b.definition.into(), b.field.into()), (b.lowest, b.above_lowest, b.highest))).collect();
    let mut stated = BTreeMap::new();
    let definitions = schema["$defs"].as_object().unwrap().iter().map(|(name, node)| (name.as_str(), node)).chain([("", &schema)]);
    for (definition, node) in definitions {
        for (field, property) in node["properties"].as_object().into_iter().flatten() {
            let bounds = if property["items"].is_object() { &property["items"] } else { property };
            let lowest = bounds["minimum"].as_f64().map(|value| (value, false)).or(bounds["exclusiveMinimum"].as_f64().map(|value| (value, true)));
            let highest = bounds["maximum"].as_f64();
            assert!(lowest.is_some() || highest.is_none(), "{definition}.{field}");
            if let Some((lowest, above)) = lowest.filter(|_| field != "dwellingCount") {
                stated.insert((definition.to_owned(), field.clone()), (lowest, above, highest));
            }
        }
    }
    assert_eq!(listed, stated);
    assert_eq!(stated.len(), 23);
    assert!(evaluate_document(&doc).checks.iter().all(|check| !check.id.starts_with("din18599.input.")));
    doc.elements[0].u_value_w_m2k = -0.1;
    doc.zones[0].volume_m3 = 0.0;
    doc.zones[0].theta_i_heat_c = f64::NAN;
    doc.heated_volume_m3 = 0.0;
    doc.climate.g_h_w_m2[2] = -1.0;
    doc.climate.theta_e_c[7] = 61.0;
    let report = evaluate_document(&doc);
    let failing: Vec<_> = report.checks.iter().filter(|check| check.id.starts_with("din18599.input.")).collect();
    assert_eq!(failing.iter().map(|check| check.id.clone()).collect::<BTreeSet<_>>(), BTreeSet::from([
        format!("din18599.input.uValueWM2k.elements.{}", doc.elements[0].id),
        format!("din18599.input.volumeM3.zones.{}", doc.zones[0].id),
        format!("din18599.input.thetaIHeatC.zones.{}", doc.zones[0].id),
        "din18599.input.heatedVolumeM3".to_owned(),
        "din18599.input.gHWM2.month.3".to_owned(),
        "din18599.input.thetaEC.month.8".to_owned(),
    ]));
    let transmittance = failing.iter().find(|check| check.id.contains("uValueWM2k")).unwrap();
    assert!(transmittance.explanation.en.contains("= -0.1 must") && transmittance.explanation.de.contains("= -0,1 muss"));
    for check in failing {
        assert_eq!(check.status, CheckStatus::Fail, "{}", check.id);
        assert!(check.explanation.en.contains("must be") && check.explanation.de.contains("muss"), "{}", check.id);
    }
}

#[test]
fn annex3_groups_by_class_and_exact_heating_setpoint() {
    let mut doc = Din18599Snapshot::default();
    doc.building_category = BuildingCategory::NonResidential;
    let mut different_zone = doc.zones[0].clone();
    different_zone.id = "zone-second".into();
    different_zone.theta_i_heat_c = 21.0;
    doc.zones.push(different_zone);
    doc.zones.iter_mut().for_each(|zone| zone.usage_profile = UsageProfile::Office);
    doc.attachment = Attachment::MidTerrace;
    let closing: Vec<_> = doc.elements.iter().filter(|e| matches!(e.id.as_str(), "roof" | "floor")).cloned().map(|e| semio_s_artifact_norm_din18599_model::EnvelopeElement { adjacency: Adjacency::Heated, ..e }).collect();
    let mut wall = doc.elements[0].clone();
    wall.kind = semio_s_artifact_norm_din18599_model::ElementKind::Wall;
    wall.adjacency = semio_s_artifact_norm_din18599_model::Adjacency::Outdoor;
    wall.u_value_w_m2k = 0.5;
    let mut other_wall = wall.clone();
    other_wall.id = "other-wall".into();
    other_wall.zone_id = "zone-second".into();
    other_wall.u_value_w_m2k = 0.16;
    doc.elements = [wall, other_wall].into_iter().chain(closing).collect();
    let (groups, missing_basis) = crate::annex3_envelope_groups(&doc);
    assert!(!missing_basis);
    assert_eq!(groups.len(), 2);
    assert_ne!(groups[0].check_id(), groups[1].check_id());
    let report = evaluate_document(&doc);
    let results: Vec<_> = groups.iter().map(|group| {
        report.checks.iter().find(|check| check.id == group.check_id()).unwrap()
    }).collect();
    assert_eq!(results[0].status, CheckStatus::Fail);
    assert!(within_cited_limit(results[1]));
    let remedy = &results[0].remedies[0];
    assert!((remedy.required.value - 0.28).abs() < 1e-12);
}

#[test]
fn annex3_normative_tables_and_weighting_match_fixtures() {
    use crate::{annex3_limit, annex3_mean_u, Annex3EnvelopeClass};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🏢annex-3-envelope/🔣️.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        let class = Annex3EnvelopeClass::ALL.into_iter().find(|class| format!("{class:?}") == row["envelopeClass"].as_str().unwrap()).unwrap();
        let theta = row["setpointC"].as_f64().unwrap();
        let components: Vec<(f64, f64, f64)> = serde_json::from_value(row["components"].clone()).unwrap();
        assert_eq!(annex3_limit(class, theta), row["limitU"].as_f64());
        match (annex3_mean_u(components), row["meanU"].as_f64()) {
            (Some(mean), Some(expected)) => assert!((mean - expected).abs() < 1e-12, "{row}"),
            (None, None) => {}
            mismatch => panic!("Unexpected mean {mismatch:?} for {row}"),
        }
    }
}

#[test]
fn annex2_reference_preserves_geometry_and_shading() {
    use semio_s_artifact_norm_din18599_model::{Adjacency, ElementKind};
    let mut doc = Din18599Snapshot::default();
    doc.building_category = BuildingCategory::NonResidential;
    doc.zones[0].theta_i_heat_c = 18.0;
    let mut element = doc.elements[0].clone();
    element.kind = ElementKind::CurtainWall;
    element.adjacency = Adjacency::Outdoor;
    element.fc = 0.45;
    let reference = crate::energy_reference_element(&doc, &element);
    assert_eq!(reference.u_value_w_m2k, 1.9);
    assert_eq!(reference.g_value, 0.60);
    assert_eq!(reference.area_m2, element.area_m2);
    assert_eq!(reference.fc, element.fc);
    let roof = crate::annex2_reference_values(ElementKind::RooflightStrip, Adjacency::Outdoor, 19.0).unwrap();
    assert_eq!(roof.u_value_w_m2k, 2.4);
    assert_eq!(roof.solar_transmittance, Some(0.55));
    assert_eq!(roof.visible_transmittance, Some(0.48));
}

#[test]
fn annex2_bridge_covers_only_listed_exterior_components() {
    use semio_s_artifact_norm_din18599_model::{Adjacency, ElementKind};
    let doc = Din18599Snapshot::default();
    let mut wall = doc.elements[0].clone();
    wall.kind = ElementKind::Wall;
    wall.adjacency = Adjacency::Outdoor;
    wall.area_m2 = 20.0;
    let mut curtain_wall = wall.clone();
    curtain_wall.kind = ElementKind::CurtainWall;
    let mut internal_wall = wall.clone();
    internal_wall.adjacency = Adjacency::Heated;
    let components = [&wall, &curtain_wall, &internal_wall];
    assert_eq!(crate::annex2_reference_bridge_w_k(&components, 19.0), 1.0);
    assert_eq!(crate::annex2_reference_bridge_w_k(&components, 18.0), 2.0);
}

#[test]
fn standard_photovoltaic_mean_peak_matches_neutral_vectors() {
    use crate::{PvCrystallineCell, standard_photovoltaic_mean_peak_kw};
    for line in include_str!("🧫️fixtures/☀️pv-peak.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let cell = match c[2] {
            "mono" => PvCrystallineCell::Mono,
            "poly" => PvCrystallineCell::Poly,
            _ => panic!("invalid cell in fixture"),
        };
        let actual = standard_photovoltaic_mean_peak_kw(c[1].parse().unwrap(), cell, c[3].parse().unwrap());
        let expected = c[4].parse::<f64>().ok();
        match (actual, expected) {
            (Some(actual), Some(expected)) => assert!((actual / expected - 1.0).abs() <= 4.0 * f64::EPSILON, "{}", c[0]),
            _ => assert_eq!(actual, expected, "{}", c[0]),
        }
    }
}

#[test]
fn monthly_photovoltaic_generation_matches_neutral_vectors() {
    for row in include_str!("🧫️fixtures/☀️pv-yield.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let actual = crate::monthly_photovoltaic_yield_kwh(c[1].parse().unwrap(), c[2].parse().unwrap(), c[3].parse().unwrap());
        let expected = c[4].parse::<f64>().ok();
        match (actual, expected) {
            (Some(actual), Some(expected)) if expected != 0.0 => assert!((actual / expected - 1.0).abs() <= 4.0 * f64::EPSILON, "{}", c[0]),
            _ => assert_eq!(actual, expected, "{}", c[0]),
        }
    }
    assert_eq!(crate::monthly_photovoltaic_yield_kwh(f64::NAN, 1.0, 1.0), None);
}

#[test]
fn photovoltaic_balance_sources_match_neutral_vectors() {
    use crate::derived_balance::pv_balance_generation;
    use semio_s_artifact_norm_din18599_model::PvMonthlyEvidence;
    for line in include_str!("🧫️fixtures/☀️pv-balance.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let number = |at: usize| c[at].parse::<f64>().unwrap();
        let evidence = (c[4] != "-").then(|| PvMonthlyEvidence {
            mean_peak_power_kw: number(4),
            performance_factor: number(5),
            plane_irradiation_kwh_m2: [number(6); 12],
            operating_mode: semio_s_artifact_norm_din18599_model::PvOperatingMode::SiteUse,
        });
        let (basis, generation) = pv_balance_generation(number(1), number(2), &[number(3); 12], evidence.as_ref());
        assert_eq!(format!("{basis:?}"), c[7], "{}", c[0]);
        for (actual, expected) in [(generation[0], number(8)), (generation[1], number(9)), (generation.iter().sum::<f64>(), number(10))] {
            assert!((actual - expected).abs() < 1e-9, "{}", c[0]);
        }
    }
}

#[test]
fn monthly_photovoltaic_evidence_drives_the_indicative_balance_but_keeps_statutory_basis_unverified() {
    use semio_s_artifact_norm_din18599_model::PvMonthlyEvidence;
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    doc.renewables.pv_area_m2 = 0.0;
    let absent = evaluate_document(&doc);
    assert_eq!(absent.checks.iter().find(|c| c.id == "din18599.9.photovoltaic-yield.evidence").unwrap().status, CheckStatus::NotApplicable);
    doc.renewables.pv_area_m2 = 10.0;
    let before = derive_balance(&doc);
    let missing = evaluate_document(&doc);
    let missing_rows: Vec<_> = missing.checks.iter().filter(|c| c.id.starts_with("din18599.9.photovoltaic-yield.")).collect();
    assert_eq!(missing_rows.len(), 1);
    assert_eq!(missing_rows[0].status, if doc.renewables.pv_area_m2 > 0.0 { CheckStatus::UnverifiedBasis } else { CheckStatus::NotApplicable });
    doc.renewables.pv_monthly = Some(PvMonthlyEvidence { mean_peak_power_kw: 5.0, performance_factor: 0.8, plane_irradiation_kwh_m2: [100.0; 12], operating_mode: semio_s_artifact_norm_din18599_model::PvOperatingMode::SiteUse });
    let report = evaluate_document(&doc);
    for month in 1..=12 {
        let check = report.checks.iter().find(|c| c.id == format!("din18599.9.photovoltaic-yield.{month}")).unwrap();
        assert_eq!(check.status, CheckStatus::Info);
        assert!((check.computed.value - Quantity::energy_kwh(400.0).value).abs() < 1e-3);
    }
    let explicit = derive_balance(&doc);
    assert_eq!(explicit.pv_generation_basis, crate::PvGenerationBasis::ModulePlane);
    assert_eq!(explicit.q_p_ref_kwh, before.q_p_ref_kwh);
    assert!(explicit.renewable_electricity_months.iter().all(|month|
        month.generation_kwh == 400.0 && month.credit_kwh == 400.0_f64.min(month.eligible_electricity_kwh)
    ));
    doc.renewables.pv_area_m2 = 0.0;
    let report = evaluate_document(&doc);
    for id in ["din18599.geg.renewable-electricity", "din18599.geg.qp"] {
        assert_eq!(report.checks.iter().find(|c| c.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
    assert_eq!(derive_balance(&doc).q_pv_kwh, explicit.q_pv_kwh);
    doc.renewables.pv_monthly.as_mut().unwrap().plane_irradiation_kwh_m2[0] = -1.0;
    let report = evaluate_document(&doc);
    assert_eq!(report.checks.iter().find(|c| c.id == "din18599.9.photovoltaic-yield.1").unwrap().status, CheckStatus::UnverifiedBasis);
    assert_eq!(report.checks.iter().find(|c| c.id == "din18599.9.photovoltaic-yield.2").unwrap().status, CheckStatus::Info);
    let invalid = derive_balance(&doc);
    assert_eq!(invalid.pv_generation_basis, crate::PvGenerationBasis::Unverified);
    assert_eq!(invalid.q_pv_kwh, 0.0);
    assert_eq!(invalid.q_p_ref_kwh, explicit.q_p_ref_kwh);
}

fn with_transparent_ratio(mut doc: Din18599Snapshot) -> Din18599Snapshot {
    for element in doc.elements.iter_mut().filter(|element| element.kind.transmits_solar_radiation()) {
        element.transparent_area_ratio = Some(0.7);
    }
    doc
}

fn row<'a>(report: &'a CheckReport, id: &str) -> &'a semio_s_plugin_norm_compliance::CheckResult {
    report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"))
}

#[test]
fn full_grid_export_follows_the_neutral_cases() {
    use semio_s_artifact_norm_din18599_model::{PvMonthlyEvidence, PvOperatingMode};
    for line in include_str!("🧫️fixtures/☀️pv-grid-export.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let mut doc = Din18599Snapshot::default();
        doc.renewables.pv_monthly = (c[1] != "-").then(|| PvMonthlyEvidence {
            mean_peak_power_kw: c[2].parse().unwrap(),
            performance_factor: c[3].parse().unwrap(),
            plane_irradiation_kwh_m2: c[4].split(',').map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>().try_into().unwrap(),
            operating_mode: if c[1] == "fullGridExport" { PvOperatingMode::FullGridExport } else { PvOperatingMode::SiteUse },
        });
        let report = evaluate_document(&doc);
        let export = report.checks.iter().find(|check| check.id == "din18599.9.photovoltaic.full-grid-export");
        match c[5] {
            "no-row" => assert!(export.is_none(), "{}", c[0]),
            "unverified" => assert_eq!(export.unwrap().status, CheckStatus::UnverifiedBasis, "{}", c[0]),
            expected => {
                let export = export.unwrap();
                assert_eq!(export.status, CheckStatus::Info, "{}", c[0]);
                assert!((export.computed.value - Quantity::energy_kwh(expected.parse().unwrap()).value).abs() < 1e-3, "{}", c[0]);
            }
        }
    }
}

#[test]
fn balance_input_substitutes_are_disclosed_and_never_decide() {
    let mut complete = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
    complete.cooling.plant = Some(semio_s_artifact_norm_din18599_model::CoolingPlant { eer: 3.0, energy_carrier: "electricity".into() });
    let report = evaluate_document(&complete);
    assert!(report.checks.iter().all(|check| check.id != "din18599.2.balance-input-basis"));
    assert_eq!(row(&report, "din18599.geg.qp").status, CheckStatus::UnverifiedBasis);
    assert!(!row(&report, "din18599.geg.qp").remedies.is_empty());
    let (heating, balance) = (row(&report, "din18599.2.heating-demand"), derive_balance(&complete));
    assert!(balance.q_h_nd_kwh > balance.q_h_ref_kwh, "the sample needs more heat than its reference");
    assert_eq!((heating.status, heating.utilization), (CheckStatus::Info, 0.0));
    assert_eq!((heating.computed.value, heating.limit.value), (Quantity::energy_kwh(balance.q_h_nd_kwh).value, Quantity::energy_kwh(balance.q_h_ref_kwh).value));
    assert!(heating.remedies.is_empty());
    assert!(heating.explanation.en.contains("No source for a limit") && heating.explanation.de.contains("keine Quelle erfasst"));
    let cases: [(&str, fn(&mut Din18599Snapshot)); 6] = [
        ("recovery above one", |doc| doc.ventilation.heat_recovery_eta = 1.5),
        ("no heating efficiency", |doc| doc.heating.generation_efficiency = 0.0),
        ("no cooling efficiency", |doc| doc.cooling.plant.as_mut().unwrap().eer = 0.0),
        ("no custom heat capacity", |doc| { doc.zones[0].thermal_mass_class = ThermalMassClass::Custom; doc.zones[0].c_wirk_wh_m2k = 0.0; }),
        ("window tilt outside the table", |doc| doc.elements.iter_mut().find(|element| element.id == "win-s").unwrap().tilt_deg = 120.0),
        ("no zone", |doc| doc.zones.clear()),
    ];
    for (name, spoil) in cases {
        let mut doc = complete.clone();
        spoil(&mut doc);
        let report = evaluate_document(&doc);
        for id in ["din18599.2.balance-input-basis", "din18599.2.heating-demand", "din18599.7.cooling", "din18599.geg.qp"] {
            assert_eq!(row(&report, id).status, CheckStatus::UnverifiedBasis, "{name}: {id}");
            assert!(row(&report, id).remedies.is_empty(), "{name}: {id}");
        }
        for id in ["din18599.2.heating-demand", "din18599.7.cooling"] {
            assert_eq!(row(&report, id).limit.value, 0.0, "{name}: {id}");
        }
    }
}

/// 🕳️ A forgotten entry of 0 never carries a pass: its field is named, and a failure the entered values already prove stays.
#[test]
fn a_forgotten_entry_of_zero_is_named_and_never_carries_a_pass() {
    let basis = "din18599.2.zero-entries";
    let house = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house());
    let office = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::cooled_office_building());
    assert!([&house, &office].into_iter().all(|doc| evaluate_document(doc).checks.iter().all(|check| check.id != basis)));
    assert!(within_cited_limit(row(&evaluate_document(&house), "din18599.geg.ht-prime")));
    let cases: [(&Din18599Snapshot, &str, fn(&mut Din18599Snapshot), Option<&str>); 9] = [
        (&house, "elements[id=wall-n].uValueWM2k", |doc| doc.elements.iter_mut().find(|e| e.id == "wall-n").unwrap().u_value_w_m2k = 0.0, Some("din18599.geg.ht-prime")),
        (&house, "ventilation.fanPowerW", |doc| doc.ventilation.fan_power_w = 0.0, None),
        (&house, "dhw.storageLossKwhA", |doc| doc.dhw.storage_loss_kwh_a = 0.0, None),
        (&house, "dhw.distributionLossKwhA", |doc| doc.dhw.distribution_loss_kwh_a = 0.0, None),
        (&office, "elements[id=win-s].gValue", |doc| doc.elements.iter_mut().find(|e| e.id == "win-s").unwrap().g_value = 0.0, Some("din18599.7.cooling")),
        (&office, "elements[id=win-s].uValueWM2k", |doc| doc.elements.iter_mut().find(|e| e.id == "win-s").unwrap().u_value_w_m2k = 0.0, Some("din18599.2.heating-demand")),
        (&office, "dhw.specificDemandKwhPersonA", |doc| doc.dhw.specific_demand_kwh_person_a = 0.0, None),
        (&office, "lighting.controlFactor", |doc| doc.lighting.control_factor = 0.0, None),
        (&office, "zones[id=zone-living].lightingPowerWM2", |doc| doc.zones[0].lighting_power_w_m2 = 0.0, None),
    ];
    for (base, path, forget, touched) in cases {
        let mut doc = base.clone();
        forget(&mut doc);
        let report = evaluate_document(&doc);
        assert_eq!(row(&report, basis).status, CheckStatus::UnverifiedBasis, "{path}");
        assert_eq!(row(&report, basis).remedies.iter().map(|remedy| remedy.target.path.as_str()).collect::<Vec<_>>(), [path]);
        for id in touched.into_iter().chain(["din18599.geg.qp"]) {
            assert_eq!(row(&report, id).status, CheckStatus::UnverifiedBasis, "{path}: {id}");
        }
    }
    let mut failing = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
    failing.elements[0].u_value_w_m2k = 0.0;
    let report = evaluate_document(&failing);
    assert_eq!(row(&report, basis).status, CheckStatus::UnverifiedBasis);
    assert_eq!(row(&report, "din18599.geg.ht-prime").status, CheckStatus::Fail, "the entered values prove the failure");
    assert_eq!(row(&report, "din18599.geg.qp").status, CheckStatus::UnverifiedBasis);
}

/// 0️⃣ A stated 0 counts and its reason is quoted; it clears no other entry, and fails by itself when the document contradicts it.
#[test]
fn a_stated_zero_clears_its_own_entry_only() {
    let (basis, energy, fault) = ("din18599.2.zero-entries", "din18599.geg.qp", "din18599.1.statedZero.1");
    let stating = |entries: &[(&str, &str)]| Some(entries.iter().map(|(path, reason)| semio_s_plugin_norm_compliance::StatedZero { path: (*path).into(), reason: (*reason).into() }).collect::<Vec<_>>());
    let named = |report: &CheckReport| row(report, basis).remedies.iter().map(|remedy| remedy.target.path.clone()).collect::<Vec<_>>();
    let (storage, distribution) = ("dhw.storageLossKwhA", "dhw.distributionLossKwhA");
    let mut house = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house());
    house.automation_class = AutomationClass::D;
    assert!(row(&evaluate_document(&house), energy).explanation.en.contains("the comparison does not decide"));
    house.dhw.storage_loss_kwh_a = 0.0;
    house.dhw.distribution_loss_kwh_a = 0.0;
    house.stated_zeros = stating(&[(storage, "Plan H-3")]);
    let report = evaluate_document(&house);
    assert_eq!((named(&report), row(&report, basis).status, row(&report, energy).status), (vec![distribution.to_owned()], CheckStatus::UnverifiedBasis, CheckStatus::UnverifiedBasis));
    house.stated_zeros = stating(&[(distribution, " "), (storage, "Plan H-3")]);
    assert_eq!(named(&evaluate_document(&house)), [distribution]);
    house.stated_zeros = stating(&[(distribution, "Photo 7"), (storage, "Plan H-3")]);
    let report = evaluate_document(&house);
    assert_eq!((row(&report, basis).status, row(&report, energy).status), (CheckStatus::Info, CheckStatus::UnverifiedBasis));
    assert!(row(&report, energy).explanation.en.contains("the comparison does not decide"));
    for text in [&row(&report, basis).explanation, &row(&report, energy).explanation] {
        assert!([&text.en, &text.de].into_iter().all(|text| text.contains("Photo 7") && text.contains("Plan H-3")));
    }
    house.elements[0].u_value_w_m2k = 0.0;
    house.stated_zeros = stating(&[("elements[id=wall-n].uValueWM2k", "Plan H-3")]);
    let report = evaluate_document(&house);
    assert_eq!((row(&report, fault).status, row(&report, energy).status), (CheckStatus::Fail, CheckStatus::UnverifiedBasis));
    let mut failing = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
    failing.dhw.storage_loss_kwh_a = 0.0;
    failing.stated_zeros = stating(&[(storage, "Plan H-3")]);
    let report = evaluate_document(&failing);
    assert_eq!((row(&report, energy).status, row(&report, basis).status), (CheckStatus::UnverifiedBasis, CheckStatus::Info));
    failing.dhw.storage_loss_kwh_a = 100.0;
    assert_eq!(row(&evaluate_document(&failing), fault).status, CheckStatus::Fail);
}

/// 🧍️ In a non-residential building without persons every zone is its own entry; a stated demand of 0 answers for the whole building.
#[test]
fn every_zone_without_persons_is_its_own_entry() {
    let stating = |path: &str| Some(vec![semio_s_plugin_norm_compliance::StatedZero { path: path.into(), reason: "Lease, page 2".into() }]);
    let mut office = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::cooled_office_building());
    let mut store = office.zones[0].clone();
    store.id = "zone-store".into();
    office.zones.push(store);
    office.zones.iter_mut().for_each(|zone| zone.occupants = 0);
    let named = |doc: &Din18599Snapshot| evaluate_document(doc).checks.iter().find(|check| check.id == "din18599.2.zero-entries").map_or_else(Vec::new, |check| check.remedies.iter().map(|remedy| remedy.target.path.clone()).collect());
    let entries: Vec<String> = office.zones.iter().map(|zone| format!("zones[id={}].occupants", zone.id)).collect();
    assert_eq!(named(&office), entries);
    office.stated_zeros = stating(&entries[1]);
    assert_eq!(named(&office), entries[..1]);
    office.dhw.specific_demand_kwh_person_a = 0.0;
    assert_eq!(named(&office), ["dhw.specificDemandKwhPersonA"]);
    office.stated_zeros = stating("dhw.specificDemandKwhPersonA");
    assert!(named(&office).is_empty());
}

/// 🕳️ No envelope row may drop out as not applicable while a heated zone has no assessed component; only a building without such a zone needs none.
#[test]
fn a_heated_zone_without_an_assessed_component_keeps_the_mean_transmittance_open() {
    let office = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    let basis = |edit: fn(&mut Din18599Snapshot)| {
        let mut doc = office.clone();
        edit(&mut doc);
        let report = evaluate_document(&doc);
        assert!(report.checks.iter().filter(|check| check.id.starts_with("din18599.geg.mean-u.")).all(|check| check.id == "din18599.geg.mean-u.basis"));
        row(&report, "din18599.geg.mean-u.basis").clone()
    };
    let interior_slab_only = |doc: &mut Din18599Snapshot| {
        doc.elements.truncate(1);
        doc.elements[0].kind = ElementKind::GroundSlabInterior;
        doc.elements[0].adjacency = Adjacency::Ground;
    };
    let other_zone_only = |doc: &mut Din18599Snapshot| {
        let mut store = doc.zones[0].clone();
        store.id = "store".into();
        store.theta_i_heat_c = 8.0;
        doc.zones.push(store);
        doc.elements.iter_mut().for_each(|element| element.zone_id = "store".into());
    };
    assert_eq!(basis(|doc| doc.elements.clear()).status, CheckStatus::UnverifiedBasis);
    assert_eq!(basis(|doc| doc.elements.iter_mut().for_each(|element| element.adjacency = Adjacency::Heated)).status, CheckStatus::UnverifiedBasis);
    for edit in [interior_slab_only as fn(&mut Din18599Snapshot), other_zone_only] {
        let check = basis(edit);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis);
        assert!(check.explanation.en.contains(&office.zones[0].label_en) && check.explanation.de.contains(&office.zones[0].label_de), "{:?}", check.explanation);
    }
    let cold = basis(|doc| doc.zones.iter_mut().for_each(|zone| zone.theta_i_heat_c = 11.0));
    assert_eq!(cold.status, CheckStatus::UnverifiedBasis);
    assert!(cold.explanation.en.contains("(11 °C, Office)") && cold.explanation.de.contains("(11 °C, Büro)") && cold.explanation.en.contains(&office.zones[0].label_en), "{:?}", cold.explanation);
    assert_eq!(basis(|doc| doc.zones.iter_mut().for_each(|zone| {
        zone.theta_i_heat_c = 11.0;
        zone.occupancy_profile = Some(semio_s_artifact_norm_din18599_model::OccupancyProfile::LogisticsHall2018);
    })).status, CheckStatus::NotApplicable);
}

#[test]
fn a_missing_envelope_leaves_the_transmission_limit_unverified() {
    let mut doc = Din18599Snapshot::default();
    doc.elements.clear();
    let report = evaluate_document(&doc);
    assert_eq!(row(&report, "din18599.geg.ht-prime").status, CheckStatus::UnverifiedBasis);
    assert!(row(&report, "din18599.geg.ht-prime").remedies.is_empty());
}

#[test]
fn matching_entries_inform_shortfalls_stay_open_and_contradictions_fail() {
    let base = Din18599Snapshot::default();
    let report = evaluate_document(&base);
    for id in ["din18599.1.heated-volume", "din18599.1.net-floor-area", "din18599.1.climate-composition", "din18599.1.element-zone.win-s"] {
        assert_eq!((row(&report, id).status, row(&report, id).utilization), (CheckStatus::Info, 0.0), "{id}");
    }
    let mut doc = base.clone();
    doc.heated_volume_m3 = doc.zones[0].volume_m3 * 0.9;
    doc.net_floor_area_m2 = doc.zones[0].area_m2 * 0.9;
    let report = evaluate_document(&doc);
    for (id, required, entered) in [("din18599.1.heated-volume", doc.zones[0].volume_m3, doc.heated_volume_m3), ("din18599.1.net-floor-area", doc.zones[0].area_m2, doc.net_floor_area_m2)] {
        let check = row(&report, id);
        assert_eq!((check.status, check.evidence_only, check.computed.value, check.limit.value), (CheckStatus::Fail, false, required, entered), "{id}");
        assert!((check.utilization - 1.0 / 0.9).abs() < 1e-9, "{id}: {}", check.utilization);
        assert!((check.remedies[0].required.value - required).abs() < 1e-9, "{id}");
        assert!(check.explanation.en.contains("contradict each other") && check.explanation.de.contains("widersprechen sich"), "{id}");
    }
    let mut doc = base.clone();
    doc.heated_volume_m3 = doc.zones[0].volume_m3 / 0.5;
    doc.net_floor_area_m2 = doc.zones[0].area_m2 * 2.0;
    let report = evaluate_document(&doc);
    for id in ["din18599.1.heated-volume", "din18599.1.net-floor-area"] {
        assert_eq!(row(&report, id).status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(row(&report, id).remedies.is_empty(), "{id}");
    }
    let mut doc = base;
    doc.elements.iter_mut().find(|element| element.id == "win-s").unwrap().zone_id = "nowhere".into();
    doc.climate.theta_e_c[0] -= 1.0;
    let report = evaluate_document(&doc);
    for id in ["din18599.1.element-zone.win-s", "din18599.1.climate-composition"] {
        assert_eq!(row(&report, id).status, CheckStatus::Fail, "{id}");
        assert!(row(&report, id).remedies.iter().any(|remedy| !remedy.options.is_empty()), "{id}");
    }
}

/// 🌦️ A typed month turns the reference climate into a project climate, and the report names that month.
#[test]
fn a_month_that_leaves_the_reference_climate_is_named() {
    let told = |edit: &dyn Fn(&mut semio_s_artifact_norm_din18599_model::MonthlyClimate)| {
        let mut doc = Din18599Snapshot { climate: semio_s_artifact_norm_din18599_model::MonthlyClimate::potsdam_reference(), ..Default::default() };
        edit(&mut doc.climate);
        let check = row(&evaluate_document(&doc), "din18599.10.climate-reference-basis").clone();
        (check.status, check.explanation)
    };
    assert_eq!(told(&|_| {}).0, CheckStatus::Info);
    let (status, text) = told(&|climate| climate.theta_e_c[2] += 0.5);
    assert_eq!(status, CheckStatus::UnverifiedBasis);
    assert!(text.en.contains("Outdoor temperature: March. Irradiance: no month.") && text.de.contains("Außentemperatur: März. Strahlung: kein Monat."), "{text:?}");
    let (_, text) = told(&|climate| climate.g_h_w_m2.iter_mut().for_each(|value| *value += 1.0));
    assert!(text.en.contains("Irradiance: all months.") && text.de.contains("Strahlung: alle Monate."), "{text:?}");
}

#[test]
fn cooling_setpoints_follow_the_usage_and_only_a_cooled_building_depends_on_them() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    let id = format!("din18599.2.cooling-need.{}", doc.zones[0].id);
    assert_eq!(row(&evaluate_document(&doc), &id).status, CheckStatus::UnverifiedBasis);
    doc.zones[0].theta_i_cool_c = crate::profile_cooling_setpoint_c(doc.zones[0].usage_profile);
    assert_eq!(row(&evaluate_document(&doc), &id).status, CheckStatus::Info);
    doc.zones[0].theta_i_cool_c = 26.0;
    doc.cooling.plant = None;
    assert_eq!(row(&evaluate_document(&doc), &id).status, CheckStatus::Info);
}

#[test]
fn the_carrier_remedy_only_offers_a_lower_primary_energy_factor() {
    let doc = with_transparent_ratio(semio_s_artifact_norm_din18599_model::subjects::noncompliant_detached_house());
    let report = evaluate_document(&doc);
    let remedy = row(&report, "din18599.geg.qp").remedies.iter().find(|remedy| remedy.target.path == "heating.energyCarrier").unwrap();
    assert!(!remedy.options.is_empty());
    assert!(remedy.options.iter().all(|carrier| primary_energy_factor(carrier) < primary_energy_factor(&doc.heating.energy_carrier)));
}

#[test]
fn solar_balance_discloses_the_missing_transparent_area_basis() {
    let mut doc = Din18599Snapshot::default();
    let before = doc.clone();
    let report = evaluate_document(&doc);
    let row = report.checks.iter().find(|c| c.id == "din18599.2.transparent-area-basis").unwrap();
    assert_eq!(row.status, CheckStatus::UnverifiedBasis);
    assert_eq!(doc, before);
    for element in &mut doc.elements { element.g_value = 0.0; }
    assert!(evaluate_document(&doc).checks.iter().any(|c| c.id == "din18599.2.transparent-area-basis"));
    doc.elements.retain(|element| !element.kind.transmits_solar_radiation());
    assert!(evaluate_document(&doc).checks.iter().all(|c| c.id != "din18599.2.transparent-area-basis"));
}

#[test]
fn authored_transparent_area_controls_monthly_gain_and_evidence_status() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/☀️transparent-area/🔣️.json")).unwrap();
    let month = fixture["month"].as_u64().unwrap() as usize;
    let mut doc = Din18599Snapshot::default();
    doc.climate.g_h_w_m2[month] = fixture["horizontalIrradianceWM2"].as_f64().unwrap();
    let mut window = doc.elements.iter().find(|e| e.kind.transmits_solar_radiation()).unwrap().clone();
    window.tilt_deg = 0.0;
    window.area_m2 = fixture["grossAreaM2"].as_f64().unwrap();
    window.g_value = fixture["gValue"].as_f64().unwrap();
    window.fc = fixture["shadingFactor"].as_f64().unwrap();
    doc.elements = vec![window];
    for row in fixture["cases"].as_array().unwrap() {
        doc.elements[0].transparent_area_ratio = row["ratio"].as_f64();
        let expected = row["gainKwh"].as_f64().unwrap();
        let gain = crate::solar_gains_month_kwh(&doc, &doc.climate, month);
        let zones = zone_heating_months(&doc);
        assert!((gain - expected).abs() < 1e-10, "{}", row["name"]);
        assert!((zones[0].1[month].q_s_kwh - expected).abs() < 1e-10, "{}", row["name"]);
        let report = evaluate_document(&doc);
        let has_unverified_basis = report.checks.iter().any(|c| c.id == "din18599.2.transparent-area-basis" && c.status == CheckStatus::UnverifiedBasis);
        assert_eq!(has_unverified_basis, row["unverified"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn solar_dependent_verdicts_preserve_estimates_without_unverified_remedies() {
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    doc.automation_class = AutomationClass::D;
    for element in &mut doc.elements { element.u_value_w_m2k *= 10.0; }
    let before = doc.clone();
    let balance = derive_balance(&doc);
    let report = evaluate_document(&doc);
    for (id, value) in [
        ("din18599.2.heating-demand", balance.q_h_nd_kwh),
        ("din18599.7.cooling", balance.q_c_nd_kwh),
        ("din18599.geg.qp", balance.q_p_kwh),
    ] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap();
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert_eq!(check.computed.value, Quantity::energy_kwh(value).value, "{id}");
        assert!(check.remedies.is_empty(), "{id}");
    }
    assert_eq!(report.checks.iter().find(|c| c.id == "din18599.11.automation").unwrap().status, CheckStatus::Info);
    assert_eq!(doc, before);
    for zone in &mut doc.zones { zone.theta_i_cool_c = -50.0; }
    let cooling_balance = derive_balance(&doc);
    assert!(cooling_balance.q_c_nd_kwh > cooling_balance.q_h_nd_kwh.max(1.0) * 0.5);
    let cooling_report = evaluate_document(&doc);
    let cooling = cooling_report.checks.iter().find(|c| c.id == "din18599.7.cooling").unwrap();
    assert_eq!(cooling.status, CheckStatus::UnverifiedBasis);
    assert!(cooling.remedies.is_empty());
    doc.cooling.plant = None;
    let report = evaluate_document(&doc);
    assert_eq!(report.checks.iter().find(|c| c.id == "din18599.7.cooling").unwrap().status, CheckStatus::NotApplicable);
    doc.elements.retain(|e| !e.kind.transmits_solar_radiation());
    assert_ne!(evaluate_document(&doc).checks.iter().find(|c| c.id == "din18599.2.heating-demand").unwrap().status, CheckStatus::UnverifiedBasis);
}

#[test]
fn extended_bridge_evidence_drives_actual_balance_and_discloses_fallback() {
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence};
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    for element in &mut doc.elements { element.area_m2 = 0.0; }
    doc.elements[0].area_m2 = 512.0;
    doc.elements[0].adjacency = Adjacency::Outdoor;
    let original = doc.delta_u_wb_w_m2k;
    let entry = |id: &str, length_m, actual_psi_w_mk, reference_psi_w_mk| ThermalBridgeEvidence { id: id.into(), source: "Bavaria guide figure 9".into(), length_m, actual_psi_w_mk, reference_psi_w_mk: Some(reference_psi_w_mk) };
    doc.thermal_bridge_correction = Some(ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: vec![entry("reveal",48.3,0.18,0.07),entry("sill",15.2,0.25,0.10)] });
    let expected = 0.044830078125;
    assert!((effective_thermal_bridge_surcharge(&doc) - expected).abs() < 1e-12);
    assert_eq!(doc.delta_u_wb_w_m2k, original);
    let report = evaluate_document(&doc);
    let check = report.checks.iter().find(|c| c.id == "din18599.2.6.2.5.thermal_bridge_correction").unwrap();
    assert_eq!(check.status, CheckStatus::Info);
    assert!((check.computed.value - expected).abs() < 1e-12);
    doc.thermal_bridge_correction.as_mut().unwrap().coverage_confirmed = false;
    assert_eq!(effective_thermal_bridge_surcharge(&doc), original);
    let report = evaluate_document(&doc);
    assert_eq!(report.checks.iter().find(|c| c.id == "din18599.2.6.2.5.thermal_bridge_correction").unwrap().status, CheckStatus::UnverifiedBasis);
}

#[test]
fn decoding_refuses_what_the_schema_limits_forbid() {
    use semio_framework_value::{DslValue, FromValue};
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, EnvelopeElement, MonthlyClimate, ThermalZone};
    fn dsl(value: &serde_json::Value) -> DslValue {
        match value {
            serde_json::Value::Null => DslValue::Null,
            serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
            serde_json::Value::Number(number) => number.as_u64().map(DslValue::uint).or_else(|| number.as_i64().map(DslValue::int)).unwrap_or_else(|| DslValue::float(number.as_f64().unwrap())),
            serde_json::Value::String(text) => DslValue::String(text.clone()),
            serde_json::Value::Array(items) => DslValue::Array(items.iter().map(dsl).collect()),
            serde_json::Value::Object(entries) => DslValue::Object(entries.iter().map(|(key, entry)| (key.clone(), dsl(entry))).collect()),
        }
    }
    fn decodes(kind: &str, value: &serde_json::Value) -> Option<bool> {
        let value = dsl(value);
        Some(match kind {
            "AirTreatmentEvidence" => AirTreatmentEvidence::from_value(value).is_ok(),
            "EnvelopeElement" => EnvelopeElement::from_value(value).is_ok(),
            "MonthlyClimate" => MonthlyClimate::from_value(value).is_ok(),
            "ThermalZone" => ThermalZone::from_value(value).is_ok(),
            "Din18599Snapshot" => Din18599Snapshot::from_value(value).is_ok(),
            _ => return None,
        })
    }
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🚧️limits/🧫️fixtures/🔣️.json")).unwrap();
    let mut covered = 0;
    for case in vectors["cases"].as_array().unwrap() {
        let kind = case["type"].as_str().unwrap();
        let mut value = vectors["valid"][kind].clone();
        let Some(valid) = decodes(kind, &value) else { continue };
        assert!(valid, "{kind}");
        let pointer: String = case["at"].as_array().unwrap().iter().map(|part| format!("/{}", part.as_str().map_or_else(|| part.to_string(), str::to_owned))).collect();
        if case["absent"] == true {
            let (owner, key) = pointer.rsplit_once('/').unwrap();
            value.pointer_mut(owner).unwrap().as_object_mut().unwrap().remove(key).unwrap();
        } else {
            *value.pointer_mut(&pointer).unwrap() = case["value"].clone();
        }
        assert_eq!(decodes(kind, &value), case["admitted"].as_bool(), "{}", case["id"]);
        covered += 1;
    }
    assert_eq!(covered, 76);
}

#[test]
fn air_treatment_choices_are_the_closed_lists_of_the_schema() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    use semio_s_artifact_norm_din18599_model::{AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../📸️snapshot/🔣️.json")).unwrap();
    let fields = &schema["$defs"]["AirTreatmentEvidence"]["properties"];
    let mut covered = 0;
    macro_rules! agrees {
        ($ty:ident, $listed:expr) => {{
            let listed: Vec<String> = $listed;
            assert_eq!($ty::ALL.map($ty::wire).to_vec(), listed);
            for entry in $ty::ALL {
                assert_eq!(serde_json::to_value(entry).unwrap(), entry.wire());
                assert_eq!(entry.to_value(), DslValue::String(entry.wire().into()));
                assert_eq!($ty::from_value(entry.to_value()).unwrap(), entry);
                assert_eq!($ty::from_wire(entry.wire()), Some(entry));
                covered += 1;
            }
            assert!($ty::from_value(DslValue::String("13".into())).is_err());
            assert_eq!($ty::from_wire("13"), None);
        }};
    }
    agrees!(AirTreatmentPeriod, serde_json::from_value(fields["period"]["enum"].clone()).unwrap());
    agrees!(AirTreatmentProcess, serde_json::from_value(fields["process"]["enum"].clone()).unwrap());
    agrees!(AirTreatmentScope, vec![fields["scope"]["const"].as_str().unwrap().to_owned()]);
    assert_eq!(covered, 18);
}

#[test]
fn documented_air_treatment_is_reported_without_claiming_upstream_completeness() {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    let mut doc = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    let row = |d: &Din18599Snapshot| evaluate_document(d).checks.into_iter().find(|c| c.id == "din18599.3.7.5.documented-air-treatment").unwrap();
    assert_eq!(row(&doc).status, CheckStatus::UnverifiedBasis);
    doc.air_treatment_evidence = Some(AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "corrected indicator".into(), airflow_reference: "design airflow".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir });
    let check = row(&doc);
    assert_eq!(check.status, CheckStatus::Info);
    assert!(check.remedies.is_empty());
    doc.air_treatment_evidence.as_mut().unwrap().indicator_reference.clear();
    assert_eq!(row(&doc).status, CheckStatus::UnverifiedBasis);
}

#[test]
fn extreme_counts_and_sizes_are_evaluated_and_named() {
    use semio_s_artifact_norm_din18599_model::{FacadeDaylightEvidence, LightingRoomIndexEvidence};
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🔢️extremes/🔣️.json")).unwrap();
    let started = std::time::Instant::now();
    let mut office = semio_s_artifact_norm_din18599_model::subjects::cooled_office_building();
    office.zones.truncate(1);
    office.zones.push(semio_s_artifact_norm_din18599_model::ThermalZone { id: "zone-second".into(), ..office.zones[0].clone() });
    office.dhw.specific_demand_kwh_person_a = 2.0;
    let refused = |doc: &Din18599Snapshot, id: &str| evaluate_document(doc).checks.iter().any(|check| check.id == id && check.status == CheckStatus::Fail);
    for case in vectors["counts"].as_array().unwrap() {
        let each = u32::try_from(case["each"].as_u64().unwrap()).unwrap();
        let mut doc = office.clone();
        doc.zones.iter_mut().for_each(|zone| zone.occupants = each);
        doc.dhw.dwelling_count = each;
        assert_eq!(derive_balance(&doc).q_w_useful_kwh, case["twoZones"].as_u64().unwrap() as f64 * 2.0, "{each}");
        assert_eq!(refused(&doc, "din18599.input.occupants.zones.zone-second"), case["refused"].as_bool().unwrap(), "{each}");
        let mut home = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
        home.dhw.dwelling_count = each;
        assert!(!evaluate_document(&home).checks.is_empty(), "{each}");
    }
    for size in vectors["sizes"].as_array().unwrap().iter().map(|size| size.as_f64().unwrap()).chain([f64::MAX]) {
        let zone = office.zones[0].id.clone();
        let element = office.elements[0].id.clone();
        let sized: [(String, bool, fn(&mut Din18599Snapshot, f64)); 5] = [
            (format!("din18599.input.areaM2.zones.{zone}"), true, |doc, size| doc.zones[0].area_m2 = size),
            (format!("din18599.input.volumeM3.zones.{zone}"), true, |doc, size| doc.zones[0].volume_m3 = size),
            (format!("din18599.input.areaM2.elements.{element}"), true, |doc, size| doc.elements[0].area_m2 = size),
            ("din18599.input.netFloorAreaM2".into(), false, |doc, size| doc.net_floor_area_m2 = size),
            ("din18599.input.heatedVolumeM3".into(), false, |doc, size| doc.heated_volume_m3 = size),
        ];
        for (id, has_highest, set) in sized {
            let mut doc = office.clone();
            set(&mut doc, size);
            assert_eq!(refused(&doc, &id), size <= 0.0 || (has_highest && size > 1e7), "{id} at {size}");
        }
        let mut doc = office.clone();
        doc.zones[0].facade_daylight = Some(FacadeDaylightEvidence { room_depth_m: size, room_width_m: size, opening_width_m: size, lintel_height_m: size, work_plane_height_m: size, allow_extended_depth: false, reference: "survey".into() });
        doc.zones[0].lighting_room_index = Some(LightingRoomIndexEvidence { room_length_m: size, room_width_m: size, luminaire_height_m: size, work_plane_height_m: size, reference: "survey".into() });
        assert!(!evaluate_document(&doc).checks.is_empty(), "room of {size}");
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(60), "{:?}", started.elapsed());
}

#[path = "🚧️unsafe-entries/🦀️.rs"]
mod unsafe_entries;
#[path = "➖️extreme-numbers/🦀️.rs"]
mod extreme_numbers;
