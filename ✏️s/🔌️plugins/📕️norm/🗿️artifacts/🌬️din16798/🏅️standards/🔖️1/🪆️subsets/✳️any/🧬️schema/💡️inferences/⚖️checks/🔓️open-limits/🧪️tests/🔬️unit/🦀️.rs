//! 🧪️ No row passes on a limit without a confirmed source, a limit the program derived itself or an assumed input.

use super::*;
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, UnoccupiedVentilation, UnoccupiedVentilationOperation};

fn row(document: &Din16798Snapshot, id: &str) -> CheckResult {
    let mut rows = check_full_environment(document).checks.into_iter().filter(|row| row.id == id);
    let found = rows.next().unwrap_or_else(|| panic!("missing {id}"));
    assert!(rows.next().is_none(), "{id} is reported exactly once");
    found
}

#[test]
fn a_met_class_limit_and_a_met_draught_rate_stay_open_with_their_reason() {
    let mut document = Din16798Snapshot::compliant_office();
    for class in 0..=6 {
        document.vent_systems[0].sfp_required_class = class;
        document.vent_systems[0].sfp_w_m3_s = part_3::sfp_bound(class);
        let met = row(&document, "din16798-3.sfp.vent-central");
        assert_eq!((met.status, met.utilization), (CheckStatus::UnverifiedBasis, 1.0), "class {class}");
        assert!(met.explanation.en.contains("Unverified basis") && met.explanation.de.contains("Ungeprüfte Grundlage") && met.remedies.is_empty(), "class {class}");
        document.vent_systems[0].sfp_w_m3_s += 1.0;
        let missed = row(&document, "din16798-3.sfp.vent-central");
        assert_eq!(missed.status, CheckStatus::Fail, "class {class}");
        assert!(!missed.remedies.is_empty(), "class {class}");
    }
    let draught = row(&document, "din16798-1.draught.zone-office");
    assert_eq!(draught.status, CheckStatus::UnverifiedBasis);
    assert!(draught.utilization > 0.0 && draught.utilization < 1.0 && draught.explanation.en.contains("not recorded") && draught.explanation.de.contains("nicht erfasst"));
}

#[test]
fn the_draught_rate_is_judged_only_at_a_recorded_local_air_temperature() {
    let mut document = Din16798Snapshot::compliant_office();
    let id = "din16798-1.draught.zone-office";
    for speed in [0.1, 0.35] {
        document.zones[0].local_air_temperature_c = None;
        document.zones[0].air_speed_m_s = speed;
        let missing = row(&document, id);
        assert_eq!(missing.status, CheckStatus::UnverifiedBasis, "{speed}");
        assert_eq!(missing.utilization > 1.0, speed > 0.1, "{speed}");
        assert!(missing.remedies.len() == 1 && missing.remedies[0].target.path.ends_with("localAirTemperatureC"), "{speed}");
        document.zones[0].local_air_temperature_c = Some(24.5);
        let judged = row(&document, id);
        assert_eq!(judged.computed.value.to_bits(), missing.computed.value.to_bits(), "{speed}");
        assert_eq!(judged.status, if speed > 0.1 { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, "{speed}");
    }
    document.zones[0].air_speed_m_s = 0.1;
    let warm = row(&document, id);
    assert!(warm.explanation.en.contains("ndp.en16798-1.draught.category-ii") && warm.explanation.de.contains("ndp.en16798-1.draught.category-ii"));
    document.zones[0].local_air_temperature_c = Some(21.0);
    assert!(row(&document, id).computed.value > warm.computed.value, "cooler air raises the draught rate");
    document.zones[0].local_air_temperature_c = Some(19.0);
    let outside = row(&document, id);
    assert!(outside.status == CheckStatus::UnverifiedBasis && outside.explanation.en.contains("between 20 and 26 °C"));
}

#[test]
fn a_met_vote_stays_open_and_names_its_limit_and_a_missed_one_fails() {
    for annex in [AnnexChoice::De, AnnexChoice::En] {
        let mut document = Din16798Snapshot { annex, ..Din16798Snapshot::compliant_office() };
        let ids = ["pmv.summer", "ppd.summer", "pmv.winter", "ppd.winter"].map(|key| format!("din16798-1.{key}.zone-office"));
        for id in &ids {
            let met = row(&document, id);
            assert_eq!(met.status, CheckStatus::UnverifiedBasis, "{annex:?} {id}");
            assert!(met.utilization > 0.0 && met.utilization <= 1.0 && met.remedies.is_empty(), "{id}");
            assert!(met.explanation.en.contains("category-ii") && met.explanation.de.contains("category-ii"), "{id}");
        }
        document.zones[0].t_op_summer_c = 30.0;
        document.zones[0].t_op_winter_c = 14.0;
        for id in &ids {
            assert_eq!(row(&document, id).status, CheckStatus::Fail, "{annex:?} {id}");
        }
    }
}

#[test]
fn assumed_references_inform_on_both_sides_and_name_the_assumption() {
    let mut document = Din16798Snapshot::compliant_office();
    let rows = [("din16798-3.hr.vent-central", part_3::HEAT_RECOVERY_NDP), ("din16798-3.filter.vent-central", "ndp.en16798-3.filter.oda2"), ("din16798-5-1.setback", "ndp.en16798-5-1.night-setback.daytime")];
    for (eta, filter, setback) in [(0.75, "ePM1_80", 4.0), (0.55, "ePM10_50", 1.0)] {
        document.vent_systems[0].heat_recovery_eta = eta;
        document.vent_systems[0].filter_sup_class = filter.into();
        document.night_setback_k = setback;
        for (id, ndp) in rows {
            let shown = row(&document, id);
            assert_eq!((shown.status, shown.utilization, shown.limit.value), (CheckStatus::Info, 0.0, 0.0), "{id}");
            assert_eq!(*shown.ndps(), [ndp], "{id}");
            assert!(shown.explanation.en.contains(ndp) && shown.explanation.de.contains(ndp) && shown.remedies.is_empty(), "{id}");
        }
    }
    assert_eq!(row(&document, "din16798-3.filter.vent-central").computed.value, -2.0);
    document.vent_systems[0].filter_sup_class = "unknown".into();
    let unknown = row(&document, "din16798-3.filter.vent-central");
    assert_eq!(unknown.status, CheckStatus::UnverifiedBasis);
    assert!(unknown.explanation.en.contains("«unknown»") && unknown.explanation.de.contains("«unknown»"));
    assert!(unknown.remedies.iter().any(|remedy| remedy.options.iter().all(|class| part_3::filter_rank(class) > 0) && remedy.options.len() == 5));
}

#[test]
fn comparisons_of_recorded_values_inform_and_only_a_shortfall_fails() {
    let mut document = Din16798Snapshot::compliant_office();
    document.vent_systems[0].humidification_required_kg_h = 2.0;
    document.vent_systems[0].humidification_provided_kg_h = 2.0;
    for id in ["din16798.zone.ventSystem.zone-office", "din16798-3.capacity.vent-central", "din16798-3.humid.vent-central", "din16798-5-1.fan-flow.vent-central"] {
        let met = row(&document, id);
        assert_eq!((met.status, met.utilization, met.limit.value), (CheckStatus::Info, 0.0, 0.0), "{id}");
        assert!(!met.explanation.en.is_empty() && !met.explanation.de.is_empty() && met.remedies.is_empty(), "{id}");
    }
    document.vent_systems[0].fan_q_v_m3_s *= 2.0;
    assert_eq!(row(&document, "din16798-5-1.fan-flow.vent-central").status, CheckStatus::Info, "no confirmed clause limits the operating flow");
    document.vent_systems[0].design_airflow_m3_h /= 2.0;
    document.vent_systems[0].humidification_provided_kg_h = 1.0;
    for id in ["din16798-3.capacity.vent-central", "din16798-3.humid.vent-central"] {
        let missed = row(&document, id);
        assert_eq!(missed.status, CheckStatus::Fail, "{id}");
        assert!(missed.utilization > 1.0 && !missed.remedies.is_empty(), "{id}");
    }
    document.zones[0].vent_system_id = "vent-missing".into();
    assert_eq!(row(&document, "din16798.zone.ventSystem.zone-office").status, CheckStatus::Fail);
}

#[test]
fn unoccupied_non_residential_airflow_is_open_when_met_and_fails_below() {
    let mut document = Din16798Snapshot { annex: AnnexChoice::En, ..Din16798Snapshot::compliant_office() };
    for (operation, area, volume, minutes, needed) in [(UnoccupiedVentilationOperation::NonResidentialReduced, 200.0, 0.0, 0.0, 108.0), (UnoccupiedVentilationOperation::NonResidentialPurge, 0.0, 600.0, 120.0, 300.0)] {
        for (supplied, status) in [(needed, CheckStatus::UnverifiedBasis), (needed - 1.0, CheckStatus::Fail)] {
            document.zones[0].unoccupied_ventilation = Some(UnoccupiedVentilation { operation, assessed_area_m2: area, zone_volume_m3: volume, minutes_before_occupancy: minutes, residential_design_rate_l_per_s_m2: 0.0, outdoor_air_m3_h: supplied });
            let check = row(&document, "din16798-1.vent.unoccupied.zone-office");
            assert_eq!(check.status, status, "{supplied} of {needed}");
            assert!(check.explanation.en.contains("Unverified basis") && check.explanation.de.contains("Ungeprüfte Grundlage"));
            assert_eq!(check.remedies.is_empty(), status == CheckStatus::UnverifiedBasis);
        }
    }
}
