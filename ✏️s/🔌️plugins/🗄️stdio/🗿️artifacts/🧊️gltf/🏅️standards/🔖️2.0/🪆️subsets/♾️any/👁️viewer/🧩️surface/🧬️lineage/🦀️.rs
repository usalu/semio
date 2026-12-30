//! 🧬️ Which nodes a view marks, by identities that survive renumbering. A node's identity is its index until nodes are
//! inserted, removed or reordered; from then on the lineage records which identity sits at each index. Only document edits
//! rewrite it, so history restores it whatever the person marked in between.

use super::config::{GltfViewConfig, GltfViewConfigMutation};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::{self as kinds, GltfMutation};
use std::collections::BTreeSet;

const DOCUMENTS: usize = 32;

/// 🔀️ One renumbering of the document's nodes by a mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shift {
    Created(usize),
    Deleted(usize),
    Moved(usize, usize),
    Reordered(Vec<usize>),
}

fn prefix(document_id: &str) -> String {
    format!("{}:{document_id}:", document_id.len())
}

/// 📖️ What `entries` hold for one document.
pub fn entry<'a>(entries: &'a [String], document_id: &str) -> Option<&'a str> {
    let prefix = prefix(document_id);
    entries.iter().find_map(|entry| entry.strip_prefix(&prefix))
}

/// ✍️ `entries` with the body of one document replaced, or removed; the documents written longest ago leave first.
pub fn stored(entries: &[String], document_id: &str, body: Option<String>) -> Vec<String> {
    let prefix = prefix(document_id);
    let mut kept: Vec<String> = entries.iter().filter(|entry| !entry.starts_with(&prefix)).cloned().collect();
    kept.extend(body.map(|body| format!("{prefix}{body}")));
    kept.split_off(kept.len().saturating_sub(DOCUMENTS))
}

/// 🗜️ Identities as runs: `0+3,7` is 0, 1, 2 and 7.
pub fn encode(ids: impl IntoIterator<Item = u32>) -> String {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for id in ids {
        match runs.last_mut() {
            Some((start, length)) if start.checked_add(*length) == Some(id) => *length += 1,
            _ => runs.push((id, 1)),
        }
    }
    runs.iter().map(|(start, length)| if *length == 1 { start.to_string() } else { format!("{start}+{length}") }).collect::<Vec<_>>().join(",")
}

/// 🗜️ The identities of [`encode`]d runs.
pub fn decode(runs: &str) -> impl Iterator<Item = u32> + '_ {
    runs.split(',').filter_map(|run| {
        let (start, length) = run.split_once('+').unwrap_or((run, "1"));
        Some((start.parse::<u32>().ok()?, length.parse::<u32>().ok()?))
    })
    .flat_map(|(start, length)| start..start.saturating_add(length))
}

fn exact_ids(runs: &str, count: usize) -> Option<Vec<u32>> {
    let ids: Vec<u32> = decode(runs).take(count.saturating_add(1)).collect();
    (ids.len() == count).then_some(ids)
}

/// 🪪️ The authoritative node identities of a rendered revision, including the original untouched order.
pub fn published_ids(body: &str, count: usize) -> Option<Vec<u32>> {
    if body.is_empty() {
        return Some((0..u32::try_from(count).ok()?).collect());
    }
    exact_ids(body.split_once(';')?.1, count)
}

/// 📌️ The identities one mark entry names.
pub fn marks(entries: &[String], document_id: &str) -> BTreeSet<u32> {
    entry(entries, document_id).and_then(|body| body.rsplit(';').next()).map(|runs| decode(runs).collect()).unwrap_or_default()
}

/// 🌊️ The first identity that did not exist when the isolation began.
fn since(config: &GltfViewConfig, document_id: &str) -> Option<u32> {
    entry(&config.isolated, document_id)?.split(';').nth(1)?.parse().ok()
}

fn mark_entries<'a>(config: &'a GltfViewConfig, document_id: &str) -> [(&'a [String], Option<&'a str>); 3] {
    [&config.hidden, &config.collapsed, &config.isolated].map(|entries| (entries.as_slice(), entry(entries, document_id)))
}

/// 🧬️ The identity of the node at each index of one document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lineage {
    ids: Vec<u32>,
    next: u32,
    stale: bool,
}

impl Lineage {
    /// 🔎️ The lineage of `count` nodes. A change no lineage followed leaves it stale: every node then gets an identity no
    /// mark names, so nothing is marked rather than the wrong nodes.
    pub fn of(config: &GltfViewConfig, document_id: &str, count: usize) -> Self {
        let size = u32::try_from(count).unwrap_or(u32::MAX);
        let floor = mark_entries(config, document_id).iter().filter_map(|(entries, _)| marks(entries, document_id).last().map(|id| id.saturating_add(1))).chain(since(config, document_id)).max().unwrap_or(0);
        let fresh = || Self { ids: (floor..floor.saturating_add(size)).collect(), next: floor.saturating_add(size), stale: true };
        match entry(&config.nodes, document_id).and_then(|body| body.split_once(';')) {
            Some((next, runs)) => {
                exact_ids(runs, count).map_or_else(fresh, |ids| Self { ids, next: next.parse().unwrap_or(0).max(floor), stale: false })
            }
            None => {
                let seen = |body: &str| body.split_once(';').and_then(|(seen, _)| seen.parse::<usize>().ok());
                if mark_entries(config, document_id).iter().any(|(_, body)| body.and_then(seen).is_some_and(|seen| seen != count)) { fresh() } else { Self { ids: (0..size).collect(), next: size.max(floor), stale: false } }
            }
        }
    }

    /// 📇️ The present indices of the marked identities, ascending.
    pub fn indices(&self, marks: &BTreeSet<u32>) -> Vec<u32> {
        if marks.is_empty() {
            return Vec::new();
        }
        (0..).zip(&self.ids).filter(|(_, id)| marks.contains(*id)).map(|(index, _)| index).collect()
    }

    fn head(&self, config: &GltfViewConfig, document_id: &str) -> String {
        if entry(&config.nodes, document_id).is_some() { String::new() } else { self.ids.len().to_string() }
    }

    /// 📌️ `entries` marking exactly `indices` among the present nodes; identities of absent nodes stay for history.
    pub fn marked(&self, config: &GltfViewConfig, entries: &[String], document_id: &str, indices: &[u32]) -> Vec<String> {
        let mut ids = marks(entries, document_id);
        if !ids.is_empty() {
            let present: BTreeSet<u32> = self.ids.iter().copied().collect();
            ids.retain(|id| !present.contains(id));
        }
        ids.extend(indices.iter().filter_map(|index| self.ids.get(*index as usize).copied()));
        stored(entries, document_id, (!ids.is_empty()).then(|| format!("{};{}", self.head(config, document_id), encode(ids))))
    }

    /// 🔍️ The isolation entries with these subtree roots; nodes created from now on belong to the isolation.
    pub fn isolating(&self, config: &GltfViewConfig, document_id: &str, roots: &[u32]) -> Vec<String> {
        let ids: BTreeSet<u32> = roots.iter().filter_map(|index| self.ids.get(*index as usize).copied()).collect();
        stored(&config.isolated, document_id, (!ids.is_empty()).then(|| format!("{};{};{}", self.head(config, document_id), self.next, encode(ids))))
    }

    /// 🫂️ The isolated subtree roots and the nodes created since; empty when no isolated node is present.
    pub fn isolation(&self, config: &GltfViewConfig, document_id: &str) -> Vec<u32> {
        let roots = marks(&config.isolated, document_id);
        let mut shown = self.indices(&roots);
        if let Some(since) = since(config, document_id).filter(|_| !shown.is_empty()) {
            shown = (0..).zip(&self.ids).filter(|(_, id)| **id >= since || roots.contains(*id)).map(|(index, _)| index).collect();
        }
        shown
    }

    /// 🌱️ The row that has to accompany new marks when the stored lineage no longer fits the document.
    pub fn repair(&self, config: &GltfViewConfig, document_id: &str) -> Option<Vec<String>> {
        self.stale.then(|| stored(&config.nodes, document_id, Some(self.body())))
    }

    fn body(&self) -> String {
        format!("{};{}", self.next, encode(self.ids.iter().copied()))
    }

    fn remove(&mut self, descending: &mut Vec<usize>) {
        if descending.is_empty() {
            return;
        }
        let mut gone = descending.iter().rev().copied().peekable();
        let mut at = 0;
        self.ids.retain(|_| {
            let removed = gone.next_if_eq(&at).is_some();
            at += 1;
            !removed
        });
        descending.clear();
    }

    /// 🔀️ Renumbers the identities as the mutations renumber the nodes.
    pub fn apply(&mut self, shifts: &[Shift]) {
        let mut deleted: Vec<usize> = Vec::new();
        for shift in shifts {
            if let Shift::Deleted(index) = shift {
                if deleted.last().is_some_and(|last| index >= last) {
                    self.remove(&mut deleted);
                }
                deleted.push(*index);
                continue;
            }
            self.remove(&mut deleted);
            match shift {
                Shift::Created(at) => {
                    self.ids.insert((*at).min(self.ids.len()), self.next);
                    self.next = self.next.saturating_add(1);
                }
                Shift::Moved(from, to) if *from < self.ids.len() => {
                    let id = self.ids.remove(*from);
                    self.ids.insert((*to).min(self.ids.len()), id);
                }
                Shift::Reordered(order) => self.ids = order.iter().filter_map(|old| self.ids.get(*old).copied()).collect(),
                Shift::Moved(..) | Shift::Deleted(_) => {}
            }
        }
        self.remove(&mut deleted);
    }
}

/// 🧲️ The lineage entries after a document edit renumbered nodes, `None` when it renumbered none.
pub fn follow(config: &GltfViewConfig, document_id: &str, count: usize, shifts: &[Shift]) -> Option<Vec<String>> {
    if shifts.is_empty() {
        return None;
    }
    let mut lineage = Lineage::of(config, document_id, count);
    lineage.apply(shifts);
    Some(stored(&config.nodes, document_id, Some(lineage.body())))
}

fn follow_animations(entries: &[String], document_id: &str, count: usize, shifts: &[Shift]) -> Option<Vec<String>> {
    if shifts.is_empty() { return None; }
    let body = entry(entries, document_id).unwrap_or_default();
    let ids = published_ids(body, count)?;
    let issued = ids.iter().max().map_or(0, |id| id.saturating_add(1));
    let next = body.split_once(';').and_then(|(next, _)| next.parse::<u32>().ok()).unwrap_or_default().max(issued);
    let mut lineage = Lineage { ids, next, stale: false };
    lineage.apply(shifts);
    Some(stored(entries, document_id, Some(lineage.body())))
}

/// 🧵️ Follows the document's renumbering in the view configuration published with the edit.
pub fn follow_edits<'a>(snapshot: &GltfSnapshot, mutations: &mut dyn Iterator<Item = &'a GltfMutation>, config: &GltfViewConfig, document_id: &str) -> Vec<GltfViewConfigMutation> {
    let (mut nodes, mut animations) = (Vec::new(), Vec::new());
    for edit in mutations {
        if let Some(shift) = node_shift(edit) { nodes.push(shift); }
        else if let Some(shift) = animation_shift(edit) { animations.push(shift); }
    }
    follow(config, document_id, snapshot.document.nodes.len(), &nodes).map(GltfViewConfigMutation::Nodes).into_iter()
        .chain(follow_animations(&config.animations, document_id, snapshot.document.animations.len(), &animations).map(GltfViewConfigMutation::Animations)).collect()
}

/// 🔀️ How `mutation` renumbers the nodes of a document.
fn node_shift(mutation: &GltfMutation) -> Option<Shift> {
    match mutation {
        GltfMutation::CreateNode(kinds::create_node::CreateNodeMutation::Apply(payload)) => Some(Shift::Created(payload.position)),
        GltfMutation::DeleteNode(kinds::delete_node::DeleteNodeMutation::Apply(payload)) => Some(Shift::Deleted(payload.index)),
        GltfMutation::MoveNode(kinds::move_node::MoveNodeMutation::Apply(payload)) => Some(Shift::Moved(payload.index, payload.position)),
        GltfMutation::ReorderNodes(kinds::reorder_nodes::ReorderNodesMutation::Apply(payload)) => Some(Shift::Reordered(payload.order.clone())),
        _ => None,
    }
}

/// 🔀️ How `mutation` renumbers the animation clips of a document.
fn animation_shift(mutation: &GltfMutation) -> Option<Shift> {
    match mutation {
        GltfMutation::CreateAnimation(kinds::create_animation::CreateAnimationMutation::Apply(payload)) => Some(Shift::Created(payload.position)),
        GltfMutation::DeleteAnimation(kinds::delete_animation::DeleteAnimationMutation::Apply(payload)) => Some(Shift::Deleted(payload.index)),
        GltfMutation::MoveAnimation(kinds::move_animation::MoveAnimationMutation::Apply(payload)) => Some(Shift::Moved(payload.index, payload.position)),
        GltfMutation::ReorderAnimations(kinds::reorder_animations::ReorderAnimationsMutation::Apply(payload)) => Some(Shift::Reordered(payload.order.clone())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
