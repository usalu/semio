//! 🧬️ Routes only the edited instance through an exact preview mesh generation.

use semio_ui_prepared::PreparedMeshPreviewIdentity;
use ui_scene::math::{Instance3d, SceneDraw3d, SceneMaterialDraw3d};

pub(super) fn retarget_draws(draws: &mut Vec<SceneDraw3d>, identity: &PreparedMeshPreviewIdentity, instance_id: &str) {
    let count = draws.len();
    for index in 0..count {
        let draw = &mut draws[index];
        if !matches_base(identity, &draw.mesh_key, draw.mesh_version) { continue; }
        let Some(instance) = take_instance(&mut draw.instances, instance_id) else { continue; };
        let key = identity.key().to_owned();
        if draw.instances.is_empty() {
            draw.mesh_key = key;
            draw.mesh_version = identity.version();
            draw.instances.push(instance);
        } else {
            let alias = SceneDraw3d { mesh_key: key, mesh_version: identity.version(), instances: vec![instance], shadow_role: draw.shadow_role };
            draws.push(alias);
        }
    }
}

pub(super) fn retarget_material_draws(draws: &mut Vec<SceneMaterialDraw3d>, identity: &PreparedMeshPreviewIdentity, instance_id: &str) {
    for index in (0..draws.len()).rev() {
        let draw = &mut draws[index];
        if !matches_base(identity, &draw.mesh_key, draw.mesh_version) { continue; }
        let Some(position) = draw.instances.iter().position(|instance| instance.id == instance_id) else { continue; };
        if draw.instances.len() == 1 {
            draw.mesh_key = identity.key().to_owned();
            draw.mesh_version = identity.version();
            continue;
        }
        let instance = draw.instances.remove(position);
        let suffix = draw.instances.split_off(position);
        let alias = SceneMaterialDraw3d {
            mesh_key: identity.key().to_owned(), mesh_version: identity.version(), first_index: draw.first_index, index_count: draw.index_count,
            instances: vec![instance], material: draw.material.clone(), translucent: draw.translucent,
        };
        if draw.instances.is_empty() {
            draw.instances = suffix;
            draws.insert(index, alias);
        } else if suffix.is_empty() {
            draws.insert(index + 1, alias);
        } else {
            let tail = SceneMaterialDraw3d {
                mesh_key: draw.mesh_key.clone(), mesh_version: draw.mesh_version, first_index: draw.first_index, index_count: draw.index_count,
                instances: suffix, material: draw.material.clone(), translucent: draw.translucent,
            };
            drop(draws.splice(index + 1..index + 1, [alias, tail]));
        }
    }
}

fn matches_base(identity: &PreparedMeshPreviewIdentity, key: &str, version: u64) -> bool {
    identity.base_key() == key && identity.base_version() == version
}

fn take_instance(instances: &mut Vec<Instance3d>, instance_id: &str) -> Option<Instance3d> {
    let index = instances.iter().position(|instance| instance.id == instance_id)?;
    Some(instances.swap_remove(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn exact_preview_alias_preserves_shared_instances_and_materials() {
        let cases: Value = serde_json::from_str(include_str!("component-preview-draws.json")).unwrap();
        let base = &cases["base"];
        let alias = &cases["alias"];
        let identity = PreparedMeshPreviewIdentity::new(alias["key"].as_str().unwrap(), alias["version"].as_u64().unwrap(), base["key"].as_str().unwrap(), base["version"].as_u64().unwrap()).unwrap();
        let target = cases["target"].as_str().unwrap();
        for row in cases["rows"].as_array().unwrap() {
            let ids = |key: &str| row[key].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            let instance_rows = ids("instances").into_iter().map(|id| Instance3d { id, model: ui_scene::math::Mat4::identity(), component_source: None, color: [1.0; 4], selected: false, hovered: false, material: Default::default() }).collect::<Vec<_>>();
            let key = row["key"].as_str().unwrap().to_owned();
            let version = row["version"].as_u64().unwrap();
            let material = ui_scene::math::SceneMaterialKind3d::Painted { texture_key: row["material"].as_str().unwrap().to_owned() };
            let mut plain = vec![SceneDraw3d { mesh_key: key.clone(), mesh_version: version, instances: instance_rows.clone(), shadow_role: Default::default() }];
            let mut paint = vec![SceneMaterialDraw3d { mesh_key: key, mesh_version: version, instances: instance_rows, first_index: 3, index_count: 21, translucent: true, material: material.clone() }];
            retarget_draws(&mut plain, &identity, target);
            retarget_material_draws(&mut paint, &identity, target);
            let mut actual_base = Vec::new();
            let mut actual_preview = Vec::new();
            for draw in plain {
                let output = if draw.mesh_key == identity.key() && draw.mesh_version == identity.version() { &mut actual_preview } else { &mut actual_base };
                output.extend(draw.instances.into_iter().map(|instance| instance.id));
            }
            actual_base.sort();
            let mut expected_base = ids("expectedBase");
            expected_base.sort();
            assert_eq!(actual_base, expected_base);
            assert_eq!(actual_preview, ids("expectedPreview"));
            let paint_order: Vec<_> = paint.iter().flat_map(|draw| draw.instances.iter().map(|instance| instance.id.clone())).collect();
            assert_eq!(paint_order, ids("instances"));
            let mut paint_base = Vec::new();
            let mut paint_preview = Vec::new();
            for draw in paint {
                assert_eq!((draw.first_index, draw.index_count, draw.translucent, &draw.material), (3, 21, true, &material));
                let output = if draw.mesh_key == identity.key() && draw.mesh_version == identity.version() { &mut paint_preview } else { &mut paint_base };
                output.extend(draw.instances.into_iter().map(|instance| instance.id));
            }
            assert_eq!((paint_base, paint_preview), (ids("expectedBase"), actual_preview));
        }
    }
}
