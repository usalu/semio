/// ✏️ Direct editing through the real action route: one batch per finished gesture, nothing for a cancelled one.

async fn edit_in_window(app: &mut EnergyEditorApp, utility: &str, action: &str, args: Vec<(&str, semio_plugin::DslValue)>) {
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(semio_plugin::ViewModel {
        window_id: Some("window-1".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "window-1".into(), window_kind_id: model_window::WINDOW_KIND_ID.into() }],
        active_utility_id: Some(utility.into()),
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    let args = semio_plugin::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), value)).collect());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(args), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} settles: {fault:?}"));
}

fn at(x: f64, y: f64) -> Vec<(&'static str, semio_plugin::DslValue)> {
    use semio_plugin::DslValue;
    vec![("position", DslValue::Array(vec![DslValue::float(x), DslValue::float(y), DslValue::float(0.0)])), ("unitsPerPixel", DslValue::float(0.01))]
}

fn counts(app: &EnergyEditorApp) -> (usize, usize, usize) {
    let model = plain_model(&app.snapshot().expect("projection"));
    (model.zones.len(), model.surfaces.len(), model.fenestrations.len())
}

#[semio_framework_async_macros::async_test]
async fn a_finished_gesture_is_one_history_row_and_a_cancelled_one_leaves_nothing() {
    use semio_plugin::DslValue;
    let mut app = dispatchable_app().await;
    let rows = history_rows_and_mutations(&mut app).await;
    for (action, point) in [("worldPointerDown", at(0.0, 0.0)), ("worldPointerUp", at(0.0, 0.0)), ("worldPointerMove", at(3.0, 0.0)), ("worldPointerDown", at(5.0, 0.0)), ("worldPointerUp", at(5.0, 0.0))] {
        edit_in_window(&mut app, "draw-zone", action, point).await;
    }
    edit_in_window(&mut app, "draw-zone", "gesture-cancel", Vec::new()).await;
    assert_eq!((counts(&app), history_rows_and_mutations(&mut app).await), ((0, 0, 0), rows), "an open and cancelled outline writes nothing");
    edit_in_window(&mut app, "draw-zone", "worldPointerDown", at(0.0, 0.0)).await;
    edit_in_window(&mut app, "draw-zone", "worldPointerUp", at(5.0, 4.0)).await;
    assert_eq!(counts(&app), (1, 6, 0), "a swept rectangle is a zone with four walls, floor and roof");
    let drawn = history_rows_and_mutations(&mut app).await;
    assert_eq!(drawn.0, rows.0 + 1, "one gesture, one row");
    let model = plain_model(&app.snapshot().expect("projection"));
    assert_eq!(model.zones[0].volume_m3, 60.0);
    let wall = model.surfaces[0].id.0;
    edit_in_window(&mut app, "select", "add-window", vec![("surface", DslValue::float(f64::from(wall))), ("width", DslValue::float(2.0)), ("height", DslValue::float(1.2)), ("sill", DslValue::float(0.9))]).await;
    assert_eq!(counts(&app), (1, 6, 1));
    assert_eq!(history_rows_and_mutations(&mut app).await.0, drawn.0 + 1, "one typed window, one row");
    assert_eq!(plain_model(&app.snapshot().expect("projection")).fenestrations[0].vertices_m.len(), 4);
    close(app);
}

/// 🧮️ A colliding frequency edit leaves the original source and history untouched.
#[semio_framework_async_macros::async_test]
async fn output_frequency_edit_collision_is_atomic_through_public_editor() {
    use semio_plugin::{DslValue, PluginApp as _};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️output-frequency.json")).unwrap();
    let mut model = examples::demo::model();
    model.output_variables = serde_json::from_value(law["before"].clone()).unwrap();
    let mut app = dispatchable_app().await;
    let files = document_files(snapshot_of(&model)).await;
    semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    let before = model_value(&app.snapshot().unwrap());
    let history = format!("{:?}", app.history_snapshot().await.unwrap());
    let args = |frequency: &str| DslValue::Object(vec![
        ("target".into(), DslValue::String("o0".into())),
        ("field".into(), DslValue::String("reporting_frequency".into())),
        ("value".into(), DslValue::String(frequency.into())),
    ]);
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(semio_plugin::ViewModel {
        window_id: Some("window-1".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "window-1".into(), window_kind_id: model_window::WINDOW_KIND_ID.into() }],
        active_utility_id: Some("select".into()),
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    let attempt = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "set-entity-field", Some(args("Daily")), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await;
    if attempt.is_ok() {
        let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
    assert_eq!(model_value(&app.snapshot().unwrap()), before);
    assert_eq!(format!("{:?}", app.history_snapshot().await.unwrap()), history);
    edit_in_window(&mut app, "select", "set-entity-field", vec![("target", DslValue::String("o0".into())), ("field", DslValue::String("reporting_frequency".into())), ("value", DslValue::String("Monthly".into()))]).await;
    assert_eq!(model_value(&app.snapshot().unwrap())["output_variables"], law["after"]);
    assert_eq!(transaction_rows(&mut app).await.len(), 1);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(model_value(&app.snapshot().unwrap()), before);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", meta.instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(model_value(&app.snapshot().unwrap())["output_variables"], law["after"]);
    close(app);
}
