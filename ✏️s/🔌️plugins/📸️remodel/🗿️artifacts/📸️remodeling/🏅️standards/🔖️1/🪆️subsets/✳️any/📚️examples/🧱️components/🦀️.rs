//! 🧱️ Authored schematic building component geometry, in metres.

/// 🏘️ Original authored example, retaining shared glTF mesh references.
pub const TWO_DWELLINGS_SOURCE_GLB: &[u8] = include_bytes!("🏠️two-dwellings-source.glb");

/// 🧱️ Axis-aligned solids for each original schematic preview.
pub fn solids(id: &str) -> Option<&'static [[[f32; 3]; 2]]> {
    match id {
        "authored-window" => Some(&[
            [[-0.6,-0.06,0.0],[-0.52,0.06,1.2]], [[0.52,-0.06,0.0],[0.6,0.06,1.2]],
            [[-0.52,-0.06,0.0],[0.52,0.06,0.08]], [[-0.52,-0.06,1.12],[0.52,0.06,1.2]],
            [[-0.04,-0.04,0.08],[0.04,0.04,1.12]],
        ]),
        "authored-door" => Some(&[
            [[-0.45,-0.06,0.0],[-0.38,0.06,2.1]], [[0.38,-0.06,0.0],[0.45,0.06,2.1]],
            [[-0.38,-0.06,2.03],[0.38,0.06,2.1]], [[-0.38,-0.025,0.0],[0.38,0.025,2.03]],
        ]),
        "authored-timber-wall" => Some(&[
            [[-1.2,-0.12,0.0],[1.2,0.12,0.12]], [[-1.2,-0.12,2.28],[1.2,0.12,2.4]],
            [[-1.2,-0.12,0.12],[-1.08,0.12,2.28]], [[-0.64,-0.12,0.12],[-0.52,0.12,2.28]],
            [[-0.06,-0.12,0.12],[0.06,0.12,2.28]], [[0.52,-0.12,0.12],[0.64,0.12,2.28]],
            [[1.08,-0.12,0.12],[1.2,0.12,2.28]],
        ]),
        "authored-ribbed-plate" => Some(&[
            [[-1.0,-0.6,0.0],[1.0,0.6,0.08]], [[-0.8,-0.6,0.08],[-0.68,0.6,0.24]],
            [[-0.36,-0.6,0.08],[-0.24,0.6,0.24]], [[0.24,-0.6,0.08],[0.36,0.6,0.24]],
            [[0.68,-0.6,0.08],[0.8,0.6,0.24]],
        ]),
        _ => None,
    }
}

/// 🧩️ One occurrence of a reusable authored component in world metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub id: String,
    pub component: String,
    pub translation: [f32; 3],
    pub quarter_turn: bool,
}

/// 🏘️ Source instances for a schematic or one identity instance for an isolated component.
pub fn instances(id: &str) -> Option<Vec<Instance>> {
    if solids(id).is_some() {
        return Some(vec![Instance { id: id.into(), component: id.into(), translation: [0.0; 3], quarter_turn: false }]);
    }
    if id != "authored-two-dwellings" { return None; }
    let source: serde_json::Value = serde_json::from_str(include_str!("🏠️two-dwellings.json")).ok()?;
    if source["schema"].as_str()? != "remodeling.component-assembly.v1" { return None; }
    source["instances"].as_array()?.iter().map(|item| {
        let id = item["id"].as_str()?;
        let component = item["component"].as_str()?;
        solids(component)?;
        let v = item["translation"].as_array()?;
        if v.len() != 3 { return None; }
        let translation = [v[0].as_f64()? as f32, v[1].as_f64()? as f32, v[2].as_f64()? as f32];
        if !translation.iter().all(|n| n.is_finite()) { return None; }
        let quarter_turn = match item["quarterTurn"].as_u64()? { 0 => false, 1 => true, _ => return None };
        Some(Instance { id: id.into(), component: component.into(), translation, quarter_turn })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_reuses_the_shared_components() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../✏️editor/📚️examples/🧪️tests/🧫️picker/🔣️.json")).unwrap();
        let expected = fixture["components"].as_array().unwrap().iter().find(|row| row["id"] == "authored-two-dwellings").unwrap();
        let items = instances("authored-two-dwellings").unwrap();
        let counts = expected["instances"].as_object().unwrap();
        assert_eq!(items.len(), counts.values().map(|value| value.as_u64().unwrap() as usize).sum());
        for (id, count) in counts {
            assert_eq!(items.iter().filter(|item| &item.component == id).count(), count.as_u64().unwrap() as usize);
        }
        assert!(items.iter().all(|item| solids(&item.component).is_some()));
    }
}
