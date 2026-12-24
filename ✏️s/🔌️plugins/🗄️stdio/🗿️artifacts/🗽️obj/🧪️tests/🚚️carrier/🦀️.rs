use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../../🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/🎨️material/🧪️tests/🧫️fixtures/🧪️pattern-sphere/🧊️.obj");

/// 🔮️ An independent count of the vertex and face rows.
fn rows(bytes: &[u8]) -> (Vec<Vec<f64>>, usize) {
    let text = std::str::from_utf8(bytes).unwrap();
    let vertices = text.lines().filter_map(|line| line.trim().strip_prefix("v ")).map(|line| line.split_whitespace().map(|word| word.parse().unwrap()).collect()).collect();
    (vertices, text.lines().filter(|line| line.trim().starts_with("f ")).count())
}

#[test]
fn a_real_obj_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::ObjCarrier>(DEMO, &[]);
    assert_eq!(rows(&written), rows(DEMO));
}

#[test]
fn a_face_naming_a_missing_vertex_is_refused() {
    use semio_s_artifact_stdio_contract::carrier::CarrierCodec;
    assert!(crate::ObjCarrier::decode(b"v 0 0 0\nf 1 2 3\n").is_err());
}
