//! 🧬️ Direct change-material-texture mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::pbr_block;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::erases_default_block;

pub const ID: &str = "s.stdio.gltf.mutation.change-material-texture.v1";

/// 🧵️ The five texture slots of a material (glTF 2.0 §3.9).
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum GltfMaterialTextureSlot {
    BaseColor,
    MetallicRoughness,
    Normal,
    Occlusion,
    Emissive,
}

/// 🔎️ The texture reference `material` holds in `slot`, without the slot's own scale or strength.
pub fn bound_texture(material: &GltfMaterial, slot: GltfMaterialTextureSlot) -> Option<GltfTextureInfo> {
    let pbr = material.pbr_metallic_roughness.as_ref();
    match slot {
        GltfMaterialTextureSlot::BaseColor => pbr.and_then(|block| block.base_color_texture.clone()),
        GltfMaterialTextureSlot::MetallicRoughness => pbr.and_then(|block| block.metallic_roughness_texture.clone()),
        GltfMaterialTextureSlot::Normal => material.normal_texture.as_ref().map(|info| GltfTextureInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), extras: info.extras.clone() }),
        GltfMaterialTextureSlot::Occlusion => material.occlusion_texture.as_ref().map(|info| GltfTextureInfo { index: info.index, tex_coord: info.tex_coord, extensions: info.extensions.clone(), extras: info.extras.clone() }),
        GltfMaterialTextureSlot::Emissive => material.emissive_texture.clone(),
    }
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeMaterialTexturePayload {
    pub material: usize,
    pub slot: GltfMaterialTextureSlot,
    pub binding: Option<GltfTextureInfo>,
    pub prune: bool,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoring: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeMaterialTexturePayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    if let Some(binding) = p.binding.as_ref().filter(|binding| !p.restoring && bound_texture(&base.document.materials[p.material], p.slot).map(|bound| bound.index) != Some(binding.index)) {
        checked_index(binding.index, base.document.textures.len(), "document/textures")?;
    }
    let material = &base.document.materials[p.material];
    let mut diff = GltfMaterialDiff::default();
    match p.slot {
        GltfMaterialTextureSlot::BaseColor | GltfMaterialTextureSlot::MetallicRoughness => {
            let next = pbr_block(&material.pbr_metallic_roughness, p.prune, |block| match p.slot {
                GltfMaterialTextureSlot::BaseColor => block.base_color_texture = p.binding.clone(),
                _ => block.metallic_roughness_texture = p.binding.clone(),
            });
            diff.pbr_metallic_roughness = (material.pbr_metallic_roughness != next).then_some(next);
        }
        GltfMaterialTextureSlot::Normal => {
            let scale = material.normal_texture.as_ref().map_or(1.0, |info| info.scale);
            let next = p.binding.clone().map(|info| GltfNormalTextureInfo { index: info.index, tex_coord: info.tex_coord, scale, extensions: info.extensions, extras: info.extras });
            diff.normal_texture = (material.normal_texture != next).then_some(next);
        }
        GltfMaterialTextureSlot::Occlusion => {
            let strength = material.occlusion_texture.as_ref().map_or(1.0, |info| info.strength);
            let next = p.binding.clone().map(|info| GltfOcclusionTextureInfo { index: info.index, tex_coord: info.tex_coord, strength, extensions: info.extensions, extras: info.extras });
            diff.occlusion_texture = (material.occlusion_texture != next).then_some(next);
        }
        GltfMaterialTextureSlot::Emissive => diff.emissive_texture = (material.emissive_texture != p.binding).then(|| p.binding.clone()),
    }
    Ok(GltfDiff { materials: patch(p.material, diff), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeMaterialTexturePayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::ChangeMaterialMetallicRoughnessMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_texture::ChangeMaterialTextureMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::ChangeMaterialNormalScaleMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::ChangeMaterialOcclusionStrengthMutation>,
{
    let Some(diff) = plan(p, base).ok().filter(|diff| *diff != GltfDiff::default()) else {
        return Vec::new();
    };
    if erases_default_block(base, p.material, &diff) {
        return crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::default_block_rows(p.material);
    }
    let material = &base.document.materials[p.material];
    let pbr_slot = matches!(p.slot, GltfMaterialTextureSlot::BaseColor | GltfMaterialTextureSlot::MetallicRoughness);
    let restore = mutation(GltfChangeMaterialTexturePayload { restoring: bound_texture(material, p.slot).is_some_and(|info| info.index >= base.document.textures.len()), material: p.material, slot: p.slot, binding: bound_texture(material, p.slot), prune: pbr_slot && material.pbr_metallic_roughness.is_none() });
    let scale = (p.slot == GltfMaterialTextureSlot::Normal && p.binding.is_none()).then(|| material.normal_texture.as_ref().map(|info| info.scale)).flatten().filter(|scale| *scale != 1.0);
    let strength = (p.slot == GltfMaterialTextureSlot::Occlusion && p.binding.is_none()).then(|| material.occlusion_texture.as_ref().map(|info| info.strength)).flatten().filter(|strength| *strength != 1.0);
    let mut rows = Vec::new();
    if let Some(value) = scale {
        rows.push(crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::mutation(crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::GltfChangeMaterialNormalScalePayload { material: p.material, value }));
    }
    if let Some(value) = strength {
        rows.push(crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::mutation(crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::GltfChangeMaterialOcclusionStrengthPayload { material: p.material, value }));
    }
    rows.push(restore);
    rows
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeMaterialTextureMutation {
    Apply(GltfChangeMaterialTexturePayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeMaterialTexturePayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_texture::ChangeMaterialTextureMutation>,
{
    Op::from(ChangeMaterialTextureMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeMaterialTextureMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeMaterialTextureMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "material-texture", kind: "change-material-texture", record: "ChangedMaterialTexture" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Material Texture", "Materialtextur ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-material-texture".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeMaterialTextureMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::ChangeMaterialMetallicRoughnessMutation> + From<ChangeMaterialTextureMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_normal_scale::ChangeMaterialNormalScaleMutation> + From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_occlusion_strength::ChangeMaterialOcclusionStrengthMutation>,
{
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> {
        match self {
            Self::Apply(payload) => match plan(payload, base) {
                Ok(diff) => protocol::MutationOutcome::new(diff),
                Err(error) => rejection_outcome(&error.code, &error.path, error.detail),
            },
        }
    }
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        match self {
            Self::Apply(payload) => Ok(inverse(payload, base)),
        }
    }
}
//#endregion 🧬️DirectMutation
