//! 🎨️ Material records: the glTF core model, the `KHR_materials_*` coefficients and `KHR_texture_transform`.

use super::{GltfFinding, GltfRenderMaterial, GltfRenderSampler, GltfRenderTexture, GltfSeverity, GltfTextureTransform};
use crate::standards::v2_0::subsets::any::io::{json_index, json_member, json_number};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAlphaMode, GltfDocument, GltfJson};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ImageAvailability {
    Missing,
    Webp,
    Ktx2,
    Other,
}

/// 🧱️ The extension whose source is a KTX2 texture.
pub(super) const BASISU: &str = "KHR_texture_basisu";
/// 🕸️ The extension whose source is a WebP picture.
pub(super) const WEBP: &str = "EXT_texture_webp";

/// 🖼️ Chooses the source of a texture extension whose image is readable as that extension promises, else the core image.
pub(super) fn choose_texture<T>(document: &GltfDocument, texture: usize, mut load: impl FnMut(usize) -> Option<T>, promised: impl Fn(&T) -> Option<&'static str>) -> Option<(usize, T)> {
    let texture = document.textures.get(texture)?;
    for extension in [BASISU, WEBP] {
        let declared = json_member(texture.extensions.as_ref(), extension);
        if let Some(index) = json_index(json_member(declared, "source")) {
            if let Some(value) = load(index) { if promised(&value) == Some(extension) || (texture.source == Some(index) && !(extension == WEBP && document.extensions_required.iter().any(|required| required == WEBP))) { return Some((index, value)); } }
        }
        if extension == WEBP && declared.is_some() && document.extensions_required.iter().any(|required| required == WEBP) { return None; }
    }
    let index = texture.source?;
    load(index).map(|value| (index, value))
}

fn texture_image(document: &GltfDocument, texture: usize, images: &[ImageAvailability]) -> Option<usize> {
    let load = |index| images.get(index).copied().filter(|kind| *kind != ImageAvailability::Missing);
    let promised = |kind: &ImageAvailability| match kind {
        ImageAvailability::Ktx2 => Some(BASISU),
        ImageAvailability::Webp => Some(WEBP),
        ImageAvailability::Missing | ImageAvailability::Other => None,
    };
    choose_texture(document, texture, load, promised).map(|(index, _)| index)
}

fn optional_webp_fallback(document: &GltfDocument, texture: usize, selected: usize, images: &[ImageAvailability]) -> Option<usize> {
    if document.extensions_required.iter().any(|required| required == WEBP) { return None; }
    let texture = document.textures.get(texture)?;
    let webp = json_index(json_member(json_member(texture.extensions.as_ref(), WEBP), "source"))?;
    let core = texture.source?;
    (selected == webp && core != selected && matches!(images.get(core), Some(ImageAvailability::Other))).then_some(core)
}

fn pair(json: Option<&GltfJson>, default: f64) -> [f64; 2] {
    match json {
        Some(GltfJson::Array(values)) if values.len() == 2 => std::array::from_fn(|index| json_number(values.get(index)).unwrap_or(default)),
        _ => [default, default],
    }
}

fn triple(json: Option<&GltfJson>, default: [f64; 3]) -> [f64; 3] {
    match json {
        Some(GltfJson::Array(values)) if values.len() == 3 => std::array::from_fn(|index| json_number(values.get(index)).unwrap_or(default[index])),
        _ => default,
    }
}

fn unit(value: f64, fallback: f64) -> f64 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { fallback }
}

/// 🧩️ The texture members of the material extensions; each record member keeps the extension's own name.
const EXTENSION_TEXTURES: [(&str, &'static str); 12] = [
    ("KHR_materials_clearcoat", "clearcoatTexture"),
    ("KHR_materials_clearcoat", "clearcoatRoughnessTexture"),
    ("KHR_materials_clearcoat", "clearcoatNormalTexture"),
    ("KHR_materials_sheen", "sheenColorTexture"),
    ("KHR_materials_sheen", "sheenRoughnessTexture"),
    ("KHR_materials_transmission", "transmissionTexture"),
    ("KHR_materials_volume", "thicknessTexture"),
    ("KHR_materials_specular", "specularTexture"),
    ("KHR_materials_specular", "specularColorTexture"),
    ("KHR_materials_iridescence", "iridescenceTexture"),
    ("KHR_materials_iridescence", "iridescenceThicknessTexture"),
    ("KHR_materials_anisotropy", "anisotropyTexture"),
];

struct Binding<'a> {
    slot: &'static str,
    texture: usize,
    coordinate: u64,
    extensions: Option<&'a GltfJson>,
}

#[cfg(test)]
#[path = "binding-tests.rs"]
mod binding_tests;

struct Bindings<'a> {
    items: [Option<Binding<'a>>; 5 + EXTENSION_TEXTURES.len()],
    length: usize,
}

impl<'a> Bindings<'a> {
    fn new() -> Self { Self { items: std::array::from_fn(|_| None), length: 0 } }
    fn push(&mut self, binding: Binding<'a>) { self.items[self.length] = Some(binding); self.length += 1; }
    fn extend(&mut self, binding: Option<Binding<'a>>) { if let Some(binding) = binding { self.push(binding); } }
}

/// 🧵️ The material record of `material` for a primitive owning the UV sets `uv_sets`; textures that cannot be shown are
/// left out and reported.
pub(super) fn record(document: &GltfDocument, material: Option<usize>, uv_sets: u64, images: &[ImageAvailability], pointer: &str, findings: &mut Vec<GltfFinding>) -> GltfRenderMaterial {
    let source = material.and_then(|index| document.materials.get(index));
    let mut out = GltfRenderMaterial {
        material: material.filter(|_| source.is_some()),
        name: source.and_then(|material| material.name.clone()).unwrap_or_default(),
        base_color: [1.0; 4],
        metallic: 1.0,
        roughness: 1.0,
        emissive: [0.0; 3],
        normal_scale: 1.0,
        occlusion_strength: 1.0,
        alpha_mode: "OPAQUE",
        alpha_cutoff: 0.5,
        double_sided: false,
        unlit: false,
        textures: Vec::new(),
        coefficients: Vec::new(),
        colors: Vec::new(),
    };
    let Some(source) = source else { return out };
    let mut bindings = Bindings::new();
    if let Some(pbr) = &source.pbr_metallic_roughness {
        out.base_color = pbr.base_color_factor.map(|value| unit(value, 1.0));
        out.metallic = unit(pbr.metallic_factor, 1.0);
        out.roughness = unit(pbr.roughness_factor, 1.0);
        bindings.extend(pbr.base_color_texture.as_ref().map(|info| Binding { slot: "baseColorTexture", texture: info.index, coordinate: info.tex_coord, extensions: info.extensions.as_ref() }));
        bindings.extend(pbr.metallic_roughness_texture.as_ref().map(|info| Binding { slot: "metallicRoughnessTexture", texture: info.index, coordinate: info.tex_coord, extensions: info.extensions.as_ref() }));
    }
    if let Some(info) = &source.normal_texture {
        out.normal_scale = if info.scale.is_finite() { info.scale } else { 1.0 };
        bindings.push(Binding { slot: "normalTexture", texture: info.index, coordinate: info.tex_coord, extensions: info.extensions.as_ref() });
    }
    if let Some(info) = &source.occlusion_texture {
        out.occlusion_strength = unit(info.strength, 1.0);
        bindings.push(Binding { slot: "occlusionTexture", texture: info.index, coordinate: info.tex_coord, extensions: info.extensions.as_ref() });
    }
    bindings.extend(source.emissive_texture.as_ref().map(|info| Binding { slot: "emissiveTexture", texture: info.index, coordinate: info.tex_coord, extensions: info.extensions.as_ref() }));
    out.emissive = source.emissive_factor.map(|value| if value.is_finite() { value.max(0.0) } else { 0.0 });
    out.alpha_mode = match source.alpha_mode {
        GltfAlphaMode::Opaque => "OPAQUE",
        GltfAlphaMode::Mask => "MASK",
        GltfAlphaMode::Blend => "BLEND",
    };
    out.alpha_cutoff = if source.alpha_cutoff.is_finite() { source.alpha_cutoff.max(0.0) } else { 0.5 };
    out.double_sided = source.double_sided;
    extensions(source.extensions.as_ref(), &mut out);
    for (extension, slot) in EXTENSION_TEXTURES {
        let info = json_member(json_member(source.extensions.as_ref(), extension), slot);
        let Some(info) = info else { continue };
        if slot == "clearcoatNormalTexture" {
            out.coefficients.extend(json_number(json_member(Some(info), "scale")).filter(|scale| *scale != 1.0).map(|scale| ("clearcoatNormalScale", scale)));
        }
        let texture = json_index(json_member(Some(info), "index")).unwrap_or(usize::MAX);
        let coordinate = json_index(json_member(Some(info), "texCoord")).unwrap_or(0) as u64;
        bindings.push(Binding { slot, texture, coordinate, extensions: json_member(Some(info), "extensions") });
    }
    for binding in bindings.items.into_iter().flatten() {
        let pointer = format!("{pointer}/{}", binding.slot);
        let Some(image) = texture_image(document, binding.texture, images) else {
            findings.push(GltfFinding::new(GltfSeverity::Warning, "texture-unavailable", pointer, "A texture has no readable image and is not shown.", "Eine Textur hat kein lesbares Bild und wird nicht angezeigt."));
            continue;
        };
        let transform = json_member(binding.extensions, "KHR_texture_transform");
        let coordinate = json_index(json_member(transform, "texCoord")).map_or(binding.coordinate, |set| set as u64);
        if coordinate >= uv_sets {
            findings.push(GltfFinding::new(GltfSeverity::Error, "missing-texture-coordinates", pointer, &format!("The texture uses TEXCOORD_{coordinate}, which the primitive does not have."), &format!("Die Textur nutzt TEXCOORD_{coordinate}, das dem Primitiv fehlt.")));
            continue;
        }
        let sampler = document.textures[binding.texture].sampler.and_then(|sampler| document.samplers.get(sampler));
        let code = |value: u64, allowed: &[u64]| if allowed.contains(&value) { value } else { 10497 };
        out.textures.push(GltfRenderTexture {
            slot: binding.slot,
            image: format!("image-{image}"),
            fallback_image: optional_webp_fallback(document, binding.texture, image, images).map(|index| format!("image-{index}")),
            texture_coordinate: coordinate,
            sampler: GltfRenderSampler {
                wrap_s: sampler.map_or(10497, |sampler| code(sampler.wrap_s, &[33071, 33648, 10497])),
                wrap_t: sampler.map_or(10497, |sampler| code(sampler.wrap_t, &[33071, 33648, 10497])),
                mag_filter: sampler.and_then(|sampler| sampler.mag_filter).filter(|value| [9728, 9729].contains(value)),
                min_filter: sampler.and_then(|sampler| sampler.min_filter).filter(|value| [9728, 9729, 9984, 9985, 9986, 9987].contains(value)),
            },
            transform: transform.map(|transform| GltfTextureTransform {
                offset: pair(json_member(Some(transform), "offset"), 0.0),
                rotation: json_number(json_member(Some(transform), "rotation")).unwrap_or(0.0),
                scale: pair(json_member(Some(transform), "scale"), 1.0),
            }),
        });
    }
    out
}

fn extensions(json: Option<&GltfJson>, out: &mut GltfRenderMaterial) {
    out.unlit = json_member(json, "KHR_materials_unlit").is_some();
    let numbers: [(&str, &str, &'static str, f64); 16] = [
        ("KHR_materials_emissive_strength", "emissiveStrength", "emissiveStrength", 1.0),
        ("KHR_materials_ior", "ior", "ior", 1.5),
        ("KHR_materials_clearcoat", "clearcoatFactor", "clearcoat", 0.0),
        ("KHR_materials_clearcoat", "clearcoatRoughnessFactor", "clearcoatRoughness", 0.0),
        ("KHR_materials_transmission", "transmissionFactor", "transmission", 0.0),
        ("KHR_materials_volume", "thicknessFactor", "thickness", 0.0),
        ("KHR_materials_volume", "attenuationDistance", "attenuationDistance", f64::INFINITY),
        ("KHR_materials_specular", "specularFactor", "specular", 1.0),
        ("KHR_materials_sheen", "sheenRoughnessFactor", "sheenRoughness", 0.0),
        ("KHR_materials_iridescence", "iridescenceFactor", "iridescence", 0.0),
        ("KHR_materials_iridescence", "iridescenceIor", "iridescenceIor", 1.3),
        ("KHR_materials_anisotropy", "anisotropyStrength", "anisotropy", 0.0),
        ("KHR_materials_anisotropy", "anisotropyRotation", "anisotropyRotation", 0.0),
        ("KHR_materials_dispersion", "dispersion", "dispersion", 0.0),
        ("KHR_materials_iridescence", "iridescenceThicknessMinimum", "iridescenceThicknessMinimum", 100.0),
        ("KHR_materials_iridescence", "iridescenceThicknessMaximum", "iridescenceThicknessMaximum", 400.0),
    ];
    for (extension, member, name, default) in numbers {
        if let Some(value) = json_number(json_member(json_member(json, extension), member)).filter(|value| *value != default) {
            out.coefficients.push((name, value));
        }
    }
    let colors: [(&str, &str, &'static str, [f64; 3]); 3] = [
        ("KHR_materials_volume", "attenuationColor", "attenuationColor", [1.0; 3]),
        ("KHR_materials_specular", "specularColorFactor", "specularColor", [1.0; 3]),
        ("KHR_materials_sheen", "sheenColorFactor", "sheenColor", [0.0; 3]),
    ];
    for (extension, member, name, default) in colors {
        let value = triple(json_member(json_member(json, extension), member), default);
        if value != default {
            out.colors.push((name, value));
        }
    }
}
