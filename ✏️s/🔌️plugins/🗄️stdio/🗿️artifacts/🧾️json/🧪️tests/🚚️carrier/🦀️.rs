use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/🧪️example/🔣️.json");

#[test]
fn a_real_json_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::JsonCarrier>(DEMO, &[0, 1, DEMO.len() / 2, DEMO.len() - 3]);
    let read = |bytes: &[u8]| serde_json::from_slice::<serde_json::Value>(bytes).unwrap();
    assert_eq!(read(&written), read(DEMO));
}

#[test]
fn hostile_nesting_is_refused() {
    use semio_s_artifact_stdio_contract::carrier::CarrierCodec;
    assert!(crate::JsonCarrier::decode("[".repeat(1_000_000).as_bytes()).is_err());
}
