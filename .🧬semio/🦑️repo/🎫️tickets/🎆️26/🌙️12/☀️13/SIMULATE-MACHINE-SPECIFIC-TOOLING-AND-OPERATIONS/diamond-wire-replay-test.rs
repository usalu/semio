use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, diamond_wire_placement_at, diamond_wire_rule_context, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid, piece_id,
};

/// 🔬️ Replays the complete tangent loop and validates the retained volumes and motor clearance.
#[test]
fn diamond_wire_crosscut_replays_a_certified_concrete_box() {
    let contract: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/diamond-wire-square-cut.json")).unwrap();
    let start: [f64; 3] = serde_json::from_value(contract["stock"]["min"].clone()).unwrap();
    let end: [f64; 3] = serde_json::from_value(contract["stock"]["max"].clone()).unwrap();
    let translation = [1.25, -0.5, 0.75];
    let [width, depth, height] = std::array::from_fn(|axis| end[axis] - start[axis]);
    let concrete = StockMaterial::Concrete;
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            id: "concrete".into(), material: Some(concrete),
            solid: WorkingSolid::Box { width, depth, height },
            pose: Pose {
                position: std::array::from_fn(|axis| (start[axis] + end[axis]) * 0.5 + translation[axis]),
                ..Pose::default()
            },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    let setting = |id| contract["rig"][id].as_f64().unwrap();
    let guide_y: [f64; 2] = serde_json::from_value(contract["rig"]["guideY"].clone()).unwrap();
    let request = ProcessMeasure::DiamondWireCrosscut {
        wire_diameter: setting("wireDiameter"), wire_span: setting("wireSpan"), max_section: setting("maxSection"),
        guide_offset: start[1] - guide_y[0], return_offset: setting("returnX") - end[0],
        approach_clearance: setting("approachZ") - end[2], exit_clearance: start[2] - setting("finishZ"),
        guide_pitch_radius: setting("guidePitchRadius"), drive_pitch_radius: setting("drivePitchRadius"),
        guide_width: setting("guideWidth"), drive_width: setting("driveWidth"), side_clearance: setting("sideClearance"),
        rail_half_width: setting("railHalfWidth"),
        drive_housing: serde_json::from_value(contract["rig"]["driveHousing"].clone()).unwrap(),
        station: 0.0,
    };
    let pointer = [setting("station") + translation[0], (start[1] + end[1]) * 0.5 + translation[1], end[2] + translation[2]];
    let (placed, plan) = diamond_wire_placement_at(&scene, 0, "concrete", request.clone(), pointer).unwrap();
    assert!((plan.rig.return_x - setting("returnX") - translation[0]).abs() < 1e-12);
    assert!((diamond_wire_rule_context(&plan).stock_depth - depth).abs() < 1e-12);
    assert!((plan.removed_volume - contract["expected"]["removed"].as_f64().unwrap()).abs() < 1e-12);

    let step = |id: &str, input: &str, measure| ProcessStep {
        id: id.into(), input: input.into(), enabled: true, label: id.into(), origin: None, measure,
    };
    scene.steps.push(step("crosscut", "concrete", placed.clone()));
    let mut session = ProcessKernelReplay::new();
    let tree = replay_tree(&mut session, &scene, None).unwrap();
    tree.require_no_failure().unwrap();
    let outputs = tree.leaves().collect::<Vec<_>>();
    assert_eq!(outputs.len(), 2);
    for (index, output) in outputs.iter().enumerate() {
        let volume = contract["expected"]["volumes"][index].as_f64().unwrap();
        assert_eq!(output.declared_material(), Some(concrete));
        assert!((output.volume - volume).abs() < 1e-12);
    }

    let obstacle = &contract["cases"].as_array().unwrap().iter().find(|row| row["id"] == "motor-obstacle").unwrap()["obstacle"];
    let obstruction_min: [f64; 3] = serde_json::from_value(obstacle["min"].clone()).unwrap();
    let obstruction_max: [f64; 3] = serde_json::from_value(obstacle["max"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|axis| obstruction_max[axis] - obstruction_min[axis]);
    scene.steps = vec![step("fixture", "concrete", ProcessMeasure::PlaceMember {
        width, depth, height, material: StockMaterial::MildSteel,
        pose: Pose {
            position: std::array::from_fn(|axis| (obstruction_min[axis] + obstruction_max[axis]) * 0.5 + translation[axis]),
            ..Pose::default()
        },
    })];
    replay_tree(&mut session, &scene, None).unwrap().require_no_failure().unwrap();
    let retained = piece_id("fixture", 0);
    assert!(diamond_wire_placement_at(&scene, 1, &retained, request, pointer).is_err());
    scene.steps.push(step("crosscut", &retained, placed));
    assert!(replay_tree(&mut session, &scene, None).unwrap().require_no_failure().is_err());
}

