//! 🧪️ The native weather payload receives the exact link and paged source.
use super::*;
#[path="../../../../📸️snapshot/🧳️state/🧪️tests/🧰️helpers/🦀️.rs"]mod helpers;

#[derive(semio_framework_value::NativeReceive,semio_framework_value::RetireOwned)]
#[value(rename_all="camelCase")]
struct Payload { weather_link: Link, portable_weather: Capture }
struct Path;
impl PortableWeatherPath<Payload> for Path {
    const FIELD_WORK: u64 = 1;
    fn link(p: RetainedCloneRef<'_,Payload>) -> RetainedCloneRef<'_,Link> { p.project(0, |p| &p.weather_link) }
    fn capture(p: RetainedCloneRef<'_,Payload>) -> RetainedCloneRef<'_,Capture> { p.project(1, |p| &p.portable_weather) }
}

#[test]
fn native_payload_receiving_preserves_the_pinned_utf8_source() {
    fn assert_preparation<C: RowFieldPreparation<Input=Payload, Inverse=(Link,Capture)>>() {}
    assert_preparation::<PortableWeatherPreparation<Path,Payload>>();
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../📸️snapshot/🌧️portable-weather/🧪️.json")).unwrap();
    let text = law["source"].as_str().unwrap().repeat(160);
    let value = serde_json::json!({"weatherLink": law["link"], "portableWeather": {"link": law["link"], "source": text}});
    let payload = helpers::receive::<Payload>(&value);
    let capture = payload.portable_weather.as_ref().unwrap();
    assert!(capture.selected_by(payload.weather_link.as_ref()));
    assert!(capture.source.bytes().eq(text.bytes()));
    helpers::drain(payload);
}
