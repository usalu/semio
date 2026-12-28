#!/usr/bin/env python3
"""The layer delta locates its ids once and rebuilds each touched list once; every check precedes the edit.
Run after `apply.py apply`, `apply-one-copy.py apply` and `apply-depth.py apply`, before `apply-shared.py`."""
import os, runpy, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE.split("/.🧬semio/")[0]
DIFF = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff"
APPLY = f"{DIFF}/🩹️apply-delta/🦀️.rs"

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
files, missing = {}, []
if mode == "check":
    held = sys.argv
    sys.argv = [f"{HERE}/apply-depth.py", "check"]
    files.update(runpy.run_path(f"{HERE}/apply-depth.py", run_name="prepared")["files"])
    sys.argv = held

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def between(start, end, new):
    source = text(APPLY)
    if new in source:
        return
    if source.count(start) != 1 or source.count(end) != 1 or source.index(end) < source.index(start):
        missing.append(f"range {start[:70]!r} ({source.count(start)}) .. {end[:70]!r} ({source.count(end)})")
        return
    files[APPLY] = source[: source.index(start)] + new + source[source.index(end):]

def replace(old, new):
    source = text(APPLY)
    if new in source:
        return
    if source.count(old) != 1:
        missing.append(f"{source.count(old)} matches of {old[:110]!r}")
        return
    files[APPLY] = source.replace(old, new)

CORE = '''/// 🧩 Applies a positional layer delta to a layer tree in place. Every check reads the untouched tree first, so a refused delta leaves it as it
/// was and the edit itself cannot fail. The ids the delta names are located in one walk, every list that loses or gains rows is rebuilt once,
/// and only the groups on the way to a named layer are opened.
pub fn apply_layers_delta(layers: &mut Layers, delta: &DrawingLayersDelta) -> protocol::MutationApplyResult<()> {
    let plan = plan_layers_delta(layers, delta)?;
    edit_layers(layers, plan);
    Ok(())
}

type Key = PagedUtf8<{usize::MAX}>;

fn key(id: &str) -> Key {
    id.to_string().into()
}

/// 📍️ Where a named layer stands: its node, its index in its list and the groups above it, outermost first.
pub struct LayerPlace<'a> {
    pub node: &'a DrawingLayerNode,
    pub index: usize,
    pub ancestors: Vec<&'a PagedUtf8<{usize::MAX}>>,
}

/// 🗺️ The places of the layers named in `wanted`, from one walk that stops once all are found. Build it once per edit and share it.
pub fn locate_layers<'a>(layers: &'a Layers, wanted: &BTreeSet<PagedUtf8<{usize::MAX}>>) -> BTreeMap<&'a PagedUtf8<{usize::MAX}>, LayerPlace<'a>> {
    fn walk<'a>(list: &'a Layers, wanted: &BTreeSet<Key>, ancestors: &mut Vec<&'a Key>, found: &mut BTreeMap<&'a Key, LayerPlace<'a>>) {
        for (index, node) in list.iter().enumerate() {
            if found.len() == wanted.len() {
                return;
            }
            let id = layer_id(node);
            if wanted.contains(id) {
                found.entry(id).or_insert_with(|| LayerPlace { node, index, ancestors: ancestors.clone() });
            }
            if let DrawingLayerNode::Group(group) = node {
                ancestors.push(id);
                walk(&group.children, wanted, ancestors, found);
                ancestors.pop();
            }
        }
    }
    let mut found = BTreeMap::new();
    walk(layers, wanted, &mut Vec::new(), &mut found);
    found
}

/// 📥️ One row about to enter a list: an inserted layer of the delta, or a moved layer by id.
enum Entering<'a> {
    Inserted(&'a DrawingLayerNode),
    Moved(Key),
}

/// 🧭️ Everything an edit does, decided before it starts. `open` holds the groups on the way to anything named.
struct Plan<'a> {
    removed: BTreeSet<Key>,
    moved: BTreeSet<Key>,
    open: BTreeSet<Key>,
    losing: BTreeSet<Option<Key>>,
    entering: BTreeMap<Option<Key>, Vec<(usize, Entering<'a>)>>,
    patched: BTreeMap<Key, DrawingLayerNode>,
    replaced: Vec<(Key, DrawingLayerNode)>,
}

/// 🌱️ A group an inserted subtree brings: the insertion it comes with, how far below its root it stands, the groups above it inside the subtree and its rows.
struct Born {
    row: usize,
    below: usize,
    above: Vec<Key>,
    rows: usize,
}

fn refusal(code: &'static str, message: &'static str, target: [String; 2]) -> protocol::MutationApplyError {
    protocol::MutationApplyError::new(code, message).at(target)
}

fn born_groups(layer: &DrawingLayerNode, row: usize, above: &mut Vec<Key>, born: &mut BTreeMap<Key, Born>) {
    if let DrawingLayerNode::Group(group) = layer {
        born.entry(group.base.id.clone()).or_insert_with(|| Born { row, below: above.len(), above: above.clone(), rows: group.children.len() });
        above.push(group.base.id.clone());
        for child in group.children.iter() {
            born_groups(child, row, above, born);
        }
        above.pop();
    }
}

/// 📏️ The layers on the deepest path of a subtree once the rows in `gone` have left it.
fn height(layer: &DrawingLayerNode, gone: [&BTreeSet<Key>; 2]) -> usize {
    1 + match layer {
        DrawingLayerNode::Group(group) => group.children.iter().filter(|child| !gone.iter().any(|set| set.contains(layer_id(child)))).map(|child| height(child, gone)).max().unwrap_or(0),
        _ => 0,
    }
}

/// 🧷️ A layer without a group's rows, which no field patch touches.
fn childless(layer: &DrawingLayerNode) -> DrawingLayerNode {
    match layer {
        DrawingLayerNode::Group(group) => DrawingLayerNode::Group(semio_s_artifact_draw_drawing_model::DrawingGroupBody { base: group.base.clone(), isolation: group.isolation, children: Default::default() }),
        other => other.clone(),
    }
}

/// 🪪️ The ids the edited tree will hold must differ; `dropped` follows removed subtrees, out of which moved rows are carried.
fn distinct_ids<'a>(list: &'a Layers, plan_removed: &BTreeSet<Key>, plan_moved: &BTreeSet<Key>, replaced: &BTreeSet<Key>, dropped: bool, seen: &mut BTreeSet<&'a Key>) -> bool {
    list.iter().all(|node| {
        let id = layer_id(node);
        let gone = !plan_moved.contains(id) && (dropped || plan_removed.contains(id));
        (gone || seen.insert(id)) && match node {
            DrawingLayerNode::Group(group) if !replaced.contains(id) => distinct_ids(&group.children, plan_removed, plan_moved, replaced, gone, seen),
            _ => true,
        }
    })
}

fn entering_ids<'a>(layer: &'a DrawingLayerNode, seen: &mut BTreeSet<&'a Key>) -> bool {
    seen.insert(layer_id(layer)) && match layer {
        DrawingLayerNode::Group(group) => group.children.iter().all(|child| entering_ids(child, seen)),
        _ => true,
    }
}

fn plan_layers_delta<'a>(layers: &Layers, delta: &'a DrawingLayersDelta) -> protocol::MutationApplyResult<Plan<'a>> {
    let wanted: BTreeSet<Key> = delta.removed.iter().map(|row| key(&row.id))
        .chain(delta.moved.iter().map(|row| key(&row.id)))
        .chain(delta.modified.iter().map(|entry| key(&entry.id)))
        .chain(delta.inserted.iter().filter_map(|row| row.parent_id.as_deref().map(key)))
        .chain(delta.moved.iter().filter_map(|row| row.to.parent_id.as_deref().map(key)))
        .collect();
    let places = locate_layers(layers, &wanted);
    let at_base = |parent: &Option<String>, index: usize, id: &Key| places.get(id).is_some_and(|place| place.index == index && place.ancestors.last().copied() == parent.as_deref().map(key).as_ref());

    let (mut removed, mut moved) = (BTreeSet::new(), BTreeSet::new());
    for (index, row) in delta.removed.iter().enumerate() {
        let id = key(&row.id);
        if !at_base(&row.parent_id, row.index, &id) {
            return Err(refusal("mutation.apply.missing-target", "removed layer is not at its base address", ["removed".to_string(), index.to_string()]));
        }
        if !removed.insert(id) {
            return Err(refusal("mutation.apply.duplicate-target", "layer is removed or moved more than once", ["removed".to_string(), index.to_string()]));
        }
    }
    for (index, row) in delta.moved.iter().enumerate() {
        let id = key(&row.id);
        if !at_base(&row.from.parent_id, row.from.index, &id) {
            return Err(refusal("mutation.apply.missing-target", "moved layer is not at its base address", ["moved".to_string(), index.to_string()]));
        }
        if removed.contains(&id) || !moved.insert(id) {
            return Err(refusal("mutation.apply.duplicate-target", "layer is removed or moved more than once", ["moved".to_string(), index.to_string()]));
        }
    }
    let mut modified = BTreeSet::new();
    for (index, entry) in delta.modified.iter().enumerate() {
        let id = key(&entry.id);
        if !places.contains_key(&id) {
            return Err(refusal("mutation.apply.missing-target", "modified layer does not exist", ["modified".to_string(), index.to_string()]));
        }
        if removed.contains(&id) {
            return Err(refusal("mutation.apply.conflicting-target", "layer cannot be removed and modified", ["modified".to_string(), index.to_string()]));
        }
        if !modified.insert(id) {
            return Err(refusal("mutation.apply.duplicate-target", "layer is modified more than once", ["modified".to_string(), index.to_string()]));
        }
    }
    let mut lifted_before = BTreeSet::new();
    for (index, row) in delta.moved.iter().enumerate() {
        let id = key(&row.id);
        if places[&id].ancestors.iter().any(|above| removed.contains(*above) || lifted_before.contains(*above)) {
            return Err(refusal("mutation.apply.missing-target", "moved layer was removed with an ancestor", ["moved".to_string(), index.to_string()]));
        }
        lifted_before.insert(id);
    }

    let mut born = BTreeMap::new();
    for (row, insertion) in delta.inserted.iter().enumerate() {
        born_groups(&insertion.layer, row, &mut Vec::new(), &mut born);
    }
    // the groups from the root down to `id`, and the innermost of them that moves; `None` when a removal takes `id` with it
    let carried_by = |id: &Key| -> Option<(Vec<Key>, Option<usize>)> {
        let place = places.get(id)?;
        let chain: Vec<Key> = place.ancestors.iter().map(|above| (*above).clone()).chain(std::iter::once(id.clone())).collect();
        let carrier = chain.iter().rposition(|step| moved.contains(step));
        (!chain.iter().skip(carrier.map_or(0, |at| at + 1)).any(|step| removed.contains(step))).then_some((chain, carrier))
    };
    let rows: Vec<(Option<Key>, usize, Entering<'a>)> = delta.inserted.iter().map(|row| (row.parent_id.as_deref().map(key), row.index, Entering::Inserted(&row.layer)))
        .chain(delta.moved.iter().map(|row| (row.to.parent_id.as_deref().map(key), row.to.index, Entering::Moved(key(&row.id)))))
        .collect();
    let mut inserted_at: Vec<Option<usize>> = vec![None; delta.inserted.len()];
    let mut moved_at: BTreeMap<Key, usize> = BTreeMap::new();
    let mut waiting: Vec<usize> = (0..rows.len()).collect();
    while !waiting.is_empty() {
        let before = waiting.len();
        waiting.retain(|&at| {
            let depth = match &rows[at].0 {
                None => Some(1),
                Some(parent) => match born.get(parent) {
                    Some(group) => inserted_at[group.row].map(|root| root + group.below + 1),
                    None => match carried_by(parent) {
                        Some((chain, carrier)) if matches!(places[parent].node, DrawingLayerNode::Group(_)) => match carrier {
                            None => Some(chain.len() + 1),
                            Some(carrier) => moved_at.get(&chain[carrier]).map(|root| root + chain.len() - carrier),
                        },
                        _ => None,
                    },
                },
            };
            let Some(depth) = depth else { return true };
            match &rows[at].2 {
                Entering::Inserted(_) => inserted_at[at] = Some(depth),
                Entering::Moved(id) => {
                    moved_at.insert(id.clone(), depth);
                }
            }
            false
        });
        if waiting.len() == before {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "an entering layer's parent group does not exist").at(["inserted"]));
        }
    }

    let mut deepest = 0;
    for (at, (_, _, row)) in rows.iter().enumerate() {
        deepest = deepest.max(match row {
            Entering::Inserted(layer) => inserted_at[at].unwrap_or(1) + height(layer, [&removed, &removed]) - 1,
            Entering::Moved(id) => moved_at.get(id).copied().unwrap_or(1) + height(places[id].node, [&removed, &moved]) - 1,
        });
    }

    let mut open = BTreeSet::new();
    for place in places.values() {
        open.extend(place.ancestors.iter().map(|above| (*above).clone()));
    }
    let losing: BTreeSet<Option<Key>> = delta.removed.iter().map(|row| row.parent_id.as_deref().map(key)).chain(delta.moved.iter().map(|row| row.from.parent_id.as_deref().map(key))).collect();
    let mut leaving_from: BTreeMap<Option<Key>, usize> = BTreeMap::new();
    for parent in delta.removed.iter().map(|row| &row.parent_id).chain(delta.moved.iter().map(|row| &row.from.parent_id)) {
        *leaving_from.entry(parent.as_deref().map(key)).or_default() += 1;
    }
    let mut entering: BTreeMap<Option<Key>, Vec<(usize, Entering<'a>)>> = BTreeMap::new();
    for (parent, index, row) in rows {
        if let Some(parent) = &parent {
            open.insert(parent.clone());
            if let Some(group) = born.get(parent) {
                open.extend(group.above.iter().cloned());
            }
        }
        entering.entry(parent).or_default().push((index, row));
    }
    for (parent, rows) in &entering {
        let held = match parent {
            None => layers.len(),
            Some(parent) => born.get(parent).map_or_else(|| match places[parent].node { DrawingLayerNode::Group(group) => group.children.len(), _ => 0 }, |group| group.rows),
        };
        let after = held.saturating_sub(leaving_from.get(parent).copied().unwrap_or(0)) + rows.len();
        let mut taken = BTreeSet::new();
        for (index, (at, _)) in rows.iter().enumerate() {
            if *at >= after {
                return Err(refusal("mutation.apply.invalid-index", "entering layer lies past the end of the after list", ["inserted".to_string(), index.to_string()]));
            }
            if !taken.insert(*at) {
                return Err(refusal("mutation.apply.duplicate-target", "two layers take the same after index", ["inserted".to_string(), index.to_string()]));
            }
        }
    }

    let (mut patched, mut replaced) = (BTreeMap::new(), Vec::new());
    let replacing: BTreeSet<Key> = delta.modified.iter().filter(|entry| entry.patch.layer.is_some()).map(|entry| key(&entry.id)).collect();
    for (index, entry) in delta.modified.iter().enumerate() {
        let id = key(&entry.id);
        let survives = carried_by(&id).filter(|_| !places[&id].ancestors.iter().any(|above| replacing.contains(*above)));
        let Some((chain, carrier)) = survives else {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "modified layer does not exist after structural edits").at(["modified".to_string(), index.to_string(), entry.id.clone()]));
        };
        let mut row = childless(places[&id].node);
        apply_layer_patch(&mut row, &entry.patch).map_err(|error| error.under(["modified".to_string(), index.to_string()]))?;
        if replacing.contains(&id) {
            let depth = carrier.map_or(chain.len(), |carrier| moved_at.get(&chain[carrier]).map_or(1, |root| root + chain.len() - carrier - 1));
            deepest = deepest.max(depth + height(&row, [&removed, &removed]) - 1);
            replaced.push((id, row));
        } else {
            patched.insert(id, row);
        }
    }

    if !delta.inserted.is_empty() || !replaced.is_empty() {
        let mut seen = BTreeSet::new();
        let replaced_ids: BTreeSet<Key> = replaced.iter().map(|(id, _)| id.clone()).collect();
        let unique = distinct_ids(layers, &removed, &moved, &replaced_ids, false, &mut seen)
            && delta.inserted.iter().all(|row| entering_ids(&row.layer, &mut seen))
            && replaced.iter().all(|(_, row)| match row { DrawingLayerNode::Group(group) => group.children.iter().all(|child| entering_ids(child, &mut seen)), _ => true });
        if !unique {
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "resulting layer tree contains duplicate identities").at(["identities"]));
        }
    }
    if deepest > semio_s_artifact_draw_drawing_model::MAXIMUM_LAYER_DEPTH && deepest > semio_s_artifact_draw_drawing_model::drawing_layer_depth(layers.iter()) {
        return Err(protocol::MutationApplyError::new("mutation.apply.invalid-value", "drawing.layer.too-deep").at(["depth"]));
    }
    Ok(Plan { removed, moved, open, losing, entering, patched, replaced })
}

/// 🧱️ One row of a list, and the four ways the edit handles it.
type Row = DrawingLayerNode;
fn node_of(row: &Row) -> &DrawingLayerNode {
    row
}
fn fresh_row(layer: &DrawingLayerNode) -> Row {
    layer.clone()
}
fn pop_one(list: &mut Layers) -> Option<Row> {
    list.pop()
}
fn push_one(list: &mut Layers, row: Row) {
    list.push(row);
}

fn drain_rows(list: &mut Layers) -> Vec<Row> {
    let mut rows = Vec::with_capacity(list.len());
    while let Some(row) = pop_one(list) {
        rows.push(row);
    }
    rows.reverse();
    rows
}

/// 🚪️ Runs `act` on the rows list of every open group, the groups inside first or after.
fn open_groups(list: &mut Layers, open: &BTreeSet<Key>, inside_first: bool, parent: Option<&Key>, act: &mut impl FnMut(Option<&Key>, &mut Layers)) {
    if !inside_first {
        act(parent, list);
    }
    for at in 0..list.len() {
        let Some(id) = list.get(at).filter(|node| matches!(node, DrawingLayerNode::Group(_))).map(layer_id).filter(|id| open.contains(*id)).cloned() else { continue };
        if let Some(DrawingLayerNode::Group(group)) = list.get_mut(at) {
            open_groups(&mut group.children, open, inside_first, Some(&id), act);
        }
    }
    if inside_first {
        act(parent, list);
    }
}

fn edit_layers(layers: &mut Layers, plan: Plan<'_>) {
    let Plan { removed, moved, open, losing, mut entering, mut patched, replaced } = plan;
    if !patched.is_empty() {
        open_groups(layers, &open, false, None, &mut |_, list| {
            for at in 0..list.len() {
                let Some(mut next) = list.get(at).and_then(|node| patched.remove(layer_id(node))) else { continue };
                if let Some(node) = list.get_mut(at) {
                    if let (DrawingLayerNode::Group(current), DrawingLayerNode::Group(patched)) = (&mut *node, &mut next) {
                        patched.children = std::mem::take(&mut current.children);
                    }
                    *node = next;
                }
            }
        });
    }
    let mut carried: BTreeMap<Key, Row> = BTreeMap::new();
    if !losing.is_empty() {
        open_groups(layers, &open, true, None, &mut |parent, list| {
            if !losing.contains(&parent.cloned()) {
                return;
            }
            for row in drain_rows(list) {
                let id = layer_id(node_of(&row));
                if moved.contains(id) {
                    carried.insert(id.clone(), row);
                } else if !removed.contains(id) {
                    push_one(list, row);
                }
            }
        });
    }
    if !entering.is_empty() {
        open_groups(layers, &open, false, None, &mut |parent, list| {
            let Some(rows) = entering.remove(&parent.cloned()) else { return };
            let survivors = drain_rows(list);
            let mut slots: Vec<Option<Row>> = (0..survivors.len() + rows.len()).map(|_| None).collect();
            for (at, row) in rows {
                slots[at] = match row {
                    Entering::Inserted(layer) => Some(fresh_row(layer)),
                    Entering::Moved(id) => carried.remove(&id),
                };
            }
            let mut rest = survivors.into_iter();
            for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
                *slot = rest.next();
            }
            for row in slots.into_iter().flatten() {
                push_one(list, row);
            }
        });
    }
    for (id, row) in replaced {
        let mut row = Some(row);
        update_layer_in_tree(layers, &id, &mut |layer| {
            if let Some(row) = row.take() {
                *layer = row;
            }
        });
    }
}

/// 🧩 Rebuilds a list of a subtree the delta itself inserts, while deltas compose: an index the rows cannot take puts its layer at the end.
fn fill_slots(children: &mut Layers, entering: Vec<(usize, DrawingLayerNode)>) {
    let survivors = drain_rows(children);
    let mut slots: Vec<Option<Row>> = (0..survivors.len() + entering.len()).map(|_| None).collect();
    let mut over = Vec::new();
    for (at, layer) in entering {
        match slots.get_mut(at) {
            Some(slot) if slot.is_none() => *slot = Some(fresh_row(&layer)),
            _ => over.push(fresh_row(&layer)),
        }
    }
    let mut rest = survivors.into_iter();
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        *slot = rest.next();
    }
    for row in slots.into_iter().flatten().chain(rest).chain(over) {
        push_one(children, row);
    }
}

pub(super) fn container_of<'a>(layers: &'a Layers, parent_id: Option<&str>) -> Option<&'a Layers> {
    match parent_id {
        None => Some(layers),
        Some(parent_id) => layers.iter().find_map(|layer| match layer {
            DrawingLayerNode::Group(group) if group.base.id == parent_id => Some(&group.children),
            DrawingLayerNode::Group(group) => container_of(&group.children, Some(parent_id)),
            _ => None,
        }),
    }
}

fn holds_group(layer: &DrawingLayerNode, id: &str) -> bool {
    matches!(layer, DrawingLayerNode::Group(group) if group.base.id == id || group.children.iter().any(|child| holds_group(child, id)))
}

/// 🧱️ The child list of a group inside `layers`, opening only the groups on the way to it.
fn container_mut<'a>(layers: &'a mut Layers, parent_id: Option<&str>) -> Option<&'a mut Layers> {
    let Some(parent_id) = parent_id else { return Some(layers) };
    let at = layers.iter().position(|layer| holds_group(layer, parent_id))?;
    let DrawingLayerNode::Group(group) = layers.get_mut(at)? else { return None };
    if group.base.id == parent_id {
        return Some(&mut group.children);
    }
    container_mut(&mut group.children, Some(parent_id))
}

/// 🧭️ The `(parent id, index)` address of the layer `id`, for a builder of one row; a builder of many uses [`locate_layers`].
pub(super) fn address_of(layers: &Layers, id: &str) -> Option<(Option<String>, usize)> {
    let places = locate_layers(layers, &BTreeSet::from([key(id)]));
    places.values().next().map(|place| (place.ancestors.last().map(|parent| parent.to_string_owner()), place.index))
}

'''
between("/// 🧩 Applies a positional layer delta to a layer tree", "fn apply_layer_patch(layer:", CORE)

# inverse: one walk for all rows
between("        let inserted = self\n            .removed\n            .iter()\n            .filter_map(|row| container_of(base,", "        let moved = self.moved.iter().map(|row| DrawingLayerRelocation",
'''        let wanted: BTreeSet<Key> = self.removed.iter().map(|row| key(&row.id)).chain(self.modified.iter().map(|entry| key(&entry.id))).collect();
        let places = locate_layers(base, &wanted);
        let inserted = self
            .removed
            .iter()
            .filter_map(|row| places.get(&key(&row.id)).map(|place| DrawingLayerInsertion { parent_id: row.parent_id.clone(), index: row.index, layer: place.node.clone() }))
            .collect();
''')
replace(".filter_map(|entry| find_node(base, &entry.id).map(|source| DrawingLayerModification { id: entry.id.clone(), patch: entry.patch.inverse(source) }))",
        ".filter_map(|entry| places.get(&key(&entry.id)).map(|place| DrawingLayerModification { id: entry.id.clone(), patch: entry.patch.inverse(place.node) }))")
# absorb: three searches per row become map lookups
replace("        let mut inserted = Vec::new();\n        let mut moved = Vec::new();\n        for (container, index, slot) in entering {\n",
        "        let mut left_at: BTreeMap<String, (Option<String>, usize)> = leaving.iter().map(|(parent, id, index)| (id.clone(), (parent.clone(), *index))).collect();\n        let mut inserted = Vec::new();\n        let mut moved = Vec::new();\n        for (container, index, slot) in entering {\n")
replace("                    if let Some(at) = leaving.iter().position(|(_, id, _)| *id == slot.id) {\n                        let (from_parent, id, from_index) = leaving.remove(at);\n                        moved.push(DrawingLayerRelocation { id, from:",
        "                    if let Some((from_parent, from_index)) = left_at.remove(&slot.id) {\n                        moved.push(DrawingLayerRelocation { id: slot.id, from:")
replace("let removed: Vec<DrawingLayerRemoval> = leaving.into_iter().map(", "let removed: Vec<DrawingLayerRemoval> = leaving.into_iter().filter(|(_, id, _)| left_at.contains_key(id)).map(")
replace("        let gone: BTreeSet<&str> = removed.iter().map(|row| row.id.as_str()).filter(|id| !inserted.iter().any(|row| layer_id(&row.layer).eq_text(*id))).collect();\n",
        "        let returning: BTreeSet<String> = inserted.iter().map(|row| layer_id(&row.layer).to_string_owner()).collect();\n        let gone: BTreeSet<&str> = removed.iter().map(|row| row.id.as_str()).filter(|id| !returning.contains(*id)).collect();\n")
replace("        for entry in later.modified {\n            if gone.contains(",
        "        let mut modified_at: BTreeMap<String, usize> = modified.iter().enumerate().map(|(at, entry)| (entry.id.clone(), at)).collect();\n        for entry in later.modified {\n            if gone.contains(")
replace("            match modified.iter_mut().find(|existing| existing.id == entry.id) {\n                Some(existing) => existing.patch.absorb(entry.patch),\n                None => modified.push(entry),\n            }\n",
        "            match modified_at.get(&entry.id) {\n                Some(&at) => modified[at].patch.absorb(entry.patch),\n                None => {\n                    modified_at.insert(entry.id.clone(), modified.len());\n                    modified.push(entry);\n                }\n            }\n")

if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode == "apply":
    for path, source in files.items():
        open(path, "w", encoding="utf-8").write(source)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files would change")
