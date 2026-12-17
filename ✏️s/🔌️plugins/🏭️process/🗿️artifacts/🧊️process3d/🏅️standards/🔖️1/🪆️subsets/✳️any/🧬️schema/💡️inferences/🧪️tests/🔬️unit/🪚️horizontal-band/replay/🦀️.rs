use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, horizontal_band_placement_at, horizontal_band_rule_context, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
    piece_id,
};

/// 🔬️ Cuts the clamped bar into certified pieces and refuses an obstructed descending blade.
#[test]
fn horizontal_band_cut_replays_two_steel_pieces() {
    let contract: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/horizontal-band.json")).unwrap();
    let stock = &contract["stock"];
    let min: [f64; 3] = serde_json::from_value(stock["min"].clone()).unwrap();
    let max: [f64; 3] = serde_json::from_value(stock["max"].clone()).unwrap();
    let [width, depth,height] = std::array::from_fn(|axis| max[axis] - min[axis]);
    let steel = StockMaterial::MildSteel;
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            id: "bar".into(),
            material: Some(steel),
            solid: WorkingSolid::Box { width, depth, height },
            pose: Pose {
                position: std::array::from_fn(|axis| min[axis] + (max[axis] - min[axis]) * 0.5),
                ..Pose::default()
            },
            ..Stock::default()
        },
        steps: vec![],
    };
    let setting = |id| contract["machine"][id].as_f64().unwrap();
    let measure = ProcessMeasure::HorizontalBandCrosscut {
        kerf: setting("kerf"),
        blade_width: setting("bladeWidth"),
        throat_depth: setting("throatDepth"),
        max_cut_height: setting("maxCutHeight"),
        minimum_clamp_length: setting("minimumClampLength"),
        minimum_offcut_length: setting("minimumOffcutLength"),
        approach_clearance: setting("approachClearance"),
        station: 0.0,
    };
    let point: [f64; 3] = serde_json::from_value(contract["cut"]["contact"].clone()).unwrap();
    let (placed, plan) = horizontal_band_placement_at(&scene, 0, "bar", measure.clone(), point).unwrap();
    assert!((horizontal_band_rule_context(&plan).stock_height - height).abs() < 1e-12);
    let step = |id: &str, input: &str, measure| ProcessStep {
        id: id.into(), input: input.into(), enabled: true, label: id.into(), origin: None, measure,
    };
    scene.steps.push(step("crosscut", "bar", placed.clone()));
    let mut session = ProcessKernelReplay::new();
    let result = replay_tree(&mut session, &scene, None).unwrap();
    result.require_no_failure().unwrap();
    let outputs = result.leaves().collect::<Vec<_>>();
    assert_eq!(outputs.len(), 2);
    for (index, output) in outputs.iter().enumerate() {
        let volume = contract["expected"]["pieceVolumes"][index].as_f64().unwrap();
        assert_eq!(output.declared_material(), Some(steel));
        assert!((output.volume - volume).abs() < 1e-12);
    }

    let obstacle = &contract["cases"].as_array().unwrap().iter()
        .find(|row| row["id"] == "blade-body-obstruction").unwrap()["occupied"][0];
    let [minimum, maximum]: [[f64; 3]; 2] = serde_json::from_value(obstacle.clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|axis| maximum[axis] - minimum[axis]);
    scene.steps = vec![step(
        "fixture",
        "bar",
        ProcessMeasure::PlaceMember {
            width,
            depth,
            height,
            material: steel,
            pose: Pose { position: minimum, ..Pose::default() },
        },
    )];
    let with_fixture = replay_tree(&mut session, &scene, None).unwrap();
    with_fixture.require_no_failure().unwrap();
    let retained = piece_id("fixture", 0);
    let obstruction = piece_id("fixture", 1);
    assert_eq!(
        with_fixture.leaves().find(|piece| piece.id == retained).unwrap().member_id(),
        Some("bar")
    );
    let obstacle = with_fixture.leaves().find(|piece| piece.id == obstruction).unwrap();
    assert_eq!(obstacle.member_id(), Some(obstruction.as_str()));
    let bounds = session.kernel_mut().bounds_sync(&obstacle.handle).unwrap();
    assert!([bounds.min, bounds.max].into_iter().flatten().zip([minimum, maximum].into_iter().flatten())
        .all(|(actual, expected)| (actual - expected).abs() < 1e-12));
    let error = horizontal_band_placement_at(&scene, 1, &retained, measure, point).unwrap_err();
    assert!(error.to_string().contains("blade, clamp, or clearance"));
    scene.steps.push(step("crosscut", &retained, placed));
    assert!(replay_tree(&mut session, &scene, None).unwrap().require_no_failure().is_err());
}
