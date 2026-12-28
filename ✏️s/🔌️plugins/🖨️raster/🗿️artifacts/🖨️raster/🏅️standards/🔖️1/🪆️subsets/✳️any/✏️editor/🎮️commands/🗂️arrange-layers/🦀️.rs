//! 🗂️ Raster layer arrangement: group, ungroup, step, block drop and keyboard selection over the layer tree, each one undoable edit.

use crate::config::{RasterConfig, RasterConfigMutation};
use crate::layer_selection::{select_layers_effect, selected_roots};
use semio_s_artifact_raster_raster_editor_session::RASTER_EMPTY_GROUP_ROW_SUFFIX;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{create_layer_of_kind, find_layer, layer_blend_mode, layer_node_id, layer_visible, require_layer_edit, RasterBlendMode, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer;
use semio_s_artifact_raster_raster_mutations_layers::reorder_layers::ReorderLayers;
use semio_s_artifact_raster_raster_mutations_layers::ungroup_layer::UngroupLayer;

/// 🧭️ One arrangement of the selected layers. `Raise` points at the top of the stack, which the panel lists first.
#[derive(Clone, Debug, PartialEq)]
pub enum Arrangement {
    Group { name: Option<String> },
    Ungroup,
    Raise,
    Lower,
    ToTop,
    ToBottom,
    Drop { target_id: String, position: String },
    SelectAbove { extend: bool },
    SelectBelow { extend: bool },
}

struct Node {
    id: String,
    group: bool,
    children: Vec<Node>,
}

/// 🌳️ The tree shape the planned mutations are replayed on, so every index is the one its mutation meets.
struct Skeleton {
    roots: Vec<Node>,
    mutations: Vec<RasterMutation>,
}

fn shape(layers: &[RasterLayerNode]) -> Vec<Node> {
    layers.iter().map(|layer| match layer {
        RasterLayerNode::Group { children, .. } => Node { id: layer_node_id(layer).into(), group: true, children: shape(children) },
        _ => Node { id: layer_node_id(layer).into(), group: false, children: Vec::new() },
    }).collect()
}

fn locate(nodes: &[Node], parent: Option<&str>, id: &str) -> Option<(Option<String>, usize)> {
    nodes.iter().enumerate().find_map(|(index, node)| if node.id == id { Some((parent.map(str::to_owned), index)) } else { locate(&node.children, Some(&node.id), id) })
}

fn node<'a>(nodes: &'a [Node], id: &str) -> Option<&'a Node> {
    nodes.iter().find_map(|child| if child.id == id { Some(child) } else { node(&child.children, id) })
}

fn children_mut<'a>(nodes: &'a mut Vec<Node>, parent: Option<&str>) -> Option<&'a mut Vec<Node>> {
    let Some(parent) = parent else { return Some(nodes) };
    for child in nodes {
        if child.id == parent { return Some(&mut child.children); }
        if let Some(found) = children_mut(&mut child.children, Some(parent)) { return Some(found); }
    }
    None
}

fn missing() -> Fault { Fault::from("raster-layer-not-found") }

impl Skeleton {
    fn siblings(&self, parent: Option<&str>) -> Result<&[Node], Fault> {
        match parent { Some(parent) => node(&self.roots, parent).map(|node| node.children.as_slice()).ok_or_else(missing), None => Ok(&self.roots) }
    }
    fn place(&self, id: &str) -> Result<(Option<String>, usize), Fault> { locate(&self.roots, None, id).ok_or_else(missing) }
    /// 🔀️ Lifts `id` out and files it in `parent` at the index `at` picks from the list without it.
    fn relocate(&mut self, id: &str, parent: Option<String>, at: impl FnOnce(&[Node]) -> usize) -> Result<(), Fault> {
        let (from, from_index) = self.place(id)?;
        let lifted = children_mut(&mut self.roots, from.as_deref()).ok_or_else(missing)?.remove(from_index);
        let destination = children_mut(&mut self.roots, parent.as_deref()).ok_or_else(|| Fault::from("raster-layer-drop-cycle"))?;
        let index = at(destination).min(destination.len());
        destination.insert(index, lifted);
        if from != parent || from_index != index { self.mutations.push(RasterMutation::ReorderLayers(ReorderLayers { layer_id: id.into(), parent_id: parent, index })); }
        Ok(())
    }
}

/// ⌨️ The layer ids top to bottom as the panel lists them.
fn listed(layers: &[RasterLayerNode], ids: &mut Vec<String>) {
    for layer in layers.iter().rev() {
        ids.push(layer_node_id(layer).into());
        if let RasterLayerNode::Group { children, .. } = layer { listed(children, ids); }
    }
}

fn stepped_selection(layers: &[RasterLayerNode], selection: &[String], above: bool, extend: bool) -> Vec<String> {
    let mut order = Vec::new();
    listed(layers, &mut order);
    let at: Vec<usize> = order.iter().enumerate().filter(|(_, id)| selection.contains(id)).map(|(index, _)| index).collect();
    let Some(edge) = (if above { at.first() } else { at.last() }).copied() else { return order.first().cloned().into_iter().collect() };
    let next = if above { edge.saturating_sub(1) } else { (edge + 1).min(order.len() - 1) };
    let mut chosen = if extend { at.iter().map(|index| order[*index].clone()).collect() } else { Vec::new() };
    if !chosen.contains(&order[next]) { chosen.push(order[next].clone()); }
    chosen
}

fn emit(mutations: Vec<RasterMutation>, selection: Option<Vec<String>>) -> Emit<RasterMutation, RasterConfigMutation> {
    Emit { artifact_mutations: mutations, effects: selection.map(|ids| select_layers_effect(&ids)).into_iter().collect(), ..Default::default() }
}

/// 🎨️ Whether the look of a visible layer inside a group depends on the group keeping its layers apart from those below.
fn reaches_below(layer: &RasterLayerNode) -> bool {
    layer_visible(layer) && (matches!(layer, RasterLayerNode::Adjustment { .. }) || layer_blend_mode(layer) != RasterBlendMode::Normal)
}

/// 📣️ What ungrouping the selected groups stops applying to their layers, or nothing when every group is neutral.
pub fn ungroup_notice(layers: &[RasterLayerNode], selection: &[String], labels: &RasterGroupLabels) -> Option<String> {
    let chosen = selected_roots(layers, selection);
    let any = |changes: fn(&RasterLayerNode) -> bool| chosen.iter().any(|layer| matches!(layer, RasterLayerNode::Group { .. }) && changes(layer));
    let parts: Vec<&str> = [
        (any(|group| matches!(group, RasterLayerNode::Group { opacity, .. } if *opacity != 1.0)), &labels.ungroup_opacity),
        (any(|group| layer_blend_mode(group) != RasterBlendMode::Normal), &labels.ungroup_blend),
        (any(|group| matches!(group, RasterLayerNode::Group { mask: Some(mask), .. } if mask.enabled)), &labels.ungroup_mask),
        (any(|group| !layer_visible(group)), &labels.ungroup_hidden),
        (any(|group| matches!(group, RasterLayerNode::Group { children, .. } if children.iter().any(reaches_below))), &labels.ungroup_inner),
    ].into_iter().filter(|(applies, _)| *applies).map(|(_, label)| label.as_str()).collect();
    (!parts.is_empty()).then(|| format!("{}: {}. {}", labels.ungroup_lead.as_str(), parts.join("; "), labels.ungroup_undo.as_str()))
}

/// 🗣️ [`arrange`], telling the user in their language what an ungroup changes about the picture.
pub fn arrange_localized(document: &RasterSnapshot, selection: &[String], arrangement: &Arrangement, labels: Option<&RasterGroupLabels>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let mut emit = arrange(document, selection, arrangement)?;
    if *arrangement == Arrangement::Ungroup {
        let notice = labels.and_then(|labels| ungroup_notice(&document.layers, selection, labels));
        emit.effects.extend(notice.map(|message| semio_framework::kernel::Effect::Notify { message }));
    }
    Ok(emit)
}

/// 🗂️ Plans one arrangement of `selection` against the document; locked layers refuse as every structural edit does.
pub fn arrange(document: &RasterSnapshot, selection: &[String], arrangement: &Arrangement) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    if let Arrangement::Drop { target_id, .. } = arrangement {
        if let Some(group_id) = target_id.strip_suffix(RASTER_EMPTY_GROUP_ROW_SUFFIX) { return arrange(document, selection, &Arrangement::Drop { target_id: group_id.into(), position: "inside".into() }); }
    }
    let layers = &document.layers;
    if let Arrangement::SelectAbove { extend } | Arrangement::SelectBelow { extend } = arrangement {
        let chosen = stepped_selection(layers, selection, matches!(arrangement, Arrangement::SelectAbove { .. }), *extend);
        return Ok(if chosen.is_empty() { Emit::default() } else { emit(Vec::new(), Some(chosen)) });
    }
    let mut chosen: Vec<&RasterLayerNode> = selected_roots(layers, selection);
    if *arrangement == Arrangement::Ungroup { chosen.retain(|layer| matches!(layer, RasterLayerNode::Group { .. })); }
    if chosen.is_empty() { return Err(Fault::from(if *arrangement == Arrangement::Ungroup { "raster-layer-group-required" } else { "raster-layer-selection-required" })); }
    let ids: Vec<String> = chosen.iter().map(|layer| layer_node_id(layer).to_owned()).collect();
    if let Arrangement::Drop { target_id, .. } = arrangement {
        if ids.contains(target_id) { return Ok(Emit::default()); }
    }
    for id in &ids { require_layer_edit(layers, id, true).map_err(Fault::from)?; }
    let enterable = |id: &str| require_layer_edit(layers, id, false).is_ok();
    let mut tree = Skeleton { roots: shape(layers), mutations: Vec::new() };
    let mut reselect = None;
    match arrangement {
        Arrangement::Group { name } => {
            let (parent, index) = tree.place(ids.last().ok_or_else(missing)?)?;
            let mut group = create_layer_of_kind("group").map_err(|error| Fault::from(error.to_string()))?;
            if let (Some(name), RasterLayerNode::Group { name: title, .. }) = (name.as_deref().filter(|name| !name.trim().is_empty()), &mut group) { *title = name.into(); }
            let group_id = layer_node_id(&group).to_owned();
            children_mut(&mut tree.roots, parent.as_deref()).ok_or_else(missing)?.insert(index + 1, Node { id: group_id.clone(), group: true, children: Vec::new() });
            tree.mutations.push(RasterMutation::CreateLayer(CreateLayer { parent_id: parent, index: index + 1, layer: Box::new(group) }));
            for (slot, id) in ids.iter().enumerate() { tree.relocate(id, Some(group_id.clone()), |_| slot)?; }
            reselect = Some(vec![group_id]);
        }
        Arrangement::Ungroup => {
            let mut released = Vec::new();
            for layer in &chosen {
                let RasterLayerNode::Group { children, .. } = layer else { continue };
                released.extend(children.iter().map(|child| layer_node_id(child).to_owned()));
                tree.mutations.push(RasterMutation::UngroupLayer(UngroupLayer { layer_id: layer_node_id(layer).into() }));
            }
            reselect = Some(released);
        }
        Arrangement::Raise => for id in ids.iter().rev() {
            let (parent, index) = tree.place(id)?;
            match tree.siblings(parent.as_deref())?.get(index + 1) {
                Some(next) if ids.contains(&next.id) => {}
                Some(next) if next.group && enterable(&next.id) => { let group = next.id.clone(); tree.relocate(id, Some(group), |_| 0)?; }
                Some(_) => tree.relocate(id, parent, |_| index + 1)?,
                None => if let Some(group) = parent { let (outer, at) = tree.place(&group)?; tree.relocate(id, outer, |_| at + 1)?; },
            }
        },
        Arrangement::Lower => for id in &ids {
            let (parent, index) = tree.place(id)?;
            match index.checked_sub(1).map(|below| tree.siblings(parent.as_deref()).map(|siblings| (siblings[below].id.clone(), siblings[below].group))).transpose()? {
                Some((next, _)) if ids.contains(&next) => {}
                Some((next, true)) if enterable(&next) => tree.relocate(id, Some(next), <[Node]>::len)?,
                Some(_) => tree.relocate(id, parent, |_| index - 1)?,
                None => if let Some(group) = parent { let (outer, at) = tree.place(&group)?; tree.relocate(id, outer, |_| at)?; },
            }
        },
        Arrangement::ToTop => for id in &ids {
            let (parent, _) = tree.place(id)?;
            tree.relocate(id, parent, <[Node]>::len)?;
        },
        Arrangement::ToBottom => for id in ids.iter().rev() {
            let (parent, _) = tree.place(id)?;
            tree.relocate(id, parent, |_| 0)?;
        },
        Arrangement::Drop { target_id, position } => {
            if !matches!(position.as_str(), "before" | "after" | "inside") { return Err(Fault::from("raster-layer-drop-position-invalid")); }
            let target = find_layer(layers, target_id).ok_or_else(|| Fault::from("raster-layer-target-missing"))?;
            if chosen.iter().any(|layer| matches!(layer, RasterLayerNode::Group { children, .. } if find_layer(children, target_id).is_some())) { return Err(Fault::from("raster-layer-drop-cycle")); }
            let parent = if position == "inside" {
                if !matches!(target, RasterLayerNode::Group { .. }) { return Err(Fault::from("raster-layer-drop-requires-group")); }
                Some(target_id.clone())
            } else {
                tree.place(target_id)?.0
            };
            if let Some(parent) = &parent { require_layer_edit(layers, parent, false).map_err(Fault::from)?; }
            let mut previous: Option<&str> = None;
            for id in &ids {
                tree.relocate(id, parent.clone(), |siblings| {
                    let after = |anchor: &str, offset: usize| siblings.iter().position(|node| node.id == anchor).map_or(siblings.len(), |index| index + offset);
                    match (previous, position.as_str()) {
                        (Some(previous), _) => after(previous, 1),
                        (None, "before") => after(target_id, 1),
                        (None, "after") => after(target_id, 0),
                        (None, _) => siblings.len(),
                    }
                })?;
                previous = Some(id);
            }
        }
        Arrangement::SelectAbove { .. } | Arrangement::SelectBelow { .. } => {}
    }
    Ok(emit(tree.mutations, reselect))
}

macro_rules! arrangement_command {
    ($module:ident, $payload:ident, $keyword:tt, $arrangement:expr) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            #[value(rename_all = "camelCase")]
            pub struct $payload {
                #[value(default)]
                pub layer_ids: Vec<String>,
            }

            pub fn handle(payload: &$payload, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
                arrange(doc.snapshot, &payload.layer_ids, &$arrangement)
            }
        }
    };
}

arrangement_command!(ungroup_layers, UngroupLayers, "ungroup-layers", Arrangement::Ungroup);
arrangement_command!(raise_layers, RaiseLayers, "raise-layers", Arrangement::Raise);
arrangement_command!(lower_layers, LowerLayers, "lower-layers", Arrangement::Lower);
arrangement_command!(layers_to_top, LayersToTop, "layers-to-top", Arrangement::ToTop);
arrangement_command!(layers_to_bottom, LayersToBottom, "layers-to-bottom", Arrangement::ToBottom);
arrangement_command!(select_layer_above, SelectLayerAbove, "select-layer-above", Arrangement::SelectAbove { extend: false });
arrangement_command!(select_layer_below, SelectLayerBelow, "select-layer-below", Arrangement::SelectBelow { extend: false });
arrangement_command!(extend_layers_above, ExtendLayersAbove, "extend-layers-above", Arrangement::SelectAbove { extend: true });
arrangement_command!(extend_layers_below, ExtendLayersBelow, "extend-layers-below", Arrangement::SelectBelow { extend: true });

semio_ui_locale::app_labels! {
    /// 🗂️ The name a new group takes and the words of the ungroup notice in the dispatching locale.
    pub struct RasterGroupLabels {
        group_name: native_en "Group", native_de "Gruppe", reuse_en "Group", reuse_de "Gruppe";
        ungroup_lead: native_en "Ungrouping changes the picture", native_de "Das Auflösen der Gruppe ändert das Bild", reuse_en "Ungrouping changes the picture", reuse_de "Das Auflösen der Gruppe ändert das Bild";
        ungroup_opacity: native_en "the group opacity no longer applies", native_de "die Deckkraft der Gruppe entfällt", reuse_en "the group opacity no longer applies", reuse_de "die Deckkraft der Gruppe entfällt";
        ungroup_blend: native_en "the group blend mode no longer applies", native_de "der Mischmodus der Gruppe entfällt", reuse_en "the group blend mode no longer applies", reuse_de "der Mischmodus der Gruppe entfällt";
        ungroup_mask: native_en "the group mask no longer applies", native_de "die Maske der Gruppe entfällt", reuse_en "the group mask no longer applies", reuse_de "die Maske der Gruppe entfällt";
        ungroup_hidden: native_en "the layers of the hidden group become visible", native_de "die Ebenen der ausgeblendeten Gruppe werden sichtbar", reuse_en "the layers of the hidden group become visible", reuse_de "die Ebenen der ausgeblendeten Gruppe werden sichtbar";
        ungroup_inner: native_en "blend modes and adjustments from inside the group now affect the layers below", native_de "Mischmodi und Korrekturen aus der Gruppe wirken nun auf die Ebenen darunter", reuse_en "blend modes and adjustments from inside the group now affect the layers below", reuse_de "Mischmodi und Korrekturen aus der Gruppe wirken nun auf die Ebenen darunter";
        ungroup_undo: native_en "Undo restores the group.", native_de "Rückgängig stellt die Gruppe wieder her.", reuse_en "Undo restores the group.", reuse_de "Rückgängig stellt die Gruppe wieder her.";
    }
}

pub mod group_layers {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "group-layers")]
    #[value(rename_all = "camelCase")]
    pub struct GroupLayers {
        #[value(default)]
        pub layer_ids: Vec<String>,
        #[value(default)]
        pub name: Option<String>,
    }

    pub fn handle(payload: &GroupLayers, doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
        arrange(doc.snapshot, &payload.layer_ids, &Arrangement::Group { name: payload.name.clone() })
    }
}
