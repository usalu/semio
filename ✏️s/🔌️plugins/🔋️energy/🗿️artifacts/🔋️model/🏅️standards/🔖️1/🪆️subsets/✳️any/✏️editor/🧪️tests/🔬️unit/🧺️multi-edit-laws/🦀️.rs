/// 🧺️ Multi-edit laws: one edit reaches every selected row of the primary's family, as one undo step.

//#region 🧺️MultiEdit
fn multi_edit_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧮️reduce-and-helpers/🧪️tests/🧫️fixtures/🧺️multi-edit/🔣️.json")).expect("multi-edit fixture")
}

fn multi_edit_model(before: &serde_json::Value) -> crate::model::Model {
    let mut model = populated_model();
    model.zones = serde_json::from_value(before["zones"].clone()).expect("fixture zones");
    model.thermostats = serde_json::from_value(before["thermostats"].clone()).expect("fixture thermostats");
    for surface in &mut model.surfaces {
        surface.id = EntityId(serde_json::from_value(before["surfaceIds"][0].clone()).expect("fixture surface id"));
    }
    for id in 3..=5 {
        model.schedules.constants.push(crate::schedule::ConstantSchedule { id: ScheduleId(id), value: f64::from(id) });
    }
    model
}

fn selected_ids(value: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(value.clone()).expect("fixture selection")
}

fn multi_edit_command(command: &serde_json::Value) -> EnergyModelEditorCommand {
    let args = &command["args"];
    let number = |key: &str| u32::try_from(args[key].as_u64().expect("fixture id")).expect("fixture id range");
    let real = |key: &str| args[key].as_f64().expect("fixture number");
    let text = |key: &str| args[key].as_str().expect("fixture text").to_string();
    match command["action"].as_str().expect("fixture action") {
        "set-zone-property" => EnergyModelEditorCommand::SetZoneProperty { zone: number("zone"), property: text("property"), value: text("value") },
        "set-thermostat-setpoints" => EnergyModelEditorCommand::SetThermostatSetpoints { thermostat: number("thermostat"), zone: number("zone"), heating_schedule: number("heatingSchedule"), cooling_schedule: number("coolingSchedule"), heating_throttle_range_k: real("heatingThrottleRangeK"), cooling_throttle_range_k: real("coolingThrottleRangeK") },
        other => panic!("the fixture names an unknown action {other}"),
    }
}

/// ⚖️ LAW: the fixture's mutations, refusals and resulting rows — one emission per edit.
#[semio_framework_async_macros::async_test]
async fn a_selection_edit_emits_the_fixture_mutations_in_one_batch() {
    use protocol::ColdMutation as _;
    use protocol::Mutation as _;
    let fixture = multi_edit_fixture();
    let snapshot = snapshot_of(&multi_edit_model(&fixture["before"]));
    let history = HistoryView::empty();
    for case in fixture["cases"].as_array().expect("cases") {
        let (name, expected) = (case["name"].as_str().expect("case name"), &case["expected"]);
        let doc = ArtifactView::new(&snapshot, &history);
        let reduced = reduce_selected(&multi_edit_command(&case["command"]), &doc, None, &selected_ids(&case["selection"]));
        assert_eq!(reduced.is_err(), expected["refused"].as_bool().expect("refused"), "{name}");
        let mutations = reduced.map(|emit| emit.artifact_mutations).unwrap_or_default();
        let wanted: Vec<EnergyModelMutation> = expected["mutations"].as_array().expect("mutations").iter().map(|mutation| semio_framework_pack_json::from_json_str(&mutation.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture mutation")).collect();
        assert_eq!(mutations, wanted, "{name}");
        assert_eq!(u64::from(!mutations.is_empty()), expected["undoSteps"].as_u64().expect("undo steps"), "{name}");
        let mut next = snapshot.clone();
        for mutation in &mutations {
            next = protocol::apply_diff_cold(mutation.diff(&next).diff(), &next).expect("diff applies");
        }
        let after = plain_value(&plain_model(&next));
        for (collection, rows) in expected["after"].as_object().expect("after") {
            assert_eq!(&after[collection], rows, "{name}: {collection}");
        }
    }
}

/// ⚖️ LAW: the inspector heading says what an edit reaches, in every authored language.
#[semio_framework_async_macros::async_test]
async fn the_selection_heading_says_what_an_edit_reaches() {
    let fixture = multi_edit_fixture();
    let snapshot = snapshot_of(&multi_edit_model(&fixture["before"]));
    for case in fixture["headings"].as_array().expect("headings") {
        let selection = selected_ids(&case["selection"]);
        for (language, locale) in [("en", semio_ui_locale::Locale::En), ("de", semio_ui_locale::Locale::De)] {
            let heading = crate::editor_interaction::multi_selection::heading(&snapshot.model.read(), &selection, locale);
            assert_eq!(heading.as_deref(), case["expected"][language].as_str(), "{selection:?} {language}");
        }
    }
}

async fn multi_edit_dispatch(app: &mut EnergyEditorApp, verb: &str, args: Option<semio_plugin::DslValue>) {
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, args, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{verb} did not settle: {fault:?}"));
}

fn multipliers(app: &EnergyEditorApp) -> Vec<u32> {
    plain_model(&app.snapshot().expect("projection")).zones.iter().map(|zone| zone.multiplier).collect()
}

/// ⚖️ LAW: through the real action route the selection edit is one history row, and one undo restores every row.
#[semio_framework_async_macros::async_test]
async fn a_dispatched_selection_edit_is_one_history_row_and_one_undo() {
    use semio_plugin::DslValue;
    let object = |entries: Vec<(&str, DslValue)>| Some(DslValue::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect()));
    let text = |value: &str| DslValue::String(value.to_string());
    let mut app = dispatchable_app().await;
    for name in ["North", "South"] {
        multi_edit_dispatch(&mut app, CREATE_ZONE_ACTION_ID, object(vec![("name", text(name)), ("volumeM3", DslValue::float(50.0))])).await;
    }
    let zones: Vec<u32> = plain_model(&app.snapshot().expect("projection")).zones.iter().map(|zone| zone.id.0).collect();
    let targets = serde_json::Value::Array(zones.iter().map(|id| serde_json::json!({ "granularity": "zone", "id": id.to_string() })).collect()).to_string();
    multi_edit_dispatch(&mut app, "interactionSelect", object(vec![("domainId", text(ENERGY_MODEL_INTERACTION_DOMAIN)), ("merge", text("replace")), ("method", text("pick")), ("targets", text(&targets))])).await;
    let rows = transaction_rows(&mut app).await.len();
    multi_edit_dispatch(&mut app, SET_ZONE_PROPERTY_ACTION_ID, object(vec![("zone", DslValue::uint(u64::from(zones[0]))), ("property", text("multiplier")), ("value", text("3"))])).await;
    assert_eq!(multipliers(&app), vec![3, 3]);
    assert_eq!(transaction_rows(&mut app).await.len(), rows + 1, "one edit, one row");
    multi_edit_dispatch(&mut app, "undo", None).await;
    assert_eq!(multipliers(&app), vec![1, 1], "one undo restores both");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}
//#endregion 🧺️MultiEdit
