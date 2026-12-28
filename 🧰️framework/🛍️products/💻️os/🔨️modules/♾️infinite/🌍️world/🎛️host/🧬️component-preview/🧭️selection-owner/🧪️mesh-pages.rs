use super::build_page;
use serde_json::Value;

#[test]
fn exact_preview_page_ranges_match_language_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("mesh-preview-pages.json")).unwrap();
    let capacity = fixture["capacity"].as_u64().unwrap() as usize;
    let stride = fixture["stride"].as_u64().unwrap() as usize;
    let translation: [f32; 3] = serde_json::from_value(fixture["translation"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let count = case["count"].as_u64().unwrap() as usize;
        let expected = case["pages"].as_array().unwrap();
        for (page_index, length) in expected.iter().enumerate() {
            let (page, final_page) = build_page(count, page_index as u64, |index| {
                Some(semio_ui_prepared::PreparedMeshPreviewPatch { vertex: (index * stride) as u32, position: [index as f32 + translation[0], translation[1], translation[2]], normal: [0.0, 0.0, 1.0] })
            }).unwrap();
            assert_eq!(page.as_slice().len(), length.as_u64().unwrap() as usize);
            assert_eq!(final_page, page_index + 1 == expected.len());
            for (offset, row) in page.as_slice().iter().enumerate() {
                let index = page_index * capacity + offset;
                assert_eq!(row.vertex, (index * stride) as u32);
                assert_eq!(row.position, [index as f32 + translation[0], translation[1], translation[2]]);
            }
        }
        assert!(build_page(count, expected.len() as u64, |_| None).is_none());
    }
    assert!(build_page(1, u64::MAX, |_| None).is_none());
    assert!(build_page(2, 0, |_| Some(semio_ui_prepared::PreparedMeshPreviewPatch::default())).is_none());
}

#[test]
fn preview_status_reports_localized_bounded_progress() {
    use super::super::PreviewProgress;
    let fixture: Value = serde_json::from_str(include_str!("mesh-preview-pages.json")).unwrap();
    for row in fixture["progress"].as_array().unwrap() {
        let counts = (row["completed"].as_u64().unwrap(), row["total"].as_u64().unwrap());
        let progress = match row["phase"].as_str().unwrap() {
            "geometry" => PreviewProgress::Geometry(counts),
            "upload" => PreviewProgress::Upload(counts),
            _ => panic!("unknown preview progress phase"),
        };
        let (label, fraction) = progress.presentation(row["language"].as_str().unwrap());
        assert_eq!(label, row["label"].as_str().unwrap());
        assert_eq!(fraction, row["fraction"].as_f64().unwrap() as f32);
    }
}
