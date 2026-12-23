//! 🫧️ Retained `ungroup-layer`: the group's children take its place one owner per turn, so no layer is ever cloned or dropped.

use super::*;
use super::inverse::{mask, text};
use semio_s_artifact_raster_raster_model::RasterLayerMask;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform::ChangeLayerTransform;
use semio_s_artifact_raster_raster_mutations_layers::{create_layer::CreateLayer, reorder_layers::ReorderLayers, ungroup_layer::released_transform};
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask::ChangeLayerMask;

#[derive(Clone, Copy)]
enum Stage {
    Detach,
    Tail,
    Release,
    Head,
    Reverse(usize),
    Attach,
    Reserve,
    Restore(usize),
    Reorder(usize),
    Create,
}

/// 🧺️ The owners in flight while one group dissolves; `merged` is built back to front.
pub(super) struct RasterUngrouping {
    parent: Option<RasterLayerAddress>,
    at: usize,
    released: usize,
    merged: Vec<RasterLayerNode>,
    rest: Vec<RasterLayerNode>,
    group: Option<RasterLayerNode>,
    stage: Stage,
}

fn bytes(capacity: usize) -> usize {
    capacity * size_of::<RasterLayerNode>()
}

fn quote(copy: usize, capacity: usize, release: usize) -> semio_framework_value::RetirementDemand {
    semio_framework_value::RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, release_bytes: release, depth: 1, ..Default::default() }
}

fn place(node: &mut RasterLayerNode, group: &RasterTransform) {
    if let RasterLayerNode::Pixel { transform, mask, .. } | RasterLayerNode::Group { transform, mask, .. } = node {
        *transform = released_transform(group, transform);
        if let Some(mask) = mask.as_mut().filter(|mask| !mask.linked) {
            mask.transform = released_transform(group, &mask.transform);
        }
    }
}

fn base_group<'a>(current: &'a RasterSnapshot, address: RasterLayerAddress) -> Result<(&'a String, &'a RasterTransform, &'a [RasterLayerNode]), &'static str> {
    match RasterLayerLocator::node_at(current, address) {
        Some(RasterLayerNode::Group { id, transform, children, .. }) => Ok((id, transform, children)),
        _ => Err("raster-store.mutation-ungroup-target"),
    }
}

fn mask_bytes(value: &Option<RasterLayerMask>) -> usize {
    value.as_ref().and_then(|mask| mask.image_key.as_ref()).map_or(0, String::len)
}

impl RasterUngrouping {
    /// 🧮️ Hands one still-owned layer to retirement.
    pub(super) fn surrender(&mut self) -> Option<RasterLayerNode> {
        self.merged.pop().or_else(|| self.rest.pop()).or_else(|| self.group.take())
    }

    /// 🕳️ Whether only the two emptied lists are left.
    pub(super) fn is_spent(&self) -> bool {
        self.merged.is_empty() && self.rest.is_empty() && self.group.is_none()
    }

    /// 📏️ Page bytes of the two emptied lists.
    pub(super) fn backing(&self) -> usize {
        bytes(self.merged.capacity()) + bytes(self.rest.capacity())
    }
}

impl RasterMutationCandidateAuthority {
    pub(super) fn ungroup_demands(&self, current: &RasterSnapshot) -> Result<semio_framework_value::RetirementDemand, &'static str> {
        let node = size_of::<RasterLayerNode>();
        let header = 2 * size_of::<Vec<RasterLayerNode>>();
        let address = self.primary.ok_or("raster-store.mutation-address")?;
        let Some(state) = self.ungroup.as_ref() else {
            let (_, _, children) = base_group(current, address)?;
            let siblings = match address.parent() {
                Some(parent) => base_group(current, parent)?.2.len(),
                None => current.layers.len(),
            };
            let capacity = bytes(siblings + children.len());
            return Ok(quote(size_of::<RasterUngrouping>(), capacity, 0));
        };
        Ok(match state.stage {
            Stage::Detach => quote(header, 0, 0),
            Stage::Tail | Stage::Release | Stage::Head => quote(2 * node, 0, 0),
            Stage::Reverse(_) => quote(3 * node, 0, 0),
            Stage::Attach => quote(header, 0, bytes(state.rest.capacity())),
            Stage::Reserve => {
                let count = 1 + 3 * state.released;
                quote(size_of::<Vec<RasterMutation>>(), count * size_of::<RasterMutation>(), 0)
            }
            Stage::Restore(left) => {
                let (_, _, children) = base_group(current, address)?;
                let child = &children[left - 1];
                let mask = match child {
                    RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. } => 2 * mask_bytes(mask),
                    RasterLayerNode::Adjustment { .. } => 0,
                };
                let text = 2 * RasterLayerLocator::node_id(child).len() + mask;
                quote(2 * size_of::<RasterMutation>() + text, text, 0)
            }
            Stage::Reorder(left) => {
                let (id, _, children) = base_group(current, address)?;
                let text = id.len() + RasterLayerLocator::node_id(&children[left - 1]).len();
                quote(size_of::<RasterMutation>() + text, text, 0)
            }
            Stage::Create => {
                let parent = address.parent().map(|parent| base_group(current, parent).map(|(id, _, _)| id.len())).transpose()?.unwrap_or(0);
                let shell = state.group.as_ref().map_or(0, |group| match group { RasterLayerNode::Group { children, .. } => bytes(children.capacity()), _ => 0 });
                quote(size_of::<RasterMutation>() + node + parent, node + parent, shell)
            }
        })
    }

    /// 🫧️ Advances the dissolve by one owner.
    pub(super) fn step_ungroup(&mut self, current: &RasterSnapshot, cx: &mut dyn RasterWork) -> Result<bool, &'static str> {
        let demand = self.ungroup_demands(current)?;
        if !admit_clone(cx, demand.copy_bytes, demand.capacity_bytes, demand.release_bytes) {
            return Ok(false);
        }
        let address = self.primary.ok_or("raster-store.mutation-address")?;
        let snapshot = self.value.as_mut().ok_or("raster-store.mutation-apply-snapshot")?;
        let mut capacity = demand.capacity_bytes;
        let Some(state) = self.ungroup.as_mut() else {
            let (_, _, children) = base_group(current, address)?;
            let released = children.len();
            let merged: Vec<RasterLayerNode> = empty_vec(demand.capacity_bytes / size_of::<RasterLayerNode>());
            capacity = bytes(merged.capacity());
            *self.ungroup = Some(RasterUngrouping { parent: address.parent(), at: address.index(), released, merged, rest: Vec::new(), group: None, stage: Stage::Detach });
            record_clone(cx, demand.copy_bytes, capacity, 0)?;
            return Ok(false);
        };
        let mut finished = false;
        match state.stage {
            Stage::Detach => {
                state.rest = std::mem::take(RasterLayerLocator::container_mut(snapshot, state.parent).ok_or("raster-store.mutation-remove-address")?);
                state.stage = Stage::Tail;
            }
            Stage::Tail => {
                if state.rest.len() > state.at + 1 {
                    state.merged.extend(state.rest.pop());
                } else {
                    state.group = state.rest.pop();
                    state.stage = Stage::Release;
                }
            }
            Stage::Release => match state.group.as_mut() {
                Some(RasterLayerNode::Group { transform, children, .. }) => match children.pop() {
                    Some(mut child) => {
                        place(&mut child, transform);
                        state.merged.push(child);
                    }
                    None => state.stage = Stage::Head,
                },
                _ => return Err("raster-store.mutation-ungroup-target"),
            },
            Stage::Head => match state.rest.pop() {
                Some(node) => state.merged.push(node),
                None => state.stage = Stage::Reverse(0),
            },
            Stage::Reverse(index) => {
                let length = state.merged.len();
                if index < length / 2 {
                    state.merged.swap(index, length - 1 - index);
                    state.stage = Stage::Reverse(index + 1);
                } else {
                    state.stage = Stage::Attach;
                }
            }
            Stage::Attach => {
                *RasterLayerLocator::container_mut(snapshot, state.parent).ok_or("raster-store.mutation-remove-address")? = std::mem::take(&mut state.merged);
                drop(std::mem::take(&mut state.rest));
                if self.prepare_inverse {
                    state.stage = Stage::Reserve;
                } else {
                    self.retirement.put(RasterDisplaced::Layer(state.group.take().ok_or("raster-store.mutation-ungroup-shell")?));
                    finished = true;
                }
            }
            Stage::Reserve => {
                let steps: Vec<RasterMutation> = empty_vec(demand.capacity_bytes / size_of::<RasterMutation>());
                capacity = steps.capacity() * size_of::<RasterMutation>();
                *self.inverse = Some(steps);
                state.stage = if state.released == 0 { Stage::Create } else { Stage::Restore(state.released) };
            }
            Stage::Restore(left) => {
                let (_, group, children) = base_group(current, address)?;
                let child = &children[left - 1];
                let steps = self.inverse.as_mut().ok_or("raster-store.inverse-clone")?;
                if let RasterLayerNode::Pixel { transform, mask: own, .. } | RasterLayerNode::Group { transform, mask: own, .. } = child {
                    let id = RasterLayerLocator::node_id(child);
                    if let Some(before) = own.as_ref().filter(|own| !own.linked) {
                        let placed = released_transform(group, &before.transform);
                        if placed != before.transform {
                            let mut after = mask(own);
                            if let Some(after) = after.as_mut() {
                                after.transform = placed;
                            }
                            steps.push(RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id: text(id), expected: after, mask: mask(own) }));
                        }
                    }
                    let placed = released_transform(group, transform);
                    if placed != *transform {
                        steps.push(RasterMutation::ChangeLayerTransform(ChangeLayerTransform { layer_id: text(id), expected: placed, transform: transform.clone() }));
                    }
                }
                state.stage = if left == 1 { Stage::Reorder(state.released) } else { Stage::Restore(left - 1) };
            }
            Stage::Reorder(left) => {
                let (id, _, children) = base_group(current, address)?;
                let child = RasterLayerLocator::node_id(&children[left - 1]);
                self.inverse.as_mut().ok_or("raster-store.inverse-clone")?.push(RasterMutation::ReorderLayers(ReorderLayers { layer_id: text(child), parent_id: Some(text(id)), index: left - 1 }));
                state.stage = if left == 1 { Stage::Create } else { Stage::Reorder(left - 1) };
            }
            Stage::Create => {
                let parent_id = address.parent().map(|parent| base_group(current, parent).map(|(id, _, _)| text(id))).transpose()?;
                let mut shell = state.group.take().ok_or("raster-store.mutation-ungroup-shell")?;
                if let RasterLayerNode::Group { children, .. } = &mut shell {
                    drop(std::mem::take(children));
                }
                self.inverse.as_mut().ok_or("raster-store.inverse-clone")?.push(RasterMutation::CreateLayer(CreateLayer { parent_id, index: state.at, layer: Box::new(shell) }));
                finished = true;
            }
        }
        record_clone(cx, demand.copy_bytes, capacity, demand.release_bytes)?;
        if finished {
            drop(self.ungroup.take());
            self.inverse_ready = self.prepare_inverse;
            self.phase = RasterMutationCandidatePhase::Drain;
        }
        Ok(false)
    }
}
