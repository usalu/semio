use crate::*;

#[semio_framework_async_macros::async_test]
async fn norm_config_dsl_round_trips() {
    semio_os_store_test_support::assert_dsl_round_trip(&NormResultsWindowConfig::default());
    semio_os_store_test_support::assert_dsl_round_trip(&NormResultsWindowConfig { selected_check_id: Some("en1992-4.interaction.anc-1".into()) });
}

#[semio_framework_async_macros::async_test]
async fn norm_config_dsl_pack_equivalence() {
    semio_os_store_test_support::assert_dsl_pack_equivalence(&NormResultsWindowConfig::default());
    semio_os_store_test_support::assert_dsl_pack_equivalence(&NormResultsWindowConfig { selected_check_id: Some("en1992-4.interaction.anc-1".into()) });
}


norm_results_window_config_owner!(TargetFixtureOwner, "results");

#[test]
fn results_target_follows_the_shared_roster_contract() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🎯️targets.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = row["source"].as_str().map(str::to_owned);
        view.focused_window_id = row["focused"].as_str().map(str::to_owned);
        view.window_instances = row["windows"].as_array().unwrap().iter().map(|window| semio_plugin::ViewWindowInstance { id: window[0].as_str().unwrap().into(), window_kind_id: window[1].as_str().unwrap().into() }).collect();
        assert_eq!(target::<TargetFixtureOwner>(&view).ok().map(|(id, _)| id), row["target"].as_str());
        assert_eq!(view.window_id.as_deref(), row["source"].as_str());
    }
}
