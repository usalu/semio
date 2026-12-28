//! 🧬️ Direct change-texture mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch};

pub const ID: &str = "s.stdio.gltf.mutation.change-texture.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeTexturePayload {
    pub texture: usize,
    pub name: Option<String>,
    pub source: Option<usize>,
    pub sampler: Option<usize>,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoring: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeTexturePayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.texture, base.document.textures.len(), "document/textures")?;
    if !p.restoring {
        if let Some(source) = p.source.filter(|source| base.document.textures[p.texture].source != Some(*source)) {
            checked_index(source, base.document.images.len(), "document/images")?;
        }
        if let Some(sampler) = p.sampler.filter(|sampler| base.document.textures[p.texture].sampler != Some(*sampler)) {
            checked_index(sampler, base.document.samplers.len(), "document/samplers")?;
        }
    }
    let current = &base.document.textures[p.texture];
    Ok(GltfDiff { textures: patch(p.texture, GltfTextureDiff { name: (current.name != p.name).then(|| p.name.clone()), source: (current.source != p.source).then_some(p.source), sampler: (current.sampler != p.sampler).then_some(p.sampler), ..Default::default() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeTexturePayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_texture::ChangeTextureMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation({
        let current = &base.document.textures[p.texture];
        GltfChangeTexturePayload { restoring: current.source.is_some_and(|index| index >= base.document.images.len()) || current.sampler.is_some_and(|index| index >= base.document.samplers.len()), texture: p.texture, name: current.name.clone(), source: current.source, sampler: current.sampler }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeTextureMutation {
    Apply(GltfChangeTexturePayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeTexturePayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_texture::ChangeTextureMutation>,
{
    Op::from(ChangeTextureMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeTextureMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeTextureMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "texture", kind: "change-texture", record: "ChangedTexture" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Texture", "Textur ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-texture".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeTextureMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeTextureMutation>,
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
