//! 🧪️ Language-neutral region areas with an independent overlay cross-check.
use super::*;
use i_overlay::core::fill_rule::FillRule as OverlayFill;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use semio_framework_test_fixtures::fixture_text;

#[path = "../../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs"]
mod funding;

fn wallet() -> funding::Wallet {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../../../🔤️text/🧪️tests/🎟️original/🔣️.json")).unwrap();
    let grant = |key: &str| value["stock"][key].as_u64().unwrap() as usize;
    funding::Wallet::from_grant(semio_framework_value::RetainedCloneGrant { maximum_items: grant("items"), maximum_copy_bytes: grant("copy"), maximum_capacity_bytes: grant("capacity"), maximum_release_bytes: grant("release"), maximum_depth: grant("depth") }, 2_000_000)
}

fn read<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn request(value: &serde_json::Value) -> RegionRequest {
    let flatness = value["flatness"].as_f64().unwrap_or(0.01);
    match value["kind"].as_str().unwrap() {
        "outline" => RegionRequest::Outline { segments: read(&value["segments"]), transform: read(&value["transform"]), fill_rule: read(&value["fillRule"]), stroke: read(&value["stroke"]), flatness },
        "erase" => RegionRequest::erase(read(&value["segments"]), read(&value["transform"]), read(&value["fillRule"]), &read::<Vec<[f64; 2]>>(&value["trail"]), value["radius"].as_f64().unwrap(), flatness),
        "offset" => RegionRequest::Offset { segments: read(&value["segments"]), fill_rule: read(&value["fillRule"]), closed: value["closed"].as_bool().unwrap(), distance: value["distance"].as_f64().unwrap(), join: read(&value["join"]), flatness },
        _ => RegionRequest::Resolve {
            nodes: value["nodes"].as_array().unwrap().iter().map(|node| RegionNode {
                operation: match node["operation"].as_str().unwrap() { "union" => BooleanOperation::Union, "difference" => BooleanOperation::Difference, "intersection" => BooleanOperation::Intersection, _ => BooleanOperation::Xor },
                operands: node["operands"].as_array().unwrap().iter().map(|operand| match operand["node"].as_u64() {
                    Some(index) => RegionOperand::Node(index as usize),
                    None => RegionOperand::Path { segments: read(&operand["segments"]), transform: read(&operand["transform"]), fill_rule: read(&operand["fillRule"]) },
                }).collect(),
            }).collect(),
            flatness,
        },
    }
}

fn run(request: RegionRequest, grant: usize) -> RegionRings {
    let mut wallet = wallet();
    let mut job = RegionJob::new(request);
    assert!(job.result().is_err());
    for _ in 0..50_000_000u64 {
        if wallet.turn_effect(grant, |ledger, effect| job.advance(ledger, effect)).unwrap() { return job.result().unwrap().clone(); }
    }
    panic!("region operation exceeded finite fuel");
}

fn shoelace(ring: &[[f64; 2]]) -> f64 {
    (0..ring.len()).map(|index| {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        a[0] * b[1] - b[0] * a[1]
    }).sum::<f64>() / 2.0
}

fn inside(ring: &[[f64; 2]], point: [f64; 2]) -> bool {
    (0..ring.len()).filter(|&index| {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    }).count() % 2 == 1
}

/// 📐️ Even-odd area of disjoint result rings from their nesting depth, on the coordinates as they are: no overlay grid.
fn area(rings: &RegionRings) -> f64 {
    rings.iter().enumerate().map(|(index, ring)| {
        let probe = [(ring[0][0] + ring[1][0]) / 2.0, (ring[0][1] + ring[1][1]) / 2.0];
        let depth = rings.iter().enumerate().filter(|(other, outer)| *other != index && inside(outer, probe)).count();
        if depth % 2 == 0 { shoelace(ring).abs() } else { -shoelace(ring).abs() }
    }).sum()
}

#[test]
fn an_outward_offset_that_would_come_out_empty_is_an_error() {
    let flat = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [10.0, 0.0] }, PathSegment::Close];
    let mut wallet = wallet();
    let mut job = RegionJob::new(RegionRequest::Offset { segments: flat, fill_rule: FillRule::Nonzero, closed: true, distance: 3.0, join: StrokeJoin::Round, flatness: 0.02 });
    let failed = (0..1_000_000).find_map(|_| match wallet.turn_effect(4096, |ledger, effect| job.advance(ledger, effect)) {
        Ok(false) => None,
        outcome => Some(outcome.is_err()),
    });
    assert_eq!(failed, Some(true));
}

fn capsule(a: [f64; 2], b: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let heading = (b[1] - a[1]).atan2(b[0] - a[0]);
    [(b, heading - std::f64::consts::FRAC_PI_2), (a, heading + std::f64::consts::FRAC_PI_2)].into_iter().flat_map(|(center, from)| (0..=64).map(move |step| {
        let angle = from + std::f64::consts::PI * f64::from(step) / 64.0;
        [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]
    })).collect()
}

#[test]
fn crossing_overlapping_splitting_and_vanishing_contours_offset_like_a_sum_of_capsules() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🪡️region-operations/🔣️.json")).unwrap();
    let empty: RegionRings = Vec::new();
    for row in fixture["crossing"].as_array().unwrap() {
        let distance = row["distance"].as_f64().unwrap();
        let lobes: RegionRings = read::<RegionRings>(&row["lobes"]).into_iter().map(|mut ring| { if shoelace(&ring) < 0.0 { ring.reverse(); } ring }).collect();
        let rule = if row["combine"] == "xor" { OverlayFill::EvenOdd } else { OverlayFill::NonZero };
        let fill: RegionRings = lobes.overlay(&empty, OverlayRule::Subject, rule).into_iter().flatten().collect();
        let capsules: RegionRings = fill.iter().flat_map(|ring| (0..ring.len()).map(|index| capsule(ring[index], ring[(index + 1) % ring.len()], distance.abs()))).collect();
        let band: RegionRings = capsules.overlay(&empty, OverlayRule::Subject, OverlayFill::NonZero).into_iter().flatten().collect();
        let operation = if distance > 0.0 { OverlayRule::Union } else { OverlayRule::Difference };
        let independent: RegionRings = fill.overlay(&band, operation, OverlayFill::NonZero).into_iter().flatten().collect();
        let segments: Vec<PathSegment> = read(&row["segments"]);
        let rings = run(RegionRequest::Offset { segments, fill_rule: read(&row["fillRule"]), closed: true, distance, join: StrokeJoin::Round, flatness: 0.02 }, 4096);
        assert_eq!(rings.len() as u64, row["contours"].as_u64().unwrap(), "{}", row["name"]);
        assert!(rings.iter().map(Vec::len).sum::<usize>() as u64 <= row["maxPoints"].as_u64().unwrap(), "{}", row["name"]);
        let length: f64 = rings.iter().flat_map(|ring| (0..ring.len()).map(move |index| { let next = ring[(index + 1) % ring.len()]; (next[0] - ring[index][0]).hypot(next[1] - ring[index][1]) })).sum();
        let difference: f64 = rings.overlay(&independent, OverlayRule::Xor, OverlayFill::EvenOdd).iter().flatten().map(|ring| shoelace(ring)).sum::<f64>().abs();
        assert!(difference <= 0.021 * length + 1e-3, "{}: {difference}", row["name"]);
    }
}

#[test]
fn large_miter_offsets_of_curves_stay_within_the_bound_with_few_edges() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🪡️region-operations/🔣️.json")).unwrap();
    for row in fixture["miterOutsets"].as_array().unwrap() {
        let segments: Vec<PathSegment> = read(&row["segments"]);
        let (radius, distance, bound) = (row["radius"].as_f64().unwrap(), row["distance"].as_f64().unwrap(), row["bound"].as_f64().unwrap());
        let rings = run(RegionRequest::Offset { segments, fill_rule: FillRule::Nonzero, closed: true, distance, join: StrokeJoin::Miter, flatness: 0.02 }, 4096);
        assert_eq!(rings.len(), 1, "{}", row["name"]);
        assert!(rings[0].len() as u64 <= row["maxPoints"].as_u64().unwrap(), "{}: {} points", row["name"], rings[0].len());
        for (index, point) in rings[0].iter().enumerate() {
            let next = rings[0][(index + 1) % rings[0].len()];
            for sample in [*point, [(point[0] + next[0]) / 2.0, (point[1] + next[1]) / 2.0]] {
                assert!((sample[0].hypot(sample[1]) - radius - distance).abs() <= bound, "{}: {sample:?}", row["name"]);
            }
        }
    }
}

#[test]
fn region_operations_match_shared_areas_under_every_grant() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🪡️region-operations/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let rings = run(request(&row["request"]), 4096);
        assert_eq!(rings.len(), row["expected"]["contours"].as_u64().unwrap() as usize, "{}", row["name"]);
        assert!((area(&rings) - row["expected"]["area"].as_f64().unwrap()).abs() <= row["expected"]["tolerance"].as_f64().unwrap(), "{}", row["name"]);
        assert_eq!(run(request(&row["request"]), 7), rings, "{}", row["name"]);
    }
}
