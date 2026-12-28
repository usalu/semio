//! 🪢️ Plans the merge of any selected set of layers into one pixel layer; the TypeScript twin is `🟦️.ts`.
//!
//! The merged layer lands in the deepest group that holds every participant, at the place of the branch with the
//! topmost participant. Hidden selected layers take no part and stay where they are.

#[path = "🚶️walk/🦀️.rs"]
pub mod walk;
#[path = "🎯️validation/🦀️.rs"]
pub mod validation;
#[path = "📇️index/🦀️.rs"]
pub mod index;
#[path = "📚️collection/🦀️.rs"]
pub mod collection;
#[path = "🔎️inspection/🦀️.rs"]
pub mod inspection;
#[path = "📍️placement/🦀️.rs"]
pub mod placement;
#[path = "📤️output/🦀️.rs"]
pub mod output;
#[path = "🏗️materialization/🦀️.rs"]
pub mod materialization;

use semio_s_artifact_raster_raster_model::{find_layer, layer_blend_mode, layer_clipping, layer_node_id, layer_opacity, layer_visible, require_layer_edit, RasterBlendMode, RasterLayerNode};

/// ⚠️ Where the picture may differ after the merge, and how many hidden selected layers were left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct MergeNotes {
    pub between: bool,
    pub blend: bool,
    pub group: bool,
    pub adjustment: bool,
    pub hidden: usize,
}

impl MergeNotes {
    /// 🗒️ The names of the raised notes, in a fixed order.
    pub fn names(&self) -> Vec<&'static str> {
        [(self.between, "between"), (self.blend, "blend"), (self.group, "group"), (self.adjustment, "adjustment")].into_iter().filter_map(|(raised, name)| raised.then_some(name)).collect()
    }

    /// 📢️ The one notice the merge raises in `locale`, or nothing when the picture stays as it was and every selected layer took part.
    pub fn notice(&self, locale: &str) -> Option<String> {
        let german = locale.starts_with("de");
        let mut sentences = Vec::new();
        if self.hidden > 0 {
            sentences.push(if german { format!("Ausgeblendete Ebenen wurden nicht vereint und bleiben erhalten: {}.", self.hidden) } else { format!("Hidden layers were not merged and are kept: {}.", self.hidden) });
        }
        let changes: Vec<&str> = [
            (self.between, "layers in between now lie below the merged layer", "dazwischenliegende Ebenen liegen jetzt unter der vereinten Ebene"),
            (self.blend, "blend modes no longer act on the layers below", "Mischmodi wirken nicht mehr auf die Ebenen darunter"),
            (self.group, "a group now applies its settings separately to the merged and the remaining layers", "eine Gruppe wendet ihre Einstellungen jetzt getrennt auf die vereinte und die übrigen Ebenen an"),
            (self.adjustment, "an adjustment no longer changes layers outside the merge", "eine Einstellungsebene ändert Ebenen außerhalb der Vereinigung nicht mehr"),
        ]
        .into_iter()
        .filter_map(|(raised, english, deutsch)| raised.then_some(if german { deutsch } else { english }))
        .collect();
        if !changes.is_empty() {
            sentences.push(if german { format!("Das Bild kann anders aussehen: {}. Rückgängig stellt die Ebenen wieder her.", changes.join("; ")) } else { format!("The picture may look different: {}. Undo restores the layers.", changes.join("; ")) });
        }
        (!sentences.is_empty()).then(|| sentences.join(" "))
    }
}

/// 🪢️ One admitted merge: child indices lead from the document root; `removed` and `skipped` are bottom of the stack first.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct MergeSet {
    pub parent_path: Vec<usize>,
    pub parent_id: Option<String>,
    pub removed: Vec<Vec<usize>>,
    pub skipped: Vec<String>,
    pub insert: usize,
    pub blend: RasterBlendMode,
    pub notes: MergeNotes,
}

struct Entry<'a> {
    node: &'a RasterLayerNode,
    path: Vec<usize>,
    shown: bool,
    base: usize,
}

fn walk<'a>(layers: &'a [RasterLayerNode], path: &mut Vec<usize>, shown: bool, entries: &mut Vec<Entry<'a>>) {
    let mut base: Option<(usize, bool)> = None;
    for (index, node) in layers.iter().enumerate() {
        let at = entries.len();
        let (base_at, base_shown) = match base { Some(base) if layer_clipping(node) => base, _ => (at, true) };
        let visible = shown && base_shown && layer_visible(node);
        if base_at == at { base = Some((at, layer_visible(node))); }
        path.push(index);
        entries.push(Entry { node, path: path.clone(), shown: visible, base: base_at });
        if let RasterLayerNode::Group { children, .. } = node { walk(children, path, visible, entries); }
        path.pop();
    }
}

/// 📍️ The layer at `path`, if the document still has one there.
pub fn layer_at<'a>(layers: &'a [RasterLayerNode], path: &[usize]) -> Option<&'a RasterLayerNode> {
    let (first, rest) = path.split_first()?;
    let node = layers.get(*first)?;
    if rest.is_empty() { return Some(node); }
    match node { RasterLayerNode::Group { children, .. } => layer_at(children, rest), _ => None }
}

fn neutral(node: &RasterLayerNode) -> bool {
    let masked = match node { RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. } => mask.as_ref().is_some_and(|mask| mask.enabled), RasterLayerNode::Adjustment { .. } => false };
    !masked && layer_opacity(node) >= 1.0 && layer_blend_mode(node) == RasterBlendMode::Normal
}

/// 🎟️ Admits the merge of `ids` or names why it is refused.
pub fn merge_set(layers: &[RasterLayerNode], ids: &[String]) -> Result<MergeSet, &'static str> {
    if ids.iter().any(|id| find_layer(layers, id).is_none()) { return Err("raster.merge-target-missing"); }
    let mut entries = Vec::new();
    walk(layers, &mut Vec::new(), true, &mut entries);
    let mut roots: Vec<usize> = Vec::new();
    for (at, entry) in entries.iter().enumerate() {
        if ids.iter().any(|id| id == layer_node_id(entry.node)) && !roots.iter().any(|&root| entry.path.starts_with(&entries[root].path)) { roots.push(at); }
    }
    let taken: Vec<usize> = roots.iter().copied().filter(|&at| entries[at].shown).collect();
    if taken.is_empty() || taken.len() == 1 && !matches!(entries[taken[0]].node, RasterLayerNode::Group { .. }) { return Err("raster.merge-needs-two"); }
    for &at in &taken { require_layer_edit(layers, layer_node_id(entries[at].node), true)?; }
    let inside = |path: &[usize]| taken.iter().any(|&root| path.starts_with(&entries[root].path));
    let holds = |path: &[usize]| taken.iter().any(|&root| entries[root].path.starts_with(path));
    for (at, entry) in entries.iter().enumerate() {
        if entry.base != at && entry.shown && inside(&entry.path) != inside(&entries[entry.base].path) { return Err("raster.merge-clipping-split"); }
    }
    let mut parent_path = entries[taken[0]].path[..entries[taken[0]].path.len() - 1].to_vec();
    for &at in &taken[1..] {
        let common = parent_path.iter().zip(&entries[at].path[..entries[at].path.len() - 1]).take_while(|(left, right)| left == right).count();
        parent_path.truncate(common);
    }
    let depth = parent_path.len();
    let top = &entries[taken[taken.len() - 1]].path;
    let position = top[depth] + usize::from(top.len() > depth + 1);
    let below = taken.iter().filter(|&&at| entries[at].path.len() == depth + 1 && entries[at].path[depth] < position).count();
    let skipped = entries
        .iter()
        .filter(|entry| entry.path.len() > depth && entry.path.starts_with(&parent_path) && !inside(&entry.path) && !holds(&entry.path))
        .filter(|entry| holds(&entry.path[..entry.path.len() - 1]))
        .map(|entry| layer_node_id(entry.node).to_owned())
        .collect();
    let others: Vec<usize> = (0..entries.len()).filter(|&at| entries[at].shown && !matches!(entries[at].node, RasterLayerNode::Group { .. }) && !inside(&entries[at].path)).collect();
    let (first, last) = (taken[0], taken[taken.len() - 1]);
    let between = others.iter().any(|&at| at > first && at < last);
    let under = |limit: usize| others.iter().any(|&at| at < limit);
    let wrappers: Vec<usize> = (0..entries.len()).filter(|&at| entries[at].path.len() > depth && entries[at].path.starts_with(&parent_path) && !inside(&entries[at].path) && holds(&entries[at].path)).collect();
    let shared = layer_blend_mode(entries[first].node);
    let inherited = matches!(shared, RasterBlendMode::Multiply | RasterBlendMode::Screen)
        && !between
        && taken.iter().all(|&at| {
            let node = entries[at].node;
            entries[at].path.len() == depth + 1 && layer_blend_mode(node) == shared && !layer_clipping(node) && !matches!(node, RasterLayerNode::Adjustment { .. })
        });
    let blend = !inherited && taken.iter().chain(&wrappers).any(|&at| layer_blend_mode(entries[at].node) != RasterBlendMode::Normal && under(at));
    let group = wrappers.iter().any(|&wrapper| !neutral(entries[wrapper].node) && others.iter().any(|&at| entries[at].path.starts_with(&entries[wrapper].path)));
    let adjustment = taken.iter().any(|&at| matches!(entries[at].node, RasterLayerNode::Adjustment { .. }) && under(first));
    let parent_id = (depth > 0).then(|| layer_at(layers, &parent_path).map(|node| layer_node_id(node).to_owned())).flatten();
    Ok(MergeSet {
        removed: taken.iter().map(|&at| entries[at].path.clone()).collect(),
        skipped,
        insert: position - below,
        blend: if inherited { shared } else { RasterBlendMode::Normal },
        notes: MergeNotes { between, blend, group, adjustment, hidden: roots.len() - taken.len() },
        parent_path,
        parent_id,
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
