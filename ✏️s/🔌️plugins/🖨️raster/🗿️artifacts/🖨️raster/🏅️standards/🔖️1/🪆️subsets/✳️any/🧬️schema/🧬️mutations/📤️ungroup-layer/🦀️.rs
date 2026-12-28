//! 📤️ `ungroup-layer`: dissolves a group into its parent without ever removing a layer.
//!
//! The payload names the group only, so replay releases whatever the group holds at that moment, including layers another author
//! added or moved in meanwhile. The children take the group's position in their parent and keep their place on the canvas. A group
//! that no longer exists refuses with `mutation.target-missing`.

use semio_s_artifact_raster_raster_diff::{RasterDiff, RasterLayerAddress, RasterLayerModification, RasterLayerRelocation, RasterLayerRemoval, RasterLayersDelta};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_node_id, locate_layer, RasterLayerMask, RasterLayerNode, RasterLayerPatch, RasterMaskContent, RasterTransform};
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask;

use crate::create_layer::mutation::CreateLayer;
use crate::reorder_layers::mutation::ReorderLayers;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UngroupLayer {
    pub layer_id: String,
}

/// 📐️ A released child's placement in the parent's space: the dissolved group's transform applied after its own.
pub fn released_transform(group: &RasterTransform, local: &RasterTransform) -> RasterTransform {
    if *group == RasterTransform::default() {
        return local.clone();
    }
    RasterTransform::from_affine(semio_framework_pixels::compositing::multiply(group.as_affine(), local.as_affine()))
}

/// 🎭️ A released child's mask: an unlinked mask lives in the parent's space, so it moves with the child; a linked one follows the
/// child's own transform.
fn released_mask(group: &RasterTransform, mask: &Option<RasterLayerMask>) -> Option<RasterLayerMask> {
    let mask = mask.as_ref().filter(|mask| !mask.linked)?;
    let transform = released_transform(group, &mask.transform);
    (transform != mask.transform).then(|| RasterLayerMask { transform, ..mask.clone() })
}

/// 🩹️ What leaving the group changes on one child.
struct Release<'a> {
    id: &'a str,
    transform: Option<(RasterTransform, RasterTransform)>,
    mask: Option<(Option<RasterLayerMask>, RasterLayerMask)>,
}

fn release<'a>(group: &RasterTransform, child: &'a RasterLayerNode) -> Release<'a> {
    let (transform, mask) = match child {
        RasterLayerNode::Pixel { transform, mask, .. } | RasterLayerNode::Group { transform, mask, .. } => {
            let next = released_transform(group, transform);
            ((next != *transform).then(|| (transform.clone(), next)), released_mask(group, mask).map(|next| (mask.clone(), next)))
        }
        RasterLayerNode::Adjustment { .. } => (None, None),
    };
    Release { id: layer_node_id(child), transform, mask }
}

fn missing(layer_id: &str) -> protocol::MutationOutcome<RasterDiff> {
    protocol::MutationOutcome::error("mutation.target-missing", format!("Group \"{layer_id}\" does not exist."), [layer_id.to_string()])
}

/// 🐘️ The most layers one ungroup releases: its inverse is one row for the group plus at most three per layer, inside the
/// `x-semio-inverse-rows` bound of the leaf schema.
pub const UNGROUP_MAXIMUM_CHILDREN: usize = 1365;

pub fn diff(payload: &UngroupLayer, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
    let id = payload.layer_id.as_str();
    let (Some(RasterLayerNode::Group { children, transform, .. }), Some((parent_id, at))) = (find_layer(&base.layers, id), locate_layer(&base.layers, id)) else { return missing(id) };
    if children.len() > UNGROUP_MAXIMUM_CHILDREN {
        return protocol::MutationOutcome::error("mutation.too-large", format!("Group \"{id}\" holds more than {UNGROUP_MAXIMUM_CHILDREN} layers."), [id.to_string()]);
    }
    let mut delta = RasterLayersDelta { removed: vec![RasterLayerRemoval { id: id.to_string(), parent_id: parent_id.clone(), index: at }], ..Default::default() };
    for (index, child) in children.iter().enumerate() {
        let released = release(transform, child);
        delta.moved.push(RasterLayerRelocation { id: released.id.to_string(), from: RasterLayerAddress { parent_id: Some(id.to_string()), index }, to: RasterLayerAddress { parent_id: parent_id.clone(), index: at + index } });
        if released.transform.is_some() || released.mask.is_some() {
            let patch = RasterLayerPatch { transform: released.transform.map(|(_, next)| next), mask_content: released.mask.map(|(_, next)| RasterMaskContent { mask: Some(next) }), ..Default::default() };
            delta.modified.push(RasterLayerModification { id: released.id.to_string(), patch });
        }
    }
    protocol::MutationOutcome::new(RasterDiff { layers: Some(delta), ..Default::default() })
}

/// ↩️ The steps that rebuild the group, listed so that the reverse replay creates it empty at its old position, gathers the released
/// layers and then restores each placement that still is what the release wrote.
pub fn inverse<Op>(payload: &UngroupLayer, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<CreateLayer> + From<ReorderLayers> + From<ChangeLayerTransform> + From<ChangeLayerMask>,
{
    let group_id = payload.layer_id.as_str();
    let (Some(RasterLayerNode::Group { id, name, visible, locked, clipping, opacity, blend_mode, transform, mask, children, style }), Some((parent_id, index))) = (find_layer(&base.layers, group_id), locate_layer(&base.layers, group_id)) else { return Ok(Vec::new()) };
    let shell = RasterLayerNode::Group { id: id.clone(), name: name.clone(), visible: *visible, locked: *locked, clipping: *clipping, opacity: *opacity, blend_mode: *blend_mode, transform: transform.clone(), mask: mask.clone(), children: Vec::new(), style: style.clone() };
    let mut steps: Vec<Op> = vec![Op::from(CreateLayer { parent_id, index, layer: Box::new(shell) })];
    for (slot, child) in children.iter().enumerate() {
        steps.push(Op::from(ReorderLayers { layer_id: layer_node_id(child).to_string(), parent_id: Some(group_id.to_string()), index: slot }));
    }
    for child in children {
        let released = release(transform, child);
        if let Some((before, after)) = released.transform {
            steps.push(Op::from(ChangeLayerTransform { layer_id: released.id.to_string(), expected: after, transform: before }));
        }
        if let Some((before, after)) = released.mask {
            steps.push(Op::from(ChangeLayerMask { layer_id: released.id.to_string(), expected: Some(after), mask: before }));
        }
    }
    steps.reverse();
    Ok(steps)
}

impl<Op> protocol::MutationKind<RasterSnapshot, Op> for UngroupLayer
where
    Op: protocol::Mutation<RasterSnapshot, Diff = RasterDiff> + From<UngroupLayer>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "ungroup", entity: "layer", kind: "ungroup-layer", record: "UngroupedLayer" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Ungroup layers", "Gruppe auflösen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for UngroupLayer
where
    Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = RasterDiff> + From<UngroupLayer> + From<CreateLayer> + From<ReorderLayers> + From<ChangeLayerTransform> + From<ChangeLayerMask>,
{
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        diff(self, base)
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse(self, base)
    }
}
