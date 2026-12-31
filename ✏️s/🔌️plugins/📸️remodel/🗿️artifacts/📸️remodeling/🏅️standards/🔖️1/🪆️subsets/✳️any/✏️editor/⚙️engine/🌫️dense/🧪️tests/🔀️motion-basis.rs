use super::*;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Se3;

fn fixture_pose(value: &serde_json::Value) -> remodeling_camera::CameraPose {
    let twist = std::array::from_fn(|index| value[index].as_f64().expect("pose component"));
    remodeling_camera::CameraPose(Se3::exp(twist))
}

#[test]
fn the_shared_world_basis_preserves_each_source_motion() {
    let value: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/motion-basis.json")).expect("motion cases");
    let image = remodeling_image::ImageGray::new(8, 8);
    let rays = RayTable::new(8, 8);
    for case in value.as_array().expect("cases") {
        let reference = fixture_pose(&case["reference"]);
        let to_world = reference.0.inverse();
        let sources: Vec<_> = case["sources"].as_array().expect("sources").iter().map(|value| {
            let intrinsics = remodeling_camera::Intrinsics {
                fx: 24.0, fy: 24.0, cx: 4.0, cy: 4.0, skew: 0.0, distortion: remodeling_camera::Distortion::None,
            };
            (remodeling_image::ImageGray::new(8, 8), fixture_pose(value), intrinsics)
        }).collect();
        let context = RefContext::new(&image, &rays, &reference, &sources, 3);
        assert_eq!(context.motions.len(), sources.len(), "{}", case["id"]);
        for (motion, (_, pose, _)) in context.motions.iter().zip(&sources) {
            let carried = |point| pose.0.act(to_world.act(point));
            let origin = carried([0.0; 3]);
            let columns: [[f64; 3]; 3] = std::array::from_fn(|axis| {
                let end = carried(std::array::from_fn(|other| if other == axis { 1.0 } else { 0.0 }));
                std::array::from_fn(|row| end[row] - origin[row])
            });
            assert_eq!(motion.translation.map(f64::to_bits), origin.map(f64::to_bits), "{}", case["id"]);
            assert_eq!(motion.columns.map(|row| row.map(f64::to_bits)), columns.map(|row| row.map(f64::to_bits)), "{}", case["id"]);
        }
    }
}
