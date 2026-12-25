//! 🧪️ Reading, the one-edit operations, the size guard and the wording of a person's own weather file.

use super::*;

const FIXTURE: &str = include_str!("../../../../../../../../../../../../../../🧩️extensions/🌦️epw/📎️embedded/🧪️tests/🧫️fixtures/🔣️.json");

fn file(case: &str) -> String {
    serde_json::from_str::<serde_json::Value>(FIXTURE).unwrap()["cases"][case]["file"].as_str().unwrap().to_string()
}

fn read(snapshot: &EnergyModelSnapshot, case: &str) -> (Result<Option<Vec<EnergyModelMutation>>, MediaError>, Option<NaturalFileNotice>) {
    let args = semio_framework::dsl_value!({ "fileName": "own.epw", "historyBytes": "0" });
    let mut stream = stream(snapshot, Some(&args));
    let result = stream.push(file(case).as_bytes()).and_then(|()| stream.finish());
    (result, stream.take_notice())
}

#[test]
fn a_good_file_is_the_source_and_every_column() {
    let (result, notice) = read(&EnergyModelSnapshot::empty().unwrap(), "one-day");
    assert_eq!(result.unwrap().unwrap().len(), 1 + COLUMNS.len());
    assert_eq!(notice.unwrap().code, IMPORTED_NOTICE);
}

#[test]
fn a_refused_file_yields_no_operation_and_is_told_in_both_languages() {
    let (result, notice) = read(&EnergyModelSnapshot::empty().unwrap(), "missing-dry-bulb");
    assert!(result.is_err());
    let notice = notice.unwrap();
    assert_eq!(notice.code, "energy.weather.missing-value");
    assert_ne!(notice.params[0].1, notice.params[1].1);
}

#[test]
fn the_document_limit_counts_the_history_and_the_first_content() {
    let edit = 80 * 1024;
    assert!(fits(MAXIMUM_DOCUMENT_BYTES - 2 * edit, edit, false));
    assert!(!fits(MAXIMUM_DOCUMENT_BYTES - 2 * edit + 1, edit, false));
    assert!(fits(MAXIMUM_DOCUMENT_BYTES - edit, edit, true));
    assert!(!fits(MAXIMUM_DOCUMENT_BYTES - edit + 1, edit, true));
    assert_ne!(Refusal::NoRoom.en(), Refusal::NoRoom.de());
}

#[test]
fn the_window_states_station_period_coordinates_temperatures_and_file() {
    let weather = imported(&semio_s_plugin_energy_epw::embedded::read("own.epw", file("one-day").as_bytes()).unwrap());
    for locale in [Locale::En, Locale::De] {
        let lines = headline_lines(&weather, locale).unwrap();
        assert_eq!(lines.len(), 5);
        assert!(lines[0].contains(&weather.source.city) && lines[1].contains("24") && lines[2].contains(&weather.source.latitude) && lines[4].contains("own.epw"), "{lines:?}");
        assert!(export_note("own.epw", locale).contains("own.epw"));
    }
    assert_ne!(undo_label(Locale::En), undo_label(Locale::De));
}
