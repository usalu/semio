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
}
