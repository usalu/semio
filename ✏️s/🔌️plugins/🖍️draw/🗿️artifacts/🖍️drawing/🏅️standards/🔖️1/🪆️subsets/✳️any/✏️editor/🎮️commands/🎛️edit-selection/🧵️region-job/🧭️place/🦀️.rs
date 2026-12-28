//! 🧭️ Places the finished layers of a region command in a document; twin of `🟦️.ts`.

use semio_framework::Fault;
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::paths::{create, delete};
use semio_s_artifact_draw_drawing_geometry::{inverse, multiply};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform, drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, DrawingLayerNode, FillStyle};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::collections::{BTreeMap, BTreeSet};

/// 🧮️ Most layers one result may create.
pub const PLACED_LAYER_CAPACITY: usize = 4_096;

/// ➕️ The one place that creates layers for region commands; a list operation replaces it here.
fn create_layers(layers: Vec<(Option<String>, usize, DrawingLayerNode)>) -> impl Iterator<Item = DrawingMutation> {
    layers.into_iter().map(|(parent, index, node)| create(parent.as_deref(), index, node))
}

/// ➖️ The one place that deletes layers for region commands.
fn delete_layers(ids: &[String]) -> Vec<DrawingMutation> {
    ids.iter().map(|id| delete(id)).collect()
}

/// 🧱️ One finished layer: `owner` styles it and `anchor` is the source it replaces or follows, both places in the sources. Its geometry is in the owner's local coordinates.
pub struct Draft {
    pub node: DrawingLayerNode,
    pub owner: Option<usize>,
    pub anchor: Option<usize>,
}

/// 🧾️ A result before it has a place.
pub struct Planned {
    pub sources: Vec<String>,
    pub deleted: Vec<String>,
    pub drafts: Vec<Draft>,
    pub selected: Vec<usize>,
    pub ordered: bool,
    pub groups: Vec<usize>,
    pub color: Option<[f64; 4]>,
}

/// 🎨️ The first place with the same paint key, per source; a source without key stands alone.
pub fn groups(keys: &[Option<String>]) -> Vec<usize> {
    keys.iter().enumerate().map(|(at, key)| key.as_ref().and_then(|key| keys[..at].iter().position(|other| other.as_ref() == Some(key))).unwrap_or(at)).collect()
}

/// 🗂️ One walk of a drawing: every layer with its parent, and every sibling list. The only place that reads the layer lists.
struct Index<'a> {
    layers: BTreeMap<String, (Option<String>, &'a DrawingLayerNode)>,
    lists: BTreeMap<Option<String>, Vec<String>>,
}

impl<'a> Index<'a> {
    fn of(document: &'a DrawingSnapshot) -> Self {
        let mut index = Self { layers: BTreeMap::new(), lists: BTreeMap::new() };
        index.walk(None, document.layers.iter());
        index
    }

    fn walk(&mut self, parent: Option<String>, layers: impl Iterator<Item = &'a DrawingLayerNode>) {
        for layer in layers {
            let id = layer_base(layer).id.to_string_owner();
            self.lists.entry(parent.clone()).or_default().push(id.clone());
            self.layers.insert(id.clone(), (parent.clone(), layer));
            if let DrawingLayerNode::Group(group) = layer { self.walk(Some(id), group.children.iter()); }
        }
    }

    fn world(&self, parent: &Option<String>) -> [f64; 6] {
        let mut chain = Vec::new();
        let mut at = parent.as_deref();
        while let Some((above, layer)) = at.and_then(|id| self.layers.get(id)) {
            chain.push(*layer);
            at = above.as_deref();
        }
        chain.iter().rev().fold([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |matrix, layer| multiply(matrix, drawing_transform_to_matrix(&layer_base(layer).transform)))
    }
}

#[derive(Clone, PartialEq)]
enum Slot {
    Old(String),
    New(usize),
}

fn solid(layer: &DrawingLayerNode) -> Option<[f64; 4]> {
    match &layer_base(layer).attributes.fill { Some(FillStyle::Solid { color }) => Some(*color), _ => None }
}

impl Planned {
    pub fn new(sources: Vec<String>) -> Self {
        Self { sources, deleted: Vec::new(), drafts: Vec::new(), selected: Vec::new(), ordered: false, groups: Vec::new(), color: None }
    }

    /// 📍️ Deletes, then creates each layer under its anchor's parent with its owner's style and effective transform; answers the mutations and the ids to select.
    pub fn place(&self, document: &DrawingSnapshot) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
        let index = Index::of(document);
        let mut lists: BTreeMap<Option<String>, Vec<Slot>> = BTreeMap::new();
        let mut last: BTreeMap<Option<usize>, Slot> = BTreeMap::new();
        for (at, draft) in self.drafts.iter().enumerate() {
            let anchor = draft.anchor.and_then(|place| self.sources.get(place));
            let parent = anchor.and_then(|id| index.layers.get(id.as_str())).and_then(|(parent, _)| parent.clone());
            let list = lists.entry(parent.clone()).or_insert_with(|| index.lists.get(&parent).map_or_else(Vec::new, |ids| ids.iter().cloned().map(Slot::Old).collect()));
            let previous = last.get(&draft.anchor).cloned().or_else(|| anchor.map(|id| Slot::Old(id.clone())));
            let position = previous.and_then(|previous| list.iter().position(|slot| *slot == previous)).map_or(list.len(), |found| found + 1);
            list.insert(position, Slot::New(at));
            last.insert(draft.anchor, Slot::New(at));
        }
        let mut mutations = delete_layers(&self.deleted);
        let mut created = Vec::with_capacity(self.drafts.len());
        let mut selection = self.selected.iter().filter_map(|&place| self.sources.get(place).cloned()).collect::<Vec<_>>();
        let gone = self.deleted.iter().collect::<BTreeSet<_>>();
        for (parent, list) in &lists {
            let kept = list.iter().filter(|slot| !matches!(slot, Slot::Old(id) if gone.contains(id)));
            for (position, slot) in kept.enumerate() {
                let Slot::New(at) = *slot else { continue };
                let draft = &self.drafts[at];
                let mut node = draft.node.clone();
                let own = layer_base(&node).id.to_string_owner();
                let mut id = own.clone();
                let mut ordinal = 1;
                while index.layers.contains_key(id.as_str()) && !gone.contains(&id) {
                    ordinal += 1;
                    id = format!("{own}-{ordinal}");
                }
                let owner = draft.owner.and_then(|place| self.sources.get(place)).and_then(|source| index.layers.get(source.as_str()));
                let fill_rule = layer_base(&node).attributes.fill_rule.clone();
                let base = layer_base_mut(&mut node);
                if let Some((above, owner)) = owner {
                    *base = layer_base(owner).clone();
                    base.attributes.fill_rule = fill_rule;
                    if above != parent {
                        let into = inverse(index.world(parent)).ok_or_else(|| Fault::from("drawing.transform.the-layer-has-a-singular-transform"))?;
                        base.transform = drawing_matrix_to_transform(multiply(into, multiply(index.world(above), drawing_transform_to_matrix(&base.transform))));
                    }
                }
                base.id = id.as_str().into();
                selection.push(id);
                created.push((parent.clone(), position, node));
            }
        }
        mutations.extend(create_layers(created));
        Ok((mutations, selection))
    }

    /// 🔎️ Refuses what changed among the sources although none of them did; for a document other than the one the result was computed from.
    pub fn check(&self, document: &DrawingSnapshot) -> Result<(), Fault> {
        let index = Index::of(document);
        let wanted = self.sources.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let gone = self.deleted.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let mut stack = index.lists.get(&None).map(|ids| ids.iter().rev().collect::<Vec<_>>()).unwrap_or_default();
        let mut order = Vec::new();
        while let Some(id) = stack.pop() {
            if wanted.contains(id.as_str()) { order.push(id.as_str()); }
            if let Some((_, DrawingLayerNode::Boolean(boolean))) = index.layers.get(id.as_str()) {
                if boolean.children.iter().any(|child| gone.contains(child.to_string_owner().as_str())) { return Err(Fault::from("drawing.publication.source-in-boolean")); }
            }
            if let Some(children) = index.lists.get(&Some(id.clone())) { stack.extend(children.iter().rev()); }
        }
        if self.ordered && !order.iter().copied().eq(self.sources.iter().map(String::as_str)) { return Err(Fault::from("drawing.publication.source-order")); }
        let layers = self.sources.iter().filter_map(|id| index.layers.get(id.as_str()).map(|(_, layer)| *layer)).collect::<Vec<_>>();
        if !self.groups.is_empty() {
            let keys = layers.iter().map(|layer| solid(layer).map(|color| format!("{color:?}"))).collect::<Vec<_>>();
            if groups(&keys) != self.groups { return Err(Fault::from("drawing.publication.fills-differ")); }
        }
        if let Some(color) = self.color {
            if layers.iter().any(|layer| solid(layer) != Some(color) || layer_base(layer).attributes.stroke.as_ref().is_some_and(|stroke| stroke.width > 0.0)) { return Err(Fault::from("drawing.publication.source-changed")); }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
