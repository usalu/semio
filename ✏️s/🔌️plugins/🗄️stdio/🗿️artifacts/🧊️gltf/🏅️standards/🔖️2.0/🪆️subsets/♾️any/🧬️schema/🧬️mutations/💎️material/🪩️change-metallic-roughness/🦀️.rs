//! 🧬️ Direct change-material-metallic-roughness mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::finite_factors;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::pbr_block;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::erases_default_block;

pub const ID: &str = "s.stdio.gltf.mutation.change-material-metallic-roughness.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeMaterialMetallicRoughnessPayload {
    pub material: usize,
    pub metallic: f64,
    pub roughness: f64,
    pub prune: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeMaterialMetallicRoughnessPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    finite_factors(&[p.metallic, p.roughness], &format!("document/materials/{}/pbrMetallicRoughness", p.material))?;
    let current = &base.document.materials[p.material].pbr_metallic_roughness;
    let next = pbr_block(current, p.prune, |block| {
        block.metallic_factor = p.metallic;
        block.roughness_factor = p.roughness;
    });
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { pbr_metallic_roughness: (current != &next).then_some(next), ..Default::default() }), ..Default::default() })
}

/// 🫥️ The rows, applied last to first, that give a material its spelled-out default `pbrMetallicRoughness` block back.
pub fn default_block_rows<Op>(material: usize) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::ChangeMaterialMetallicRoughnessMutation>,
{
    [1.0, 0.0].map(|metallic| mutation(GltfChangeMaterialMetallicRoughnessPayload { material, metallic, roughness: 1.0, prune: false })).into()
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeMaterialMetallicRoughnessPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::ChangeMaterialMetallicRoughnessMutation>,
{
    let Some(diff) = plan(p, base).ok().filter(|diff| *diff != GltfDiff::default()) else {
        return Vec::new();
    };
    if erases_default_block(base, p.material, &diff) {
        return default_block_rows(p.material);
    }
    vec![mutation({
        let current = base.document.materials[p.material].pbr_metallic_roughness.clone().unwrap_or_default();
        GltfChangeMaterialMetallicRoughnessPayload { material: p.material, metallic: current.metallic_factor, roughness: current.roughness_factor, prune: base.document.materials[p.material].pbr_metallic_roughness.is_none() }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeMaterialMetallicRoughnessMutation {
    Apply(GltfChangeMaterialMetallicRoughnessPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeMaterialMetallicRoughnessPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_metallic_roughness::ChangeMaterialMetallicRoughnessMutation>,
{
    Op::from(ChangeMaterialMetallicRoughnessMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeMaterialMetallicRoughnessMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeMaterialMetallicRoughnessMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "material-metallic-roughness", kind: "change-material-metallic-roughness", record: "ChangedMaterialMetallicRoughness" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Metallic and Roughness", "Metallisch und Rauheit ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-material-metallic-roughness".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeMaterialMetallicRoughnessMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeMaterialMetallicRoughnessMutation>,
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
