//! 🧪️ Mounted raster-lane segmentation contracts.
use super::*;
use semio_plugin::ScenePageSegment;

fn identity() -> SceneIdentity {
    SceneIdentity { instance: 1, base: 2, generation: 3, revision: [4; 32] }
}

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX }
}

fn fixture(extra: usize) -> String {
    let rows = vec![
        ("first\"雪", format!("data:image/png;base64,{}", "A".repeat(SEGMENT_BYTES / 2 + extra))),
        ("second\\🖼️", format!("data:image/png;base64,{}", "B".repeat(SEGMENT_BYTES - 1024))),
        ("third\n🌿", format!("data:image/png;base64,{}", "C".repeat(SEGMENT_BYTES - 2048))),
    ];
    serde_json::to_string(&rows).unwrap()
}

fn prepare(input: &str, rows: usize) -> OwnedLane {
    let capacity = OwnedLane::segment_capacity(input.len()).unwrap();
    let bytes = SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap();
    let mut lane = OwnedLane::admit_raster(identity(), 9, bytes, Vec::with_capacity(capacity), rows, grant()).ok().unwrap().0;
    assert!(lane.view(identity(), 9).is_none());
    while !lane.ready() {
        let turn = lane.step(identity(), 9, 65536, grant());
        assert!(turn.result.is_ok());
        assert!(turn.work > 0);
    }
    lane
}

fn check(input: &str, lane: &OwnedLane) -> Vec<(usize, usize, u64)> {
    let view = lane.view(identity(), 9).unwrap();
    let digest = input.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    assert_eq!(view.digest, digest);
    assert_eq!(view.lane.len(), input.len());
    assert!(view.segments.len() <= input.len().div_ceil(SEGMENT_BYTES));
    let mut position = 0;
    let mut segments = Vec::new();
    for segment in view.segments {
        assert_eq!(segment.start(), position);
        assert!(input.is_char_boundary(segment.start()));
        assert!(input.is_char_boundary(segment.end()));
        assert!(segment.end() > segment.start());
        assert!(segment.end() - segment.start() <= SEGMENT_BYTES);
        let text = &input[segment.start()..segment.end()];
        let independent = semio_ui_contract::window_resource::WindowResource::new("window", "lane", text).unwrap().digest;
        assert_eq!(segment.digest(), independent);
        segments.push((segment.start(), segment.end(), segment.digest()));
        position = segment.end();
    }
    assert_eq!(position, input.len());
    segments
}

#[test]
fn changing_first_uri_reuses_complete_later_rows_within_fixed_budget() {
    let old = fixture(0);
    let new = fixture(19);
    let parsed_old: Vec<(String, String)> = serde_json::from_str(&old).unwrap();
    let parsed_new: Vec<(String, String)> = serde_json::from_str(&new).unwrap();
    assert_eq!(&parsed_old[1..], &parsed_new[1..]);
    assert_ne!(parsed_old[0].1, parsed_new[0].1);
    let old_lane = prepare(&old, 3);
    let new_lane = prepare(&new, 3);
    let old_segments = check(&old, &old_lane);
    let new_segments = check(&new, &new_lane);
    assert_eq!(old_segments.len(), 3);
    assert_eq!(new_segments.len(), 3);
    for index in 1..3 {
        let (a, b, digest) = old_segments[index];
        let (c, d, next_digest) = new_segments[index];
        assert_eq!(&old[a..b], &new[c..d]);
        assert_eq!(digest, next_digest);
        assert!(old[a..].starts_with(','));
    }
}

#[test]
fn no_row_budget_uses_fixed_segments_and_preserves_utf8() {
    let rows = vec![("雪\"🖼️", format!("{}🙂é", "x".repeat(SEGMENT_BYTES - 20)))];
    let input = serde_json::to_string(&rows).unwrap();
    let parsed: Vec<(String, String)> = serde_json::from_str(&input).unwrap();
    assert_eq!(parsed, rows.iter().map(|(id, uri)| (id.to_string(), uri.clone())).collect::<Vec<_>>());
    let raster = prepare(&input, 0);
    let actual = check(&input, &raster);
    let count = OwnedLane::segment_capacity(input.len()).unwrap();
    let bytes = SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap();
    let mut fixed = OwnedLane::admit(identity(), 9, bytes, Vec::with_capacity(count), grant()).ok().unwrap().0;
    while !fixed.ready() { assert!(fixed.step(identity(), 9, 65536, grant()).result.is_ok()); }
    assert_eq!(actual, check(&input, &fixed));
    let bytes = SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap();
    assert!(OwnedLane::admit_raster(identity(), 9, bytes, Vec::new(), 1, grant()).is_err());
}

#[test]
fn row_cuts_that_exceed_the_fixed_page_budget_fall_back() {
    let rows = vec![("one🖼️", "A".repeat(SEGMENT_BYTES + SEGMENT_BYTES / 4)), ("two\"雪", "B".repeat(SEGMENT_BYTES + SEGMENT_BYTES / 4))];
    let input = serde_json::to_string(&rows).unwrap();
    let parsed: Vec<(String, String)> = serde_json::from_str(&input).unwrap();
    assert_eq!(parsed.len(), 2);
    let raster = prepare(&input, 2);
    let actual = check(&input, &raster);
    let count = OwnedLane::segment_capacity(input.len()).unwrap();
    let bytes = SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap();
    let mut fixed = OwnedLane::admit(identity(), 9, bytes, Vec::with_capacity(count), grant()).ok().unwrap().0;
    while !fixed.ready() { assert!(fixed.step(identity(), 9, 65536, grant()).result.is_ok()); }
    assert_eq!(actual, check(&input, &fixed));
}
