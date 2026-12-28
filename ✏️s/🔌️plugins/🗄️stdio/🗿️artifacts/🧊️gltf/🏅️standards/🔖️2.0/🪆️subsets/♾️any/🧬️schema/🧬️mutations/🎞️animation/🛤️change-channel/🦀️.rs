//! 🧬️ Direct change-animation-channel mutation owner: payload, validation, typed diff, inverse, and outcomes.
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::diff::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::rejection_outcome;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level::{reject, GltfTopLevelMutationRejection};
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::structure_geometry::checked_index;
use crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections::{patch, repeats, replacement};
use protocol::list_delta::KeyOf;

pub const ID: &str = "s.stdio.gltf.mutation.change-animation-channel.v1";


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GltfChangeAnimationChannelPayload {
    pub animation: usize,
    pub channel: usize,
    pub sampler: usize,
    pub node: Option<usize>,
    pub path: GltfAnimationPath,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoring: bool,
}

/// 🗺️ Validates the request against `base` and answers the sparse change, empty when nothing differs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn plan(p: &GltfChangeAnimationChannelPayload, base: &GltfSnapshot) -> Result<GltfDiff, GltfTopLevelMutationRejection> {
    checked_index(p.animation, base.document.animations.len(), "document/animations")?;
    let animation = &base.document.animations[p.animation];
    checked_index(p.channel, animation.channels.len(), "document/animations/channels")?;
    if !p.restoring && p.sampler != animation.channels[p.channel].sampler {
        checked_index(p.sampler, animation.samplers.len(), "document/animations/samplers")?;
    }
    if let Some(node) = p.node.filter(|node| !p.restoring && animation.channels[p.channel].target.node != Some(*node)) {
        checked_index(node, base.document.nodes.len(), "document/nodes")?;
    }
    let current = &animation.channels[p.channel];
    let next = GltfAnimationChannel { sampler: p.sampler, target: GltfAnimationChannelTarget { node: p.node, path: p.path, ..current.target.clone() }, ..current.clone() };
    let mut after = animation.channels.clone();
    after[p.channel] = next.clone();
    if current != &next && repeats(&after) {
        if !p.restoring && animation.channels.contains(&next) {
            return Err(reject("gltf.mutation.duplicate-id", "document/animations/channels", "another channel already animates this target the same way"));
        }
        return Ok(GltfDiff { animations: replacement(p.animation, GltfAnimation { channels: after, ..animation.clone() }), ..Default::default() });
    }
    let channels = (current != &next).then(|| GltfChannelsDelta::rows(vec![(GltfAnimationChannelKeys::key_of(current), p.channel)], vec![(p.channel, next)], Vec::new()));
    Ok(GltfDiff { animations: patch(p.animation, GltfAnimationDiff { channels, ..Default::default() }), ..Default::default() })
}

/// ↩️ The mutations that restore `base`, applied last to first.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn inverse<Op>(p: &GltfChangeAnimationChannelPayload, base: &GltfSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_animation_channel::ChangeAnimationChannelMutation>,
{
    if !matches!(plan(p, base), Ok(diff) if diff != GltfDiff::default()) {
        return Vec::new();
    }
    vec![mutation({
        let current = &base.document.animations[p.animation].channels[p.channel];
        GltfChangeAnimationChannelPayload { restoring: base.document.animations[p.animation].channels.iter().filter(|channel| *channel == current).count() > 1 || current.sampler >= base.document.animations[p.animation].samplers.len() || current.target.node.is_some_and(|index| index >= base.document.nodes.len()), animation: p.animation, channel: p.channel, sampler: current.sampler, node: current.target.node, path: current.target.path }
    })]
}

//#region 🧬️DirectMutation
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol, payload = Apply)]
#[value(tag = "phase", content = "value", rename_all = "camelCase")]
pub enum ChangeAnimationChannelMutation {
    Apply(GltfChangeAnimationChannelPayload),
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mutation<Op>(payload: GltfChangeAnimationChannelPayload) -> Op
where
    Op: From<crate::standards::v2_0::subsets::any::schema::mutations::change_animation_channel::ChangeAnimationChannelMutation>,
{
    Op::from(ChangeAnimationChannelMutation::Apply(payload))
}

impl<Op> protocol::MutationKind<GltfSnapshot, Op> for ChangeAnimationChannelMutation
where
    Op: protocol::Mutation<GltfSnapshot, Diff = GltfDiff> + From<ChangeAnimationChannelMutation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "animation-channel", kind: "change-animation-channel", record: "ChangedAnimationChannel" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Animation Channel", "Animationskanal ändern")
    }

    fn target(&self) -> Vec<String> {
        vec!["change-animation-channel".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<GltfSnapshot, Op> for ChangeAnimationChannelMutation
where
    Op: protocol::ColdMutation<GltfSnapshot, ReferenceDiff = GltfDiff> + From<ChangeAnimationChannelMutation>,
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
