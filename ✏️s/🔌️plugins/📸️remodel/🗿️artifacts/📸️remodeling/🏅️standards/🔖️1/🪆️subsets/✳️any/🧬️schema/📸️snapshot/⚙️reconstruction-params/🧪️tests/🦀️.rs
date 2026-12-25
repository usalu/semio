//! 🌱️ Partly written reconstruction parameters keep the authored defaults of every stage they leave out.
use super::*;
use semio_framework_value::{DslValue, FromValue, NativeDecodeControl, ToValue as _};

fn decode<T: FromValue + PartialEq + std::fmt::Debug>(entries: &[(&str, DslValue)]) -> T {
    let value = DslValue::Object(entries.iter().map(|(key, value)| ((*key).to_string(), value.clone())).collect());
    let mut admit = |_| true;
    let controlled = T::from_value_controlled(&value, &mut NativeDecodeControl::new(1 << 16, &mut admit)).expect("controlled");
    let plain = T::from_value(value).expect("plain");
    assert_eq!(plain, controlled);
    plain
}

#[test]
fn absent_parameters_are_the_authored_defaults() {
    assert_eq!(decode::<IngestParams>(&[]), IngestParams::default());
    assert_eq!(decode::<FeatureParams>(&[]), FeatureParams::default());
    assert_eq!(decode::<MatchParams>(&[]), MatchParams::default());
    assert_eq!(decode::<SfmParams>(&[]), SfmParams::default());
    assert_eq!(decode::<DenseParams>(&[]), DenseParams::default());
    assert_eq!(decode::<MeshParams>(&[]), MeshParams::default());
    assert_eq!(decode::<MotionParams>(&[]), MotionParams::default());
    assert_eq!(decode::<GeoParams>(&[]), GeoParams::default());
    assert_eq!(decode::<ReconstructionParams>(&[]), ReconstructionParams::default());
}

#[test]
fn one_written_parameter_leaves_the_others_authored() {
    let mesh = decode::<MeshParams>(&[("textureEnabled", false.to_value()), ("smoothingIterations", 0u32.to_value())]);
    assert_eq!(mesh, MeshParams { texture_enabled: false, smoothing_iterations: 0, ..MeshParams::default() });
    let sparse = decode::<SfmParams>(&[("minTrackLength", 4u32.to_value())]);
    assert_eq!(sparse, SfmParams { min_track_length: 4, ..SfmParams::default() });
}
