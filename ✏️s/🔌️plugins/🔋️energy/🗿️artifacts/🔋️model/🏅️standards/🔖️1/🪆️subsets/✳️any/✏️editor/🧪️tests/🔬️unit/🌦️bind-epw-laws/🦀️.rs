/// 🌦️ The command the shell answers an EPW import with binds the artifact in one undo step or refuses.
mod bind_epw_laws {
    use super::*;

    const FIXTURE: &str = include_str!("../../../🎭️modes/✏️edit/🪟️windows/⚡️simulation/🧪️tests/🧫️fixtures/🌦️bind-epw/🔣️.json");

    #[test]
    fn the_answered_address_binds_the_weather_link_in_one_undo_step() {
        use protocol::SemanticMutation as _;
        let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
        let snapshot = snapshot_of(&inspector_model());
        for case in fixture["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let value = case["command"]["args"]["value"].as_str().unwrap();
            let command = EnergyModelEditorCommand::SelectWeatherFile { value: value.into() };
            let history = HistoryView::empty();
            let reduced = reduce(&command, &ArtifactView::new(&snapshot, &history), None);
            let linked = semio_s_artifact_energy_model_import::epw::weather_link(value);
            let Some(expected) = case["expected"]["refusal"].as_str() else {
                let link = linked.expect(name);
                let want = &case["expected"]["link"];
                assert_eq!(link.target.artifact_id, want["target"]["artifactId"].as_str().unwrap(), "{name}");
                assert_eq!(link.target.dialect.artifact_kind, want["target"]["dialect"]["artifactKind"].as_str().unwrap(), "{name}");
                assert_eq!(link.target.dialect.standard, want["target"]["dialect"]["standard"].as_str().unwrap(), "{name}");
                assert_eq!(link.target.dialect.subset, want["target"]["dialect"]["subset"].as_str().unwrap(), "{name}");
                assert_eq!(link.pin, store::LinkPin::Head, "{name}");
                assert_eq!(link.role, want["role"].as_str().unwrap(), "{name}");
                let kinds: Vec<String> = reduced.expect(name).artifact_mutations.iter().map(|mutation| mutation.semantics().kind.to_string()).collect();
                assert_eq!(kinds, ["bind-weather-file"], "{name}");
                continue;
            };
            assert_eq!(linked.expect_err(name).code, expected, "{name}");
            assert_eq!(reduced.err().expect(name).code.0.as_str(), "energy.weather.link", "{name}");
        }
    }

    #[test]
    fn changing_the_weather_clears_the_personal_capture_in_one_undoable_event() {
        use protocol::SemanticMutation as _;
        use semio_framework_value::ToValue;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("portable-selection.json")).unwrap();
        let mut link = semio_s_artifact_energy_model_import::epw::weather_link(fixture["address"].as_str().unwrap()).unwrap();
        link.pin = store::LinkPin::Checkpoint { id: "original-weather".into() };
        let capture = crate::snapshot::portable_weather::PortableWeather {
            link: link.clone(),
            source: semio_framework_value::paged::PagedUtf8::try_from_str("Private source").unwrap(),
        };
        let snapshot = EnergyModelSnapshot::from_document(semio_framework_value::DslValue::object([
            ("schema".into(), semio_framework_value::DslValue::String(crate::ENERGY_MODEL_DOCUMENT_SCHEMA.into())),
            ("model".into(), inspector_model().to_value()),
            ("referencedModel".into(), semio_framework_value::DslValue::Null),
            ("weatherLink".into(), link.to_value()),
            ("portableWeather".into(), capture.to_value()),
        ])).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let value = case["value"].as_str().map(|value| {
                let key = if value == "same" { "address" } else { value };
                fixture[key].as_str().unwrap().to_string()
            });
            let command = value.clone().map_or(EnergyModelEditorCommand::ClearWeatherFile, |value| EnergyModelEditorCommand::SelectWeatherFile { value });
            let history = HistoryView::empty();
            let emit = reduce(&command, &ArtifactView::new(&snapshot, &history), None).unwrap();
            if case["keepsCapture"].as_bool().unwrap() {
                assert!(emit.artifact_mutations.is_empty());
                assert_eq!(snapshot.selected_portable_weather(), Some(&capture));
            } else {
                let [mutation] = emit.artifact_mutations.as_slice() else { panic!("capture removal must be a single edit"); };
                assert_eq!(mutation.semantics().kind, case["event"].as_str().unwrap());
                let EnergyModelMutation::SetPortableWeather(payload) = mutation else { panic!("weather link and capture must change together"); };
                assert!(payload.portable_weather.is_none());
                let wanted = value.map(|value| semio_s_artifact_energy_model_import::epw::weather_link(&value).unwrap());
                assert_eq!(payload.weather_link, wanted);
            }
        }
    }
}
