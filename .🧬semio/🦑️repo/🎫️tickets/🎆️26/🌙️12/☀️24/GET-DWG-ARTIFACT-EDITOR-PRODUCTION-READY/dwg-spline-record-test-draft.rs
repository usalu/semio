#[test]
fn spline_counts_respect_authenticated_main_stream() {
    use semio_s_artifact_stdio_dwg_read_records::standards::v_ac1024::subsets::any::io::import::records::entities::{decode_entity_body, DwgObjectLayout, DwgObjectRecordFrame};
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("spline-record-cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let mut frame = DwgObjectRecordFrame::open(DwgObjectLayout::R2010, &bytes, 33, 0).expect("independent CRC frame");
        frame.skip_extended_data().unwrap();
        let result = decode_entity_body(&mut frame, false);
        if case["truncated"].as_bool().unwrap() {
            assert!(result.unwrap_err().contains("spline counts exceed main stream"));
        } else {
            let (DwgEntityBody::Spline(spline), _) = result.unwrap().unwrap() else { panic!("spline body expected") };
            assert_eq!(spline.knots, [0.0, 1.0]);
            assert_eq!(spline.control_points, [0.0, 1.0, 0.0]);
            assert_eq!(spline.weights, if case["weighted"].as_bool().unwrap() { vec![1.0] } else { vec![] });
        }
    }
}
