//! 🧩️ Material extension fields, the core and extension texture slots with their `KHR_texture_transform`, and the extension declarations each edit keeps in step.

use super::records::{member, with_member};
use super::{index_arg, linear_of_hex, member_bool, number, string, unit, Fault, GltfMutation};
use crate::viewer::gltf::surface::faults::refuse;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations as kinds;

pub const UNLIT: &str = "KHR_materials_unlit";
pub const TRANSFORM: &str = "KHR_texture_transform";

/// 🎛️ How an extension member is edited, with the value the extension implies when the member is absent.
#[derive(Clone, Copy, PartialEq)]
pub enum FieldKind {
    Unit(f64),
    Color([f64; 3]),
    Number { default: f64, minimum: f64 },
    Distance,
    Angle,
}

/// 🧩️ The material extensions the inspector edits: field, extension, member and kind.
pub const EXTENSION_FIELDS: &[(&str, &str, &str, FieldKind)] = &[
    ("clearcoat", "KHR_materials_clearcoat", "clearcoatFactor", FieldKind::Unit(0.0)),
    ("clearcoatRoughness", "KHR_materials_clearcoat", "clearcoatRoughnessFactor", FieldKind::Unit(0.0)),
    ("transmission", "KHR_materials_transmission", "transmissionFactor", FieldKind::Unit(0.0)),
    ("specular", "KHR_materials_specular", "specularFactor", FieldKind::Unit(1.0)),
    ("specularColor", "KHR_materials_specular", "specularColorFactor", FieldKind::Color([1.0; 3])),
    ("sheenColor", "KHR_materials_sheen", "sheenColorFactor", FieldKind::Color([0.0; 3])),
    ("sheenRoughness", "KHR_materials_sheen", "sheenRoughnessFactor", FieldKind::Unit(0.0)),
    ("iridescence", "KHR_materials_iridescence", "iridescenceFactor", FieldKind::Unit(0.0)),
    ("iridescenceIor", "KHR_materials_iridescence", "iridescenceIor", FieldKind::Number { default: 1.3, minimum: 1.0 }),
    ("iridescenceThicknessMinimum", "KHR_materials_iridescence", "iridescenceThicknessMinimum", FieldKind::Number { default: 100.0, minimum: 0.0 }),
    ("iridescenceThicknessMaximum", "KHR_materials_iridescence", "iridescenceThicknessMaximum", FieldKind::Number { default: 400.0, minimum: 0.0 }),
    ("anisotropy", "KHR_materials_anisotropy", "anisotropyStrength", FieldKind::Unit(0.0)),
    ("anisotropyRotation", "KHR_materials_anisotropy", "anisotropyRotation", FieldKind::Angle),
    ("thickness", "KHR_materials_volume", "thicknessFactor", FieldKind::Number { default: 0.0, minimum: 0.0 }),
    ("attenuationDistance", "KHR_materials_volume", "attenuationDistance", FieldKind::Distance),
    ("attenuationColor", "KHR_materials_volume", "attenuationColor", FieldKind::Color([1.0; 3])),
    ("dispersion", "KHR_materials_dispersion", "dispersion", FieldKind::Number { default: 0.0, minimum: 0.0 }),
    ("ior", "KHR_materials_ior", "ior", FieldKind::Number { default: 1.5, minimum: 1.0 }),
    ("emissiveStrength", "KHR_materials_emissive_strength", "emissiveStrength", FieldKind::Number { default: 1.0, minimum: 0.0 }),
];

/// 🧵️ The texture slots of a material: slot, extension (empty for the core slots) and member.
pub const TEXTURE_SLOTS: &[(&str, &str, &str)] = &[
    ("baseColor", "", "baseColorTexture"),
    ("metallicRoughness", "", "metallicRoughnessTexture"),
    ("normal", "", "normalTexture"),
    ("occlusion", "", "occlusionTexture"),
    ("emissive", "", "emissiveTexture"),
    ("clearcoat", "KHR_materials_clearcoat", "clearcoatTexture"),
    ("clearcoatRoughness", "KHR_materials_clearcoat", "clearcoatRoughnessTexture"),
    ("clearcoatNormal", "KHR_materials_clearcoat", "clearcoatNormalTexture"),
    ("sheenColor", "KHR_materials_sheen", "sheenColorTexture"),
    ("sheenRoughness", "KHR_materials_sheen", "sheenRoughnessTexture"),
    ("specular", "KHR_materials_specular", "specularTexture"),
    ("specularColor", "KHR_materials_specular", "specularColorTexture"),
    ("transmission", "KHR_materials_transmission", "transmissionTexture"),
    ("thickness", "KHR_materials_volume", "thicknessTexture"),
    ("iridescence", "KHR_materials_iridescence", "iridescenceTexture"),
    ("iridescenceThickness", "KHR_materials_iridescence", "iridescenceThicknessTexture"),
    ("anisotropy", "KHR_materials_anisotropy", "anisotropyTexture"),
];

/// 🖇️ The texture reference of one slot.
pub struct SlotInfo {
    pub index: usize,
    pub tex_coord: u64,
    pub extensions: Option<GltfJson>,
    pub scale: f64,
}

/// 🧭️ The `KHR_texture_transform` of a texture reference, rotation in radians.
pub struct Transform {
    pub offset: [f64; 2],
    pub rotation: f64,
    pub scale: [f64; 2],
}

fn number_of(value: Option<&GltfJson>, default: f64) -> f64 {
    match value {
        Some(GltfJson::Number(value)) => *value,
        _ => default,
    }
}

fn pair(value: Option<&GltfJson>, default: f64) -> [f64; 2] {
    match value {
        Some(GltfJson::Array(parts)) => std::array::from_fn(|at| number_of(parts.get(at), default)),
        _ => [default; 2],
    }
}

/// ✂️ `value` without `key`; `None` when nothing is left.
pub fn without_member(value: Option<&GltfJson>, key: &str) -> Option<GltfJson> {
    let Some(GltfJson::Object(members)) = value else { return None };
    let rest: Vec<_> = members.iter().filter(|(name, _)| name != key).cloned().collect();
    (!rest.is_empty()).then_some(GltfJson::Object(rest))
}

/// 🔎️ The texture `material` holds in `slot`.
pub fn slot_info(material: &GltfMaterial, slot: &str) -> Option<SlotInfo> {
    let plain = |info: &GltfTextureInfo| SlotInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), scale: 1.0 };
    let surface = material.pbr_metallic_roughness.as_ref();
    match slot {
        "baseColor" => surface?.base_color_texture.as_ref().map(plain),
        "metallicRoughness" => surface?.metallic_roughness_texture.as_ref().map(plain),
        "normal" => material.normal_texture.as_ref().map(|info| SlotInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), scale: info.scale }),
        "occlusion" => material.occlusion_texture.as_ref().map(|info| SlotInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), scale: info.strength }),
        "emissive" => material.emissive_texture.as_ref().map(plain),
        _ => {
            let (_, extension, name) = TEXTURE_SLOTS.iter().find(|row| row.0 == slot && !row.1.is_empty())?;
            let info = member(member(material.extensions.as_ref()?, extension)?, name)?;
            let GltfJson::Number(index) = member(info, "index")? else { return None };
            Some(SlotInfo { index: *index as usize, tex_coord: number_of(member(info, "texCoord"), 0.0) as u64, extensions: member(info, "extensions").cloned(), scale: number_of(member(info, "scale"), 1.0) })
        }
    }
}

/// 🧭️ The transform the extensions of a texture reference carry, the identity when they carry none.
pub fn transform_of(extensions: Option<&GltfJson>) -> Transform {
    let record = extensions.and_then(|extensions| member(extensions, TRANSFORM));
    let value = |key| record.and_then(|record| member(record, key));
    Transform { offset: pair(value("offset"), 0.0), rotation: number_of(value("rotation"), 0.0), scale: pair(value("scale"), 1.0) }
}

fn mentions(value: &GltfJson, name: &str) -> bool {
    match value {
        GltfJson::Object(members) => members.iter().any(|(key, value)| key == name || mentions(value, name)),
        GltfJson::Array(values) => values.iter().any(|value| mentions(value, name)),
        _ => false,
    }
}

fn material_uses(material: &GltfMaterial, name: &str) -> bool {
    let surface = material.pbr_metallic_roughness.as_ref();
    let core = [
        surface.and_then(|surface| surface.base_color_texture.as_ref()).and_then(|info| info.extensions.as_ref()),
        surface.and_then(|surface| surface.metallic_roughness_texture.as_ref()).and_then(|info| info.extensions.as_ref()),
        material.normal_texture.as_ref().and_then(|info| info.extensions.as_ref()),
        material.occlusion_texture.as_ref().and_then(|info| info.extensions.as_ref()),
        material.emissive_texture.as_ref().and_then(|info| info.extensions.as_ref()),
    ];
    material.extensions.iter().chain(core.into_iter().flatten()).any(|value| mentions(value, name))
}

/// 📣️ `change` of one material between the declarations it newly needs and the withdrawal of those no material needs any more.
fn declared(document: &GltfDocument, index: usize, after: &GltfMaterial, change: Vec<GltfMutation>) -> Vec<GltfMutation> {
    let before = &document.materials[index];
    let mut names = vec![TRANSFORM.to_string()];
    for material in [before, after] {
        if let Some(GltfJson::Object(members)) = &material.extensions {
            names.extend(members.iter().map(|(name, _)| name.clone()));
        }
    }
    names.sort();
    names.dedup();
    let (mut first, mut last) = (Vec::new(), Vec::new());
    let mut position = document.extensions_used.len();
    for name in names {
        let used = document.extensions_used.contains(&name);
        if material_uses(after, &name) {
            if !used {
                first.push(kinds::add_used_extension::mutation(kinds::add_used_extension::GltfDeclareUsedExtensionPayload { extension: name, position }));
                position += 1;
            }
        } else if used && material_uses(before, &name) && !document.materials.iter().enumerate().any(|(other, material)| other != index && material_uses(material, &name)) {
            if document.extensions_required.contains(&name) {
                last.push(kinds::remove_required_extension::mutation(kinds::remove_required_extension::GltfUnrequireExtensionPayload { extension: name.clone() }));
            }
            last.push(kinds::remove_used_extension::mutation(kinds::remove_used_extension::GltfWithdrawUsedExtensionPayload { extension: name }));
        }
    }
    first.extend(change);
    first.extend(last);
    first
}

fn set_block(document: &GltfDocument, index: usize, extension: &str, block: Option<GltfJson>) -> Vec<GltfMutation> {
    use kinds::change_material_extensions::{GltfChangeMaterialExtensionsPayload, GltfDataPresence};
    let current = document.materials[index].extensions.as_ref();
    let next = match block {
        Some(block) => Some(with_member(current, extension, block)),
        None if current.is_some_and(|current| member(current, extension).is_some()) => without_member(current, extension),
        None => current.cloned(),
    };
    let mut after = document.materials[index].clone();
    after.extensions = next.clone();
    let change = if next.as_ref() == current {
        Vec::new()
    } else {
        let data = next.map_or(GltfDataPresence::Absent, |value| GltfDataPresence::Present { value });
        vec![kinds::change_material_extensions::mutation(GltfChangeMaterialExtensionsPayload { material: index, data })]
    };
    declared(document, index, &after, change)
}

fn blank(args: &DslValue) -> bool {
    string(args, "value").is_some_and(|text| text.trim().is_empty())
}

/// 🎚️ One extension field of material `index`; a blank number removes the member, and an extension left empty is removed.
pub fn material_field(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let current = document.materials[index].extensions.as_ref();
    let block_of = |extension: &str| current.and_then(|extensions| member(extensions, extension));
    if field == "unlit" {
        let present = block_of(UNLIT).is_some();
        let on = member_bool(args, "value").unwrap_or(!present);
        return Ok(if on == present { Vec::new() } else { set_block(document, index, UNLIT, on.then(|| GltfJson::Object(Vec::new()))) });
    }
    if field == "removeExtension" {
        let name = string(args, "value").filter(|name| *name == UNLIT || EXTENSION_FIELDS.iter().any(|row| row.1 == *name)).ok_or_else(|| refuse("unknown material field"))?;
        return Ok(set_block(document, index, name, None));
    }
    let (_, extension, name, kind) = EXTENSION_FIELDS.iter().find(|row| row.0 == field).ok_or_else(|| refuse("unknown material field"))?;
    let finite = || number(args, "value").filter(|value| value.is_finite()).ok_or_else(|| refuse("a number is required"));
    let value = match kind {
        FieldKind::Unit(_) => Some(GltfJson::Number(unit(args)?)),
        FieldKind::Color(_) => Some(GltfJson::Array(linear_of_hex(string(args, "value").unwrap_or_default())?.into_iter().map(GltfJson::Number).collect())),
        _ if blank(args) => None,
        FieldKind::Number { minimum, .. } => Some(GltfJson::Number(Some(finite()?).filter(|value| value >= minimum || (field == "ior" && *value == 0.0)).ok_or_else(|| refuse("the value is out of range"))?)),
        FieldKind::Distance => Some(GltfJson::Number(Some(finite()?).filter(|value| *value > 0.0).ok_or_else(|| refuse("a positive number is required"))?)),
        FieldKind::Angle => Some(GltfJson::Number(finite()?.to_radians())),
    };
    let block = match value {
        Some(value) => Some(with_member(block_of(extension), name, value)),
        None => without_member(block_of(extension), name),
    };
    Ok(set_block(document, index, extension, block))
}

/// 🔗️ Binds `info` to a slot of material `index`, or empties the slot.
pub fn bind_slot(document: &GltfDocument, index: usize, slot: &str, info: Option<SlotInfo>) -> Result<Vec<GltfMutation>, Fault> {
    let (_, extension, name) = *TEXTURE_SLOTS.iter().find(|row| row.0 == slot).ok_or_else(|| refuse("unknown texture slot"))?;
    let material = &document.materials[index];
    if extension.is_empty() {
        use kinds::change_material_texture::{bound_texture, mutation, GltfChangeMaterialTexturePayload};
        let target = super::records::slot(slot)?;
        let extras = bound_texture(material, target).and_then(|info| info.extras);
        let binding = info.map(|info| GltfTextureInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions, extras });
        let mut after = material.clone();
        match slot {
            "baseColor" => after.pbr_metallic_roughness.get_or_insert_default().base_color_texture = binding.clone(),
            "metallicRoughness" => after.pbr_metallic_roughness.get_or_insert_default().metallic_roughness_texture = binding.clone(),
            "normal" => after.normal_texture = binding.clone().map(|info| GltfNormalTextureInfo { index: info.index, tex_coord: info.tex_coord, scale: 1.0, extensions: info.extensions, extras: info.extras }),
            "occlusion" => after.occlusion_texture = binding.clone().map(|info| GltfOcclusionTextureInfo { index: info.index, tex_coord: info.tex_coord, strength: 1.0, extensions: info.extensions, extras: info.extras }),
            _ => after.emissive_texture = binding.clone(),
        }
        let change = mutation(GltfChangeMaterialTexturePayload { material: index, slot: target, binding, prune: false, restoring: false });
        return Ok(declared(document, index, &after, vec![change]));
    }
    let block = material.extensions.as_ref().and_then(|extensions| member(extensions, extension));
    let next = match info {
        Some(info) => {
            let mut record = with_member(block.and_then(|block| member(block, name)), "index", GltfJson::Number(info.index as f64));
            for (key, value) in [("texCoord", (info.tex_coord != 0).then(|| GltfJson::Number(info.tex_coord as f64))), ("scale", (info.scale != 1.0).then_some(GltfJson::Number(info.scale))), ("extensions", info.extensions)] {
                record = match value {
                    Some(value) => with_member(Some(&record), key, value),
                    None => without_member(Some(&record), key).unwrap_or(GltfJson::Object(Vec::new())),
                };
            }
            Some(with_member(block, name, record))
        }
        None if block.is_some_and(|block| member(block, name).is_some()) => without_member(block, name),
        None => return Ok(Vec::new()),
    };
    Ok(set_block(document, index, extension, next))
}

fn transformed(extensions: Option<&GltfJson>, field: &str, value: Option<f64>) -> Result<Option<GltfJson>, Fault> {
    let current = transform_of(extensions);
    let (mut offset, mut rotation, mut scale) = (current.offset, current.rotation, current.scale);
    match field {
        "offsetX" => offset[0] = value.unwrap_or(0.0),
        "offsetY" => offset[1] = value.unwrap_or(0.0),
        "rotation" => rotation = value.unwrap_or(0.0).to_radians(),
        "scaleX" => scale[0] = value.unwrap_or(1.0),
        "scaleY" => scale[1] = value.unwrap_or(1.0),
        _ => return Err(refuse("unknown texture field")),
    }
    let mut record = extensions.and_then(|extensions| member(extensions, TRANSFORM)).cloned().unwrap_or(GltfJson::Object(Vec::new()));
    let numbers = |values: [f64; 2]| GltfJson::Array(values.into_iter().map(GltfJson::Number).collect());
    for (key, value) in [("offset", (offset != [0.0; 2]).then(|| numbers(offset))), ("rotation", (rotation != 0.0).then_some(GltfJson::Number(rotation))), ("scale", (scale != [1.0; 2]).then(|| numbers(scale)))] {
        record = match value {
            Some(value) => with_member(Some(&record), key, value),
            None => without_member(Some(&record), key).unwrap_or(GltfJson::Object(Vec::new())),
        };
    }
    Ok(if record == GltfJson::Object(Vec::new()) { without_member(extensions, TRANSFORM) } else { Some(with_member(extensions, TRANSFORM, record)) })
}

/// 🧵️ Puts a texture into a slot (`none` or blank empties it), or edits one `field` of the bound reference.
pub fn set_slot(document: &GltfDocument, index: usize, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let slot = string(args, "slot").unwrap_or_default();
    let current = slot_info(&document.materials[index], slot);
    let Some(field) = string(args, "field") else {
        let texture = if string(args, "value") == Some("none") { None } else { index_arg(args, "value")? };
        if texture.is_some_and(|texture| texture >= document.textures.len()) {
            return Err(refuse("the number names no texture"));
        }
        let info = texture.map(|texture| match current {
            Some(current) => SlotInfo { index: texture, ..current },
            None => SlotInfo { index: texture, tex_coord: 0, extensions: None, scale: 1.0 },
        });
        return bind_slot(document, index, slot, info);
    };
    let mut info = current.ok_or_else(|| refuse("the number names no texture"))?;
    let value = if blank(args) { None } else { Some(number(args, "value").filter(|value| value.is_finite()).ok_or_else(|| refuse("a number is required"))?) };
    match field {
        "texCoord" => info.tex_coord = index_arg(args, "value")?.unwrap_or(0) as u64,
        "scale" if slot == "clearcoatNormal" => info.scale = value.unwrap_or(1.0),
        _ => info.extensions = transformed(info.extensions.as_ref(), field, value)?,
    }
    bind_slot(document, index, slot, Some(info))
}
