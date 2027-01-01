//! 🌦️ Public EPW carrier import laws.

use semio_s_artifact_energy_model_import::epw;

const WEATHER: &[u8] = include_bytes!("../../../../../../../🧫️fixtures/🌦️weather.epw");
const ADDRESS: &str = "s.stdio.epw@energyplus/*:01890a5d-ac96-774b-bcce-b302099a8057";

#[test]
fn a_weather_file_binds_the_link_and_a_third_party_reader_agrees_on_it() {
    let import = epw::deserialize_bytes(WEATHER, ADDRESS, 39.74, -105.18).unwrap();
    let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(WEATHER);
    let records: Vec<csv::StringRecord> = reader.records().collect::<Result<_, _>>().unwrap();
    assert_eq!(import.city, records[0][1]);
    assert_eq!(import.records, records.len() - 8);
    assert_eq!(import.link.role, semio_s_artifact_energy_model_mut_model_weather::WEATHER_LINK_ROLE);
    assert!(import.warnings.is_empty());
}

#[test]
fn a_distant_station_is_reported_in_both_languages() {
    let import = epw::deserialize_bytes(WEATHER, ADDRESS, 47.4, 8.5).unwrap();
    assert_eq!(import.warnings.len(), 2);
    assert!(import.warnings.iter().all(|(en, de)| en.starts_with("The weather station") && de.contains("Wetterstation")));
}

#[test]
fn a_foreign_artifact_or_a_broken_file_is_refused() {
    assert_eq!(epw::weather_link("nonsense").unwrap_err().code, "energy.epw.address");
    assert!(epw::deserialize_bytes(b"LOCATION,x", ADDRESS, 0.0, 0.0).is_err());
}
