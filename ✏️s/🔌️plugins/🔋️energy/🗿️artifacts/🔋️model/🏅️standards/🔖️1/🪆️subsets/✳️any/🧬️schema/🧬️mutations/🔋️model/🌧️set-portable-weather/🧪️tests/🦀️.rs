//! 🧪️ The native authored payload owns its exact paged source and complete inverse identities.
use super::*;
use semio_framework_value::ToValue;
#[path = "../../../../📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs"] mod helpers;

#[test]
fn native_payload_receive_and_inverse_retain_both_authorities() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../📸️snapshot/🌧️portable-weather/🧪️.json")).unwrap();
    let mut previous = law["link"].clone();
    previous["pin"]["id"] = "older".into();
    let input = serde_json::json!({"weatherLink": law["link"], "portableWeather": {"link": law["link"], "source": law["source"]}});
    let authored = helpers::receive::<SetPortableWeather>(&input);
    assert!(authored.valid());
    let record = authored.__dsl_to_record();
    let decoded = SetPortableWeather::__dsl_from_record(&record).unwrap();
    assert_eq!(decoded, authored);
    let mut base = EnergyModelSnapshot::default();
    base.weather_link = Some(helpers::receive(&previous));
    base.portable_weather = Some(helpers::receive(&serde_json::json!({"link": law["link"], "source": "retained source\n"})));
    let undo = authored.reference_inverse(&base).unwrap();
    assert_eq!(undo.weather_link, base.weather_link);
    assert_eq!(undo.portable_weather, base.portable_weather);
    let delta = ReferenceEnergyModelDiff::portable_weather(authored.weather_link.clone(), authored.portable_weather.clone());
    let next = protocol::apply_diff_cold(&delta, &base).unwrap();
    assert_eq!(next.weather_link, authored.weather_link);
    assert_eq!(next.portable_weather, authored.portable_weather);
    let restored = protocol::apply_diff_cold(&ReferenceEnergyModelDiff::portable_weather(undo.weather_link.clone(), undo.portable_weather.clone()), &next).unwrap();
    assert_eq!(restored, base);
    assert_eq!(authored.to_value()["portableWeather"]["source"].as_str(), law["source"].as_str());
    let mut invalid = helpers::receive::<SetPortableWeather>(&input);
    invalid.portable_weather.as_mut().unwrap().link.pin = protocol::LinkPin::Head;
    assert!(!invalid.valid());
    assert!(invalid.reference_inverse(&base).is_none());
    helpers::drain(invalid);
    helpers::drain(decoded);helpers::drain(restored);helpers::drain(next);helpers::drain(delta);helpers::drain(undo);helpers::drain(base);helpers::drain(authored);
}
