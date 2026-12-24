use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️r12/🪆️subsets/📰️header/📚️examples/🎬️demo/🖼️assets/🧪️example/🖊️.dxf");

/// 🔮️ An independent reading of the group code and value pairs of the entity section.
fn entities(bytes: &[u8]) -> Vec<(i32, String)> {
    let lines: Vec<&str> = std::str::from_utf8(bytes).unwrap().lines().map(str::trim).collect();
    lines.chunks_exact(2).map(|pair| (pair[0].parse().unwrap(), pair[1].to_owned())).skip_while(|(_, value)| value != "ENTITIES").skip(1).take_while(|(_, value)| value != "ENDSEC").filter(|(code, _)| *code == 0).collect()
}

#[test]
fn a_real_dxf_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::DxfCarrier>(DEMO, &[0, 6, DEMO.len() / 2, DEMO.len() - 5]);
    assert_eq!(entities(&written), entities(DEMO));
}
