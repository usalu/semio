use super::*;
use crate::editor_commands::{OPEN_WEATHER_FILE_ACTION_ID, READ_WEATHER_STATION_ACTION_ID};

const FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🌦️bind-epw/🔣️.json");

fn text(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |root| serde_json::to_string(root).expect("item projects"))
}

#[test]
fn the_import_entry_asks_the_shell_to_bind_the_picked_file() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let expected = &fixture["importTreeItem"];
    let action = import_weather_action();
    assert_eq!(action.id.as_str(), expected["action"].as_str().unwrap());
    let declared: Vec<&str> = action.args.iter().map(|argument| argument.id.as_str()).collect();
    assert_eq!(declared, expected["args"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>());
    for locale in [Locale::En, Locale::De] {
        let item = text(import_tree_item(locale).unwrap());
        assert!(item.contains(expected["action"].as_str().unwrap()));
        for (key, value) in expected["args"].as_object().unwrap() {
            assert!(item.contains(key.as_str()) && item.contains(value.as_str().unwrap()), "{key} is missing from {item}");
        }
    }
}

fn linked() -> store::ArtifactLink {
    let mut link = EnergyWeatherSource::DenverTmy3.link().unwrap();
    link.target.artifact_id = "doc-01J9ZQ".into();
    link
}

fn view() -> semio_plugin::ViewModel {
    let mut view = semio_plugin::ViewModel::default();
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "w-run".into(), window_kind_id: super::super::WINDOW_KIND_ID.into() }];
    view
}

fn stored(station: &Station) -> EnergySimulationWindowTransient {
    EnergySimulationWindowTransient { station: semio_framework_pack_json::to_json_string(station), ..Default::default() }
}

fn lines(weather: Option<&store::ArtifactLink>, station: Option<&Station>, locale: Locale) -> String {
    station_controls(weather, station, false, locale).unwrap().into_iter().map(text).collect()
}

#[test]
fn a_stored_summary_reads_back_as_the_summary_it_was() {
    let summary = crate::session::denver_summary().unwrap();
    let link = linked();
    let owned = summary.clone();
    let location = owned.location.as_ptr();
    let identity = semio_framework_pack_json::to_json_string(&link);
    let identity_storage = identity.as_ptr();
    let ready = Station::ready(identity, owned);
    assert_eq!(ready.link.as_ptr(), identity_storage);
    assert_eq!(ready.summary.as_ref().unwrap().location.as_ptr(), location);
    let station = Station::of(&stored(&ready), Some(&link)).unwrap();
    assert_eq!(station.weather_summary().as_ref(), Some(summary));
    let mut other = link.clone();
    other.target.artifact_id = "another".into();
    assert!(Station::of(&stored(&station), Some(&other)).is_none(), "a station of another artifact is not shown");
    assert!(Station::of(&EnergySimulationWindowTransient::default(), Some(&link)).is_none());
}

#[test]
fn binding_a_linked_artifact_starts_one_read_for_each_simulation_window() {
    let mut emit = reading_emit::<(), ()>(&linked(), Some(&view()), None).unwrap();
    assert_eq!(emit.ephemeral_writes.iter().map(|write| write.window_id().to_string()).collect::<Vec<_>>(), ["w-run"]);
    assert_eq!(emit.tasks.len(), 1);
    emit.tasks.pop().unwrap().dispose_cold();
    assert!(reading_emit::<(), ()>(&linked(), None, None).unwrap().tasks.is_empty());
    assert!(reading_emit::<(), ()>(&EnergyWeatherSource::DenverTmy3.link().unwrap(), Some(&view()), None).unwrap().tasks.is_empty());
}

#[test]
fn the_station_entries_follow_the_read() {
    let link = linked();
    let address = semio_framework_pack_json::to_json_string(&link);
    assert!(station_controls(None, None, false, Locale::En).unwrap().is_empty());
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let ready = Station::ready(address.clone(), crate::session::denver_summary().unwrap().clone());
    for (locale, tag) in [(Locale::En, "en"), (Locale::De, "de")] {
        let controls = lines(Some(&link), Some(&ready), locale);
        for label in fixture["stationControls"][tag].as_array().unwrap() {
            assert!(controls.contains(label.as_str().unwrap()), "{controls}");
        }
        assert!(controls.contains(OPEN_WEATHER_FILE_ACTION_ID) && controls.contains(READ_WEATHER_STATION_ACTION_ID));
    }
    let unknown = lines(Some(&link), None, Locale::En);
    assert!(unknown.contains(OPEN_WEATHER_FILE_ACTION_ID) && unknown.contains(READ_WEATHER_STATION_ACTION_ID));
    assert!(lines(Some(&link), Some(&Station::reading(&address)), Locale::De).contains("Station wird gelesen"));
    for (locale, message, button) in [(Locale::En, "The weather file is not open.", "Open weather file"), (Locale::De, "Die Wetterdatei ist nicht geöffnet.", "Wetterdatei öffnen")] {
        let station = Station::refused(&address, "artifact.link.resolve");
        assert!(station.blocks_run());
        let closed = lines(Some(&link), Some(&station), locale);
        assert!(closed.contains(message) && closed.contains(button) && closed.contains(OPEN_WEATHER_FILE_ACTION_ID), "{closed}");
    }
    let native = lines(Some(&link), Some(&Station::refused(&address, "not-wired")), Locale::En);
    assert!(native.contains("not available in the desktop app yet") && !native.contains(OPEN_WEATHER_FILE_ACTION_ID));
    assert!(lines(Some(&link), Some(&Station::answered(address.clone(), b"junk")), Locale::De).contains("kein lesbares Wetter"));
}

#[test]
fn opening_asks_the_shell_to_open_the_linked_artifact_and_read_it_afterwards() {
    let emit = open_emit::<(), ()>(&linked());
    let [semio_framework::kernel::Effect::ReplayShellCommand { action_id, args: Some(args) }] = emit.effects.as_slice() else { panic!("one shell command") };
    assert_eq!(action_id, "os.open-artifact");
    assert_eq!(args.get("documentId").and_then(semio_framework_value::DslValue::as_str), Some("doc-01J9ZQ"));
    assert_eq!(args.get("thenAction").and_then(semio_framework_value::DslValue::as_str), Some(READ_WEATHER_STATION_ACTION_ID));
    assert!(open_emit::<(), ()>(&EnergyWeatherSource::DenverTmy3.link().unwrap()).effects.is_empty());
}

#[test]
fn station_identity_includes_the_authored_pin_and_role() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let original = linked();
    let station = Station::ready(semio_framework_pack_json::to_json_string(&original), crate::session::denver_summary().unwrap().clone());
    for case in fixture["stationIdentity"].as_array().unwrap() {
        let mut current = original.clone();
        match case["change"].as_str().unwrap() {
            "none" => {},
            "artifact" => current.target.artifact_id = "other".into(),
            "checkpoint" => current.pin = store::LinkPin::Checkpoint { id: "checkpoint-42".into() },
            "role" => current.role = "other".into(),
            _ => panic!("unknown case"),
        }
        let matches = case["matches"].as_bool().unwrap();
        assert_eq!(Station::of(&stored(&station), Some(&current)).is_some(), matches, "{}", case["change"]);
        assert_eq!(!current_station_writes("w-run", &semio_framework_pack_json::to_json_string(&station), Some(&current), None).is_empty(), matches, "{}", case["change"]);
    }
}

#[test]
fn captured_summary_transfers_location_without_a_monthly_allocation() {
    let source = crate::session::denver_summary().unwrap().clone();
    let location = source.location.as_ptr();
    let monthly = source.monthly_mean_dry_bulb_c;
    let summary = StationSummary::from(source);
    assert_eq!(summary.location.as_ptr(), location);
    assert_eq!(summary.monthly_mean_dry_bulb_c, monthly);
    assert_eq!(summary.weather_summary().monthly_mean_dry_bulb_c, monthly);
}
