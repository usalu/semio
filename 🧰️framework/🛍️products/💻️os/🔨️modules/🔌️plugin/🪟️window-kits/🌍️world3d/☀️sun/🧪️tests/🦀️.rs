//! 🌱️ A partly written sun keeps its authored defaults, exactly as serde reads it.
use super::WorldSunConfig;
use semio_framework_value::{DslValue, FromValue as _, NativeDecodeControl};

#[test]
fn a_partly_written_sun_keeps_its_authored_defaults() {
    for input in [json_sun(&[]), json_sun(&[("enabled", true.into())]), json_sun(&[("azimuth", 0.0.into()), ("color", "#000000".into())])] {
        let oracle = serde_json::from_value::<WorldSunConfig>(input.clone()).expect("serde container default");
        assert_eq!(WorldSunConfig::from_value(DslValue::from(&input)).expect("plain"), oracle);
        let mut admit = |_| true;
        assert_eq!(WorldSunConfig::from_value_controlled(&DslValue::from(&input), &mut NativeDecodeControl::new(1 << 16, &mut admit)).expect("controlled"), oracle);
    }
}

fn json_sun(entries: &[(&str, serde_json::Value)]) -> serde_json::Value {
    entries.iter().map(|(key, value)| ((*key).to_string(), value.clone())).collect::<serde_json::Map<_, _>>().into()
}
