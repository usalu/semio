//! 🧪️ Matrices against the published table, colours and pixel jobs against the shared cases.
use super::*;

#[test]
fn colour_vision_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let kind = |value: &serde_json::Value| [Deficiency::Protan, Deficiency::Deutan, Deficiency::Tritan, Deficiency::Achroma].into_iter().find(|kind| format!("{kind:?}").eq_ignore_ascii_case(value.as_str().unwrap())).unwrap();
    let bytes = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|entry| entry.as_u64().unwrap() as u8).collect::<Vec<u8>>();
    for row in fixture["matrices"].as_array().unwrap() {
        let matrix = vision_matrix(kind(&row["deficiency"]), 1.0);
        for line in 0..3 {
            for column in 0..3 {
                assert_eq!(matrix[line][column], number(&row["matrix"][line][column]), "{row}");
            }
        }
        assert_eq!(vision_matrix(kind(&row["deficiency"]), 0.0), IDENTITY);
        assert_eq!(fe_color_matrix(&matrix)[5..8], matrix[1]);
    }
    for row in fixture["seen"].as_array().unwrap() {
        let rgb: [f64; 3] = std::array::from_fn(|index| number(&row["rgb"][index]) / 255.0);
        let seen = simulate_colour(kind(&row["deficiency"]), number(&row["severity"]), rgb).map(|value| (value * 255.0).round() as u8);
        assert_eq!(seen.to_vec(), bytes(&row["seen"]), "{row}");
    }
    for row in fixture["jobs"].as_array().unwrap() {
        let pixels = bytes(&row["pixels"]);
        let total = pixels.len() / 4;
        let mut job = VisionJob::new(pixels, kind(&row["deficiency"]), number(&row["severity"])).unwrap();
        assert_eq!(job.advance(3), Ok(VisionProgress { completed: 3, total, done: false }));
        assert_eq!(job.advance(1000), Ok(VisionProgress { completed: total, total, done: true }));
        assert_eq!(job.finish(), Ok(bytes(&row["seen"])));
    }
    assert_eq!(VisionJob::new(vec![0; 3], Deficiency::Protan, 1.0).err(), Some(VisionRefusal::Shape));
    let mut cancelled = VisionJob::new(vec![1, 2, 3, 4], Deficiency::Protan, 1.0).unwrap();
    cancelled.cancel();
    assert_eq!(cancelled.advance(1), Err(VisionRefusal::Cancelled));
    assert_eq!(cancelled.finish(), Err(VisionRefusal::Cancelled));
}
