use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, orbital_sand_placement_at, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    AssumedVacuumHold, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock,
    StockMaterial, WorkingSolid,
};

/// 🔬️ Checks assumed hold admission and native coverage without changing the solid.
#[test]
fn the_orbital_sander_preserves_volume_and_replays_coverage() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/orbital-sander-raster.json")).unwrap();
    let row = &fixture["cases"][0];
    let [minimum, maximum]: [[f64; 3]; 2] =
        serde_json::from_value(row["stock"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|i| maximum[i] - minimum[i]);
    let center = std::array::from_fn(|i| (maximum[i] + minimum[i]) * 0.5);
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            id: "board".into(),
            material: Some(StockMaterial::Timber),
            solid: WorkingSolid::Box { width, depth, height },
            pose: Pose { position: center, ..Pose::default() },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    let value = |key| row["tool"][key].as_f64().unwrap();
    let hold = AssumedVacuumHold {
        centers: [[center[0] - 0.06, center[1]], [center[0] + 0.06, center[1]]],
        cup_radius: 0.025,
        pressure_delta: 50_000.0,
        friction: 0.5,
        lateral_load: 15.0,
        upward_load: 10.0,
        safety_factor: 2.0,
    };
    let draft = ProcessMeasure::OrbitalSand {
        pad_radius: value("padRadius"),
        orbit_radius: value("orbitRadius"),
        abrasion_depth: value("abrasionDepth"),
        min_remaining: value("minRemaining"),
        row_pitch: value("rowPitch"),
        head_radius: value("headRadius"),
        head_height: value("headHeight"),
        grit: value("grit"),
        grain_angle: value("grainAngle"),
        orbit_hz: value("orbitHz"),
        feed_speed: value("feedSpeed"),
        hold,
        coverage: [[0.0; 2]; 2],
    };
    let pick = [center[0], center[1], maximum[2]];
    let mut weak = draft.clone();
    if let ProcessMeasure::OrbitalSand { hold, .. } = &mut weak {
        hold.pressure_delta = 1_000.0;
    }
    assert!(orbital_sand_placement_at(&scene, 0, "board", weak, pick).is_err());
    let (placement, _) = orbital_sand_placement_at(&scene, 0, "board", draft, pick)
        .expect("valid assumed hold");
    let ProcessMeasure::OrbitalSand { coverage, .. } = &placement else { unreachable!() };
    let coverage = *coverage;
    assert!(coverage[0][0] > minimum[0] && coverage[1][0] < maximum[0]);
    assert!(coverage[0][1] > minimum[1] && coverage[1][1] < maximum[1]);
    scene.steps.push(ProcessStep {
        id: "sand".into(),
        label: "Orbital sand".into(),
        input: "board".into(),
        enabled: true,
        origin: None,
        measure: placement,
    });
    let mut session = ProcessKernelReplay::new();
    let output = {
        let tree = replay_tree(&mut session, &scene, None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves: Vec<_> = tree.leaves().collect();
        assert_eq!(leaves.len(), 1);
        let piece = leaves[0];
        assert!((piece.volume - width * depth * height).abs() < 1e-12);
        assert_eq!(piece.orbital_coverage.len(), 1);
        assert_eq!(piece.orbital_coverage[0].covered_xy, coverage);
        piece.id.clone()
    };
    let delta = [0.2, 0.3, 0.1];
    let mut moved = scene.clone();
    moved.steps.push(ProcessStep {
        id: "lift".into(),
        label: "Move sanded board".into(),
        input: output,
        enabled: true,
        origin: None,
        measure: ProcessMeasure::MoveMember { offset: delta },
    });
    let tree = replay_tree(&mut session, &moved, None).unwrap();
    tree.require_no_failure().unwrap();
    let piece = tree.leaves().next().unwrap();
    let shifted = coverage.map(|[x, y]| [x + delta[0], y + delta[1]]);
    assert_eq!(piece.orbital_coverage[0].covered_xy, shifted);

    if let ProcessMeasure::OrbitalSand { hold, .. } = &mut scene.steps[0].measure {
        hold.pressure_delta = 1_000.0;
    }
    let tree = replay_tree(&mut session, &scene, None).unwrap();
    assert!(tree.require_no_failure().is_err(), "persisted weak hold must not reuse acceptance");
}
