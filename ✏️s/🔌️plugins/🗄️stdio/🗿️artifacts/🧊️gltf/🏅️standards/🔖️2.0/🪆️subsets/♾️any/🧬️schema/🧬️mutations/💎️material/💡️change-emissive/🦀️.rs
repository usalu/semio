//! 🧬️ Direct change-material-emissive mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::material_animation::finite_factors;

pub const ID: &str = "s.stdio.gltf.mutation.change-material-emissive.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeMaterialEmissivePayload {
    pub material: usize,
    pub value: [f64; 3],
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeMaterialEmissivePayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.material, base.document.materials.len(), "document/materials")?;
    finite_factors(&p.value, &format!("document/materials/{}/emissiveFactor", p.material))?;
    let current = base.document.materials[p.material].emissive_factor;
    Ok(GltfDiff { materials: patch(p.material, GltfMaterialDiff { emissive_factor: (current != p.value).then_some(p.value), ..Default::default() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeMaterialEmissivePayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_emissive::ChangeMaterialEmissiveMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation(GltfChangeMaterialEmissivePayload { material: p.material, value: base.document.materials[p.material].emissive_factor })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeMaterialEmissiveMutation {
    Apply(GltfChangeMaterialEmissivePayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeMaterialEmissivePayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_material_emissive::ChangeMaterialEmissiveMutation>,
{
    Op::from(ChangeMaterialEmissiveMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeMaterialEmissiveMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeMaterialEmissiveMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "material-emissive", kind: "change-material-emissive", record: "ChangedMaterialEmissive" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Emissive Color", "Leuchtfarbe ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-material-emissive".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeMaterialEmissiveMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeMaterialEmissiveMutation>,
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
