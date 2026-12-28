//! 🧬️ Direct change-skin mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch, repeats, replacement};

pub const ID: &str = "s.stdio.gltf.mutation.change-skin.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeSkinPayload {
    pub skin: usize,
    pub name: Option<String>,
    pub joints: Vec<usize>,
    pub skeleton: Option<usize>,
    pub inverse_bind_matrices: Option<usize>,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoring: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeSkinPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.skin, base.document.skins.len(), "document/skins")?;
    let current = &base.document.skins[p.skin];
    if !p.restoring && current.joints != p.joints {
        for joint in p.joints.iter().filter(|joint| !current.joints.contains(joint)) {
            checked_index(*joint, base.document.nodes.len(), "document/nodes")?;
        }
    }
    if let Some(skeleton) = p.skeleton.filter(|skeleton| !p.restoring && current.skeleton != Some(*skeleton)) {
        checked_index(skeleton, base.document.nodes.len(), "document/nodes")?;
    }
    if let Some(accessor) = p.inverse_bind_matrices.filter(|accessor| !p.restoring && current.inverse_bind_matrices != Some(*accessor)) {
        checked_index(accessor, base.document.accessors.len(), "document/accessors")?;
    }
    if current.joints != p.joints && repeats(&p.joints) {
        if !p.restoring {
            return Err(reject("gltf.mutation.duplicate-id", "document/skins/joints", "a joint must be listed once"));
        }
        let item = GltfSkin { name: p.name.clone(), joints: p.joints.clone(), skeleton: p.skeleton, inverse_bind_matrices: p.inverse_bind_matrices, ..current.clone() };
        return Ok(GltfDiff { skins: replacement(p.skin, item), ..Default::default() });
    }
    let joints = (current.joints != p.joints).then(|| GltfRefsDelta::rows(current.joints.iter().enumerate().map(|(at, joint)| (*joint, at)).collect(), p.joints.iter().enumerate().map(|(at, joint)| (at, GltfRef(*joint))).collect(), Vec::new()));
    Ok(GltfDiff { skins: patch(p.skin, GltfSkinDiff { name: (current.name != p.name).then(|| p.name.clone()), joints, skeleton: (current.skeleton != p.skeleton).then_some(p.skeleton), inverse_bind_matrices: (current.inverse_bind_matrices != p.inverse_bind_matrices).then_some(p.inverse_bind_matrices), ..Default::default() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeSkinPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_skin::ChangeSkinMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation({
        let current = &base.document.skins[p.skin];
        GltfChangeSkinPayload { restoring: repeats(&current.joints) || current.joints.iter().any(|joint| *joint >= base.document.nodes.len()) || current.skeleton.is_some_and(|index| index >= base.document.nodes.len()) || current.inverse_bind_matrices.is_some_and(|index| index >= base.document.accessors.len()), skin: p.skin, name: current.name.clone(), joints: current.joints.clone(), skeleton: current.skeleton, inverse_bind_matrices: current.inverse_bind_matrices }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeSkinMutation {
    Apply(GltfChangeSkinPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeSkinPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_skin::ChangeSkinMutation>,
{
    Op::from(ChangeSkinMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeSkinMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeSkinMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "skin", kind: "change-skin", record: "ChangedSkin" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Skin", "Skin ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-skin".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeSkinMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeSkinMutation>,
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
