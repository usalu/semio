//! 🌲️ Validation and application of layer patches, layer deltas, asset deltas and pixel regions onto a snapshot.

use super::*;

pub fn remove_layer_from_tree(layers: &mut Vec<RasterLayerNode>, target_id: &str) -> Option<RasterLayerNode> {
    if let Some(index) = layers.iter().position(|layer| layer_node_id(layer) == target_id) {
        return Some(layers.remove(index));
    }
    for layer in layers.iter_mut() {
        if let RasterLayerNode::Group { children, .. } = layer {
            if let Some(removed) = remove_layer_from_tree(children, target_id) {
                return Some(removed);
            }
        }
    }
    None
}

/// 🪜️ Files every nested layer's parent group, so depths and ancestor chains read without walking the tree again.
fn parents_of<'a>(layers: &'a [RasterLayerNode], parent: Option<&'a str>, parents: &mut std::collections::BTreeMap<&'a str, &'a str>) {
    for layer in layers {
        if let Some(parent) = parent {
            parents.insert(layer_node_id(layer), parent);
        }
        if let RasterLayerNode::Group { id, children, .. } = layer {
            parents_of(children, Some(id), parents);
        }
    }
}

/// 🧗️ The layer `id` and every group around it, nearest first.
fn lineage<'p, 'a: 'p>(parents: &'p std::collections::BTreeMap<&'a str, &'a str>, id: &'a str) -> impl Iterator<Item = &'a str> + 'p {
    std::iter::successors(Some(id), |id| parents.get(*id).copied())
}

fn validate_layer_patch(node: &RasterLayerNode, patch: &RasterLayerPatch) -> protocol::MutationApplyResult<()> {
    if patch.transform.is_some()&&(patch.transform_x.is_some()||patch.transform_y.is_some()){return Err(protocol::MutationApplyError::new("mutation.apply.ambiguous-transform","full and partial transforms cannot occur in one patch"));}
    if let Some(transform)=&patch.transform {semio_framework_pixels::compositing::inverse(transform.as_affine()).map_err(|_|protocol::MutationApplyError::new("mutation.apply.invalid-transform","transform must be invertible"))?;}
    let invalid = match node {
        RasterLayerNode::Pixel { .. } => patch.adjustment_kind.is_some() || patch.adjustment_parameters.is_some(),
        RasterLayerNode::Group { .. } => patch.layer_content.is_some() || patch.pixel_content.is_some() || patch.width.is_some() || patch.height.is_some() || patch.adjustment_kind.is_some() || patch.adjustment_parameters.is_some(),
        RasterLayerNode::Adjustment { .. } => patch.layer_style.is_some() || patch.layer_content.is_some() || patch.mask_content.is_some() || patch.pixel_content.is_some() || patch.transform.is_some() || patch.transform_x.is_some() || patch.transform_y.is_some() || patch.width.is_some() || patch.height.is_some(),
    };
    if let (RasterLayerNode::Adjustment { adjustment_kind, params, .. }, true) = (node, patch.adjustment_kind.is_some() || patch.adjustment_parameters.is_some()) {
        let rows = patch.adjustment_parameters.as_deref().unwrap_or_default();
        let known = |name: &str| semio_s_artifact_raster_raster_model::RASTER_ADJUSTMENT_KINDS.iter().any(|kind| semio_s_artifact_raster_raster_model::adjustment_parameter_names(kind).contains(&name));
        let target = patch.adjustment_kind.as_deref().unwrap_or(adjustment_kind);
        let checked = semio_s_artifact_raster_raster_model::validate_adjustment(target, &|name| match rows.iter().find(|row| row.parameter == name) {
            Some(row) => row.value.as_ref().map(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::value),
            None => params.get(name),
        });
        if checked.is_err() || rows.iter().enumerate().any(|(index, row)| !known(&row.parameter) || rows[..index].iter().any(|prior| prior.parameter == row.parameter)) {
            return Err(protocol::MutationApplyError::new("mutation.apply.invalid-parameter", "invalid adjustment parameter patch"));
        }
        let added = rows.iter().filter(|row| row.value.is_some() && !params.contains_key(&row.parameter)).count();
        let removed = rows.iter().filter(|row| row.value.is_none() && params.contains_key(&row.parameter)).count();
        if params.len() + added - removed > semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY {
            return Err(protocol::MutationApplyError::new("mutation.apply.parameter-capacity", "adjustment parameter capacity exceeded"));
        }
    }
    if invalid {
        return Err(protocol::MutationApplyError::new("mutation.apply.invalid-target", "layer patch contains fields unsupported by the target layer kind"));
    }
    Ok(())
}

fn apply_layer_patch(node: &mut RasterLayerNode, patch: &RasterLayerPatch) -> RasterLayerPatch {
    let mut inverse = RasterLayerPatch::default();
    if let (Some(content), RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. }) = (&patch.mask_content, &mut *node) {
        inverse.mask_content = Some(semio_s_artifact_raster_raster_model::RasterMaskContent { mask: std::mem::replace(mask, content.mask.clone()) });
    }
    match node {
        RasterLayerNode::Pixel { name, visible, locked, clipping, alpha_locked, opacity, blend_mode, transform, width, height, image_key, content: held, style, .. } => {
            if let Some(change) = &patch.layer_style {
                inverse.layer_style = Some(semio_s_artifact_raster_raster_model::RasterLayerStyleChange { style: std::mem::replace(style, change.style.clone()) });
            }
            if let Some(change) = &patch.layer_content {
                inverse.layer_content = Some(semio_s_artifact_raster_raster_model::RasterLayerContentChange { content: std::mem::replace(held, change.content.clone()) });
            }
            if patch.pixel_content.is_some() || patch.width.is_some() || patch.height.is_some() {
                inverse.pixel_content = Some(semio_s_artifact_raster_raster_model::RasterPixelContent { image_key: image_key.clone(), width: *width, height: *height });
            }
            if let Some(content) = &patch.pixel_content {
                *image_key = content.image_key.clone();
                *width = content.width;
                *height = content.height;
            }
            if let Some(value) = &patch.transform {
                inverse.transform = Some(transform.clone());
                *transform = value.clone();
            }
            if let Some(value) = &patch.name {
                inverse.name = Some(name.clone());
                *name = value.clone();
            }
            if let Some(value) = patch.visible {
                inverse.visible = Some(*visible);
                *visible = value;
            }
            if let Some(value)=patch.locked {inverse.locked=Some(*locked);*locked=value;}
            if let Some(value)=patch.clipping {inverse.clipping=Some(*clipping);*clipping=value;}
            if let Some(value)=patch.alpha_locked {inverse.alpha_locked=Some(*alpha_locked);*alpha_locked=value;}
            if let Some(value) = patch.opacity {
                inverse.opacity = Some(*opacity);
                *opacity = value;
            }
            if let Some(value) = patch.blend_mode {
                inverse.blend_mode = Some(*blend_mode);
                *blend_mode = value;
            }
            if let Some(value) = patch.transform_x {
                inverse.transform_x = Some(transform.x);
                transform.x = value;
            }
            if let Some(value) = patch.transform_y {
                inverse.transform_y = Some(transform.y);
                transform.y = value;
            }
            if let Some(value) = patch.width {
                *width = Some(value);
            }
            if let Some(value) = patch.height {
                *height = Some(value);
            }
        }
        RasterLayerNode::Group { name, visible, locked, clipping, opacity, blend_mode, transform, style, .. } => {
            if let Some(change) = &patch.layer_style {
                inverse.layer_style = Some(semio_s_artifact_raster_raster_model::RasterLayerStyleChange { style: std::mem::replace(style, change.style.clone()) });
            }
            if let Some(value)=&patch.transform {inverse.transform=Some(std::mem::replace(transform,value.clone()));}
            if let Some(value) = &patch.name {
                inverse.name = Some(name.clone());
                *name = value.clone();
            }
            if let Some(value) = patch.visible {
                inverse.visible = Some(*visible);
                *visible = value;
            }
            if let Some(value)=patch.locked {inverse.locked=Some(*locked);*locked=value;}
            if let Some(value)=patch.clipping {inverse.clipping=Some(*clipping);*clipping=value;}
            if let Some(value) = patch.opacity {
                inverse.opacity = Some(*opacity);
                *opacity = value;
            }
            if let Some(value) = patch.blend_mode {
                inverse.blend_mode = Some(*blend_mode);
                *blend_mode = value;
            }
            if let Some(value) = patch.transform_x {
                inverse.transform_x = Some(transform.x);
                transform.x = value;
            }
            if let Some(value) = patch.transform_y {
                inverse.transform_y = Some(transform.y);
                transform.y = value;
            }
        }
        RasterLayerNode::Adjustment { name, visible, locked, clipping, opacity, blend_mode, adjustment_kind, params, .. } => {
            if let Some(parameters)=&patch.adjustment_parameters {
                inverse.adjustment_parameters=Some(parameters.iter().map(|row| {
                    let previous=params.remove_entry(&row.parameter).map(|mut entry| entry.take().1);
                    let value=previous.map(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::new);
                    semio_s_artifact_raster_raster_model::RasterAdjustmentParameter {parameter:row.parameter.clone(),value}
                }).collect());
                for row in parameters {if let Some(next)=&row.value {params.insert(row.parameter.clone(),next.literal()).expect("validated parameter fits owned map");}}
            }
            if let Some(value) = &patch.name {
                inverse.name = Some(name.clone());
                *name = value.clone();
            }
            if let Some(value) = patch.visible {
                inverse.visible = Some(*visible);
                *visible = value;
            }
            if let Some(value)=patch.locked {inverse.locked=Some(*locked);*locked=value;}
            if let Some(value)=patch.clipping {inverse.clipping=Some(*clipping);*clipping=value;}
            if let Some(value) = patch.opacity {
                inverse.opacity = Some(*opacity);
                *opacity = value;
            }
            if let Some(value) = patch.blend_mode {
                inverse.blend_mode = Some(*blend_mode);
                *blend_mode = value;
            }
            if let Some(value) = &patch.adjustment_kind {
                inverse.adjustment_kind = Some(adjustment_kind.clone());
                *adjustment_kind = value.clone();
            }
        }
    }
    inverse
}

pub fn patch_layer_in_tree(layers: &mut [RasterLayerNode], target_id: &str, patch: &RasterLayerPatch) -> Option<RasterLayerPatch> {
    for layer in layers.iter_mut() {
        if layer_node_id(layer) == target_id {
            return Some(apply_layer_patch(layer, patch));
        }
        if let RasterLayerNode::Group { children, .. } = layer {
            if let Some(inverse) = patch_layer_in_tree(children, target_id, patch) {
                return Some(inverse);
            }
        }
    }
    None
}

/// 📍️ The child list of `parent_id` (the root list when absent).
pub(super) fn container_of<'a>(layers: &'a [RasterLayerNode], parent_id: Option<&str>) -> Option<&'a [RasterLayerNode]> {
    let Some(parent_id) = parent_id else { return Some(layers) };
    layers.iter().find_map(|layer| match layer {
        RasterLayerNode::Group { id, children, .. } if id.as_str() == parent_id => Some(children.as_slice()),
        RasterLayerNode::Group { children, .. } => container_of(children, Some(parent_id)),
        _ => None,
    })
}

pub(super) fn container_mut<'a>(layers: &'a mut Vec<RasterLayerNode>, parent_id: Option<&str>) -> Option<&'a mut Vec<RasterLayerNode>> {
    let Some(parent_id) = parent_id else { return Some(layers) };
    for layer in layers.iter_mut() {
        if let RasterLayerNode::Group { id, children, .. } = layer {
            if id.as_str() == parent_id {
                return Some(children);
            }
            if let Some(found) = container_mut(children, Some(parent_id)) {
                return Some(found);
            }
        }
    }
    None
}

/// 🧮️ Checks that `entering` rows fit the after list of a child list that keeps `survivors` rows: every after index lies inside it,
/// no two rows take one slot.
pub(super) fn check_slots(survivors: usize, entering: &[(usize, RasterLayerNode)]) -> protocol::MutationApplyResult<()> {
    let after = survivors + entering.len();
    for (index, (at, _)) in entering.iter().enumerate() {
        if *at >= after {
            return Err(protocol::MutationApplyError::new("mutation.apply.invalid-index", "entering layer lies past the end of the after list").at(["inserted".to_string(), index.to_string()]));
        }
        if entering[..index].iter().any(|(prior, _)| prior == at) {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "two layers take the same after index").at(["inserted".to_string(), index.to_string()]));
        }
    }
    Ok(())
}

/// 🧩 Rebuilds one child list: the entering rows take their after index, the surviving rows fill the free slots in order. The
/// rows were validated by [`check_slots`].
pub(super) fn place_entering(children: &mut Vec<RasterLayerNode>, entering: Vec<(usize, RasterLayerNode)>) {
    let survivors = std::mem::take(children);
    let mut slots: Vec<Option<RasterLayerNode>> = (0..survivors.len() + entering.len()).map(|_| None).collect();
    for (at, node) in entering {
        slots[at] = Some(node);
    }
    let mut rest = survivors.into_iter();
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        *slot = rest.next();
    }
    *children = slots.into_iter().flatten().collect();
}

/// 🧩 Applies a positional layer delta to a layer tree: leaving rows (removed and moved) are checked at their base address and
/// lifted out deepest first, so a layer that leaves a subtree which itself leaves is taken out before it, then every container with entering rows (inserted and moved) is rebuilt slot by slot — entering rows take their
/// after index, surviving siblings fill the remaining slots in order — and the patches write last.
pub fn apply_layers_delta(layers: &[RasterLayerNode], delta: &RasterLayersDelta) -> protocol::MutationApplyResult<Vec<RasterLayerNode>> {
    let at_base = |parent: &Option<String>, index: usize, id: &str| container_of(layers, parent.as_deref()).and_then(|children| children.get(index)).is_some_and(|node| layer_node_id(node) == id);
    let mut parents = std::collections::BTreeMap::new();
    parents_of(layers, None, &mut parents);
    let mut leaving: Vec<&str> = Vec::new();
    for (index, row) in delta.removed.iter().enumerate() {
        if !at_base(&row.parent_id, row.index, &row.id) {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "removed layer is not at its base address").at(["removed".to_string(), index.to_string()]));
        }
        if leaving.contains(&row.id.as_str()) {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "layer is removed or moved more than once").at(["removed".to_string(), index.to_string()]));
        }
        leaving.push(&row.id);
    }
    for (index, row) in delta.moved.iter().enumerate() {
        if !at_base(&row.from.parent_id, row.from.index, &row.id) {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "moved layer is not at its base address").at(["moved".to_string(), index.to_string()]));
        }
        if leaving.contains(&row.id.as_str()) {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "layer is removed or moved more than once").at(["moved".to_string(), index.to_string()]));
        }
        leaving.push(&row.id);
        let beneath_itself = row.to.parent_id.as_deref().is_some_and(|parent_id| lineage(&parents, parent_id).take_while(|id| *id == row.id || !delta.moved.iter().any(|other| other.id == *id)).any(|id| id == row.id));
        if beneath_itself {
            return Err(protocol::MutationApplyError::new("mutation.apply.invalid-target", "layer cannot be moved beneath itself").at(["moved".to_string(), index.to_string(), "to".to_string()]));
        }
    }
    let mut modified = std::collections::BTreeSet::new();
    for (index, entry) in delta.modified.iter().enumerate() {
        if !modified.insert(entry.id.as_str()) {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "layer is modified more than once").at(["modified".to_string(), index.to_string()]));
        }
        if delta.removed.iter().any(|row| row.id == entry.id) {
            return Err(protocol::MutationApplyError::new("mutation.apply.conflicting-target", "layer cannot be removed and modified").at(["modified".to_string(), index.to_string()]));
        }
        let node = find_layer(layers, &entry.id).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "modified layer does not exist").at(["modified".to_string(), index.to_string()]))?;
        validate_layer_patch(node, &entry.patch).map_err(|error| error.under(["modified".to_string(), index.to_string()]))?;
    }
    let mut identities: std::collections::BTreeSet<String> = flatten_raster_layers(layers).into_iter().map(|node| layer_node_id(node).to_string()).collect();
    for row in &delta.removed {
        for id in find_layer(layers, &row.id).map(subtree_ids_of).unwrap_or_default() {
            identities.remove(&id);
        }
    }
    for (index, insertion) in delta.inserted.iter().enumerate() {
        if !identities.insert(layer_node_id(&insertion.layer).to_string()) {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "inserted layer identity already exists").at(["inserted".to_string(), index.to_string()]));
        }
    }
    let mut next = layers.to_vec();
    let mut pending: Vec<(Option<String>, Vec<(usize, RasterLayerNode)>)> = Vec::new();
    let mut departing: Vec<(&str, Option<(usize, &RasterLayerRelocation)>)> = delta.moved.iter().enumerate().map(|(index, row)| (row.id.as_str(), Some((index, row)))).chain(delta.removed.iter().map(|row| (row.id.as_str(), None))).collect();
    departing.sort_by_cached_key(|(id, _)| std::cmp::Reverse(lineage(&parents, id).count()));
    for (id, relocation) in departing {
        match (remove_layer_from_tree(&mut next, id), relocation) {
            (Some(node), Some((_, row))) => enter(&mut pending, &row.to.parent_id, row.to.index, node),
            (Some(node), None) => semio_s_artifact_raster_raster_model::retire_raster_layer(node),
            (None, Some((index, _))) => {
                retire_pending(pending, next);
                return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "moved layer does not exist").at(["moved".to_string(), index.to_string()]));
            }
            (None, None) => {}
        }
    }
    for insertion in &delta.inserted {
        enter(&mut pending, &insertion.parent_id, insertion.index, insertion.layer.clone());
    }
    while !pending.is_empty() {
        let before = pending.len();
        let mut waiting = Vec::new();
        let mut batch = std::mem::take(&mut pending).into_iter();
        while let Some((parent, rows)) = batch.next() {
            match container_mut(&mut next, parent.as_deref()) {
                Some(children) => match check_slots(children.len(), &rows) {
                    Ok(()) => place_entering(children, rows),
                    Err(error) => {
                        semio_s_artifact_raster_raster_model::retire_raster_layers(rows.into_iter().map(|(_, node)| node).collect());
                        retire_pending(batch.collect(), Vec::new());
                        retire_pending(waiting, next);
                        return Err(error);
                    }
                },
                None => waiting.push((parent, rows)),
            }
        }
        if waiting.len() == before {
            retire_pending(waiting, next);
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "an entering layer's parent group does not exist").at(["inserted"]));
        }
        pending = waiting;
    }
    for (index, entry) in delta.modified.iter().enumerate() {
        if let Err(error) = apply_layer_patch_entry(&mut next, entry) {
            semio_s_artifact_raster_raster_model::retire_raster_layers(next);
            return Err(error.under(["modified".to_string(), index.to_string()]));
        }
    }
    let next_ids: Vec<_> = flatten_raster_layers(&next).into_iter().map(layer_node_id).collect();
    if next_ids.iter().enumerate().any(|(index, id)| next_ids[..index].contains(id)) {
        drop(next_ids);
        semio_s_artifact_raster_raster_model::retire_raster_layers(next);
        return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "resulting layer tree contains duplicate identities").at(["identities"]));
    }
    Ok(next)
}

/// ➡️ Files `node` as an entering row of the container `parent`.
fn enter(pending: &mut Vec<(Option<String>, Vec<(usize, RasterLayerNode)>)>, parent: &Option<String>, index: usize, node: RasterLayerNode) {
    match pending.iter_mut().find(|(container, _)| container == parent) {
        Some((_, rows)) => rows.push((index, node)),
        None => pending.push((parent.clone(), vec![(index, node)])),
    }
}

/// 🫧 Closes the owners a refused apply still holds.
fn retire_pending(pending: Vec<(Option<String>, Vec<(usize, RasterLayerNode)>)>, tree: Vec<RasterLayerNode>) {
    for (_, rows) in pending {
        semio_s_artifact_raster_raster_model::retire_raster_layers(rows.into_iter().map(|(_, node)| node).collect());
    }
    semio_s_artifact_raster_raster_model::retire_raster_layers(tree);
}

fn apply_layer_patch_entry(layers: &mut [RasterLayerNode], entry: &RasterLayerModification) -> protocol::MutationApplyResult<()> {
    patch_layer_in_tree(layers, &entry.id, &entry.patch).map(|_| ()).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "modified layer does not exist"))
}

fn validate_assets_delta<T>(assets: &semio_s_artifact_raster_raster_model::RasterOwnedMap<T>, delta: &RasterAssetsDelta) -> protocol::MutationApplyResult<()> {
    let additional = delta.entries.iter().filter(|(key, value)| value.is_some() && !assets.contains_key(key)).count();
    let removed = delta.entries.iter().filter(|(key,value)|value.is_none()&&assets.contains_key(key)).count();
    assets.validate_additional_unique_entries(additional.saturating_sub(removed)).map_err(|reason| protocol::MutationApplyError::new("mutation.apply.capacity", reason))?;
    for (key, value) in &delta.entries {
        if value.is_none() && !assets.contains_key(key) {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "removed asset does not exist").at([key.as_str()]));
        }
    }
    Ok(())
}

impl MutationDiff<RasterSnapshot> for RasterDiff {
    fn retire_cold(self) {
        let RasterDiff { schema: _, id: _, title: _, canvas: _, guides: _, layers, assets: _, pixels: _ } = self;
        if let Some(layers) = layers {
            for insertion in layers.inserted {
                semio_s_artifact_raster_raster_model::retire_raster_layer(insertion.layer);
            }
        }
    }
    fn retire_projection(projection: RasterSnapshot) {
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(projection);
    }
}

impl protocol::ColdMutationDiff<RasterSnapshot> for RasterDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        take!(schema);
        take!(id);
        take!(title);
        take!(canvas);
        take!(guides);
        match (&mut self.layers, other.layers) {
            (Some(dst), Some(src)) => absorb_layers_delta(dst, src),
            (None, Some(src)) => self.layers = Some(src),
            _ => {}
        }
        match (&mut self.assets, other.assets) {
            (Some(dst), Some(src)) => {
                dst.entries.extend(src.entries);
            }
            (None, Some(src)) => self.assets = Some(src),
            _ => {}
        }
        self.pixels.extend(other.pixels);
    }

    /// 🧬️ Applies the sparse delta to a snapshot, POPULATED maps included. `RasterOwnedMap::clone` is
    /// a real deep copy bounded by construction (64 entries over 8 pages) and needs no retained page
    /// authority, so the blanket "populated Raster maps require the retained initialization
    /// authority" refusal that used to head this function only ever stopped the framework's own
    /// history folds: `redo` re-applies the reinstated edit's forwards through here, and so do a fold
    /// to base, a `.spr` reload and a remote ingest — every one of them was refused on a demo-shaped
    /// document (🖨️raster's redo clause, measured 2026-09-20). Asset REMOVAL is not retained either:
    /// the map hands back its exact `(key, child)` pair and the emptied page backing is released
    /// explicitly, so the history arithmetic can undo and redo `remove-layer-asset` like any verb.
    fn apply(&self, unpublished: &mut RasterSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let applied = (|snapshot: &RasterSnapshot| -> protocol::MutationApplyResult<RasterSnapshot> {
        Ok({
            if let Some(assets) = &self.assets {
                validate_assets_delta(&snapshot.assets, assets).map_err(|error| error.under(["assets"]))?;
            }
            let mut next = snapshot.clone();
            if let Some(schema) = &self.schema {
                next.schema = schema.clone();
            }
            if let Some(id) = &self.id {
                next.id = id.clone();
            }
            if let Some(title) = &self.title {
                next.title = title.clone();
            }
            if let Some(canvas) = &self.canvas {
                if let Err(reason) = canvas.validate() {
                    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(next);
                    return Err(protocol::MutationApplyError::new("mutation.apply.invalid-canvas", reason).at(["canvas"]));
                }
                next.canvas = *canvas;
            }
            if let Some(guides) = &self.guides {
                if let Err(reason) = semio_s_artifact_raster_raster_model::validate_raster_guides(guides) {
                    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(next);
                    return Err(protocol::MutationApplyError::new("mutation.apply.invalid-guides", reason).at(["guides"]));
                }
                next.guides = guides.clone();
            }
            if let Some(delta) = &self.layers {
                let displaced = std::mem::take(&mut next.layers);
                let applied = apply_layers_delta(&displaced, delta);
                semio_s_artifact_raster_raster_model::retire_raster_layers(displaced);
                match applied {
                    Ok(layers) => next.layers = layers,
                    Err(error) => {
                        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(next);
                        return Err(error.under(["layers"]));
                    }
                }
            }
            if let Some(assets) = &self.assets {
                for (key,value) in &assets.entries {
                    if value.is_none(){
                        let mut removed=next.assets.remove_entry(key).expect("asset removal was validated against this projection before ownership was cloned");
                        drop(removed.take());
                    }
                }
                for (key, value) in &assets.entries {
                    match value {
                        Some(asset) => {
                            next.assets.insert(key.clone(), semio_s_artifact_raster_raster_model::mint_raster_image_child(key, asset)).expect("unique Raster assets fit the preflighted map capacity");
                        }
                        None => {}
                    }
                }
                while let Some(page) = next.assets.take_empty_page_backing() {
                    page.release();
                }
            }
            for region in &self.pixels {
                let displaced = next;
                match apply_pixel_region(&displaced, region, capability) {
                    Ok(applied) => {
                        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(displaced);
                        next = applied;
                    }
                    Err(error) => {
                        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(displaced);
                        return Err(error.under(["pixels"]));
                    }
                }
            }
            next
        })
    
        })(&*unpublished)?;
        let displaced = std::mem::replace(unpublished, applied);
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(displaced);
        Ok(())
    }
}

//#region 🔖️PixelRegions
/// 🖌️ Applies one pixel region: the target image is rewritten in that rectangle, filed as a new content-addressed asset and
/// the layer (or its mask) repointed — the derived handle is minted here, from the applied pixels.
fn apply_pixel_region(snapshot: &RasterSnapshot, region: &RasterPixelRegion, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<RasterSnapshot> {

    let filed = painted_region(snapshot, region)?;
    let (diff, messages) = painted_diff(filed, snapshot, &region.layer_id, &region.target, None).into_parts();
    if messages.iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)) {
        MutationDiff::<RasterSnapshot>::retire_cold(diff);
        return Err(protocol::MutationApplyError::new("mutation.apply.capacity", "The rewritten image cannot be filed in the asset pool."));
    }
    let mut next = snapshot.clone();
    let applied = match protocol::ColdMutationDiff::<RasterSnapshot>::apply(&diff, &mut next, capability) {
        Ok(()) => Ok(next),
        Err(error) => {
            semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(next);
            Err(error)
        }
    };
    MutationDiff::<RasterSnapshot>::retire_cold(diff);
    applied
}
//#endregion 🔖️PixelRegions
