//! 🧬️ Editor behaviour: config-only edits, kind discipline and history through the wrapper.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_s_artifact_norm_din18599_editor::commands::selected_check;
use semio_s_artifact_norm_din18599_editor::commands::set_field;

//#region 🔖️Behavior
/// 🧮️ `setSelectedCheckId` is Results-window-config-only — it must dispatch cleanly and never touch the document.
#[semio_framework_async_macros::async_test]
async fn selected_check_id_is_a_config_only_edit() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din18599Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c2".into()) })).await;
    assert_eq!(before, app.snapshot().expect("projection"), "a Results-window-config-only command must never mutate the document");
    context::close(&mut app);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces that View actions never emit document
/// operations.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din18599Command::SetSelectedCheckId(selected_check::SetSelectedCheckId { id: Some("c1".into()) })).await;
    assert_eq!(app.snapshot().expect("projection"), before, "a View action never changes the document");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::app_with_registry().await;
    let base = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "netFloorAreaM2".into(), value_json: (base.net_floor_area_m2 + 1.0).to_string() })).await;
    let edited = app.snapshot().expect("projection");
    assert_ne!(edited, base, "the concrete setter moved the document");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("projection"), edited);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn fan_schedule_choice_updates_and_clears_the_zone_balance() {
    use semio_s_artifact_norm_din18599_checks::derive_balance;
    use semio_s_artifact_norm_din18599_model::FanOperatingSchedule;

    let mut app = context::app_with_registry().await;
    let initial = app.snapshot().expect("projection");
    let zone_id = &initial.zones[0].id;
    let path = format!("zones[id={zone_id}].fanSchedule");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path: format!("zones[id={zone_id}].usageProfile"), value_json: "\"Office\"".into(),
    })).await;
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path: "ventilation.fanPowerW".into(), value_json: "100".into(),
    })).await;
    let generic = app.snapshot().expect("generic schedule projection");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path: path.clone(), value_json: "\"groupOffice2018\"".into(),
    })).await;
    let scheduled = app.snapshot().expect("selected schedule projection");
    assert_eq!(scheduled.zones[0].fan_schedule, Some(FanOperatingSchedule::GroupOffice2018));
    let volume: f64 = scheduled.zones.iter().map(|zone| zone.volume_m3).sum();
    let added = 75.0 * scheduled.zones[0].volume_m3 / volume;
    assert!((derive_balance(&scheduled).q_f_aux_kwh - derive_balance(&generic).q_f_aux_kwh - added).abs() < 1e-8);
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path, value_json: "\"generic\"".into(),
    })).await;
    assert_eq!(app.snapshot().expect("cleared schedule projection"), generic);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn cogeneration_draft_saves_and_clears_the_evidence() {
    let mut app = context::app_with_registry().await;
    let initial = app.snapshot().expect("projection");
    let command = |draft: &str| Din18599Command::SetField(set_field::SetField {
        path: "renewables.heatLedCogenerationDraft".into(), value_json: draft.into(),
    });
    context::dispatch(&mut app, command("Heat-led motor operation = yes\nAnnual delivered heat (kWh) = 12000\nNetwork efficiency = 0.9\nCogeneration heat share = 0.6\nElectricity-to-heat ratio = 0.45\nCogeneration total efficiency = 0.85\nPeak heat efficiency = 0.9\nDesign reference = Project CHP evidence A-1")).await;
    let selected = app.snapshot().expect("selected evidence");
    assert_eq!(selected.renewables.heat_led_cogeneration.as_ref().unwrap().reference, "Project CHP evidence A-1");
    context::dispatch(&mut app, command("remove")).await;
    assert_eq!(app.snapshot().expect("cleared evidence"), initial);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn occupancy_profile_choice_updates_and_clears_the_zone() {
    use semio_s_artifact_norm_din18599_model::OccupancyProfile;
    let mut app = context::app_with_registry().await;
    let initial = app.snapshot().expect("projection");
    let path = format!("zones[id={}].occupancyProfile", initial.zones[0].id);
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path: path.clone(), value_json: "\"lectureHallAuditorium2018\"".into(),
    })).await;
    let selected = app.snapshot().expect("selected profile");
    assert_eq!(selected.zones[0].occupancy_profile, Some(OccupancyProfile::LectureHallAuditorium2018));
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField {
        path, value_json: "\"none\"".into(),
    })).await;
    assert_eq!(app.snapshot().expect("cleared profile"), initial);
    context::close(&mut app);
}

//#endregion 🧬️Behavior

#[semio_framework_async_macros::async_test]
async fn extended_thermal_bridge_draft_is_one_undoable_record() {
    use semio_s_artifact_norm_din18599_model::ThermalBridgeCategory;

    let mut app = context::app_with_registry().await;
    let initial = app.snapshot().expect("initial document");
    let command = |draft: &str| Din18599Command::SetField(set_field::SetField {
        path: "thermalBridgeCorrectionDraft".into(),
        value_json: draft.into(),
    });
    context::dispatch(&mut app, command("Kategorie = B\nAbdeckung bestätigt = ja\nW1 | 12 | 0,22 | nicht gelistet | Berechnung W1")).await;
    let edited = app.snapshot().expect("edited document");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("undone record"), initial, "one undo takes the whole record back");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("redone record"), edited);
    assert_eq!(edited.delta_u_wb_w_m2k, initial.delta_u_wb_w_m2k);
    let evidence = edited.thermal_bridge_correction.as_ref().unwrap();
    assert_eq!(evidence.category, ThermalBridgeCategory::B);
    assert!(evidence.coverage_confirmed);
    assert_eq!(evidence.bridges[0].reference_psi_w_mk, None);
    assert_eq!(evidence.bridges[0].actual_psi_w_mk, 0.22);

    context::dispatch(&mut app, command("entfernen")).await;
    assert_eq!(app.snapshot().expect("restored document"), initial);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("undo restored the evidence"), edited);
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn air_treatment_draft_is_one_undoable_record() {
    let mut app = context::app_with_registry().await;
    let initial = app.snapshot().expect("initial document");
    let command = |draft: &str| Din18599Command::SetField(set_field::SetField { path: "airTreatmentEvidenceDraft".into(), value_json: draft.into() });
    context::dispatch(&mut app, command("Zeitraum = 07\nProzess = Kühlen\nKennwert kWh je m3/h = 0,15\nZuluft m3/h = 500\nKennwertquelle = Projektberechnung\nVolumenstromquelle = Planung\nNichtwohngebäude mit mechanischer Außenluft = ja")).await;
    let edited = app.snapshot().expect("edited document");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("undone record"), initial, "one undo takes the whole record back");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("redone record"), edited);
    let evidence = edited.air_treatment_evidence.as_ref().unwrap();
    assert_eq!(evidence.period, semio_s_artifact_norm_din18599_model::AirTreatmentPeriod::July);
    assert_eq!(evidence.process, semio_s_artifact_norm_din18599_model::AirTreatmentProcess::Cooling);
    assert_eq!(evidence.airflow_m3_h, 500.0);
    context::dispatch(&mut app, command("entfernen")).await;
    assert_eq!(app.snapshot().expect("restored document"), initial);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("undo restored evidence"), edited);
    context::close(&mut app);
}

/// 🛂️ A value the document refuses never reaches the store: the command is refused, nothing changes and the app takes the next edit.
#[semio_framework_async_macros::async_test]
async fn a_refused_value_is_refused_before_the_store_and_the_app_lives_on() {
    let mut app = context::app_with_registry().await;
    let receiver = semio_plugin::artifact_app_laws::meta("local").instance_id;
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "netFloorAreaM2".into(), value_json: "120".into() })).await;
    let base = app.snapshot().expect("projection");
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &Din18599Command::SetField(set_field::SetField { path: "elements[0].orientationDeg".into(), value_json: "400".into() }), &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let refusal = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.err().expect("the value is refused");
    assert!(format!("{refusal:?}").contains("norm.editor.value-refused"), "{refusal:?}");
    assert_eq!(app.snapshot().expect("projection"), base);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let undone = app.snapshot().expect("projection");
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "netFloorAreaM2".into(), value_json: "120".into() })).await;
    assert_ne!(app.snapshot().expect("projection"), undone, "the app takes the next edit");
    context::close(&mut app);
}
