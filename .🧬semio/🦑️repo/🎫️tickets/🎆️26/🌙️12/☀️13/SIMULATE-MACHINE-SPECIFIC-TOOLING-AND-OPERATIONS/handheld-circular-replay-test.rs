use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, circular_crosscut_placement_at, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
};

/// 🔬️ Replays the two certified trapezoidal sections under a square and a bevel setup.
#[test]
fn circular_crosscut_replays_exact_square_and_beveled_remainders() {
    let contract: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/handheld-circular-crosscut.json")).unwrap();
    let cases = contract["cases"].as_array().unwrap();
    let sample = &cases[0];
    let dimensions: [f64; 3] = serde_json::from_value(sample["stock"][1].clone()).unwrap();
    let [width, depth, height] = dimensions;
    let station = sample["station"].as_f64().unwrap();
    let settings = &sample["settings"];
    let value = |name| settings[name].as_f64().unwrap();

    for row in cases.iter().take(2) {
        let tilt = row["settings"]["tilt"].as_f64().unwrap();
        let request = ProcessMeasure::CircularCrosscut {
            radius: value("radius"), kerf: value("kerf"), exposure: value("exposure"), tilt,
            travel: value("travel"), min_side: value("minSide"), shoe_length: value("shoeLength"),
            shoe_width: value("shoeWidth"), shoe_thickness: value("shoeThickness"), slot_length: value("slotLength"),
            slot_width: value("slotWidth"), min_shoe_bearing: value("minShoeBearing"),
            guard_thickness: value("guardThickness"), guard_start_z: value("guardStartZ"),
            guard_half_width: value("guardHalfWidth"), motor_size: serde_json::from_value(settings["motorSize"].clone()).unwrap(),
            motor_offset: serde_json::from_value(settings["motorOffset"].clone()).unwrap(),
            station: 0.0, feed: [0.0; 2],
        };
        let mut scene = ProcessWorkingScene {
            stock: Stock {
                id: "timber".into(), material: Some(StockMaterial::Timber),
                solid: WorkingSolid::Box { width, depth, height },
                pose: Pose { position: dimensions.map(|length| length * 0.5), ..Pose::default() },
                ..Stock::default()
            },
            steps: vec![],
        };
        assert!(circular_crosscut_placement_at(&scene, 0, "timber", request.clone(), [0.001, depth * 0.5, height]).is_err());
        let pointer = [station, depth * 0.5, height];
        let (measure, plan) = circular_crosscut_placement_at(&scene, 0, "timber", request.clone(), pointer).unwrap();
        assert!((plan.blade_axis[2] - tilt.sin()).abs() < 1e-12);
        scene.steps.push(ProcessStep { id: "saw".into(), input: "timber".into(), enabled: true, label: "Crosscut".into(), origin: None, measure });
        let mut session = ProcessKernelReplay::new();
        let tree = replay_tree(&mut session, &scene, None).unwrap();
        tree.require_no_failure().unwrap();
        let pieces = tree.leaves().collect::<Vec<_>>();
        assert_eq!(pieces.len(), 2);
        for (index, piece) in pieces.iter().enumerate() {
            assert_eq!(piece.declared_material(), Some(StockMaterial::Timber));
            let expected = row["expected"]["pieces"][index].as_f64().unwrap();
            assert!((piece.volume - expected).abs() < 1e-9);
        }
        scene.steps.clear();
        scene.stock.material = Some(StockMaterial::Concrete);
        assert!(circular_crosscut_placement_at(&scene, 0, "timber", request, pointer).is_err());
    }
}

