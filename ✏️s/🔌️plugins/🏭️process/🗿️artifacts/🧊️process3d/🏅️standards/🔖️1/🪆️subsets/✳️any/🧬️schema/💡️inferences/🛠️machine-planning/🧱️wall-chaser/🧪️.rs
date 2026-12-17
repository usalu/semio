//! 🧪️ Closed-solid law for the wall chaser's separated curved ends and central rib.

use crate::wall_chaser::{ChaserCut, ChaserTool, plan_wall_chaser};
use crate::wall_chaser::brep::cut_wall_chaser;
use semio_framework_3d_brep_engine::Brep;

#[test]
fn wall_chaser_replay_retains_two_separate_kerfs_and_web() {
    let source: serde_json::Value = serde_json::from_str(include_str!("wall-chaser-twin-disc.json")).unwrap();
    let bounds: [[f64; 3]; 2] = serde_json::from_value(source["stock"].clone()).unwrap();
    let base: [f64; 3] = serde_json::from_value(source["station"].clone()).unwrap();
    let number = |name| source["machine"][name].as_f64().unwrap();
    let triple = |name| serde_json::from_value(source["machine"][name].clone()).unwrap();
    let cut = ChaserCut {
        width: source["cut"]["width"].as_f64().unwrap(),
        length: source["cut"]["length"].as_f64().unwrap(),
        depth: source["cut"]["depth"].as_f64().unwrap(),
    };
    let tool = ChaserTool {
        radius: number("radius"), kerf: number("kerf"), max_depth: number("maxDepth"),
        feed_travel: number("feedTravel"), edge_web: number("edgeWeb"), bottom_web: number("bottomWeb"),
        shoe_length: number("shoeLength"), shoe_width: number("shoeWidth"), shoe_offset: number("shoeOffset"),
        guard_width: number("guardWidth"), guard_height: number("guardHeight"),
        motor_size: triple("motorSize"), motor_offset: triple("motorOffset"),
        dust_size: triple("dustSize"), dust_offset: triple("dustOffset"),
    };
    let cases = source["cases"].as_array().unwrap().iter().filter(|case| case["expect"] == "Ok");
    let extent: [f64; 3] = std::array::from_fn(|axis| bounds[1][axis] - bounds[0][axis]);
    let original: f64 = extent.into_iter().product();
    for case in cases {
        let shift: [f64; 3] = case.get("shift").map(|value| serde_json::from_value(value.clone()).unwrap()).unwrap_or([0.0; 3]);
        let moved = |point: [f64; 3]| std::array::from_fn(|axis| point[axis] + shift[axis]);
        let stock = bounds.map(moved);
        let station = moved(base);
        let plan = plan_wall_chaser(stock, true, station, cut, tool, &[]).unwrap();
        let mut kernel = Brep::new();
        let panel = kernel.box_prim_sync(extent[0], extent[1], extent[2]).unwrap();
        let placed = kernel.translate_sync(&panel, stock[0]).unwrap();
        let (remaining, volume) = cut_wall_chaser(&mut kernel, &placed, &plan, cut, tool).unwrap();
        assert!((original - volume - plan.removed_volume).abs() < 3e-9);
        let [x, y, top] = station;
        let mid = x + cut.length * 0.5;
        let class = |point| format!("{:?}", kernel.classify_point_sync(&remaining, point).unwrap());
        for [_, center_y, _] in plan.wheel_centers {
            assert_eq!(class([mid, center_y, top - cut.depth * 0.5]), "Outside");
            assert_eq!(class([mid, center_y, top - cut.depth * 1.5]), "Inside");
            for (end, sign) in [(x, -1.0), (x + cut.length, 1.0)] {
                let edge = end + sign * plan.chord * 0.75;
                assert_eq!(class([edge, center_y, top - cut.depth * 0.04]), "Outside");
                assert_eq!(class([edge, center_y, top - cut.depth * 0.9]), "Inside");
            }
        }
        assert_eq!(class([mid, y, top - cut.depth * 0.5]), "Inside");
        assert_eq!(class([mid, y + cut.width, top - cut.depth * 0.5]), "Inside");
    }
}
