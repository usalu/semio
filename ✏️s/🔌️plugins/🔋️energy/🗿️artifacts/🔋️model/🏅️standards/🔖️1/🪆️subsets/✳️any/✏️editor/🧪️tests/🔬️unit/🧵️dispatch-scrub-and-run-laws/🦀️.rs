use semio_plugin::artifact_app_laws as mounted_laws;

async fn settle(app: &mut EnergyEditorApp) {
    mounted_laws::settle_registered_typed_operation(&mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(), &mut mounted_laws::fixture_identity(), app.1.cx()).await.expect("mounted Energy publication");
}

async fn history_edit(app: &mut EnergyEditorApp, action: &str, values: Vec<(&str, semio_plugin::DslValue)>) {
    let args = semio_plugin::DslValue::Object(values.into_iter().map(|(key, value)| (key.into(), value)).collect());
    let invocation = mounted_laws::dispatch_fixture_action(&mut app.0, action, Some(args), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("mounted Energy action");
    assert!(invocation.output.get("rejected").is_none(), "{action}: {:?}", invocation.output);
}

async fn rename(app: &mut EnergyEditorApp, name: &str) {
    use semio_plugin::DslValue;
    history_edit(app, SET_NODE_ACTION_ID, vec![("field", DslValue::String("name".into())), ("value", DslValue::String(name.into()))]).await;
    settle(app).await;
}

async fn set_site_field(app: &mut EnergyEditorApp, field: &str, value: f64) {
    history_edit(app, SET_SITE_ACTION_ID, vec![(field, semio_plugin::DslValue::float(value))]).await;
    settle(app).await;
}

async fn transaction_rows(app: &mut EnergyEditorApp) -> Vec<semio_framework::kernel::HistoryEntry> {
    app.history_snapshot().await.expect("Energy history").upserts.into_iter().filter(|row| row.applied && !row.mutations.is_empty()).collect()
}

async fn pump_time_travel(app: &mut EnergyEditorApp, done: impl Fn(Option<semio_framework::kernel::HistoryTimeTravelStage>) -> bool) {
    for _ in 0..10_000 {
        let stage = app.history_snapshot().await.expect("Energy history").time_travel.map(|status| status.stage);
        if done(stage) {
            return;
        }
        app.0.advance_typed_operation_publication(&mut mounted_laws::fixture_identity(), app.1.cx()).await.expect("Energy history publication");
        while app.take_typed_operation_ui_progress().is_some() {}
    }
    panic!("Energy history did not settle");
}

semio_plugin::history_edit_acceptance_law!("energy", EnergyModelEditor, energy_model_manifest_for_tests, "../..");
