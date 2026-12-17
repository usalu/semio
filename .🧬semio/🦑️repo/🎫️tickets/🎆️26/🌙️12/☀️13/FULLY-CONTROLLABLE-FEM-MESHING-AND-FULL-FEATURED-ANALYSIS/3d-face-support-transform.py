from pathlib import Path
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🧭️gumball')
p=b/'🦀️.rs'; s=p.read_text(encoding='utf-8-sig'); a='            if supports.contains(support.id.as_str()) { nodes.insert(support.node_id.as_str()); }'; z='''            if supports.contains(support.id.as_str()) {
                if let Some(node) = support.node_reference() { nodes.insert(node); }
                if let Some(solid) = support.solid_reference() { solids.insert(solid); }
            }'''; assert a in s; p.write_text(s.replace(a,z,1),encoding='utf-8')
p=b/'🧪️tests/🧫️fixtures/🎯️projection/🔣️.json'; s=p.read_text(encoding='utf-8'); s=s.replace('  "pivot": [511.5, 0.0, 0.0]','  "pivot": [511.5, 0.0, 0.0],\n  "faceSupport": { "id": "face-projection", "solidId": "sol1", "face": 0, "translation": [2, 3, 0] }'); p.write_text(s,encoding='utf-8')
p=b/'🧪️tests/🔬️unit/🦀️.rs'; s=p.read_text(encoding='utf-8-sig'); anchor='/// 🧮️ Repeated opaque identities'; idx=s.index(anchor); test='''#[test]
fn a_selected_face_support_moves_its_host_solid() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️projection/🔣️.json")).unwrap();
    let face = &fixture["faceSupport"];
    let mut value = demo().to_reference();
    let mut support = value.supports[0].clone();
    support.id = face["id"].as_str().unwrap().into();
    support.node_id.clear();
    support.face.solid_id = face["solidId"].as_str().unwrap().into();
    support.face.index = face["face"].as_u64().unwrap() as usize;
    value.supports.push(support.clone());
    let doc = Retiring::new(Fem3dSnapshot::from_reference(value).expect("face support snapshot"));
    let selection = targets(&[("support", support.id.as_str())]);
    let resolved = fem3d_transform_targets(&doc, &selection);
    assert!(resolved.node_ids.is_empty());
    assert_eq!(resolved.solid_ids, ids(&[support.face.solid_id.as_str()]));
    let delta = &face["translation"];
    let tick = fem3d_gumball_tick(&doc, &selection, Fem3dGumballMotion::Translate { dx: delta[0].as_f64().unwrap(), dy: delta[1].as_f64().unwrap(), dz: delta[2].as_f64().unwrap() }).expect("face resolves to solid");
    let after = moved(&doc, tick);
    let before_solid = doc.solids.iter().find(|solid| solid.id == support.face.solid_id).unwrap();
    let after_solid = after.solids.iter().find(|solid| solid.id == support.face.solid_id).unwrap();
    assert_eq!(after_solid.outline[0], [before_solid.outline[0][0] + 2.0, before_solid.outline[0][1] + 3.0]);
    assert_eq!(after.supports.iter().find(|row| row.id == support.id).unwrap(), &support);
}

'''; p.write_text(s[:idx]+test+s[idx:],encoding='utf-8')
