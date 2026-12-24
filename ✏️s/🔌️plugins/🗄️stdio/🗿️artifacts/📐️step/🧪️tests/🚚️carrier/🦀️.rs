use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️ap214/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/📐️.step");

/// 🔮️ An independent count of the instance rows.
fn instances(bytes: &[u8]) -> usize {
    std::str::from_utf8(bytes).unwrap().split(';').filter(|statement| statement.trim_start().starts_with('#')).count()
}

#[test]
fn a_real_step_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::StepCarrier>(DEMO, &[0, 13, DEMO.len() / 2, DEMO.len() - 5]);
    assert_eq!(instances(&written), instances(DEMO));
}

#[test]
fn hostile_nesting_is_refused() {
    use semio_s_artifact_stdio_contract::carrier::CarrierCodec;
    assert!(crate::StepCarrier::decode(format!("ISO-10303-21;DATA;#1=A({}", "(".repeat(1_000_000)).as_bytes()).is_err());
}
