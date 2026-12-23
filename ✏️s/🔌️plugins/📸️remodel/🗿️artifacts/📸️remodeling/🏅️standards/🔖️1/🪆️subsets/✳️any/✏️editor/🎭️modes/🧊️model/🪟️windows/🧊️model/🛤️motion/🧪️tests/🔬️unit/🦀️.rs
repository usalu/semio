use super::*;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::MotionPaths;

/// 🛤️ A path is dotted up to the cursor, breaks where a sample has no position and marks where the point is now.
#[test]
fn a_path_is_drawn_up_to_the_cursor_and_breaks_where_the_position_is_unknown() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️kit/🛤️motion-paths/🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture");
    let paths: MotionPaths = semio_framework_pack_json::from_json_str(&fixture["paths"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("paths");
    let path = &paths.tracks[0];
    for sample in &path.samples {
        let known = path.samples.iter().filter(|seen| seen.frame_index <= sample.frame_index).collect::<Vec<_>>();
        let segments = known.windows(2).filter(|pair| pair[0].position.is_some() && pair[1].position.is_some()).count();
        let (dots, position) = path_points(path, sample.frame_index);
        assert_eq!((dots.len(), position), (segments * DOTS_PER_SEGMENT, sample.position), "frame {}", sample.frame_index);
    }
}
