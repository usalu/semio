from pathlib import Path
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh')
p=b/'🧪️tests/🧫️fixtures/🧭️intent/🔣️.json'; s=p.read_text(encoding='utf-8'); i=s.rfind('}'); s=s[:i].rstrip()+',\n  "pointMotions": [ { "angle": 1.5707963267948966, "sx": 1, "sy": 1, "position": [-1, 1, 1] }, { "angle": 0, "sx": 2, "sy": 3, "position": [2, 3, 1] } ]\n'+s[i:]; p.write_text(s,encoding='utf-8')
p=b/'🧬️schema/🧬️mutations/🧭️move-selection/🧪️tests/🔬️unit/🦀️.rs'; s=p.read_text(encoding='utf-8'); s+='''
#[test]
fn attached_point_rotation_scaling_and_refusal_are_atomic() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
    let vector = fixture();
    let mut base: Fem3dSnapshotValue = decode(&vector, "base");
    base.load_cases.push(decode(&vector, "pointCase"));
    for scenario in vector.get("pointMotions").unwrap().as_array().unwrap() {
        let Fem3dMutation::MoveSelection(mut leaf) = decode(&vector, "move") else { panic!("move vector") };
        leaf.point_load_ids.push("p".into());
        leaf.dx = 0.0;
        leaf.angle = decode(scenario, "angle");
        leaf.sx = decode(scenario, "sx");
        leaf.sy = decode(scenario, "sy");
        let operation = Fem3dMutation::MoveSelection(leaf);
        let moved = apply(&base, &operation);
        let FemLoad::Point { x, y, z, fx, fy, fz, .. } = moved.load_cases[0].loads[0] else { panic!("point") };
        let expected: [f64; 3] = decode(scenario, "position");
        for (actual, expected) in [x, y, z].into_iter().zip(expected) { assert!((actual - expected).abs() < 1e-12); }
        assert_eq!([fx, fy, fz], [10.0, 20.0, 30.0]);
        let restored = operation.inverse(&base).unwrap().iter().rev().fold(moved, |state, event| apply(&state, event));
        assert_eq!(restored, base);
    }
    let Fem3dMutation::MoveSelection(mut leaf) = decode(&vector, "move") else { panic!("move vector") };
    leaf.point_load_ids.push("p".into());
    leaf.dx = f64::MAX;
    if let FemLoad::Point { x, .. } = &mut base.load_cases[0].loads[0] { *x = f64::MAX; }
    let operation = Fem3dMutation::MoveSelection(leaf);
    assert_eq!(operation.diff(&base).diff(), &Default::default());
    assert!(operation.inverse(&base).unwrap().is_empty());
}
'''; p.write_text(s,encoding='utf-8')
