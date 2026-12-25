//! 🧪️ A mixed selection is sorted onto its frames by name.

use super::*;

#[test]
fn companions_and_poses_find_their_frames_by_name() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../🧫️fixtures/🔣️sorting.json")).expect("fixture");
    let names = |key: &str| fixture[key].as_array().expect("list").iter().map(|name| name.as_str().expect("name").to_string()).collect::<Vec<_>>();
    let frames: Vec<FramePrior> = names("frames").into_iter().map(|file_name| FramePrior { asset_id: format!("asset-{file_name}"), file_name, ..FramePrior::default() }).collect();
    let companions: Vec<StoredCompanion> = names("companions").into_iter().map(|file_name| StoredCompanion { asset_id: format!("stored-{file_name}"), file_name, width: 4, height: 3, metres_per_unit: 0.001 }).collect();
    let poses: Vec<ImportedPose> = names("poses").into_iter().map(|name| ImportedPose { name, position: [1.0, 2.0, 3.0], rotation_wxyz: [1.0, 0.0, 0.0, 0.0], camera: None, position_sigma_m: None, rotation_sigma_deg: None, depth_path: None, mask_path: None }).collect();
    let plan = plan_captures(&frames, &companions, &poses);
    let expected = &fixture["expected"];
    let count = |key: &str| expected[key].as_u64().expect("count") as usize;
    assert_eq!((plan.summary.posed, plan.summary.depth, plan.summary.confidence, plan.summary.masks), (count("posed"), count("depth"), count("confidence"), count("masks")));
    assert_eq!(plan.summary.unmatched, expected["unmatched"].as_array().expect("unmatched").iter().map(|name| name.as_str().expect("name").to_string()).collect::<Vec<_>>());
    for frame in &frames {
        let after = plan.changed.iter().find(|changed| changed.asset_id == frame.asset_id).unwrap_or(frame);
        let row = &expected["frames"][&frame.file_name];
        assert_eq!((after.pose.is_some(), after.depth.is_some(), after.mask.is_some()), (row["pose"] == true, row["depth"] == true, row["mask"] == true), "{}", frame.file_name);
    }
}
