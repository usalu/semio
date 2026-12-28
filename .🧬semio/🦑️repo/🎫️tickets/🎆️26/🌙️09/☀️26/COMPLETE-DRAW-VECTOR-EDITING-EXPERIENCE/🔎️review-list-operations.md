# 🔎️ Review of `apply-list-operations.py` (2026-12-23)

**Verdict: apply after fixes** (1, 2, 5, 6). 3, 4 and 7 decide whether the 10,000-layer goal is reached; they do not block the apply.

Method: read only. `check` passes (143 files). All earlier prepared scripts and then this one ran in memory through `check-all-plans.py`'s sandbox without a problem; the resulting files are in `/private/tmp/claude-501/s/246139639898/scratchpad/review-list-operations/` (`list.diff`). Nothing was compiled.

`D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`, `A` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`, "script" = `🧩️prepared-copies/apply-list-operations.py`.

## Certain faults, worst first

### 1. High: Alt-drag of a large selection moves the originals instead of copying them
`A/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs:178` (`dragged`); caused by `cut_transform` in the script's `LIST_RS`.

The canvas tool emit now goes through `drawing_list_operations`, which cuts a `DragLayers` above 250 KiB into several. `dragged` runs on that emit afterwards (`🖐️gesture-owners/🦀️.rs`, pointer up) and matches exactly one `DragLayers`. With two, it returns early: no copies, the originals stay moved, and the move is not remembered for repeating. A cut happens when `count × (id bytes + 8) > 255 KiB`, for 10,000 layers from 19-byte ids on.

Fix, added to `commands()` of the script. Old:
```rust
    let [DrawingMutation::DragLayers(drag)] = emit.artifact_mutations.as_slice() else { return Ok(()) };
    let world = [1.0, 0.0, 0.0, 1.0, drag.dx, drag.dy];
    let targets = drag.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
```
New:
```rust
    let Some(DrawingMutation::DragLayers(drag)) = emit.artifact_mutations.first() else { return Ok(()) };
    let world = [1.0, 0.0, 0.0, 1.0, drag.dx, drag.dy];
    let mut targets = Vec::new();
    for mutation in &emit.artifact_mutations {
        let DrawingMutation::DragLayers(part) = mutation else { return Ok(()) };
        targets.extend(part.targets.iter().map(|target| target.to_string_owner()));
    }
```

### 2. High (cost): `diff_insert_layers` is quadratic
Script `DIFF_RS`, function `diff_insert_layers` (becomes `A/🧬️schema/🔺️diff/🧺️layer-lists/🦀️.rs:118`). Every row scans all earlier rows and first compares `parent_id` strings. 10,000 pasted or imported layers, or the undo of deleting them, make about 5·10⁷ comparisons, and the function runs for the diff, again for the inverse, again for the apply, at every participant, in one turn.

Fix. Old:
```rust
        for row in inserted.iter_mut().filter(|row| row.parent_id == parent_id && row.index >= position) {
            row.index += 1;
        }
```
New:
```rust
        let top = highest.get(parent).copied();
        if top.is_some_and(|top| position <= top) {
            for row in inserted.iter_mut().filter(|row| row.parent_id == parent_id && row.index >= position) {
                row.index += 1;
            }
        }
        highest.insert(*parent, top.map_or(position, |top| if position <= top { top + 1 } else { position }));
```
and, after `let (mut born, mut held) = …;`, add `let mut highest = BTreeMap::new();`. Appends and ascending re-insertion (the delete inverse) become linear; inserting many rows in front of each other stays quadratic.

### 3. Medium (goal): recolouring strokes that differ elsewhere is still one operation per layer
`patch-layers` with `strokeColor` (also `strokeWidth`, `strokeCap` …) writes each layer's whole stroke with one member changed. The list leaf carries one whole value, so 10,000 layers with distinct widths, caps or dashes give 10,000 groups of one, each published as a single leaf: above 8,192 operations. The same holds for `fillColor` over distinct alphas. A list of one field, or rows of `(target, value)`, would be needed. This is a design choice to make before the tags are fixed.

### 4. Medium (cost): two more O(n × distinct values) searches
- `drawing_layers_by_previous` (`…/🧺️layer-lists/🦀️.rs:78`, `groups.iter_mut().find`): undo data for 10,000 layers with distinct old opacities, fills or strokes costs about 5·10⁷ comparisons and builds 10,000 one-target lists.
- `Run::take` (`A/🧬️schema/🧬️mutations/🧺️list-operations/🦀️.rs:177`, `self.patches.iter_mut().find`): the same for distinct new values (case 3, and `appearance_leaves` of a pinch with stroke scaling).

Possible fix: index the groups by the canonical bytes of the value (`BTreeMap<Vec<u8>, usize>` beside the `Vec`, which keeps the order of first appearance).

### 5. Medium: the TypeScript paint leaves import types from a module that does not export them
`…/🎨️replace-layers-fill/🦠️mutation/🟦️.ts:2` and `…/🖊️replace-layers-stroke/🦠️mutation/🟦️.ts:2` import `FillStyle` / `StrokeStyle` from `✳️any/🧬️schema/🟦️.ts`, which exports neither (it has `DrawingFill`, `DrawingStroke`). Both are declared in `✳️any/🧬️schema/🧬️mutations/🟦️.ts`. Type check fails; `bun test` does not notice because the import is type-only.

Fix in `type_script()`. Old:
```python
imported = f'import type {{ {ts} }} from "../../../../../✳️any/🧬️schema/🟦️.ts";\n' if nested else ""
```
New:
```python
imported = f'import type {{ {ts} }} from "../../../../../✳️any/🧬️schema/🧬️mutations/🟦️.ts";\n' if nested else ""
```

### 6. Medium: the new TypeScript laws never run
`✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts:154` names every mutation test file; the new `…/🧬️mutations/🧪️tests/🧺️list-operations/🟦️.ts` is not added. The Ajv and Immer oracle that the new catalog entries claim is therefore never executed.

Fix, on that line. Old:
```ts
join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️drag-path-points/🟦️.ts"), 
```
New:
```ts
join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧪️drag-path-points/🟦️.ts"), join(subset, "🧬️schema/🧬️mutations/🧪️tests/🧺️list-operations/🟦️.ts"), 
```

### 7. Not part of the script, but 10,000 is still refused after it
- `A/✏️editor/💾️store-preparation/🦀️.rs:14` `DRAWING_BOUNDED_WORK_ITEMS = 4_096`: publication refuses a base with more top-level layers plus assets.
- `A/✏️editor/🎮️commands/✂️delete-selection/🦀️.rs:21`: more than 4,096 selected ids fails with `drawing.gesture.delete-capacity`.

## Suspicions and latent points

- `DrawingCreatedLayer` is the first record inside a list that itself holds a `#[dsl(statements)]` node (`drag-path-points` rows are flat). Whether `DslRecord` / `DslOwnedReceiving` accept it, and whether the text form round-trips, only the compiler and `committed_vectors_hold` can tell.
- Code that looks only for `CreateLayer` does not see `CreateLayers`: `place_in_entered_group` (`…/🖌️drawing-session/🦀️.rs`, `let DrawingMutation::CreateLayer … else continue`) and the `landed` test of `repeat` (`🖐️gesture-owners/🦀️.rs`, `_ => false`). I found no canvas tool commit that creates two layers today, so neither happens now. An arm for the list in both would keep it that way.
- TypeScript twin: `same` compares `JSON.stringify` output, so equal paints with another key order count as changed (Rust compares values), and the twins do not refuse duplicate targets or a non-finite opacity (Rust: fatal; the schema catches duplicates).
- `✳️any/🔮️oracles/🔣️.json` (the `drawing-1-any-*` catalogs, which do list `replace-text-path`) gets no list kinds. I found no test that requires them.

## Not checked

Compilation, borrow checking against the real signatures of the shared-rows types, derive acceptance, Ajv compilation of the new schemas, canonical and binary bytes of the fixtures, Bazel and project input lists, the `.feature` files, existing command tests that expect single leaves, and the `RetainedMutation` path (`🧳️retained`): it does not recognise the list leaves, but it already does not recognise create or delete, and draw publication uses the cold preparation.
