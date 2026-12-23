use semio_framework_test_fixtures::{fixture_path, fixture_text};

#[test]
fn snapping_matches_shared_cases() {
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🧲️snapping/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let boxes: Vec<[f64; 4]> = serde_json::from_value(row["boxes"].clone()).unwrap();
        let points: Vec<[f64; 2]> = serde_json::from_value(row["points"].clone()).unwrap();
        let anchors: [Vec<f64>; 2] = serde_json::from_value(row["anchors"].clone()).unwrap();
        let moving: Option<[f64; 4]> = serde_json::from_value(row["moving"].clone()).unwrap();
        let mut chunked = super::SnapIndex::default();
        boxes.iter().for_each(|next| chunked.extend(&[*next], &[]));
        points.iter().for_each(|next| chunked.extend(&[], &[*next]));
        let mut appended = super::SnapIndex::default();
        boxes.iter().for_each(|next| appended.append(&super::SnapIndex::new(&[*next], &[])));
        appended.append(&super::SnapIndex::new(&[], &points));
        for index in [super::SnapIndex::new(&boxes, &points), chunked, appended] {
            let snap = index.snap_moving([&anchors[0], &anchors[1]], moving, row["grid"].as_f64(), row["tolerance"].as_f64().unwrap(), row["zoom"].as_f64().unwrap());
            assert_eq!(snap.delta, serde_json::from_value::<[f64; 2]>(row["delta"].clone()).unwrap(), "{}", row["name"]);
            assert_eq!(snap.guides, serde_json::from_value::<Vec<[f64; 4]>>(row["guides"].clone()).unwrap(), "{}", row["name"]);
        }
    }
}

/// 🏁️ The release benchmark of snapping over one run per layer, as the scene job indexes them: index build, the first
/// snapped event of a gesture (taking over every run) and a later event. Run the ignored tests of this crate with
/// `--release --nocapture`.
#[test]
#[ignore = "release benchmark"]
fn snapping_cost_for_1000_10000_and_50000_layers() {
    for layers in [1_000_usize, 10_000, 50_000] {
        let boxes: Vec<[f64; 4]> = (0..layers).map(|at| [(at % 250) as f64 * 40.0, (at / 250) as f64 * 40.0, 24.0, 24.0]).collect();
        let start = std::time::Instant::now();
        let runs: Vec<super::SnapIndex> = boxes.iter().map(|&[x, y, width, height]| super::SnapIndex::new(&[[x, y, width, height]], &[[x, y], [x + width, y], [x + width, y + height], [x, y + height]])).collect();
        let build = start.elapsed();
        let event = |index: &super::SnapIndex, step: usize| {
            let [x, y] = [403.0 + step as f64 * 0.7, 83.0 + step as f64 * 0.3];
            index.snap_moving([&[x, x + 12.0, x + 24.0], &[y, y + 12.0, y + 24.0]], Some([x, y, 24.0, 24.0]), None, super::SNAP_TOLERANCE_PX, 1.0)
        };
        let start = std::time::Instant::now();
        let mut index = super::SnapIndex::default();
        runs.iter().for_each(|run| index.append(run));
        let first_snap = event(&index, 0);
        let first = start.elapsed();
        let mut samples: Vec<std::time::Duration> = (1..=99).map(|step| {
            let start = std::time::Instant::now();
            std::hint::black_box(event(&index, step));
            start.elapsed()
        }).collect();
        samples.sort();
        assert_eq!(first_snap.delta, [-3.0, -3.0]);
        println!("bench snapping {layers} layers: index {build:?}, first event {first:?}, later median {:?} max {:?}", samples[samples.len() / 2], samples[samples.len() - 1]);
    }
}
