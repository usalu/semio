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

//#endregion 🧺️MultiEdit
