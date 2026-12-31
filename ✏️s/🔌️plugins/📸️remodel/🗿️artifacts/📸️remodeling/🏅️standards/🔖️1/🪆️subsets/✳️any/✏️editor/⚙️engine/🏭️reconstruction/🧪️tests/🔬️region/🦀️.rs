//! 🎯️ The reconstruction region geometry laws.
use super::*;

fn number(node: &serde_json::Value) -> usize { node.as_u64().expect("number") as usize }

fn region_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎯️region-of-interest.json")).expect("region fixture json")
}

fn steps(low: f64, high: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    (0..=((high - low) / step).round() as usize).map(move |index| low + index as f64 * step)
}

#[test]
fn an_object_on_a_table_is_framed_without_the_far_background() {
    let fixture = region_fixture();
    let law = &fixture["tableObject"];
    let value = |node: &serde_json::Value| node.as_f64().expect("number");
    let cameras = &law["cameras"];
    let count = number(&cameras["count"]);
    let views: Vec<ViewCone> = (0..count)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            let centre = [value(&cameras["ringRadius"]) * angle.cos(), value(&cameras["height"]), value(&cameras["ringRadius"]) * angle.sin()];
            let toward: [f64; 3] = std::array::from_fn(|axis| value(&cameras["target"][axis]) - centre[axis]);
            let length = toward.iter().map(|c| c * c).sum::<f64>().sqrt();
            (centre, toward.map(|c| c / length), value(&cameras["halfTangent"]))
        })
        .collect();
    let mut points = Vec::new();
    let (half, height, step) = (value(&law["object"]["halfWidth"]), value(&law["object"]["height"]), value(&law["object"]["step"]));
    for a in steps(-half, half, step) {
        for b in steps(0.0, height, step) {
            points.extend([[a, b, -half], [a, b, half], [-half, b, a], [half, b, a]]);
        }
    }
    let (half, step) = (value(&law["table"]["halfWidth"]), value(&law["table"]["step"]));
    for x in steps(-half, half, step) {
        points.extend(steps(-half, half, step).map(|z| [x, 0.0, z]));
    }
    let (radius, scattered) = (value(&law["background"]["radius"]), number(&law["background"]["count"]));
    for index in 0..scattered {
        let height = 1.0 - 2.0 * (index as f64 + 0.5) / scattered as f64;
        let (around, angle) = ((1.0 - height * height).sqrt(), index as f64 * 2.399_963_229_728_653);
        points.push([radius * around * angle.cos(), radius * height, radius * around * angle.sin()]);
    }
    let (low, high) = region_of_interest(&points, &[], &views).expect("a region");
    eprintln!("[SCALE] table object region {low:?} to {high:?}");
    for axis in 0..3 {
        assert!(low[axis] <= value(&law["mustContain"]["low"][axis]) && high[axis] >= value(&law["mustContain"]["high"][axis]), "the object is cut on axis {axis}");
        assert!((-low[axis]).max(high[axis]) <= value(&law["mustStayWithin"]), "the region reaches into the background on axis {axis}");
    }
}

#[test]
fn a_facade_with_parallel_viewing_axes_is_framed_whole() {
    let fixture = region_fixture();
    let law = &fixture["facade"];
    let value = |node: &serde_json::Value| node.as_f64().expect("number");
    let cameras = &law["cameras"];
    let (count, span) = (number(&cameras["count"]), value(&cameras["halfSpan"]));
    let views: Vec<ViewCone> = (0..count).map(|index| ([-span + 2.0 * span * index as f64 / (count - 1) as f64, 1.5, -value(&cameras["distance"])], [0.0, 0.0, 1.0], value(&cameras["halfTangent"]))).collect();
    let (half, height, step) = (value(&law["wall"]["halfWidth"]), value(&law["wall"]["height"]), value(&law["wall"]["step"]));
    let points: Vec<[f64; 3]> = steps(-half, half, step).flat_map(|x| steps(0.0, height, step).map(move |y| [x, y, 0.0])).collect();
    let (low, high) = region_of_interest(&points, &[], &views).expect("a region");
    eprintln!("[SCALE] facade region {low:?} to {high:?}");
    for axis in 0..2 {
        assert!(high[axis] - low[axis] >= value(&law["minimumExtent"][axis]), "the facade is cut on axis {axis}");
    }
}
