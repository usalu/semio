//! ➕️ Atomic, reversible animation sampler and channel append.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, rejection_outcome, GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch, repeats, replacement};
use protocol::list_delta::KeyOf;

pub const ID: &str = "s.stdio.gltf.mutation.change-animation-track.v1";

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeAnimationTrackPayload { pub animation: usize, pub sampler: Box<GltfAnimationSampler>, pub channel: Box<GltfAnimationChannel>, pub remove: bool }

/// 🗺️ Validates an append or its exact last-track inverse.
pub fn plan(p: &GltfChangeAnimationTrackPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let animation = &base.document.animations[p.animation];
    let mut next = animation.clone();
    if p.remove {
        let last = animation.samplers.len().checked_sub(1).ok_or_else(|| reject("gltf.mutation.index-out-of-range", "document/animations/samplers", "a sampler is required"))?;
        if animation.samplers.last() != Some(p.sampler.as_ref()) || animation.channels.last() != Some(p.channel.as_ref()) || p.channel.sampler != last || animation.channels[..animation.channels.len().saturating_sub(1)].iter().any(|channel| channel.sampler == last) {
            return Err(reject("gltf.mutation.invalid-track", "document/animations", "the last track changed or is still referenced"));
        }
        next.channels.pop(); next.samplers.pop();
    } else {
        if p.channel.sampler != animation.samplers.len() { return Err(reject("gltf.mutation.invalid-track", "document/animations/channels", "the channel must refer to the appended sampler")); }
        checked_index(p.sampler.input, base.document.accessors.len(), "document/accessors")?;
        checked_index(p.sampler.output, base.document.accessors.len(), "document/accessors")?;
        let node = p.channel.target.node.ok_or_else(|| reject("gltf.mutation.invalid-track", "document/animations/channels", "a target node is required"))?;
        checked_index(node, base.document.nodes.len(), "document/nodes")?;
        if animation.channels.iter().any(|channel| channel.target.node == Some(node) && channel.target.path == p.channel.target.path) { return Err(reject("gltf.mutation.duplicate-id", "document/animations/channels", "the node and path are already animated")); }
        next.samplers.push((*p.sampler).clone()); next.channels.push((*p.channel).clone());
    }
    if repeats(&animation.samplers) || repeats(&next.samplers) || repeats(&animation.channels) || repeats(&next.channels) {
        return Ok(GltfDiff { animations: replacement(p.animation, next), ..Default::default() });
    }
    let (samplers, channels) = if p.remove {
        (GltfAnimationSamplersDelta::rows(vec![(GltfAnimationSamplerKeys::key_of(p.sampler.as_ref()), next.samplers.len())], Vec::new(), Vec::new()), GltfChannelsDelta::rows(vec![(GltfAnimationChannelKeys::key_of(p.channel.as_ref()), next.channels.len())], Vec::new(), Vec::new()))
    } else {
        (GltfAnimationSamplersDelta::rows(Vec::new(), vec![(animation.samplers.len(), (*p.sampler).clone())], Vec::new()), GltfChannelsDelta::rows(Vec::new(), vec![(animation.channels.len(), (*p.channel).clone())], Vec::new()))
    };
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { samplers: Some(samplers), channels: Some(channels), ..Default::default() }), ..Default::default() })
}

/// ↩️ Restores exactly the previous animation track state.
pub fn inverse<Op>(p: &GltfChangeAnimationTrackPayload, base: &GltfSnapshot) -> Vec<Op>
where Op: From<ChangeAnimationTrackMutation> {
    if plan(p, base).is_err() { return Vec::new(); }
    let mut reversed = p.clone(); reversed.remove = !reversed.remove; vec![mutation(reversed)]
}

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeAnimationTrackMutation { Apply(GltfChangeAnimationTrackPayload) }

pub fn mutation<Op: From<ChangeAnimationTrackMutation>>(payload: GltfChangeAnimationTrackPayload) -> Op { Op::from(ChangeAnimationTrackMutation::Apply(payload)) }

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeAnimationTrackMutation
where Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeAnimationTrackMutation> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "animation-track", kind: "change-animation-track", record: "ChangedAnimationTrack" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change Animation Track", "Animationsspur ändern") }
    fn target(&self) -> Vec<String> { vec!["change-animation-track".to_string()] }
}
impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeAnimationTrackMutation
where Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeAnimationTrackMutation> {
    fn diff(&self, base: &GltfSnapshot) -> protocol::MutationOutcome<GltfDiff> { match self { Self::Apply(payload) => match plan(payload, base) { Ok(diff) => protocol::MutationOutcome::new(diff), Err(error) => rejection_outcome(&error.code, &error.path, error.detail) } } }
    fn inverse(&self, base: &GltfSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { match self { Self::Apply(payload) => Ok(inverse(payload, base)) } }
}
