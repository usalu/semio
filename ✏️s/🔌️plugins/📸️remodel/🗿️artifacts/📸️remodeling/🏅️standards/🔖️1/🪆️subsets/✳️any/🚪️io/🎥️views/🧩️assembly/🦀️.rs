//! 🧩️ Bounded World3d projection of one complete reusable assembly.
use super::{remodeling_compose_wxyz, remodeling_display_mesh, remodeling_mesh_data_json, RemodelingDisplay};
use semio_plugin::{SceneContent, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{resolve_bounded_remodeling_mesh, Placement, RegionBox, RemodelingSnapshot};

/// 🧩️ World3d resources and instances for a reusable assembly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemodelingAssemblyProjection { pub meshes: Vec<String>, pub instances: Vec<String>, pub bounds: ([f64; 3], [f64; 3]) }

/// 🧱️ Projects complete bounded definitions and occurrences, or leaves the result mesh as fallback.
pub fn remodeling_assembly_scene(scene: &RemodelingSnapshot, display: RemodelingDisplay, by_content: bool, content: &mut SceneContent, selected: Option<&str>) -> UiAssemblyResult<Option<RemodelingAssemblyProjection>> {
    let Some(assembly) = scene.component_assembly.as_ref() else { return Ok(None) };
    if assembly.components.is_empty() || assembly.instances.is_empty() || assembly.components.len() > 64 || assembly.instances.len() > 256 { return Ok(None); }
    if !scene.placement.translation.iter().chain(&scene.placement.rotation_wxyz).chain([&scene.placement.scale]).all(|value| value.is_finite()) || scene.placement.scale == 0.0 { return Ok(None); }
    let limit = if by_content { 2 * 1024 * 1024 } else { 96 * 1024 };
    let mut bytes = 0usize;
    for component in &assembly.components {
        let Some(artifact) = scene.durable_artifacts.get(&component.mesh.child_id) else { return Ok(None) };
        for chunk in &artifact.chunks {
            let Some(total) = bytes.checked_add(chunk.0.len()).filter(|total| *total <= limit) else { return Ok(None) };
            bytes = total;
        }
    }
    if assembly.validate_references(&scene.durable_artifacts).is_err() { return Ok(None); }
    let mut meshes = Vec::with_capacity(assembly.components.len());
    let mut bounds_by_component = std::collections::BTreeMap::new();
    for component in &assembly.components {
        let Some(mut mesh) = resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &component.mesh) else { return Ok(None) };
        let mut local = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for point in mesh.positions.as_chunks::<3>().0 {
            for axis in 0..3 {
                local.0[axis] = local.0[axis].min(f64::from(point[axis]));
                local.1[axis] = local.1[axis].max(f64::from(point[axis]));
            }
        }
        bounds_by_component.insert(component.id.as_str(), local);
        remodeling_display_mesh(&mut mesh, display);
        let data = remodeling_mesh_data_json(&mesh);
        let Some(total) = bytes.checked_add(data.len()).filter(|total| *total <= limit) else { return Ok(None) };
        bytes = total;
        meshes.push((format!("remodeling-component:{}", component.id), data));
    }
    let mut instances = Vec::with_capacity(assembly.instances.len());
    let mut bounds = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for instance in &assembly.instances {
        let position = scene.placement.world(instance.translation);
        let rotation = remodeling_compose_wxyz(scene.placement.rotation_wxyz, instance.rotation_wxyz);
        let scale = instance.scale.map(|value| value * scene.placement.scale);
        if !position.iter().chain(&rotation).chain(&scale).all(|value| value.is_finite()) || scale.contains(&0.0) { return Ok(None); }
        let (low, high) = bounds_by_component[instance.component_id.as_str()];
        let center = std::array::from_fn(|axis| (low[axis] + high[axis]) * instance.scale[axis] * 0.5);
        let placement = Placement { scale: 1.0, rotation_wxyz: instance.rotation_wxyz, translation: instance.translation };
        let local = RegionBox {
            center: placement.world(center), rotation_wxyz: instance.rotation_wxyz,
            half_extents: std::array::from_fn(|axis| (high[axis] - low[axis]) * instance.scale[axis].abs() * 0.5),
        };
        for point in local.world_corners(&scene.placement) {
            if !point.iter().all(|coordinate| (*coordinate as f32).is_finite()) { return Ok(None); }
            for axis in 0..3 {
                bounds.0[axis] = bounds.0[axis].min(point[axis]);
                bounds.1[axis] = bounds.1[axis].max(point[axis]);
            }
        }
        let [w, x, y, z] = rotation;
        instances.push(serde_json::json!({"id":format!("remodeling-instance:{}",instance.id),"meshId":format!("remodeling-component:{}",instance.component_id),"position":position,"rotation":[x,y,z,w],"scale":scale,"selected":selected == Some(instance.id.as_str()),"hovered":false}).to_string());
    }
    let mut projected = Vec::with_capacity(meshes.len());
    for (id, data) in meshes {
        let id = serde_json::to_string(&id).expect("component id serializes");
        if by_content {
            let key = content.insert(data.into())?;
            projected.push(format!(r#"{{"id":{id},"content":{}}}"#, serde_json::to_string(&key).expect("content key serializes")));
        } else {
            projected.push(format!(r#"{{"id":{id},"data":{data}}}"#));
        }
    }
    Ok(Some(RemodelingAssemblyProjection { meshes: projected, instances, bounds }))
}
