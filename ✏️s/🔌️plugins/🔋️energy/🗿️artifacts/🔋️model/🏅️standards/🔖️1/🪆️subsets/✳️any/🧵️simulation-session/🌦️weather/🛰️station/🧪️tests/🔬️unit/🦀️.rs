use super::*;

#[test]
fn the_pack_of_a_weather_artifact_summarizes_like_its_text() {
    use pack::snapshot::ArtifactPack;
    let text = include_str!("../../../../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
    let pack = semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw(text).unwrap().encode_pack();
    assert_eq!(station_summary(&pack).as_ref(), crate::denver_summary());
    assert!(station_summary(b"not a pack").is_none());
}
