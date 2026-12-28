//! 🧬️ Direct change-animation-sampler mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch, repeats, replacement};
use protocol::list_delta::KeyOf;

pub const ID: &str = "s.stdio.gltf.mutation.change-animation-sampler.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeAnimationSamplerPayload {
    pub animation: usize,
    pub sampler: usize,
    pub input: usize,
    pub output: usize,
    pub interpolation: GltfInterpolation,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoring: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeAnimationSamplerPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let samplers = &base.document.animations[p.animation].samplers;
    checked_index(p.sampler, samplers.len(), "document/animations/samplers")?;
    for (next, current) in [(p.input, samplers[p.sampler].input), (p.output, samplers[p.sampler].output)] {
        if !p.restoring && next != current {
            checked_index(next, base.document.accessors.len(), "document/accessors")?;
        }
    }
    let current = &samplers[p.sampler];
    let next = GltfAnimationSampler { input: p.input, output: p.output, interpolation: p.interpolation, ..current.clone() };
    let mut after = samplers.clone();
    after[p.sampler] = next.clone();
    if current != &next && repeats(&after) {
        return Ok(GltfDiff { animations: replacement(p.animation, GltfAnimation { samplers: after, ..base.document.animations[p.animation].clone() }), ..Default::default() });
    }
    let rows = (current != &next).then(|| GltfAnimationSamplersDelta::rows(vec![(GltfAnimationSamplerKeys::key_of(current), p.sampler)], vec![(p.sampler, next)], Vec::new()));
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { samplers: rows, ..Default::default() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeAnimationSamplerPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_animation_sampler::ChangeAnimationSamplerMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation({
        let current = &base.document.animations[p.animation].samplers[p.sampler];
        GltfChangeAnimationSamplerPayload { restoring: current.input >= base.document.accessors.len() || current.output >= base.document.accessors.len(), animation: p.animation, sampler: p.sampler, input: current.input, output: current.output, interpolation: current.interpolation }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeAnimationSamplerMutation {
    Apply(GltfChangeAnimationSamplerPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeAnimationSamplerPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_animation_sampler::ChangeAnimationSamplerMutation>,
{
    Op::from(ChangeAnimationSamplerMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeAnimationSamplerMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeAnimationSamplerMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "animation-sampler", kind: "change-animation-sampler", record: "ChangedAnimationSampler" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Animation Sampler", "Animations-Sampler ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-animation-sampler".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeAnimationSamplerMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeAnimationSamplerMutation>,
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
