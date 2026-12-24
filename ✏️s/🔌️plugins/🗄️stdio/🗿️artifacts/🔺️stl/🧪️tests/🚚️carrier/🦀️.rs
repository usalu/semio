use semio_s_artifact_stdio_contract::carrier::{laws, CarrierCodec};

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️ascii/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🧊️.stl");

/// 🔮️ An independent reading of the vertex rows of an ASCII file.
fn vertices(text: &[u8]) -> Vec<[f64; 3]> {
    let words: Vec<&str> = std::str::from_utf8(text).unwrap().split_ascii_whitespace().collect();
    words.windows(4).filter(|window| window[0] == "vertex").map(|window| [window[1].parse().unwrap(), window[2].parse().unwrap(), window[3].parse().unwrap()]).collect()
}

#[test]
fn a_real_ascii_stl_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::StlTextCarrier>(DEMO, &[0, 5, DEMO.len() / 2, DEMO.len() - 20]);
    assert_eq!(vertices(&written), vertices(DEMO));
}

#[test]
fn a_binary_stl_file_travels_through_both_carrier_edges() {
    let snapshot = crate::StlTextCarrier::decode(DEMO).unwrap().value;
    let binary = crate::StlBinaryCarrier::encode(&snapshot).unwrap().value;
    let written = laws::round_trip::<crate::StlBinaryCarrier>(&binary, &[0, 40, 84, binary.len() - 1]);
    assert_eq!(written, binary);
    let hostile = [&[0u8; 80][..], &u32::MAX.to_le_bytes()].concat();
    assert!(crate::StlBinaryCarrier::decode(&hostile).is_err());
}
