use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, plunge_placement_at, plunge_rule_context, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
};

/// 🔬️ Replays a stopped plunge and preserves the selected timber's material and identity.
#[test]
fn circular_plunge_replays_the_fitted_world_endpoints() {
    let contract: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/plunge-groove.json")).unwrap();
    let [min, max]: [[f64; 3]; 2] = serde_json::from_value(contract["stock"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|axis| max[axis] - min[axis]);
    let timber = StockMaterial::Timber;
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            id: "board".into(),
            material: Some(timber),
            solid: WorkingSolid::Box { width, depth, height },
            pose: Pose {
                position: std::array::from_fn(|axis| (min[axis] + max[axis]) * 0.5),
                ..Pose::default()
            },
            ..Stock::default()
        },
        steps: vec![],
    };
    let tool = |key| contract["tool"][key].as_f64().unwrap();
    let request = ProcessMeasure::PlungeGroove {
        radius: tool("radius"),
        kerf: tool("kerf"),
        depth: tool("depth"),
        min_web: tool("minWeb"),
        travel: tool("travel"),
        start: [0.0; 3],
        end: [0.0; 3],
    };
    let case = &contract["tests"][0];
    let mut picks: [[f64; 3]; 2] =
        ["start", "end"].map(|key| serde_json::from_value(case[key].clone()).unwrap());
    for point in &mut picks {
        point[2] += 1e-8;
    }
    let (placed, _, plan) = plunge_placement_at(&scene, 0, "board", request.clone(), picks).unwrap();
    let ProcessMeasure::PlungeGroove { start, end, .. } = &placed else {
        unreachable!();
    };
    let top = plan.stock_bounds()[1][2];
    assert_eq!([start[2], end[2]], [top; 2]);
    assert!((top - max[2]).abs() < 1e-12);
    assert!((plunge_rule_context(&plan).stock_height - height).abs() < 1e-12);
    let mut side = picks;
    side[1][2] = min[2];
    assert!(plunge_placement_at(&scene, 0, "board", request, side).is_err());
    scene.steps.push(ProcessStep {
        id: "stopped".into(),
        label: "Stopped groove".into(),
        input: "board".into(),
        measure: placed,
        enabled: true,
        origin: None,
    });
    let mut replay = ProcessKernelReplay::new();
    let tree = replay_tree(&mut replay, &scene, None).unwrap();
    tree.require_no_failure().unwrap();
    let leaf = tree.leaves().next().unwrap();
    assert_eq!(tree.leaves().count(), 1);
    assert_eq!(leaf.member_id(), Some("board"));
    assert_eq!(leaf.declared_material(), Some(timber));
    assert!((leaf.volume - (width * depth * height - plan.removed_volume)).abs() < 1e-12);
}
