"""🔭️ Prepared, not applied: drops sparse points whose views span no angle after the strict cleanups. Run with --apply."""
import json
import math
import sys
from pathlib import Path

ENGINE = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📸️sfm"
FIXTURE = {
    "minimumAngleDeg": 2.0,
    "centres": [[-0.5, 0.0, 0.0], [0.0, 0.0, 0.0], [0.5, 0.0, 0.0]],
    "points": [
        {"at": [0.0, 0.0, 5.0], "views": [0, 1, 2], "kept": True},
        {"at": [0.0, 0.0, 28.0], "views": [0, 1, 2], "kept": True},
        {"at": [0.0, 0.0, 29.0], "views": [0, 1, 2], "kept": False},
        {"at": [0.0, 0.0, 140000.0], "views": [0, 1, 2], "kept": False},
        {"at": [0.0, 0.0, 20.0], "views": [0, 1], "kept": False},
    ],
}

HUNKS = [
    (
        "🔩️bundle-and-snapshot/🦀️.rs",
        "        if inliers < 2 || (!outliers.is_empty() && preparation.tolerance > TRIMMING_TOLERANCE) {\n",
        "        let flat = preparation.tolerance <= TRIMMING_TOLERANCE && !spans_an_angle(&track.iter().filter(|(frame, _)| !outliers.contains(frame)).filter_map(|&(frame, _)| self.pose_of(frame)).collect::<Vec<_>>(), point, self.cfg.min_triangulation_angle_rad);\n"
        "        if inliers < 2 || flat || (!outliers.is_empty() && preparation.tolerance > TRIMMING_TOLERANCE) {\n",
    ),
    (
        "🔩️bundle-and-snapshot/🦀️.rs",
        "const TRIMMING_TOLERANCE: f64 = 6.0;\n",
        "const TRIMMING_TOLERANCE: f64 = 6.0;\n\n"
        "/// 🔭️ Whether two of `poses` see `point` under at least `minimum` radians, without which its distance is not measured.\n"
        "pub(super) fn spans_an_angle(poses: &[CameraPose], point: [f64; 3], minimum: f64) -> bool {\n"
        "    poses.iter().enumerate().any(|(index, first)| poses[index + 1..].iter().any(|second| triangulation_angle(first, second, point) >= minimum))\n"
        "}\n",
    ),
]


LAW = """
/// 🔭️ A point keeps its place in the sparse cloud only when two of its views measure its distance.
#[test]
fn a_point_no_two_views_see_under_an_angle_has_no_measured_distance() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔭️parallax.json")).expect("parallax fixture");
    let vector = |value: &serde_json::Value| -> [f64; 3] { std::array::from_fn(|axis| value[axis].as_f64().expect("coordinate")) };
    let minimum = law["minimumAngleDeg"].as_f64().expect("angle").to_radians();
    for case in law["points"].as_array().expect("points") {
        let poses: Vec<CameraPose> = case["views"].as_array().expect("views").iter().map(|view| {
            let centre = vector(&law["centres"][view.as_u64().expect("view") as usize]);
            CameraPose(Se3 { r: So3::identity(), t: centre.map(|value| -value) })
        }).collect();
        assert_eq!(crate::editor::remodeling::engine::sfm::bundle_and_snapshot::spans_an_angle(&poses, vector(&case["at"]), minimum), case["kept"].as_bool().expect("verdict"), "{case}");
    }
}
"""
TESTS = "🧪️tests/🔬️unit/🧭️incremental-tests/🦀️.rs"


def angle(first, second, point):
    a = [point[k] - first[k] for k in range(3)]
    b = [point[k] - second[k] for k in range(3)]
    cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    return math.degrees(math.atan2(math.sqrt(sum(x * x for x in cross)), sum(x * y for x, y in zip(a, b))))


def main() -> None:
    for case in FIXTURE["points"]:
        centres = [FIXTURE["centres"][view] for view in case["views"]]
        widest = max(angle(a, b, case["at"]) for i, a in enumerate(centres) for b in centres[i + 1:])
        assert (widest >= FIXTURE["minimumAngleDeg"]) == case["kept"], (case, widest)
    apply = "--apply" in sys.argv[1:]
    for root in (Path.home() / ".rb/rc-bdc1", Path.home() / "Documents/semio"):
        for name, old, new in HUNKS:
            path = root / ENGINE / name
            source = path.read_text()
            if new not in source:
                assert source.count(old) == 1, (path, old)
                if apply:
                    path.write_text(source.replace(old, new))
        if apply:
            tests = root / ENGINE / TESTS
            if "has_no_measured_distance" not in tests.read_text():
                tests.write_text(tests.read_text() + LAW)
            (root / ENGINE / "🧪️tests/🧫️fixtures/🔭️parallax.json").write_text(json.dumps(FIXTURE) + "\n")
        print(root, "applied" if apply else "applies cleanly")


main()
