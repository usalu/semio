use crate::*;
use crate::mutation_bridge::{apply_din18599_mutation, inverse_din18599_mutation};

#[test]
fn change_element_u_round_trips_via_apply() {
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let id = base.elements[0].id.clone();
    let mutation = Din18599Mutation::ChangeElementU(change_element_u::ChangeElementU {
        element_id: id.clone(),
        new_u_value_w_m2k: 0.22,
    });
    let (after, _) = apply_din18599_mutation(&base, &mutation).expect("apply");
    let el = after.elements.iter().find(|e| e.id == id).unwrap();
    assert!((el.u_value_w_m2k - 0.22).abs() < 1e-12);
    let inv = inverse_din18599_mutation(&mutation, &base).expect("valid retained mutation inverse fixture");
    assert_eq!(inv.len(), 1);
}


fn applied(base: &semio_s_artifact_norm_din18599_model::Din18599Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> semio_s_artifact_norm_din18599_model::Din18599Snapshot {
    resolve_edit(base, edit).expect("resolves").iter().fold(base.clone(), |document, mutation| apply_din18599_mutation(&document, mutation).expect("apply").0)
}

#[test]
fn inserting_a_zone_and_an_element_appends_rows_with_fresh_ids() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house();
    let zones = applied(&base, &NormEdit::InsertItem { path: "zones".into(), index: usize::MAX, value: None });
    assert_eq!(zones.zones.len(), base.zones.len() + 1);
    let ids: std::collections::BTreeSet<_> = zones.zones.iter().map(|z| z.id.clone()).collect();
    assert_eq!(ids.len(), zones.zones.len(), "ids stay unique");
    let elements = applied(&base, &NormEdit::InsertItem { path: "elements".into(), index: 0, value: None });
    assert_eq!(elements.elements.len(), base.elements.len() + 1);
    assert!(elements.zones.iter().any(|z| z.id == elements.elements[0].zone_id), "the new element stands on a zone");
}

#[test]
fn removing_a_zone_removes_the_elements_standing_on_it() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::subjects::compliant_two_zone_house();
    let gone = base.zones[0].id.clone();
    let after = applied(&base, &NormEdit::RemoveItem { path: format!("zones[id={gone}]"), index: 0 });
    assert_eq!(after.zones.len(), base.zones.len() - 1);
    assert!(after.elements.iter().all(|e| e.zone_id != gone));
    let element = base.elements[0].id.clone();
    let after = applied(&base, &NormEdit::RemoveItem { path: format!("elements[id={element}]"), index: 0 });
    assert!(after.elements.iter().all(|e| e.id != element));
    assert_eq!(after.elements.len(), base.elements.len() - 1);
}

#[test]
fn pv_evidence_editor_adds_replaces_and_clears_the_record() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::PvMonthlyEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let record = PvMonthlyEvidence { mean_peak_power_kw: 5.0, performance_factor: 0.8, plane_irradiation_kwh_m2: [100.0; 12], operating_mode: semio_s_artifact_norm_din18599_model::PvOperatingMode::SiteUse };
    let set = |value| NormEdit::SetField { path: "renewables.pvMonthly".into(), value };
    let added = applied(&base, &set(record.to_value()));
    assert_eq!(added.renewables.pv_monthly, Some(record.clone()));
    let mut next = record;
    next.mean_peak_power_kw = 7.0;
    let replaced = applied(&added, &set(next.to_value()));
    assert_eq!(replaced.renewables.pv_monthly, Some(next));
    let cleared = applied(&replaced, &set(DslValue::Null));
    assert_eq!(cleared.renewables.pv_monthly, None);
    assert_eq!(cleared.renewables.pv_area_m2, base.renewables.pv_area_m2);
}

#[test]
fn fan_schedule_editor_set_clear_and_undo() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let path = format!("zones[id={}].fanSchedule", base.zones[0].id);
    let edit = |value| NormEdit::SetField { path: path.clone(), value };
    let mutation = resolve_edit(&base, &edit(DslValue::String("individualOffice2018".into()))).expect("set").remove(0);
    let (set, _) = apply_din18599_mutation(&base, &mutation).expect("apply");
    assert_eq!(set.zones[0].fan_schedule, Some(FanOperatingSchedule::IndividualOffice2018));
    let undo = inverse_din18599_mutation(&mutation, &base).expect("inverse");
    assert_eq!(apply_din18599_mutation(&set, &undo[0]).expect("undo").0, base);
    let clear = resolve_edit(&set, &edit(DslValue::String("generic".into()))).expect("clear").remove(0);
    assert!(matches!(clear.to_value(), DslValue::Object(fields) if fields.iter().any(|(key, value)| key == "newFanSchedule" && *value == DslValue::Null)));
    let (cleared, _) = apply_din18599_mutation(&set, &clear).expect("apply clear");
    assert_eq!(cleared.zones[0].fan_schedule, None);
    let undo = inverse_din18599_mutation(&clear, &set).expect("inverse clear");
    assert_eq!(apply_din18599_mutation(&cleared, &undo[0]).expect("undo clear").0, set);
    assert_eq!(applied(&set, &edit(DslValue::Null)), cleared);
}

#[test]
fn fan_schedule_event_round_trips_operation_codecs() {
    use protocol::{OpBinary, OpText};
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;
    for value in [None, Some(FanOperatingSchedule::GroupOffice2018), Some(FanOperatingSchedule::ClassroomOrKindergarten2018)] {
        let event = Din18599Mutation::ChangeZoneFanSchedule(change_zone_fan_schedule::ChangeZoneFanSchedule { zone_id: "zone-1".into(), new_fan_schedule: value });
        assert_eq!(Din18599Mutation::parse_op(&event.print_op()).expect("text"), event);
        assert_eq!(Din18599Mutation::decode_op(&event.encode_op().expect("encode")).expect("decode"), event);
    }
}

#[test]
fn thermal_bridge_evidence_set_clear_and_undo() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::{ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: vec![ThermalBridgeEvidence { id: "reveal".into(), source: "guide".into(), length_m: 48.3, actual_psi_w_mk: 0.18, reference_psi_w_mk: Some(0.07) }] };
    let edit = |value| NormEdit::SetField { path: "thermalBridgeCorrection".into(), value };
    let mutation = resolve_edit(&base, &edit(evidence.clone().to_value())).unwrap().remove(0);
    let (set, _) = apply_din18599_mutation(&base, &mutation).unwrap();
    assert_eq!(set.thermal_bridge_correction, Some(evidence));
    let undo = inverse_din18599_mutation(&mutation, &base).unwrap();
    assert_eq!(apply_din18599_mutation(&set, &undo[0]).unwrap().0, base);
    let cleared = applied(&set, &edit(DslValue::Null));
    assert_eq!(cleared.thermal_bridge_correction, None);
}

#[test]
fn air_treatment_evidence_set_clear_and_undo() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "corrected indicator".into(), airflow_reference: "design airflow".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir };
    let edit = |value| NormEdit::SetField { path: "airTreatmentEvidence".into(), value };
    let mutation = resolve_edit(&base, &edit(evidence.clone().to_value())).unwrap().remove(0);
    let (set, _) = apply_din18599_mutation(&base, &mutation).unwrap();
    assert_eq!(set.air_treatment_evidence, Some(evidence));
    let undo = inverse_din18599_mutation(&mutation, &base).unwrap();
    assert_eq!(apply_din18599_mutation(&set, &undo[0]).unwrap().0, base);
    assert_eq!(applied(&set, &edit(DslValue::Null)).air_treatment_evidence, None);
}


#[test]
fn whole_record_mutations_refuse_values_outside_the_schema_limits() {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope};
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "corrected indicator".into(), airflow_reference: "design airflow".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir };
    let air = |change: fn(&mut AirTreatmentEvidence)| { let mut next = evidence.clone(); change(&mut next); Din18599Mutation::ChangeAirTreatmentEvidence(change_air_treatment_evidence::ChangeAirTreatmentEvidence { new_air_treatment_evidence: Some(next) }) };
    let mut element = base.elements[0].clone();
    element.id = "glazed".into();
    element.transparent_area_ratio = Some(1.5);
    let mut lossless = base.elements[0].clone();
    lossless.id = "lossless".into();
    lossless.u_value_w_m2k = -0.1;
    let mut zone = base.zones[0].clone();
    zone.id = "flat".into();
    zone.volume_m3 = 0.0;
    for mutation in [
        air(|next| next.indicator_reference = " \t".into()),
        air(|next| next.airflow_reference.clear()),
        air(|next| next.airflow_m3_h = -1.0),
        Din18599Mutation::InsertElement(insert_element::InsertElement { index: 0, element }),
        Din18599Mutation::InsertElement(insert_element::InsertElement { index: 0, element: lossless }),
        Din18599Mutation::InsertZone(insert_zone::InsertZone { index: 0, zone }),
    ] {
        let (after, messages) = apply_din18599_mutation(&base, &mutation).unwrap();
        assert_eq!(after, base, "{mutation:?}");
        assert!(messages.iter().any(|message| message.ends_with("mutation.invariant")), "{messages:?}");
    }
}

#[test]
fn cogeneration_editor_adds_replaces_clears_and_undoes() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = HeatLedCogenerationEvidence { heat_led: true, annual_delivered_heat_kwh: 12000.0, network_efficiency: 0.9, cogeneration_heat_share: 0.6, electricity_to_heat_ratio: 0.45, cogeneration_total_efficiency: 0.85, peak_heat_efficiency: 0.9, reference: "CHP A-1".into() };
    let edit = |value| NormEdit::SetField { path: "renewables.heatLedCogeneration".into(), value };
    let added = applied(&base, &edit(evidence.to_value()));
    assert_eq!(added.renewables.heat_led_cogeneration, Some(evidence.clone()));
    let mut next = evidence; next.network_efficiency = 0.0;
    let replaced = applied(&added, &edit(next.to_value()));
    assert_eq!(replaced.renewables.heat_led_cogeneration, Some(next));
    let mutation = resolve_edit(&replaced, &edit(DslValue::Null)).unwrap().remove(0);
    let (cleared, _) = apply_din18599_mutation(&replaced, &mutation).unwrap();
    assert!(cleared.renewables.heat_led_cogeneration.is_none());
    assert_eq!(cleared.renewables.pv_monthly, base.renewables.pv_monthly);
    let undo = inverse_din18599_mutation(&mutation, &replaced).unwrap();
    assert_eq!(apply_din18599_mutation(&cleared, &undo[0]).unwrap().0, replaced);
}


#[test]
fn facade_daylight_editor_adds_replaces_clears_and_undoes() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::FacadeDaylightEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = FacadeDaylightEvidence { room_depth_m: 8.0, room_width_m: 5.0, opening_width_m: 2.0, lintel_height_m: 2.5, work_plane_height_m: 0.8, allow_extended_depth: false, reference: "Drawing A".into() };
    let path = format!("zones[id={}].facadeDaylight", base.zones[0].id);
    let edit = |value| NormEdit::SetField { path: path.clone(), value };
    let add = resolve_edit(&base, &edit(evidence.clone().to_value())).unwrap().remove(0);
    let restored = crate::text::din18599_mutation_from_dsl(crate::text::din18599_mutation_to_dsl(&add));
    assert_eq!(restored, add);
    let (added, _) = apply_din18599_mutation(&base, &restored).unwrap();
    assert_eq!(added.zones[0].facade_daylight, Some(evidence.clone()));
    let mut next = evidence; next.room_depth_m = 9.0;
    let replaced = applied(&added, &edit(next.to_value()));
    assert_eq!(replaced.zones[0].facade_daylight, Some(next));
    let mutation = resolve_edit(&replaced, &edit(DslValue::Null)).unwrap().remove(0);
    assert_eq!(crate::text::din18599_mutation_from_dsl(crate::text::din18599_mutation_to_dsl(&mutation)), mutation);
    let (cleared, _) = apply_din18599_mutation(&replaced, &mutation).unwrap();
    assert!(cleared.zones[0].facade_daylight.is_none());
    let undo = inverse_din18599_mutation(&mutation, &replaced).unwrap();
    assert_eq!(apply_din18599_mutation(&cleared, &undo[0]).unwrap().0, replaced);
}


#[test]
fn lighting_room_index_editor_adds_clears_and_undoes() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::LightingRoomIndexEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = LightingRoomIndexEvidence { room_length_m: 10.0, room_width_m: 6.0, luminaire_height_m: 3.0, work_plane_height_m: 0.8, reference: "Lighting plan A".into() };
    let path = format!("zones[id={}].lightingRoomIndex", base.zones[0].id);
    let edit = |value| NormEdit::SetField { path: path.clone(), value };
    let add = resolve_edit(&base, &edit(evidence.clone().to_value())).unwrap().remove(0);
    let restored = crate::text::din18599_mutation_from_dsl(crate::text::din18599_mutation_to_dsl(&add));
    assert_eq!(restored, add);
    let (added, _) = apply_din18599_mutation(&base, &restored).unwrap();
    assert_eq!(added.zones[0].lighting_room_index, Some(evidence));
    let mutation = resolve_edit(&added, &edit(DslValue::Null)).unwrap().remove(0);
    assert_eq!(crate::text::din18599_mutation_from_dsl(crate::text::din18599_mutation_to_dsl(&mutation)), mutation);
    let (cleared, _) = apply_din18599_mutation(&added, &mutation).unwrap();
    assert!(cleared.zones[0].lighting_room_index.is_none());
    let undo = inverse_din18599_mutation(&mutation, &added).unwrap();
    assert_eq!(apply_din18599_mutation(&cleared, &undo[0]).unwrap().0, added);
}


#[test]
fn blank_zone_discards_project_specific_lighting_evidence() {
    use semio_framework_value::ToValue;
    use semio_s_artifact_norm_din18599_model::{FacadeDaylightEvidence, LightingRoomIndexEvidence};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    base.zones[0].facade_daylight = Some(FacadeDaylightEvidence { room_depth_m: 8.0, room_width_m: 5.0, opening_width_m: 2.0, lintel_height_m: 2.5, work_plane_height_m: 0.8, allow_extended_depth: false, reference: "Drawing A".into() });
    base.zones[0].lighting_room_index = Some(LightingRoomIndexEvidence { room_length_m: 10.0, room_width_m: 6.0, luminaire_height_m: 3.0, work_plane_height_m: 0.8, reference: "Lighting plan A".into() });
    let blank = applied(&base, &NormEdit::InsertItem { path: "zones".into(), index: usize::MAX, value: None });
    assert!(blank.zones.last().unwrap().facade_daylight.is_none());
    assert!(blank.zones.last().unwrap().lighting_room_index.is_none());
    let explicit = applied(&base, &NormEdit::InsertItem { path: "zones".into(), index: usize::MAX, value: Some(base.zones[0].clone().to_value()) });
    assert_eq!(explicit.zones.last().unwrap().facade_daylight, base.zones[0].facade_daylight);
    assert_eq!(explicit.zones.last().unwrap().lighting_room_index, base.zones[0].lighting_room_index);
}

#[test]
fn wind_editor_adds_replaces_clears_and_undoes() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_norm_din18599_model::{WindProductionEvidence, WindPowerClass};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default();
    let evidence = WindProductionEvidence { near_building: true, hub_height_m: 20.0, height_exponent: 0.2, rated_power_kw: 5.0, wind_speed_at_10m_mps: [4.0; 12], wind_source: "project wind".into(), power_source: "manufacturer".into(), power_classes: vec![WindPowerClass { upper_mps: None, net_power_kw: 0.0 }] };
    let edit = |value| NormEdit::SetField { path: "renewables.windProduction".into(), value };
    let added = applied(&base, &edit(evidence.clone().to_value()));
    assert_eq!(added.renewables.wind_production, Some(evidence.clone()));
    let mut next = evidence; next.rated_power_kw = -1.0;
    let replaced = applied(&added, &edit(next.to_value()));
    assert_eq!(replaced.renewables.wind_production, Some(next));
    let mutation = resolve_edit(&replaced, &edit(DslValue::Null)).unwrap().remove(0);
    let (cleared, _) = apply_din18599_mutation(&replaced, &mutation).unwrap();
    assert!(cleared.renewables.wind_production.is_none());
    assert_eq!(cleared.renewables.pv_monthly, base.renewables.pv_monthly);
    let undo = inverse_din18599_mutation(&mutation, &replaced).unwrap();
    assert_eq!(apply_din18599_mutation(&cleared, &undo[0]).unwrap().0, replaced);
}
