//! 🎚️ Typed edits of textures, samplers, cameras, lights, animations and the asset information, one field per command.

use crate::viewer::gltf::surface::faults::refuse;
use super::records::{lights, member, set_lights, with_member};
use super::{composed, variants, index_arg, linear_of_hex, number, string, Fault, GltfMutation};
use crate::viewer::gltf::surface::entity_index;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations as kinds;

fn positive(args: &DslValue) -> Result<f64, Fault> {
    number(args, "value").filter(|value| *value > 0.0).ok_or_else(|| refuse("a positive number is required"))
}

fn optional_positive(args: &DslValue) -> Result<Option<f64>, Fault> {
    if string(args, "value").is_some_and(|text| text.trim().is_empty()) {
        return Ok(None);
    }
    positive(args).map(Some)
}

fn reference(args: &DslValue, count: usize) -> Result<Option<usize>, Fault> {
    let text = string(args, "value").map(str::trim);
    if text.is_some_and(str::is_empty) {
        return Ok(None);
    }
    number(args, "value").filter(|value| value.fract() == 0.0 && *value >= 0.0 && (*value as usize) < count).map(|value| Some(value as usize)).ok_or_else(|| refuse("the number names no entry"))
}

fn optional_text(args: &DslValue) -> Option<String> {
    string(args, "value").map(str::to_string).filter(|value| !value.is_empty())
}

fn texture(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<GltfMutation, Fault> {
    let current = document.textures.get(index).ok_or_else(|| refuse("the texture does not exist"))?;
    let (mut name, mut source, mut sampler) = (current.name.clone(), current.source, current.sampler);
    match field {
        "name" => name = optional_text(args),
        "source" => source = reference(args, document.images.len())?,
        "sampler" => sampler = reference(args, document.samplers.len())?,
        _ => return Err(refuse("unknown texture field")),
    }
    Ok(kinds::change_texture::mutation(kinds::change_texture::GltfChangeTexturePayload { restoring: false, texture: index, name, source, sampler }))
}

fn sampler(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<GltfMutation, Fault> {
    let current = document.samplers.get(index).ok_or_else(|| refuse("the sampler does not exist"))?;
    let (mut name, mut mag_filter, mut min_filter, mut wrap_s, mut wrap_t) = (current.name.clone(), current.mag_filter, current.min_filter, current.wrap_s, current.wrap_t);
    let code = |allowed: &[u64]| number(args, "value").filter(|value| value.fract() == 0.0).map(|value| value as u64).filter(|value| allowed.contains(value)).ok_or_else(|| refuse("the value is out of range"));
    match field {
        "name" => name = optional_text(args),
        "magFilter" => mag_filter = Some(code(&[9728, 9729])?),
        "minFilter" => min_filter = Some(code(&[9728, 9729, 9984, 9985, 9986, 9987])?),
        "wrapS" => wrap_s = code(&[33071, 33648, 10497])?,
        "wrapT" => wrap_t = code(&[33071, 33648, 10497])?,
        _ => return Err(refuse("unknown sampler field")),
    }
    Ok(kinds::change_sampler::mutation(kinds::change_sampler::GltfChangeSamplerPayload { sampler: index, name, mag_filter, min_filter, wrap_s, wrap_t }))
}

fn camera(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<GltfMutation, Fault> {
    let current = document.cameras.get(index).ok_or_else(|| refuse("the camera does not exist"))?;
    let (mut name, mut projection) = (current.name.clone(), current.projection.clone());
    match (&mut projection, field) {
        (_, "name") => name = optional_text(args),
        (GltfCameraProjection::Perspective(lens), "yfov") => lens.yfov = positive(args)?.min(179.0).to_radians(),
        (GltfCameraProjection::Perspective(lens), "znear") => lens.znear = positive(args)?,
        (GltfCameraProjection::Perspective(lens), "zfar") => lens.zfar = optional_positive(args)?,
        (GltfCameraProjection::Perspective(lens), "aspectRatio") => lens.aspect_ratio = optional_positive(args)?,
        (GltfCameraProjection::Orthographic(lens), "xmag") => lens.xmag = positive(args)?,
        (GltfCameraProjection::Orthographic(lens), "ymag") => lens.ymag = positive(args)?,
        (GltfCameraProjection::Orthographic(lens), "znear") => lens.znear = number(args, "value").filter(|value| *value >= 0.0).ok_or_else(|| refuse("a number of zero or more is required"))?,
        (GltfCameraProjection::Orthographic(lens), "zfar") => lens.zfar = positive(args)?,
        _ => return Err(refuse("unknown camera field")),
    }
    let planes = match &projection {
        GltfCameraProjection::Perspective(lens) => lens.zfar.map(|far| (lens.znear, far)),
        GltfCameraProjection::Orthographic(lens) => Some((lens.znear, lens.zfar)),
    };
    if field != "name" && planes.is_some_and(|(near, far)| far <= near) {
        return Err(refuse("the far plane lies beyond the near plane"));
    }
    Ok(kinds::change_camera::mutation(kinds::change_camera::GltfChangeCameraPayload { camera: index, name, projection }))
}

fn light(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<GltfMutation, Fault> {
    let mut all = lights(document);
    let current = all.get(index).cloned().ok_or_else(|| refuse("the light does not exist"))?;
    let value = || number(args, "value").filter(|value| *value >= 0.0).ok_or_else(|| refuse("a number of zero or more is required"));
    all[index] = match field {
        "name" => with_member(Some(&current), "name", GltfJson::String(optional_text(args).unwrap_or_default())),
        "color" => with_member(Some(&current), "color", GltfJson::Array(linear_of_hex(string(args, "value").unwrap_or_default())?.into_iter().map(GltfJson::Number).collect())),
        "intensity" => with_member(Some(&current), "intensity", GltfJson::Number(value()?)),
        "range" => with_member(Some(&current), "range", GltfJson::Number(positive(args)?)),
        "innerConeAngle" | "outerConeAngle" => {
            let angle = value()?.min(89.9).to_radians();
            let cone = |key: &str, default: f64| match member(&current, "spot").and_then(|spot| member(spot, key)) {
                Some(GltfJson::Number(value)) => *value,
                _ => default,
            };
            let (inner, outer) = if field == "innerConeAngle" { (angle, cone("outerConeAngle", std::f64::consts::FRAC_PI_4)) } else { (cone("innerConeAngle", 0.0), angle) };
            if inner >= outer {
                return Err(refuse("the inner cone lies inside the outer cone"));
            }
            let spot = with_member(member(&current, "spot"), field, GltfJson::Number(angle));
            with_member(Some(&current), "spot", spot)
        }
        _ => return Err(refuse("unknown light field")),
    };
    Ok(set_lights(document, all))
}

fn animation(snapshot: &GltfSnapshot, index: usize, field: &str, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let document = &snapshot.document;
    let current = document.animations.get(index).ok_or_else(|| refuse("the animation does not exist"))?;
    if field == "name" {
        return Ok(vec![kinds::change_animation_name::mutation(kinds::change_animation_name::GltfChangeAnimationNamePayload { animation: index, value: optional_text(args) })]);
    }
    let row = index_arg(args, "row")?.ok_or_else(|| refuse("a row is required"))?;
    match field {
        "interpolation" => {
            let interpolation = match string(args, "value") {
                Some("LINEAR") => GltfInterpolation::Linear,
                Some("STEP") => GltfInterpolation::Step,
                Some("CUBICSPLINE") => GltfInterpolation::CubicSpline,
                _ => return Err(refuse("unknown interpolation")),
            };
            composed(kinds::composite::set_animation_interpolation(snapshot, index, row, interpolation))
        }
        "target" => {
            let channel = current.channels.get(row).ok_or_else(|| refuse("the channel does not exist"))?;
            let node = reference(args, document.nodes.len())?;
            if channel.target.node == node {
                return Ok(Vec::new());
            }
            if let Some(target) = node {
                let record = &document.nodes[target];
                if record.matrix.is_some() {
                    return Err(refuse("convert the target node's matrix to TRS before animating it"));
                }
                if channel.target.path == GltfAnimationPath::Weights {
                    let width = kinds::composite::animation_track_layout(document, index, channel.sampler)
                        .map_err(|_| refuse("the morph animation has invalid samples"))?.components;
                    let mesh = record.mesh.and_then(|mesh| document.meshes.get(mesh))
                        .ok_or_else(|| refuse("the target node has no morph targets"))?;
                    if mesh.primitives.is_empty() || mesh.primitives.iter().any(|primitive| primitive.targets.len() != width) {
                        return Err(refuse("the target mesh has a different number of morph targets"));
                    }
                }
            }
            if node.is_some() && current.channels.iter().enumerate().any(|(other, entry)| other != row && entry.target.node == node && entry.target.path == channel.target.path) {
                return Err(refuse("another channel already animates that property of the node"));
            }
            Ok(vec![kinds::change_animation_channel::mutation(kinds::change_animation_channel::GltfChangeAnimationChannelPayload { restoring: false, animation: index, channel: row, sampler: channel.sampler, node, path: channel.target.path })])
        }
        "keyTime" | "keyValue" | "keyIncomingTangent" | "keyOutgoingTangent" => {
            use kinds::composite::GltfAnimationKeyframeField::*;
            let edit = match field {
                "keyTime" => Time,
                "keyValue" => Value,
                "keyIncomingTangent" => IncomingTangent,
                _ => OutgoingTangent,
            };
            let key = index_arg(args, "key")?.ok_or_else(|| refuse("a keyframe is required"))?;
            let component = if edit == Time { 0 } else { index_arg(args, "component")?.ok_or_else(|| refuse("a component is required"))? };
            let value = number(args, "value").ok_or_else(|| refuse("a number is required"))?;
            composed(kinds::composite::set_animation_keyframe(snapshot, index, row, key, component, edit, value))
        }
        "keyDuplicate" | "keyRemove" => {
            use kinds::composite::GltfAnimationKeyframeChange::{Duplicate, Remove};
            let key = index_arg(args, "key")?.ok_or_else(|| refuse("a keyframe is required"))?;
            let change = if field == "keyDuplicate" { Duplicate } else { Remove };
            composed(kinds::composite::change_animation_key_count(snapshot, index, row, key, change))
        }
        _ => Err(refuse("unknown animation field")),
    }
}

/// 🫳️ The names `mesh.extras.targetNames` gives the morph targets, numbered where it names none.
pub fn target_names(mesh: &GltfMesh) -> Vec<Option<String>> {
    let names = match mesh.extras.as_ref().and_then(|extras| member(extras, "targetNames")) {
        Some(GltfJson::Array(names)) => names.as_slice(),
        _ => &[],
    };
    (0..target_count(mesh)).map(|at| match names.get(at) { Some(GltfJson::String(name)) if !name.is_empty() => Some(name.clone()), _ => None }).collect()
}

fn target_count(mesh: &GltfMesh) -> usize {
    mesh.primitives.first().map_or(0, |primitive| primitive.targets.len())
}

/// ⚖️ The weights a node or, without one, a mesh shows: the node's own before the mesh's, zero where neither has one.
pub fn shown_weights(document: &GltfDocument, node: Option<usize>, mesh: usize) -> Vec<f64> {
    let Some(record) = document.meshes.get(mesh) else { return Vec::new() };
    let own = node.and_then(|node| document.nodes.get(node)).map(|node| &node.weights).filter(|weights| !weights.is_empty());
    let mut weights = own.unwrap_or(&record.weights).clone();
    weights.resize(target_count(record), 0.0);
    weights
}

fn weight(document: &GltfDocument, node: Option<usize>, mesh: usize, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let mut weights = shown_weights(document, node, mesh);
    let at = index_arg(args, "row")?.filter(|row| *row < weights.len()).ok_or_else(|| refuse("the number names no entry"))?;
    weights[at] = number(args, "value").filter(|value| value.is_finite()).ok_or_else(|| refuse("a number is required"))?;
    Ok(vec![match node {
        Some(node) => kinds::change_node_morph_weights::mutation(kinds::change_node_morph_weights::GltfChangeNodeMorphWeightsPayload { node, weights }),
        None => kinds::change_mesh_morph_weights::mutation(kinds::change_mesh_morph_weights::GltfChangeMeshMorphWeightsPayload { mesh, weights }),
    }])
}

/// 🎚️ Sets `field` of the entity `id` names.
pub fn set_property(snapshot: &GltfSnapshot, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let document = &snapshot.document;
    let id = string(args, "id").ok_or_else(|| refuse("an id is required"))?;
    let field = string(args, "field").ok_or_else(|| refuse("a field is required"))?;
    if field == "weight" {
        if let Some(node) = entity_index(id, "node") {
            let mesh = document.nodes.get(node).and_then(|node| node.mesh).ok_or_else(|| refuse("the target node has no morph targets"))?;
            return weight(document, Some(node), mesh, args);
        }
        let mesh = entity_index(id, "mesh").ok_or_else(|| refuse("the target node has no morph targets"))?;
        return weight(document, None, mesh, args);
    }
    if let Some(index) = entity_index(id, "variant") {
        return variants::change(document, index, field, args);
    }
    if let Some(index) = entity_index(id, "texture") {
        return Ok(vec![texture(document, index, field, args)?]);
    }
    if let Some(index) = entity_index(id, "sampler") {
        return Ok(vec![sampler(document, index, field, args)?]);
    }
    if let Some(index) = entity_index(id, "camera") {
        return Ok(vec![camera(document, index, field, args)?]);
    }
    if let Some(index) = entity_index(id, "light") {
        return Ok(vec![light(document, index, field, args)?]);
    }
    if let Some(index) = entity_index(id, "animation") {
        return animation(snapshot, index, field, args);
    }
    if entity_index(id, "asset").is_some() {
        let asset = &document.asset;
        let (mut generator, mut copyright) = (asset.generator.clone(), asset.copyright.clone());
        match field {
            "generator" => generator = optional_text(args),
            "copyright" => copyright = optional_text(args),
            _ => return Err(refuse("unknown asset field")),
        }
        return Ok(vec![kinds::change_asset_descriptive_metadata::mutation(kinds::change_asset_descriptive_metadata::GltfChangeAssetDescriptiveMetadataPayload { generator, copyright, min_version: asset.min_version.clone() })]);
    }
    Err(refuse("this entity has no editable fields"))
}
