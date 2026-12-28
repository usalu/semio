//! 🧬️ Direct change-sampler mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::GltfTopLevelMutationRejection;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;

pub const ID: &str = "s.stdio.gltf.mutation.change-sampler.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeSamplerPayload {
    pub sampler: usize,
    pub name: Option<String>,
    pub mag_filter: Option<u64>,
    pub min_filter: Option<u64>,
    pub wrap_s: u64,
    pub wrap_t: u64,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeSamplerPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.sampler, base.document.samplers.len(), "document/samplers")?;
    let current = &base.document.samplers[p.sampler];
    let next = GltfSampler { name: p.name.clone(), mag_filter: p.mag_filter, min_filter: p.min_filter, wrap_s: p.wrap_s, wrap_t: p.wrap_t, ..current.clone() };
    Ok(GltfDiff { samplers: (current != &next).then(|| GltfCollectionDiff { removed: Vec::new(), modified: vec![GltfModified { index: p.sampler, diff: next }], added: Vec::new(), amended: Vec::new() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeSamplerPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_sampler::ChangeSamplerMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation({
        let current = &base.document.samplers[p.sampler];
        GltfChangeSamplerPayload { sampler: p.sampler, name: current.name.clone(), mag_filter: current.mag_filter, min_filter: current.min_filter, wrap_s: current.wrap_s, wrap_t: current.wrap_t }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeSamplerMutation {
    Apply(GltfChangeSamplerPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeSamplerPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_sampler::ChangeSamplerMutation>,
{
    Op::from(ChangeSamplerMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeSamplerMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeSamplerMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "sampler", kind: "change-sampler", record: "ChangedSampler" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Sampler", "Sampler ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-sampler".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeSamplerMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeSamplerMutation>,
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
