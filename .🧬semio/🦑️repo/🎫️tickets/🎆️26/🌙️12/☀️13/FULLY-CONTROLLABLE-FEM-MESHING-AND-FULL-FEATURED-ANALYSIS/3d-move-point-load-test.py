from pathlib import Path
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🕸️mesh')
p=b/'🧪️tests/🧫️fixtures/🧭️intent/🔣️.json'; s=p.read_text(encoding='utf-8'); i=s.rfind('}'); s=s[:i].rstrip() + ',\n  "pointCase": { "id": "lc", "name": "Case", "selfWeight": false, "loads": [{ "kind": "point", "id": "p", "solidId": "slab", "x": 1, "y": 1, "z": 1, "fx": 10, "fy": 20, "fz": 30 }] },\n  "movedPoint": { "kind": "point", "id": "p", "solidId": "slab", "x": 5, "y": 1, "z": 1, "fx": 10, "fy": 20, "fz": 30 }\n' + s[i:]; p.write_text(s,encoding='utf-8')
p=b/'🧬️schema/🧬️mutations/🧭️move-selection/🧪️tests/🔬️unit/🦀️.rs'; s=p.read_text(encoding='utf-8'); s+='''
#[test]
fn attached_point_follows_solid_and_exact_inverse_preserves_force() {
    let vector = fixture();
    let mut base: Fem3dSnapshotValue = decode(&vector, "base");
    base.load_cases.push(decode(&vector, "pointCase"));
    let Fem3dMutation::MoveSelection(mut leaf) = decode(&vector, "move") else { panic!("move vector") };
    leaf.point_load_ids.push("p".into());
    let operation = Fem3dMutation::MoveSelection(leaf.clone());
    let moved = apply(&base, &operation);
    assert_same(&moved.load_cases[0].loads[0].to_value(), vector.get("movedPoint").unwrap());
    let inverse = operation.inverse(&base).unwrap();
    assert_eq!(inverse.len(), 3);
    let restored = inverse.iter().rev().fold(moved.clone(), |state, event| apply(&state, event));
    assert_eq!(restored, base);
    assert_eq!(apply(&restored, &operation), moved);
    leaf.point_load_ids.clear();
    let stale = Fem3dMutation::MoveSelection(leaf);
    assert_eq!(stale.diff(&base).diff(), &Default::default());
    assert!(stale.inverse(&base).unwrap().is_empty());
}
'''; p.write_text(s,encoding='utf-8')
