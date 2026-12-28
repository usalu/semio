#!/usr/bin/env python3
"""Prepared edits against whole-document copies. `check` verifies every anchor, `bench` mounts the benchmark only, `apply` writes everything."""
import os, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
DRAW = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
ANY = f"{DRAW}/🏅️standards/🔖️1/🪆️subsets/✳️any"
DIFF = f"{ANY}/🧬️schema/🔺️diff"
APPLY = f"{DIFF}/🩹️apply-delta/🦀️.rs"
MOD = f"{DIFF}/🦀️.rs"
CARGO = f"{DIFF}/📦️packages/🦀️rust/Cargo.toml"
TEXT = f"{ANY}/🚪️io/📝️text/🧬️mutations/🦀️.rs"
SESSION = f"{DRAW}/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs"
FOLDS = f"{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🧮️effective-operations-and-folds/🦀️.rs"

files = {}
missing = []

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def replace(path, old, new):
    source = text(path)
    if new and new in source:
        return
    if source.count(old) != 1:
        missing.append(f"{path}: {source.count(old)} matches of {old[:90]!r}")
        return
    files[path] = source.replace(old, new)

def between(path, start, end, new):
    """Replaces from `start` up to, not including, `end`."""
    source = text(path)
    if new in source:
        return
    if source.count(start) != 1 or source.count(end) != 1 or source.index(end) < source.index(start):
        missing.append(f"{path}: range {start[:60]!r} .. {end[:60]!r}")
        return
    files[path] = source[: source.index(start)] + new + source[source.index(end):]

LIST = "PagedList<DrawingLayerNode, {usize::MAX}>"

def bench():
    replace(MOD, '#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n',
            '#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n\n#[cfg(test)]\n#[path = "🧪️tests/🏋️copy-bench/🦀️.rs"]\nmod copy_bench;\n')
    if "semio-framework-value-testing-allocator" not in text(CARGO):
        replace(CARGO, "[dev-dependencies]\n", '[dev-dependencies]\nsemio-framework-value-testing-allocator = { path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧪️testing/💾️allocator/📦️packages/🦀️rust" }\n')

def layers():
    replace(APPLY, f"pub fn apply_layers_delta(layers: &{LIST}, delta: &DrawingLayersDelta) -> protocol::MutationApplyResult<{LIST}> {{",
            f"pub fn apply_layers_delta(layers: &mut {LIST}, delta: &DrawingLayersDelta) -> protocol::MutationApplyResult<()> {{")
    between(APPLY, "    let mut next = layers.clone();\n", "fn contains_layer(", f'''    let mut journal = LayerJournal::default();
    let outcome = rewrite_layers(layers, delta, &mut journal);
    if outcome.is_err() {{
        journal.restore(layers);
    }}
    outcome
}}

/// 📥️ One row about to enter a child list: an inserted layer of the delta, or a moved layer the journal carries.
enum Entering<'a> {{
    Inserted(&'a DrawingLayerNode),
    Moved(&'a str),
}}

type Waiting<'a> = Vec<(Option<String>, Vec<(usize, Entering<'a>)>)>;

/// 📓️ What a layer rewrite has changed so far, enough to put the tree back exactly.
#[derive(Default)]
struct LayerJournal {{
    lifted: Vec<(Option<String>, usize, String, Option<DrawingLayerNode>)>,
    carried: BTreeMap<String, DrawingLayerNode>,
    filled: Vec<(Option<String>, Vec<(usize, bool)>)>,
    patched: Vec<(DrawingLayerNode, bool)>,
}}

impl LayerJournal {{
    fn restore(mut self, layers: &mut {LIST}) {{
        while let Some((before, whole)) = self.patched.pop() {{
            let id = layer_id(&before).to_string_owner();
            let mut before = Some(before);
            update_layer_in_tree(layers, &id, &mut |layer| {{
                if let Some(before) = before.take() {{
                    restore_row(layer, before, whole);
                }}
            }});
        }}
        while let Some((parent, slots)) = self.filled.pop() {{
            let Some(children) = container_mut(layers, parent.as_deref()) else {{ continue }};
            for &(at, moved) in slots.iter().rev() {{
                let node = children.remove(at);
                if moved {{
                    self.carried.insert(layer_id(&node).to_string_owner(), node);
                }}
            }}
        }}
        while let Some((parent, at, id, node)) = self.lifted.pop() {{
            let Some(node) = node.or_else(|| self.carried.remove(&id)) else {{ continue }};
            if let Some(children) = container_mut(layers, parent.as_deref()) {{
                children.insert(at, node);
            }}
        }}
    }}
}}

fn enter<'a>(pending: &mut Waiting<'a>, parent: &Option<String>, index: usize, row: Entering<'a>) {{
    match pending.iter_mut().find(|(container, _)| container == parent) {{
        Some((_, rows)) => rows.push((index, row)),
        None => pending.push((parent.clone(), vec![(index, row)])),
    }}
}}

fn rewrite_layers(layers: &mut {LIST}, delta: &DrawingLayersDelta, journal: &mut LayerJournal) -> protocol::MutationApplyResult<()> {{
    for row in &delta.removed {{
        if let Some((parent, at, node)) = lift(layers, None, &row.id) {{
            journal.lifted.push((parent, at, row.id.clone(), Some(node)));
        }}
    }}
    for (index, row) in delta.moved.iter().enumerate() {{
        let (parent, at, node) = lift(layers, None, &row.id).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "moved layer was removed with an ancestor").at(["moved".to_string(), index.to_string()]))?;
        journal.lifted.push((parent, at, row.id.clone(), None));
        journal.carried.insert(row.id.clone(), node);
    }}
    let mut pending: Waiting<'_> = Vec::new();
    for row in &delta.inserted {{
        enter(&mut pending, &row.parent_id, row.index, Entering::Inserted(&row.layer));
    }}
    for row in &delta.moved {{
        enter(&mut pending, &row.to.parent_id, row.to.index, Entering::Moved(&row.id));
    }}
    while !pending.is_empty() {{
        let before = pending.len();
        let mut waiting = Vec::new();
        for (parent, rows) in std::mem::take(&mut pending) {{
            match container_mut(layers, parent.as_deref()) {{
                Some(children) => {{
                    check_slots(children.len(), &rows)?;
                    let mut slots = Vec::with_capacity(rows.len());
                    let mut entering = Vec::with_capacity(rows.len());
                    for (at, row) in rows {{
                        let (node, moved) = match row {{
                            Entering::Inserted(node) => (Some(node.clone()), false),
                            Entering::Moved(id) => (journal.carried.remove(id), true),
                        }};
                        if let Some(node) = node {{
                            slots.push((at, moved));
                            entering.push((at, node));
                        }}
                    }}
                    fill_slots(children, entering);
                    slots.sort_unstable();
                    journal.filled.push((parent, slots));
                }}
                None => waiting.push((parent, rows)),
            }}
        }}
        if waiting.len() == before {{
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "an entering layer's parent group does not exist").at(["inserted"]));
        }}
        pending = waiting;
    }}
    for (index, entry) in delta.modified.iter().enumerate() {{
        apply_layer_patch_entry(layers, entry, &mut journal.patched).map_err(|error| error.under(["modified".to_string(), index.to_string()]))?;
    }}
    validate_unique_layer_ids(layers)
}}

/// 🎰️ Every entering row of one container must take its own index inside the after list.
fn check_slots(survivors: usize, rows: &[(usize, Entering<'_>)]) -> protocol::MutationApplyResult<()> {{
    let after_len = survivors + rows.len();
    let mut taken = BTreeSet::new();
    for (index, (at, _)) in rows.iter().enumerate() {{
        if *at >= after_len {{
            return Err(protocol::MutationApplyError::new("mutation.apply.invalid-index", "entering layer lies past the end of the after list").at(["inserted".to_string(), index.to_string()]));
        }}
        if !taken.insert(*at) {{
            return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-target", "two layers take the same after index").at(["inserted".to_string(), index.to_string()]));
        }}
    }}
    Ok(())
}}

/// 🧩 Rebuilds one child list: the entering rows take their checked after index, the surviving rows fill the free slots in order.
fn fill_slots(children: &mut {LIST}, entering: Vec<(usize, DrawingLayerNode)>) {{
    let survivors = std::mem::take(children);
    let mut slots: Vec<Option<DrawingLayerNode>> = (0..survivors.len() + entering.len()).map(|_| None).collect();
    for (at, node) in entering {{
        slots[at] = Some(node);
    }}
    let mut rest = survivors.into_iter();
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {{
        *slot = rest.next();
    }}
    let mut rebuilt = PagedList::default();
    for node in slots.into_iter().flatten() {{
        rebuilt.push(node);
    }}
    *children = rebuilt;
}}

''')
    between(APPLY, "/// 🧩 Lifts the layer `id` (with its subtree) out of the tree.\n", "/// 🧭️ The `(parent id, index)` address of the layer `id`.", f'''/// 🧩 Lifts the layer `id` (with its subtree) out of the tree, with the address it had.
fn lift(layers: &mut {LIST}, parent: Option<&str>, id: &str) -> Option<(Option<String>, usize, DrawingLayerNode)> {{
    if let Some(index) = layers.iter().position(|layer| layer_id(layer).eq_text(id)) {{
        return Some((parent.map(str::to_owned), index, layers.remove(index)));
    }}
    layers.iter_mut().find_map(|layer| match layer {{
        DrawingLayerNode::Group(group) => {{
            let own = group.base.id.to_string_owner();
            lift(&mut group.children, Some(&own), id)
        }}
        _ => None,
    }})
}}

''')
    between(APPLY, "fn apply_layer_patch_entry(", "fn apply_layer_patch(layer:", f'''fn apply_layer_patch_entry(layers: &mut {LIST}, entry: &DrawingLayerModification, patched: &mut Vec<(DrawingLayerNode, bool)>) -> protocol::MutationApplyResult<()> {{
    let whole = entry.patch.layer.is_some();
    let mut result = Ok(());
    if !update_layer_in_tree(layers, &entry.id, &mut |layer| {{
        let before = saved_row(layer, whole);
        result = apply_layer_patch(layer, &entry.patch);
        match result {{
            Ok(()) => patched.push((before, whole)),
            Err(_) => restore_row(layer, before, whole),
        }}
    }}) {{
        return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "modified layer does not exist after structural edits").at([&entry.id]));
    }}
    result
}}

/// 🧷️ A layer as it was before a patch: without a group's children, which no field patch touches, unless the whole layer is replaced.
fn saved_row(layer: &mut DrawingLayerNode, whole: bool) -> DrawingLayerNode {{
    let children = match layer {{
        DrawingLayerNode::Group(group) if !whole => Some(std::mem::take(&mut group.children)),
        _ => None,
    }};
    let row = layer.clone();
    if let (DrawingLayerNode::Group(group), Some(children)) = (layer, children) {{
        group.children = children;
    }}
    row
}}

fn restore_row(layer: &mut DrawingLayerNode, mut row: DrawingLayerNode, whole: bool) {{
    if let (DrawingLayerNode::Group(current), DrawingLayerNode::Group(saved), false) = (&mut *layer, &mut row, whole) {{
        saved.children = std::mem::take(&mut current.children);
    }}
    *layer = row;
}}

''')
    between(APPLY, "fn apply_assets_delta(", "impl DrawingLayerPatch {", '''/// 🔎️ A removed asset must exist; checked before anything changes.
fn check_assets_delta(assets: &PagedMap<DrawingImageAsset, {usize::MAX}>, delta: &DrawingAssetsDelta) -> protocol::MutationApplyResult<()> {
    for (key, value) in &delta.entries {
        if value.is_none() && assets.get(key).is_none() {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "removed asset does not exist").at([key.as_str()]));
        }
    }
    Ok(())
}

fn apply_assets_delta(assets: &mut PagedMap<DrawingImageAsset, {usize::MAX}>, delta: &DrawingAssetsDelta) {
    for (key, value) in &delta.entries {
        match value {
            Some(asset) => {
                assets.insert(key.clone(), asset.clone());
            }
            None => {
                assets.remove(key);
            }
        }
    }
}

''')
    between(APPLY, "        let snapshot = &*unpublished;\n        let mut next = snapshot.clone();\n", "impl protocol::DiffAlgebra<DrawingSnapshot> for DrawingDiff {", '''        if let Some(assets) = &self.assets {
            check_assets_delta(&unpublished.assets, assets).map_err(|error| error.under(["assets"]))?;
        }
        if let Some(delta) = &self.layers {
            apply_layers_delta(&mut unpublished.layers, delta).map_err(|error| error.under(["layers"]))?;
        }
        if let Some(schema) = &self.schema {
            unpublished.schema = schema.clone().into();
        }
        if let Some(id) = &self.id {
            unpublished.id = id.clone().into();
        }
        if let Some(title) = &self.title {
            unpublished.title = title.clone().map(Into::into);
        }
        if let Some(assets) = &self.assets {
            apply_assets_delta(&mut unpublished.assets, assets);
        }
        if let Some(artboard) = &self.artboard {
            unpublished.artboard = artboard.clone();
        }
        Ok(())
    }
}

''')
    replace(MOD, "use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, layer_id, remove_layer_from_tree, update_layer_in_tree};",
            "use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, layer_id, update_layer_in_tree};")
    replace(MOD, "mod copy_bench;\n", 'mod copy_bench;\n\n#[cfg(test)]\n#[path = "🧪️tests/🛡️refusals/🦀️.rs"]\nmod refusals;\n') if "mod refusals;" not in text(MOD) else None

def commands():
    replace(TEXT, "    *snapshot = protocol::apply_diff_cold(<DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, snapshot).diff(), snapshot)?;\n    Ok(())\n}\n",
            "    let outcome = <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, snapshot);\n    protocol::apply_diff_cold_into(outcome.diff(), snapshot)\n}\n\n/// 🧭️ The diff `mutation` would apply to `snapshot`, for readers that need the written rows and not a changed document.\npub fn drawing_mutation_diff(snapshot: &DrawingSnapshot, mutation: &DrawingMutation) -> semio_s_artifact_draw_drawing_diff::DrawingDiff {\n    <DrawingMutation as protocol::ColdMutation<DrawingSnapshot>>::diff(mutation, snapshot).diff().clone()\n}\n")
    between(SESSION, "    let mut moved = base.clone();\n", "    let mut rebound = Vec::with_capacity(drag.targets.len());\n", "    let diff = semio_s_artifact_draw_drawing_mutations::text::drawing_mutation_diff(base, leaf);\n")
    replace(SESSION, "find_drawing_layer(&moved, &target.layer_id) else { continue };\n        let geometry = points::geometry_id(&path.segments)",
            "find_drawing_layer(base, &target.layer_id) else { continue };\n        let written = diff.layers.as_ref().and_then(|delta| delta.modified.iter().find(|entry| target.layer_id.eq_str(&entry.id))).and_then(|entry| entry.patch.path_segments.as_ref());\n        let geometry = points::geometry_id(written.unwrap_or(&path.segments))")

TRAIT = f"{ROOT}/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs"
DEMO = f"{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧮️snapshot/🦀️.rs"
DECLARED = "    const REFUSAL_LEAVES_UNCHANGED: bool = true;\n\n"
IN_PLACE = "<<Mutation as ColdMutation<P>>::ReferenceDiff as ColdMutationDiff<P>>::REFUSAL_LEAVES_UNCHANGED"

def replay():
    """The declared property and everything that writes in place only for artifacts that declare it."""
    replace(TRAIT, "    /// 🚧️ Whether [`Self::admit_local_change`] judges anything; a store builds the projection to judge only then.\n",
            "    /// 🧷️ Declares that a refused [`Self::apply`] leaves the value exactly as it was. Only a declaring artifact's value is written in place; every\n    /// other one is applied onto a copy.\n    const REFUSAL_LEAVES_UNCHANGED: bool = false;\n    /// 🚧️ Whether [`Self::admit_local_change`] judges anything; a store builds the projection to judge only then.\n")
    replace(APPLY, "    const JUDGES_LOCAL_CHANGES: bool = true;\n", "    const JUDGES_LOCAL_CHANGES: bool = true;\n    const REFUSAL_LEAVES_UNCHANGED: bool = true;\n")
    replace(DEMO, "impl ColdMutationDiff<DemoSnapshot> for DemoDiff {\n", "impl ColdMutationDiff<DemoSnapshot> for DemoDiff {\n" + DECLARED)
    replace(FOLDS, "    fn fold_operation(&mut self, operation: &Mutation, op_index: u32) {\n        if let (Some(next), _) = fold_operation::<P, Mutation>(self.as_ref(), operation, op_index) {",
            "    fn fold_operation(&mut self, operation: &Mutation, op_index: u32) {\n        if " + IN_PLACE + " {\n            if let Some(owned) = Arc::get_mut(self) {\n                let _ = fold_operation_into::<P, Mutation>(owned, operation, op_index);\n                return;\n            }\n        }\n        if let (Some(next), _) = fold_operation::<P, Mutation>(self.as_ref(), operation, op_index) {")

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
bench()
if mode != "bench":
    layers()
    commands()
if mode not in ("bench", "apply-draw"):
    replay()
if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode in ("bench", "apply", "apply-draw"):
    for path, source in files.items():
        open(path, "w", encoding="utf-8").write(source)
    print(f"{mode}: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files would change")
