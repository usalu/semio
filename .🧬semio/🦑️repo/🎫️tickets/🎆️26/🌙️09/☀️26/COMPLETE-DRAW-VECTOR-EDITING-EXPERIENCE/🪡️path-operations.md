# 🪡️ Path operations in the draw editor

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Failures first

- Run thirteen: circle outsets at 10 radii came back empty. Cause: the fill-side probe stepped over the resolved ring's doubled vertices, so with 64 vertices every probe hit a zero-length edge, no offset ring was built and the trim dropped the unchanged fill. The probe now takes real edges only, and an outward offset that comes out empty is an error. Fixed in both languages, not run (saved 19:04).
- Rust of this package is not verified by me: no local runs. The TypeScript passes reported by the coordinator (paths, region job, region-operations fixture rows and round outset) predate the changes below, which are written, not run: the erase twin, the miter cases, the finer snapping of the clipper oracle and the relocated PDF scale test.
- Run five found the curvature refinement refusing large offsets ("Boolean exceeds atomic edge budget"). Offset is rewritten (`↔️offset/{🦀️.rs,🟦️.ts}`): raw offset rings sampled on the true offset, one Boolean, no stroke union. Edge count grows with the square root of radius plus distance. Written, not run.
- Self-intersecting contours offset again: closed paths are first resolved by a Boolean union under their fill rule, resolved vertices keep their curve tangents, then the rings are offset and united. Twelve shared rows (figure eight in both rules, a loop, overlapping contours in both rules, a neck that splits, a contour that vanishes) are compared with a sum of capsules and bounded in points. Written, not run. Highly wavy outlines with a distance far above their feature size can still produce many crossings.
- The Rust row areas no longer go through i_overlay (4.0.7 has no finer fixed grid that I could find): they are exact shoelace areas signed by nesting. The capsule oracle still uses i_overlay.
- The erase cap failure was the oracle, not the flattening: snapping the clipper input to 1e-6 changes that area by 2.42e-6 (computed). The expected value is the 8-chord cap, derivation in the fixture; the row areas now snap to 1e-9.
- Live distance preview and Escape rely on the continuous number field of the React shell. Not checked in a running app, including what the host's scrub ledger does with a view command. Escape ends the preview while the press is open (after typing or arrow keys). After Enter the field itself consumes Escape, so the preview needs the Cancel row or Escape on the canvas. The wgpu shell previews per keystroke, but its Escape only reverts the typed draft.
- The planner twins (`🪡️paths/🟦️.ts`, `🧵️region-job/🟦️.ts`) model the layer tree for their tests only; the shipped editor runs the Rust planners.

## Follow-up of 22.12.

- `pdf-native-scale-test.rs` belonged to no crate. It tests that the 768-shape PDF export makes funded progress under the mounted grant. It is now `S/🚪️io/📤️export/📦️owned/🧪️tests/🐘️pdf-scale/🦀️.rs`, a module of the owned export tests, with manifest-relative fixtures. The PDF writer is unchanged.
- Erase region of filled layers: `RegionRequest::erase` / `eraserOutline` / `eraseRequest` in the region operations (Rust and TypeScript), used by the eraser planner, with three shared fixture rows and a hand-built capsule cross-check.
- Distance field: previews on every keystroke, newest value wins (one dispatch in flight, one owed, older jobs superseded). An aborted press sends `previewPathOperation` `cancel`.
- Offsets: each curve piece is sampled until curve and offset are within 0.02; true normals on curves, joins only at real corners (miter limit 4), one piece or contour per turn.

## What a user can do (once it compiles)

| Action | Command | Shortcut |
| --- | --- | --- |
| Create outlines: stroke with caps, joins, dashes, alignment and arrowheads (fill layer stays below) | `outlineStroke` | mod+shift+o |
| Offset path, miter/round/bevel | `offsetPath` | none, needs a distance |
| Flatten Boolean, removes unshared operands | `flattenBoolean` | mod+e |
| Join open paths at nearest ends | `editSelection joinPaths` | mod+j |
| Make / release compound path | `editSelection combinePaths` / `releaseCompound` | mod+8 / mod+alt+8 |
| Cut at selected anchors | `editSelection cutPath` | none |
| Cut at one anchor or segment parameter | `editPath {kind:"cut",index,t}`, "Cut Here" per node in the inspector | none |

Each is one edit, so one undo step. Locked or hidden targets are refused.

## Live preview

- `previewPathOperation` (offset or union, subtract, intersect, exclude) runs in the same resumable job, one bounded turn at a time, and draws outlines over the canvas. No document edit, so no undo entry.
- The inspector has "Offset Path" (distance, corners miter/round/bevel, apply, cancel) and "Preview Boolean" (four operations, apply, cancel). Only apply edits: `offsetPath` or `combineBoolean`.
- Escape (`canvasEscape`) drops the preview first and keeps the selection. Another selection or document revision hides it. A newer preview supersedes a running one.
- At most 16 384 outline points are painted per preview, which bounds the frame.
- State is local and ephemeral in the tool crate (`E/🎮️commands/👻️region-preview`, Rust, TypeScript twin, shared fixture).

## Error against the true curve

- Flattening 0.02 (drawing units, 0.02 px at 100 %) for outline, offset and flatten; it was 0.1 and 0.05. Outline previously flattened at 0.1.
- Fitting 0.05, with a tested bound of 1.5 times that, so 0.075. Both are divided by the layer scale where results are in local coordinates.
- Total: at most 0.095 px at 100 %. A circle test in both languages asserts 0.1 (not run).
- Offsets are sampled on the offset curve itself, so the 0.02 sampling bound holds at any distance.

## Inspector

Buttons appear only when they apply (EN and DE): join, make and release compound, "Cut at Selected Anchors", "Create Outlines", "Flatten Boolean", the offset and Boolean preview sections, and "Cut Here" per node. The new sections sit after fill and polygon rows and before simplify and nodes.

Existing inspector tree tests were updated by hand: tests that assert whole sections now use a 128-row first paint, because the added rows pushed gradient stops out of the default 48. `path_operation_sections_match_the_shared_cases` asserts the exact rows of the three new sections for eight cases (fixture `🧫️fixtures/🎛️path-operations`).

## Design

- Outline, offset and flatten are their own commands run by the resumable, cancellable job `E/🎮️commands/🎛️edit-selection/🧵️region-job`; `editSelection` is a bounded first step.
- The stroke outline is `DecorationJob` of `scene/🎀️decoration`, the same code that paints aligned and arrowed strokes. Offset uses the paint preparation kernel, flatten uses `PathBooleanJob`.
- Results are fitted back to cubics by `〰️fitting` (`ring_spans`, `fit_span`, `assemble_rings`), one span of at most 512 samples per job turn. Vertices turning more than 30 degrees stay corners, long straight edges stay lines.
- Text layers in "Create Outlines" are handled by `🔤️glyph-outline` (another agent's module).

## Limits

- Offset keeps a miter limit of 4. Outline honours the stroke's miter limit and dash offset.
- At most 64 target layers and 65 536 source segments.
- Open paths only offset outward. Mixed open and closed compounds are refused.

## Files

New:
- `S/🧬️schema/🧮️geometry/🪡️contours/`, `S/🧬️schema/🎬️scene/🎨️paint/🪡️region-operations/` (Rust, TypeScript, tests)
- `S/🧪️tests/🧫️fixtures/🧮️geometry/{🪡️contours,〰️fitting/⭕️rings}/`, `S/🧪️tests/🧫️fixtures/🎬️scene/🎨️paint/🪡️region-operations/`
- `E/🎮️commands/🎛️edit-selection/{🪡️paths,🧵️region-job}/` (planner, TypeScript twin, Rust and TypeScript tests, fixtures)
- `E/🎮️commands/{✒️outline-stroke,🫓️flatten-boolean,📏️offset-path}/`

Changed:
- `S/🧬️schema/🧮️geometry`: `🦀️.rs`, `〰️fitting` (contour fitting and tests), `✏️editing` (+ operations fixture)
- `S/🧬️schema/🎬️scene/🎨️paint/🦀️.rs`
- `E/🦀️.rs`, `🖥️play-app`, `🛂️manifest`, `🌉️args-bridge`, `🧾️bounded-commands`, `🔏️proof-catalogs`, `🗣️terminology`, `📌️panels/🔍️properties` and its `🎬️actions`
- `E/🎮️commands/{🪜️commands-2,🎛️edit-selection,✏️edit-path}`
- Test mounts: `E/🧪️tests/🍰️companion-2`, `E/🎮️commands/🧪️tests/🥣️companion`, `E/🧪️tests/🔬️unit/⌨️command-laws`

Added for preview: `E/🎮️commands/{👻️region-preview,👻️preview-path-operation}/`, the canvas window overlay, the tool crate mount and `DrawingGesturePreview.outlines`, `🚪️canvas-escape`, decoration `with_tolerance`.

## Still to run

TypeScript: `〰️fitting`, `🪡️contours`, `✏️editing`, `🪡️region-operations`, `🪡️paths`, `🧵️region-job`, `🎬️actions`, `👻️region-preview`. Rust: editor tool crate, geometry, scene-paint, editor, and both editor companion test crates.

## Boolean operands that get deleted (prepared, not applied)

`S` = drawing `🏅️standards/🔖️1/🪆️subsets/✳️any`. Found by reading; nothing was run.

### What happens today

| Case | Result |
| --- | --- |
| Delete an operand (`delete-layer`, Delete key, `editSelection delete`) | Accepted without a check. The Boolean keeps the id. Scene preparation then fails with "Missing scene operand" (`📋️prepare/🦀️.rs:397`, TS `🎟️owned/🟦️.ts` case `lookup`), so the whole plan fails, not only that layer. |
| Delete its parent group | Same, for every operand inside the group. |
| Cut | Refused with `drawing.clipboard.cut-used`. |
| Delete while another user creates or edits the Boolean | `create-layer` does not check references: same failure. Editing the operation is harmless. |
| Undo / redo | Undo recreates the layer and the reference resolves again. Redo breaks it again. |
| Ungroup a group that is itself an operand | The group is deleted, the reference dangles: same failure. Ungrouping a group that only contains operands keeps the ids. |
| Flatten a Boolean with a dangling operand | Refused, `drawing.boolean.operands-gone`. |
| Duplicate | The copy refers to the same operands. Fine. |
| Divide, trim, merge, crop | Not in this tree. The paths-and-tools session refuses operands in use. |

The notice `operands-must-reference-existing-layers` comes from admission only, which runs when a drawing is embedded as a child document. A standalone drawing is never refused.

### Rule

1. A reference to a layer that does not exist is not an operand. Reading a document never fails because of it.
2. Deleting (also cut) rewrites every Boolean that used a deleted layer, in the same edit, with the existing `delete-layer` and `create-layer`. A Boolean left with fewer than two operands is removed, unless another Boolean uses it. A locked one refuses the deletion.
3. Rewriting operations (ungroup, divide, trim, join) refuse layers in use. This matches the paths-and-tools session.

The rule lives in the commands, not in the `delete-layer` diff: conversions delete and recreate the same id and must keep their references. Known limit: a rewrite concurrent with another user's operation change on the same Boolean keeps the older operation.

### New files

`S/🧪️tests/🧫️fixtures/🔗️operands/🔣️.json`
```json
{"cases":[
{"name":"one-of-two-goes","layers":[{"id":"a"},{"id":"b"},{"id":"u","children":["a","b"]}],"removed":["a"],"dissolved":["u"],"rewritten":[]},
{"name":"one-of-three-goes","layers":[{"id":"a"},{"id":"b"},{"id":"c"},{"id":"u","children":["a","b","c"]}],"removed":["b"],"dissolved":[],"rewritten":[["u",["a","c"]]]},
{"name":"a-used-boolean-stays","layers":[{"id":"x"},{"id":"y"},{"id":"z"},{"id":"w"},{"id":"i","children":["x","y"]},{"id":"o","children":["i","z","w"]}],"removed":["x"],"dissolved":[],"rewritten":[["i",["y"]]]},
{"name":"the-outer-dissolves-first","layers":[{"id":"x"},{"id":"y"},{"id":"z"},{"id":"i","children":["x","y"]},{"id":"o","children":["i","z"]}],"removed":["x","z"],"dissolved":["o","i"],"rewritten":[]},
{"name":"a-group-takes-its-operands","layers":[{"id":"g","group":[{"id":"a"}]},{"id":"b"},{"id":"u","children":["a","b"]}],"removed":["g"],"dissolved":["u"],"rewritten":[]},
{"name":"deleting-the-boolean-changes-nothing-else","layers":[{"id":"a"},{"id":"b"},{"id":"u","children":["a","b"]}],"removed":["u"],"dissolved":[],"rewritten":[]},
{"name":"a-shared-operand","layers":[{"id":"s"},{"id":"x"},{"id":"y"},{"id":"z"},{"id":"p","children":["s","x"]},{"id":"q","children":["s","y","z"]}],"removed":["s"],"dissolved":["p"],"rewritten":[["q",["y","z"]]]},
{"name":"an-already-dangling-reference-does-not-count","layers":[{"id":"a"},{"id":"b"},{"id":"u","children":["a","b","gone"]}],"removed":["a"],"dissolved":["u"],"rewritten":[]},
{"name":"unrelated-deletion","layers":[{"id":"a"},{"id":"b"},{"id":"c"},{"id":"u","children":["a","b"]}],"removed":["c"],"dissolved":[],"rewritten":[]}
]}
```

`S/🧬️schema/🔗️operands/🦀️.rs`
```rust
//! 🔗️ What deleting layers does to the Booleans that use them.
use crate::snapshot::DrawingSnapshot;
use crate::{layer_base, DrawingLayerNode};
use std::collections::BTreeSet;

/// ✂️ Booleans to remove, and Booleans that stay with fewer operands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperandDetachment {
    pub dissolved: Vec<String>,
    pub rewritten: Vec<(String, Vec<String>)>,
}

struct Entry {
    id: String,
    operands: Option<Vec<String>>,
    removed: bool,
}

fn collect<'a>(layers: impl IntoIterator<Item = &'a DrawingLayerNode>, removed: &[String], inside: bool, out: &mut Vec<Entry>) {
    for layer in layers {
        let id = layer_base(layer).id.to_string_owner();
        let gone = inside || removed.contains(&id);
        let operands = match layer {
            DrawingLayerNode::Boolean(boolean) => Some(boolean.children.iter().map(|child| child.to_string_owner()).collect()),
            _ => None,
        };
        out.push(Entry { id, operands, removed: gone });
        if let DrawingLayerNode::Group(group) = layer { collect(group.children.iter(), removed, gone, out); }
    }
}

/// 🧮️ A Boolean that loses an operand and keeps fewer than two is dissolved unless another Boolean uses it.
pub fn detach_operands(document: &DrawingSnapshot, removed: &[String]) -> OperandDetachment {
    let mut entries = Vec::new();
    collect(document.layers.iter(), removed, false, &mut entries);
    let mut present: BTreeSet<String> = entries.iter().filter(|entry| !entry.removed).map(|entry| entry.id.clone()).collect();
    let lost: BTreeSet<String> = entries.iter().filter(|entry| entry.removed).map(|entry| entry.id.clone()).collect();
    let mut result = OperandDetachment::default();
    loop {
        let next = entries.iter().find(|entry| {
            let Some(operands) = &entry.operands else { return false };
            present.contains(&entry.id)
                && operands.iter().any(|id| lost.contains(id) || result.dissolved.contains(id))
                && operands.iter().filter(|id| present.contains(*id)).count() < 2
                && !entries.iter().any(|other| present.contains(&other.id) && other.operands.as_ref().is_some_and(|used| used.contains(&entry.id)))
        });
        let Some(id) = next.map(|entry| entry.id.clone()) else { break };
        present.remove(&id);
        result.dissolved.push(id);
    }
    for entry in &entries {
        let Some(operands) = &entry.operands else { continue };
        if !present.contains(&entry.id) || !operands.iter().any(|id| lost.contains(id) || result.dissolved.contains(id)) { continue; }
        result.rewritten.push((entry.id.clone(), operands.iter().filter(|id| present.contains(*id)).cloned().collect()));
    }
    result
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
```

`S/🧬️schema/🔗️operands/🧪️tests/🔬️unit/🦀️.rs`
```rust
//! 🧪️ Operand detachment matches the shared cases.
use super::*;
use crate::identity::DrawingIdentity;
use semio_framework_test_fixtures::fixture_text;

fn layer(value: &serde_json::Value) -> DrawingLayerNode {
    let id = value["id"].as_str().unwrap();
    let identity = DrawingIdentity::admit(id.to_string().into()).unwrap();
    if let Some(children) = value["children"].as_array() {
        return crate::create_drawing_boolean_layer(identity, id, "union", children.iter().map(|child| child.as_str().unwrap().into()).collect());
    }
    let shape = crate::create_drawing_shape_layer_rect(identity, id);
    match value["group"].as_array() {
        Some(members) => DrawingLayerNode::Group(crate::DrawingGroupBody { base: layer_base(&shape).clone(), children: members.iter().map(layer).collect(), isolation: false }),
        None => shape,
    }
}

#[test]
fn operand_detachment_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔗️operands/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let document = DrawingSnapshot { layers: case["layers"].as_array().unwrap().iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() };
        let removed: Vec<String> = serde_json::from_value(case["removed"].clone()).unwrap();
        let actual = detach_operands(&document, &removed);
        assert_eq!(serde_json::json!(actual.dissolved), case["dissolved"], "{}", case["name"]);
        assert_eq!(serde_json::json!(actual.rewritten), case["rewritten"], "{}", case["name"]);
    }
}
```

`S/🧬️schema/🔗️operands/🟦️.ts`
```ts
/** 🔗️ What deleting layers does to the Booleans that use them, twin of the Rust module. */
export type OperandLayer = { id: string; kind: string; children?: readonly (OperandLayer | string)[] };
export type OperandDetachment = { dissolved: string[]; rewritten: [string, string[]][] };
type Entry = { id: string; operands: string[] | null; removed: boolean };

function collect(layers: readonly OperandLayer[], removed: readonly string[], inside: boolean, out: Entry[]): Entry[] {
  for (const layer of layers) {
    const gone = inside || removed.includes(layer.id);
    out.push({ id: layer.id, operands: layer.kind === "boolean" ? [...layer.children as string[]] : null, removed: gone });
    if (layer.kind === "group") collect(layer.children as OperandLayer[], removed, gone, out);
  }
  return out;
}

/** 🧮️ A Boolean that loses an operand and keeps fewer than two is dissolved unless another Boolean uses it. */
export function detachOperands(layers: readonly OperandLayer[], removed: readonly string[]): OperandDetachment {
  const entries = collect(layers, removed, false, []), present = new Set(entries.filter(entry => !entry.removed).map(entry => entry.id));
  const lost = new Set(entries.filter(entry => entry.removed).map(entry => entry.id)), dissolved: string[] = [];
  const touched = (entry: Entry) => entry.operands!.some(id => lost.has(id) || dissolved.includes(id));
  for (;;) {
    const next = entries.find(entry => entry.operands && present.has(entry.id) && touched(entry)
      && entry.operands.filter(id => present.has(id)).length < 2
      && !entries.some(other => present.has(other.id) && other.operands?.includes(entry.id)));
    if (!next) break;
    present.delete(next.id);
    dissolved.push(next.id);
  }
  const rewritten = entries.filter(entry => entry.operands && present.has(entry.id) && touched(entry))
    .map(entry => [entry.id, entry.operands!.filter(id => present.has(id))] as [string, string[]]);
  return { dissolved, rewritten };
}
```

`S/🧬️schema/🔗️operands/🧪️tests/🔬️unit/🟦️.ts`
```ts
/** 🧪️ Operand detachment matches the shared cases. */
import { expect, test } from "bun:test";
import fixture from "../../../../🧪️tests/🧫️fixtures/🔗️operands/🔣️.json";
import { detachOperands, type OperandLayer } from "../../🟦️.ts";

type Row = { id: string; children?: string[]; group?: Row[] };
const layer = (row: Row): OperandLayer => row.group ? { id: row.id, kind: "group", children: row.group.map(layer) } : row.children ? { id: row.id, kind: "boolean", children: row.children } : { id: row.id, kind: "shape" };

for (const row of fixture.cases) test("operand detachment: " + row.name, () => {
  expect(detachOperands((row.layers as Row[]).map(layer), row.removed)).toEqual({ dissolved: row.dissolved, rewritten: row.rewritten as [string, string[]][] });
});
```

### Exact edits

1. `S/🧬️schema/🦀️.rs`, after the `layer_tree` mount: `#[path = "🔗️operands/🦀️.rs"]` `pub mod operands;`
2. `S/🧬️schema/🧬️mutations/🦀️.rs`, after the builder imports:
```rust
/// 🔗️ The mutations that follow the deletion of `removed`: dissolved Booleans go, the others are rebuilt in place with
/// their remaining operands. Append them after the deletions. `Err` names a locked Boolean.
pub fn detach_operand_mutations(document: &DrawingSnapshot, removed: &[String]) -> Result<Vec<DrawingMutation>, String> {
    let detachment = semio_s_artifact_draw_drawing_model::operands::detach_operands(document, removed);
    let gone: std::collections::BTreeSet<&String> = removed.iter().chain(&detachment.dissolved).collect();
    if let Some(id) = detachment.dissolved.iter().chain(detachment.rewritten.iter().map(|(id, _)| id)).find(|id| semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, id.as_str())) {
        return Err(id.clone());
    }
    let mut mutations: Vec<DrawingMutation> = detachment.dissolved.iter().map(|id| delete_layer(id.as_str().into())).collect();
    for (id, kept) in &detachment.rewritten {
        let (Some(DrawingLayerNode::Boolean(boolean)), Some(location)) = (find_drawing_layer(document, id.as_str()), semio_s_artifact_draw_drawing_model::find_drawing_layer_location(document, id.as_str())) else { continue };
        let siblings = match location.parent_id.as_ref().and_then(|parent| find_drawing_layer(document, parent)) {
            Some(DrawingLayerNode::Group(group)) => &group.children,
            _ => &document.layers,
        };
        let index = siblings.iter().take(location.index).filter(|sibling| !gone.contains(&layer_base(sibling).id.to_string_owner())).count();
        let mut rebuilt = boolean.clone();
        rebuilt.children = kept.iter().map(|child| child.as_str().into()).collect();
        mutations.push(delete_layer(id.as_str().into()));
        mutations.push(create_layer(location.parent_id.clone(), Some(index), DrawingLayerNode::Boolean(rebuilt)));
    }
    Ok(mutations)
}
```
3. Callers. Each maps `Err` to `Fault::from("drawing.layer.unlock-the-selected-layers-before-editing")` (clipboard: `invalid(...)`) and calls `semio_s_artifact_draw_drawing_mutations::detach_operand_mutations`:
   - `🗑️delete-layer/🦀️.rs`: replace the final `Ok` with `let mut artifact_mutations = vec![...delete_layer(..)]; artifact_mutations.extend(detach_operand_mutations(document, &[payload.layer_id.to_string_owner()])...?);`.
   - `✂️delete-selection/🦀️.rs`: after the `while` loop, before `let lost`: `let removed: Vec<String> = if nodes { deleted.iter().map(|id| id.to_string_owner()).collect() } else { found.iter().map(|id| id.to_string_owner()).collect() };` and, when `!mutations.is_empty()`, `mutations.extend(...)`. In the layer case only unblocked ids count: collect them where the delete mutation is pushed instead of using `found`.
   - `🎛️edit-selection/🦀️.rs`, arm `"delete"`: after `operations.extend(...)`, extend with the detach mutations of the selected ids.
   - `📋️clipboard/🦀️.rs` `cut`: replace the whole `for node in flatten_drawing_layers(..) {..cut-used..}` line and the `Ok` by deletions of `selected` followed by the detach mutations.
   - `📋️clipboard/🧵️job/🦀️.rs`: remove the `cut-used` phase check (the arm that walks `boolean.children` against `workspace.removed`) and append the detach mutations where the job emits its deletions (at apply time: read that arm in full first; it is a stepped job).
4. `🧩️ungroup/🦀️.rs`, in the first `for layer in &selected` loop:
```rust
        if semio_s_artifact_draw_drawing_model::flatten_drawing_layers(&document.layers).into_iter().any(|node|matches!(node,DrawingLayerNode::Boolean(boolean) if boolean.children.iter().any(|id|*id==group.base.id))) {return Err(Fault::from("drawing.boolean.operand-in-use"));}
```
   plus the EN/DE notice `drawing.boolean.operand-in-use` in `📢️fault-notices` ("This layer is used by a Boolean layer." / "Diese Ebene wird von einer Boolean-Ebene verwendet.").
5. `📋️prepare/🦀️.rs`, step `"references"`, after `id(key)?;` is bound and before the reference limit check:
```rust
    if matches!(self.layer(document)?,DrawingLayerNode::Boolean(_))&&semio_s_artifact_draw_drawing_model::find_drawing_layer(document,key).is_none(){if work.can_step(){self.at+=1;}return Ok(true);}
```
6. `📋️prepare/🎟️owned/🟦️.ts`, case `lookup`, replace `if(value===undefined){c.commitSemanticWork();fail("Missing scene operand");}` with
```ts
if(value===undefined){if(this.#lookupMode!=="validation"){c.commitSemanticWork();fail("Missing scene operand");}const node=this.#builder.borrowResident().nodes.at(this.#validateAt)!;(node.content as {children:string[]}).children.splice(this.#referenceAt,1);this.#stage="references";c.commitSemanticWork();return;}
```
   Check at apply time that the resident children are a plain array.
7. `✅️validation/🦀️.rs`: in the cycle walk replace `let(next,target)=lookup(slots,0,key).await.ok_or("drawing.document.operands-must-reference-existing-layers")?;` with `let Some((next,target))=lookup(slots,0,key).await else{continue};`, delete that code's row in `📢️fault-notices/🦀️.rs`, and update the admission fixture rows that expect it.
8. `🧵️region-job/🦀️.rs` `Flattening::node`: replace the `for child in boolean.children.iter()` block by `let children = boolean.children.iter().filter_map(|child| find_drawing_layer(self.document, &child.to_string_owner())).collect::<Vec<_>>();` (drop the `let mut children`).
9. `📌️panels/🗂️layers/🦀️.rs`, `DrawingLayerNode::Boolean` arm: start the filter with `find_drawing_layer(doc, child).is_some() &&`.
10. Fixture `🎬️scene/📋️prepare/⚠️invalid/🔣️.json`: remove the row `missing operand`; add it to the valid prepare rows with the Boolean's `children` reduced to the existing ids.

Still open after these: copying a Boolean that already holds a dangling reference (only possible after concurrent edits) is refused by the clipboard with a message.

## Region jobs refuse only when their own sources change (prepared against contract 2, not applied)

`E` = drawing `✏️editor`, `J` = `E/🎮️commands/🎛️edit-selection/🧵️region-job`. Nothing compiled or run. `🛂️sources` is also used by the paths-and-tools session.

### Open points first

- Rust is not compiled. In the tree since this round (new files, nothing runs them yet): the fixtures, both TypeScript twins and their tests under `J/🛂️sources` and `J/🔀️settle`.
- Joint run: `repo test-file J/🛂️sources/🧪️tests/🔬️unit/🟦️.ts` (26 rows, "source comparison: …") and `repo test-file J/🔀️settle/🧪️tests/🔬️unit/🟦️.ts` (2 rows, "settle: …"). Rust names once applied: `source_comparison_matches_the_shared_cases`, `settling_matches_the_shared_rounds`.
- The id index needs no contract change: it is a cache per drawing, verified against the drawing at every hit, so a reused address costs a walk and never a wrong answer. A state slot per publication in the contract would be cleaner.
- `publish` is not run again in the hook (it needs the command, operation identity and fitted results). `settle` answers with `Keep` and `New` steps built from the original mutations. `prepared` stays `None`.

### Numbers (estimated from the code, not measured)

| Case | Before | Now |
| --- | --- | --- |
| hook, flatten 1,024 operands in a list of 4,096 | about 4.7 million id comparisons | about 45,000 (two index lookups per delete), plus about 10 per operand of other Booleans; no search for new ids |
| hook, outline, offset, simplify, eraser (at most 64 layers) | under 200,000 | under 3,000 |
| comparison, 4,096 sources among 10,000 layers | about 1,400 turns | 2 turns: one builds both indexes (20,000 items), then one unit per source plus its segments |

The hook stays under 65,536 comparisons unless other Booleans in the drawing hold more than about 2,000 operands while 1,024 are flattened, or the index of a drawing was evicted between comparing and the hook (four are kept; rebuilding 10,000 ids is about 280,000). A source that is really gone costs one walk of the current drawing (charged to `items`).

### Which verbs can take several turns

| Verb | Evidence | Depends |
| --- | --- | --- |
| `combineBoolean` | computed in one turn: `E/🧾️bounded-commands/🦀️.rs:151` (`bounded_first_step`), `:213` (extent 1), `:217` `step` dispatches at `:304` and completes at `:308`. Publication still takes later turns, so an edit can come in between. | `Sources` |
| `editSelection` measuring text, `fitArtboardToDrawing`, `setArtboardSize` without artboard | several turns: `J/🦀️.rs:452-476` returns `Progress` while glyph jobs run (`:463`, `:468`); `measured_texts` `:312` names the cases | `Sources` when glyph jobs ran |
| the same verbs without text to measure | one call: `J/🦀️.rs:452` to `finish_selection` `:472` | `Strict` (a restart costs one turn) |

### What each job reads

Every source also counts with: existence, parent, effective transform, effective lock and visibility.

| Verb | Sources | Geometry | Style read |
| --- | --- | --- | --- |
| `outlineStroke`, path or shape | the selected layers | segments or shape body | whole stroke, whether there is a fill, fill rule |
| `outlineStroke`, text to outlines | the text and its baseline layer | content, position, size, font, typography, baseline segments | stroke, fill presence |
| `offsetPath` | the selected layers | segments or shape body | fill rule |
| `flattenBoolean` | the Boolean and every operand, through groups | operation, operand list and order, operand geometry, group members | operand fill rules |
| `erasePaths` | the layers found under the trail at start | segments or shape body | fill presence, fill rule |
| `simplifyPaths` | the gathered paths | segments | none |
| `combineBoolean` | the combined layers | geometry | whole stroke, fill presence, fill rule |
| measuring `editSelection`, fit, size | selected layers, or every top-level layer when the whole drawing is read | geometry and text fields | none |
| `previewPathOperation` | none | | answers `Nothing` |

Never a refusal: name, order among siblings and group members, another parent with the same effective transform, lock and visibility, opacity, blend, compositing, fill colour, a hidden or locked state that was already there, other layers. `settle` carries the current values over. A missing operand is never a source (operand rule).

### New files

Fixtures and TypeScript are in the tree: `J/🛂️sources/{🧫️fixtures/🔣️.json,🟦️.ts,🧪️tests/🔬️unit/🟦️.ts}`.

`J/🛂️sources/🦀️.rs`
```rust
//! 🛂️ Whether the current drawing still holds what a region job read from the drawing it started with, compared by
//! reference in bounded turns.
use semio_plugin::PublicationCompare;
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use std::collections::BTreeSet;

/// 🔎️ The style fields a verb reads; geometry, parent, transform, lock and visibility always count.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reads {
    pub stroke: bool,
    pub fill: bool,
    pub rule: bool,
}

impl Reads {
    pub const ALL: Self = Self { stroke: true, fill: true, rule: true };

    /// 📋️ The table of what each verb reads.
    pub fn of(verb: &str) -> Self {
        match verb {
            "outlineStroke" | "combineBoolean" => Self::ALL,
            "offsetPath" | "flattenBoolean" => Self { rule: true, ..Default::default() },
            "erasePaths" => Self { fill: true, rule: true, ..Default::default() },
            _ => Self::default(),
        }
    }
}

/// 🚫️ Why a changed source refuses, which picks the notice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    Changed,
    Gone,
    Locked,
}

#[path = "🗂️index/🦀️.rs"]
pub mod index;
use index::{locate, Chain};

fn shown(chain: &Chain<'_>) -> (bool, bool) {
    (chain.iter().all(|layer| layer_base(layer).visible), chain.iter().any(|layer| layer_base(layer).locked))
}

fn placed(chain: &Chain<'_>) -> [f64; 6] {
    chain.iter().fold([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |matrix, layer| multiply(matrix, drawing_transform_to_matrix(&layer_base(layer).transform)))
}

enum Stop {
    Differs,
    Paused,
}

struct Walk {
    from: u64,
    seen: u64,
    items: usize,
    reads: Reads,
}

impl Walk {
    fn unit(&mut self, same: impl FnOnce() -> bool) -> Result<(), Stop> {
        let at = self.seen;
        self.seen += 1;
        if at < self.from { return Ok(()); }
        if self.items == 0 { self.from = at; return Err(Stop::Paused); }
        self.items -= 1;
        if same() { Ok(()) } else { Err(Stop::Differs) }
    }

    fn run(&mut self, length: usize, same: impl Fn(usize) -> bool) -> Result<(), Stop> {
        let skipped = self.from.saturating_sub(self.seen).min(length as u64);
        self.seen += skipped;
        for index in skipped as usize..length { self.unit(|| same(index))?; }
        Ok(())
    }

    fn header(&self, a: &DrawingLayerNode, b: &DrawingLayerNode, root: bool) -> bool {
        let (left, right) = (layer_base(a), layer_base(b));
        let placement = root || left.transform == right.transform && left.visible == right.visible && left.locked == right.locked;
        let style = (!self.reads.stroke || left.attributes.stroke == right.attributes.stroke)
            && (!self.reads.fill || left.attributes.fill.is_some() == right.attributes.fill.is_some())
            && (!self.reads.rule || left.attributes.fill_rule == right.attributes.fill_rule);
        let body = match (a, b) {
            (DrawingLayerNode::Path(a), DrawingLayerNode::Path(b)) => a.segments.len() == b.segments.len(),
            (DrawingLayerNode::Shape(a), DrawingLayerNode::Shape(b)) => a.shape_kind == b.shape_kind && a.rect == b.rect && a.ellipse == b.ellipse && a.circle == b.circle && a.line == b.line && a.polygon.as_ref().map(|p| p.points.len()) == b.polygon.as_ref().map(|p| p.points.len()),
            (DrawingLayerNode::Text(a), DrawingLayerNode::Text(b)) => a.x == b.x && a.y == b.y && a.size == b.size && a.content.text_bytes() == b.content.text_bytes() && a.content.text_chunk_count() == b.content.text_chunk_count() && a.font_family == b.font_family && a.typography == b.typography && a.path == b.path,
            (DrawingLayerNode::Image(a), DrawingLayerNode::Image(b)) => a.image_key == b.image_key && a.width == b.width && a.height == b.height && a.crop == b.crop,
            (DrawingLayerNode::Boolean(a), DrawingLayerNode::Boolean(b)) => a.operation == b.operation && a.children == b.children,
            (DrawingLayerNode::Group(a), DrawingLayerNode::Group(b)) => a.isolation == b.isolation && a.children.len() == b.children.len(),
            (DrawingLayerNode::Trace(a), DrawingLayerNode::Trace(b)) => a.source_key == b.source_key && a.params == b.params,
            _ => false,
        };
        left.id == right.id && placement && style && body
    }

    fn node(&mut self, a: &DrawingLayerNode, b: &DrawingLayerNode, root: bool) -> Result<(), Stop> {
        let same = self.header(a, b, root);
        self.unit(|| same)?;
        match (a, b) {
            (DrawingLayerNode::Path(a), DrawingLayerNode::Path(b)) => self.run(a.segments.len(), |at| a.segments.get(at) == b.segments.get(at)),
            (DrawingLayerNode::Shape(a), DrawingLayerNode::Shape(b)) => match (&a.polygon, &b.polygon) {
                (Some(a), Some(b)) => self.run(a.points.len(), |at| a.points.get(at) == b.points.get(at)),
                _ => Ok(()),
            },
            (DrawingLayerNode::Text(a), DrawingLayerNode::Text(b)) => self.run(a.content.text_chunk_count(), |at| a.content.text_chunk(at) == b.content.text_chunk(at)),
            (DrawingLayerNode::Group(a), DrawingLayerNode::Group(b)) => {
                for (at, a) in a.children.iter().enumerate() {
                    let id = &layer_base(a).id;
                    let Some(b) = b.children.get(at).filter(|b| layer_base(b).id == *id).or_else(|| b.children.iter().find(|b| layer_base(b).id == *id)) else { return Err(Stop::Differs) };
                    self.node(a, b, false)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// ⚖️ Whether one source differs; `None` when the items of this turn are used up.
pub fn source_changed(base: &DrawingSnapshot, current: &DrawingSnapshot, id: &str, reads: Reads, cursor: &mut PublicationCompare) -> Option<bool> {
    if cursor.items == 0 { return None; }
    let mut items = cursor.items;
    if !index::advance(base, &mut items) || !index::advance(current, &mut items) {
        cursor.items = 0;
        return None;
    }
    let (before, after) = (locate(base, id, &mut items), locate(current, id, &mut items));
    let (Some(before), Some(after)) = (before, after) else {
        cursor.items = items;
        return Some(true);
    };
    if shown(&before) != shown(&after) || placed(&before) != placed(&after) { return Some(true); }
    let mut walk = Walk { from: cursor.position, seen: 0, items: items.saturating_sub(1).max(1), reads };
    let result = walk.node(before.last()?, after.last()?, true);
    cursor.items = walk.items;
    match result {
        Ok(()) => Some(false),
        Err(Stop::Differs) => Some(true),
        Err(Stop::Paused) => {
            cursor.position = walk.from;
            None
        }
    }
}

/// 🏷️ The notice of a source `source_changed` reported.
pub fn refusal(base: &DrawingSnapshot, current: &DrawingSnapshot, id: &str) -> Refusal {
    match locate(current, id, &mut usize::MAX) {
        None => Refusal::Gone,
        Some(chain) if locate(base, id, &mut usize::MAX).is_some_and(|before| shown(&before) != shown(&chain)) => Refusal::Locked,
        Some(_) => Refusal::Changed,
    }
}

/// 🧷️ `ids` and everything their geometry comes from: operands, group members and text baselines that exist.
pub fn sources(base: &DrawingSnapshot, ids: &[String]) -> Vec<String> {
    let (mut queue, mut seen, mut out) = (ids.to_vec(), BTreeSet::new(), Vec::new());
    let mut at = 0;
    while at < queue.len() {
        let id = queue[at].clone();
        at += 1;
        if !seen.insert(id.clone()) { continue; }
        let Some(chain) = locate(base, &id, &mut usize::MAX) else { continue };
        match chain.last() {
            Some(DrawingLayerNode::Boolean(boolean)) => queue.extend(boolean.children.iter().map(|child| child.to_string_owner())),
            Some(DrawingLayerNode::Group(group)) => queue.extend(group.children.iter().map(|child| layer_base(child).id.to_string_owner())),
            Some(DrawingLayerNode::Text(text)) => queue.extend(text.path.iter().map(|path| path.layer_id.to_string_owner())),
            _ => {}
        }
        out.push(id);
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
```

`J/🛂️sources/🗂️index/🦀️.rs`
```rust
//! 🗂️ The ids of one drawing in a sorted map, built in bounded steps and kept for the calls of one publication. Every hit
//! is verified against the drawing and every miss of `locate` walks it, so a stale map never gives a wrong answer.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};
use std::cell::RefCell;
use std::collections::BTreeMap;

pub type Chain<'a> = Vec<&'a DrawingLayerNode>;

const KEPT: usize = 4;

#[derive(Default)]
struct Index {
    next: Vec<u32>,
    done: bool,
    paths: BTreeMap<String, Vec<u32>>,
}

thread_local! {
    static INDEXES: RefCell<Vec<(usize, Index)>> = const { RefCell::new(Vec::new()) };
}

fn node_at<'a>(document: &'a DrawingSnapshot, path: &[u32]) -> Option<Chain<'a>> {
    let mut chain: Chain<'a> = Vec::with_capacity(path.len());
    for &at in path {
        let layer = match chain.last() {
            None => document.layers.get(at as usize),
            Some(DrawingLayerNode::Group(group)) => group.children.get(at as usize),
            Some(_) => None,
        }?;
        chain.push(layer);
    }
    Some(chain)
}

impl Index {
    fn step(&mut self, document: &DrawingSnapshot) {
        if self.next.is_empty() { self.next.push(0); }
        let Some(layer) = node_at(document, &self.next).and_then(|chain| chain.last().copied()) else {
            self.done = true;
            return;
        };
        self.paths.insert(layer_base(layer).id.to_string_owner(), self.next.clone());
        if matches!(layer, DrawingLayerNode::Group(group) if !group.children.is_empty()) {
            self.next.push(0);
            return;
        }
        while let Some(last) = self.next.last_mut() {
            *last += 1;
            if node_at(document, &self.next).is_some() { return; }
            self.next.pop();
        }
        self.done = true;
    }
}

fn with<R>(document: &DrawingSnapshot, use_index: impl FnOnce(&mut Index) -> R) -> R {
    let key = std::ptr::from_ref(document) as usize;
    INDEXES.with_borrow_mut(|indexes| {
        let at = indexes.iter().position(|(held, _)| *held == key).unwrap_or_else(|| {
            if indexes.len() == KEPT { indexes.remove(0); }
            indexes.push((key, Index::default()));
            indexes.len() - 1
        });
        use_index(&mut indexes[at].1)
    })
}

/// ▶️ Indexes up to `items` more layers; `true` once the whole drawing is indexed.
pub fn advance(document: &DrawingSnapshot, items: &mut usize) -> bool {
    with(document, |index| {
        while !index.done && *items > 0 {
            index.step(document);
            *items -= 1;
        }
        index.done
    })
}

/// 📍️ The layer the index names for `id`, if the drawing still holds it there.
pub fn hit<'a>(document: &'a DrawingSnapshot, id: &str) -> Option<Chain<'a>> {
    advance(document, &mut usize::MAX);
    let chain = with(document, |index| index.paths.get(id).and_then(|path| node_at(document, path)));
    chain.filter(|chain| chain.last().is_some_and(|layer| layer_base(layer).id.eq_str(id)))
}

fn search<'a>(layers: impl IntoIterator<Item = &'a DrawingLayerNode>, id: &str, chain: &mut Chain<'a>, items: &mut usize) -> bool {
    for layer in layers {
        *items = items.saturating_sub(1);
        chain.push(layer);
        if layer_base(layer).id.eq_str(id) { return true; }
        if let DrawingLayerNode::Group(group) = layer { if search(group.children.iter(), id, chain, items) { return true; } }
        chain.pop();
    }
    false
}

/// 🔎️ The chain down to `id`; a miss of the index is confirmed by walking the drawing, and a wrong map is dropped.
pub fn locate<'a>(document: &'a DrawingSnapshot, id: &str, items: &mut usize) -> Option<Chain<'a>> {
    if let Some(chain) = hit(document, id) { return Some(chain); }
    let mut chain = Vec::new();
    if !search(document.layers.iter(), id, &mut chain, items) { return None; }
    with(document, |index| *index = Index::default());
    Some(chain)
}
```

`J/🛂️sources/🧪️tests/🔬️unit/🦀️.rs`
```rust
//! 🧪️ Source comparison cases shared with the TypeScript twin.
use super::*;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{layer_base_mut, FillStyle, PathSegment};

fn layer(value: &serde_json::Value) -> DrawingLayerNode {
    let id = value["id"].as_str().unwrap();
    let identity = DrawingIdentity::admit(id.to_string().into()).unwrap();
    let mut node = match value["kind"].as_str().unwrap() {
        "text" => semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity, &("x".repeat(value["length"].as_u64().unwrap() as usize - 1) + value["last"].as_str().unwrap())),
        "boolean" => semio_s_artifact_draw_drawing_model::create_drawing_boolean_layer(identity, id, "union", value["operands"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect()),
        "group" => DrawingLayerNode::Group(semio_s_artifact_draw_drawing_model::DrawingGroupBody { base: layer_base(&semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity, id)).clone(), children: value["children"].as_array().unwrap().iter().map(layer).collect(), isolation: false }),
        _ => {
            let points = value["points"].as_u64().unwrap_or(2);
            let end = value["d"].as_f64().unwrap();
            let segments = (0..points).map(|at| if at == 0 { PathSegment::Move { to: [0.0, 0.0] } } else { PathSegment::Line { to: [if at + 1 == points { end } else { at as f64 }, 0.0] } }).collect::<Vec<_>>();
            semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity, id, segments.into())
        }
    };
    let base = layer_base_mut(&mut node);
    base.transform.x = value["x"].as_f64().unwrap_or(0.0);
    base.name = value["name"].as_str().unwrap_or(id).into();
    base.locked = value["locked"] == true;
    base.visible = value["visible"] != false;
    if value["kind"] == "path" {
        base.attributes.stroke = value["stroke"].as_f64().filter(|width| *width > 0.0).map(|width| serde_json::from_value(serde_json::json!({"color": [0, 0, 0, 1], "width": width, "cap": "butt", "join": "miter"})).unwrap());
        base.attributes.fill = (value["fill"] == true).then_some(FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
    }
    node
}

fn apply(layers: &mut Vec<serde_json::Value>, edit: &serde_json::Value) {
    if let Some(id) = edit["delete"].as_str() { layers.retain(|layer| layer["id"] != id); }
    if let Some(id) = edit["move"].as_str() {
        if let Some(at) = layers.iter().position(|layer| layer["id"] == id) {
            let moved = layers.remove(at);
            layers.insert(edit["to"].as_u64().unwrap() as usize, moved);
        }
    }
    for layer in layers {
        if edit["wrap"] == layer["id"] {
            *layer = serde_json::json!({"id": edit["in"], "kind": "group", "x": edit["x"], "children": [layer.clone()]});
            continue;
        }
        if edit["set"] == layer["id"] {
            for (key, value) in edit.as_object().unwrap() { if key != "set" { layer[key] = value.clone(); } }
        }
        if let Some(children) = layer.get_mut("children").and_then(|value| value.as_array_mut()) { apply(children, edit); }
    }
}

fn document(layers: &[serde_json::Value]) -> DrawingSnapshot {
    DrawingSnapshot { layers: layers.iter().map(layer).collect::<Vec<_>>().into(), ..Default::default() }
}

#[test]
fn source_comparison_matches_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut layers = fixture["layers"].as_array().unwrap().clone();
        let ids: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
        let has = |name: &str| case["reads"].as_array().unwrap().iter().any(|read| read == name);
        let reads = Reads { stroke: has("stroke"), fill: has("fill"), rule: has("rule") };
        let base = document(&layers);
        for edit in case["edits"].as_array().unwrap() { apply(&mut layers, edit); }
        let current = document(&layers);
        let items = case["items"].as_u64().unwrap_or(semio_plugin::PUBLICATION_COMPARE_ITEMS as u64) as usize;
        let (mut answer, mut turns, mut left) = (serde_json::json!(["settled"]), 1, items);
        'sources: for id in sources(&base, &ids) {
            let mut position = 0;
            loop {
                let mut cursor = PublicationCompare { position, items: left };
                let result = source_changed(&base, &current, &id, reads, &mut cursor);
                (position, left) = (cursor.position, cursor.items);
                match result {
                    Some(false) => break,
                    Some(true) => {
                        answer = serde_json::json!(["refused", id, format!("{:?}", refusal(&base, &current, &id)).to_lowercase()]);
                        break 'sources;
                    }
                    None => (left, turns) = (items, turns + 1),
                }
                assert!(turns < 1_000_000, "{}", case["name"]);
            }
        }
        assert_eq!(answer, case["answer"], "{}", case["name"]);
        assert!(turns >= case["minimumTurns"].as_u64().unwrap_or(1), "{}: {turns}", case["name"]);
    }
}
```

Fixtures and TypeScript are in the tree: `J/🔀️settle/{🧫️fixtures/🔣️.json,🟦️.ts,🧪️tests/🔬️unit/🟦️.ts}`.

`J/🔀️settle/🦀️.rs`
```rust
//! 🔀️ Answers with a region job's original mutations moved onto the current drawing, once its sources compared equal. A
//! pure function of the start drawing, the current one and those mutations, so it may run again after a later edit.
//! Ids are found through the sorted index, never by searching a list.
use crate::sources::index::{locate, Chain};
use semio_plugin::PublicationStep;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::collections::{BTreeMap, BTreeSet};

/// 📋️ One sibling list as the mutations edit it: the originals keep their places, removals and additions are kept sorted.
struct Siblings {
    originals: Vec<String>,
    removed: Vec<usize>,
    added: Vec<(usize, String)>,
}

impl Siblings {
    fn of(document: &DrawingSnapshot, parent: &str) -> Self {
        let layers = if parent.is_empty() { Some(&document.layers) } else {
            locate(document, parent, &mut usize::MAX).and_then(|chain| match chain.last() { Some(DrawingLayerNode::Group(group)) => Some(&group.children), _ => None })
        };
        Self { originals: layers.into_iter().flat_map(|layers| layers.iter()).map(|layer| layer_base(layer).id.to_string_owner()).collect(), removed: Vec::new(), added: Vec::new() }
    }

    fn len(&self) -> usize { self.originals.len() - self.removed.len() + self.added.len() }
    fn removed_before(&self, at: usize) -> usize { self.removed.partition_point(|&removed| removed < at) }
    fn rank_original(&self, at: usize) -> usize { at - self.removed_before(at) + self.added.partition_point(|(anchor, _)| *anchor <= at) }
    fn rank_added(&self, at: usize) -> usize { let anchor = self.added[at].0; at + anchor - self.removed_before(anchor) }
    fn added_at(&self, id: &str) -> Option<usize> { self.added.iter().position(|(_, added)| added == id) }

    fn at(&self, rank: usize) -> Option<&str> {
        if let Some(at) = (0..self.added.len()).find(|&at| self.rank_added(at) == rank) { return Some(&self.added[at].1); }
        let (mut low, mut high) = (0, self.originals.len());
        while low < high {
            let middle = (low + high) / 2;
            if self.rank_original(middle) < rank { low = middle + 1 } else { high = middle }
        }
        while self.removed.binary_search(&low).is_ok() { low += 1; }
        (low < self.originals.len() && self.rank_original(low) == rank).then(|| self.originals[low].as_str())
    }

    fn remove(&mut self, id: &str, original: Option<usize>) {
        if let Some(at) = self.added_at(id) { self.added.remove(at); }
        else if let Some(at) = original { if let Err(slot) = self.removed.binary_search(&at) { self.removed.insert(slot, at); } }
    }

    /// ➕️ Adds `id` behind `previous`, at the front without one, at `fallback` when `previous` is not in this list.
    fn insert_after(&mut self, previous: Option<(&str, Option<usize>)>, fallback: usize, id: String) -> usize {
        let place = match previous {
            None => Some((0, 0)),
            Some((previous, original)) => self.added_at(previous).map(|at| (self.added[at].0, at + 1))
                .or_else(|| original.map(|at| (at + 1, self.added.partition_point(|(anchor, _)| *anchor <= at)))),
        };
        let (anchor, slot) = place.unwrap_or_else(|| {
            let before = fallback.min(self.len()).checked_sub(1).and_then(|rank| self.at(rank).map(str::to_owned));
            match before {
                None => (0, 0),
                Some(before) => self.added_at(&before).map(|at| (self.added[at].0, at + 1)).unwrap_or_else(|| {
                    let at = self.originals.iter().position(|original| *original == before).unwrap_or(self.originals.len());
                    (at + 1, self.added.partition_point(|(anchor, _)| *anchor <= at))
                }),
            }
        });
        self.added.insert(slot, (anchor, id));
        self.rank_added(slot)
    }
}

fn parent_of(chain: &Chain<'_>) -> String {
    chain.len().checked_sub(2).map(|at| layer_base(chain[at]).id.to_string_owner()).unwrap_or_default()
}

fn position_in(document: &DrawingSnapshot, chain: &Chain<'_>) -> Option<usize> {
    let layer = *chain.last()?;
    let siblings = match chain.len().checked_sub(2).map(|at| chain[at]) {
        None => &document.layers,
        Some(DrawingLayerNode::Group(group)) => &group.children,
        Some(_) => return None,
    };
    siblings.iter().position(|sibling| std::ptr::eq(sibling, layer))
}

/// 🫱️ Every field the job only carried over takes its current value.
fn carry(created: &mut DrawingLayerNode, before: &DrawingLayerNode, now: &DrawingLayerNode) {
    let (before, now) = (layer_base(before), layer_base(now));
    let base = layer_base_mut(created);
    macro_rules! keep { ($($field:ident).+) => { if base.$($field).+ == before.$($field).+ { base.$($field).+ = now.$($field).+.clone(); } }; }
    keep!(name);
    keep!(opacity);
    keep!(blend_mode);
    keep!(transform);
    keep!(visible);
    keep!(locked);
    keep!(attributes.fill);
    keep!(attributes.stroke);
    keep!(attributes.compositing);
}

/// 📍️ The chain of a layer the drawing may hold; a new id of the job is in no drawing and is not searched.
fn known<'a>(document: &'a DrawingSnapshot, id: &str, fresh: bool) -> Option<Chain<'a>> {
    if fresh { None } else { locate(document, id, &mut usize::MAX) }
}

fn used_by_others(layers: &semio_framework_value_persistent::list::PagedList<DrawingLayerNode, {usize::MAX}>, deleted: &BTreeSet<String>, used: &mut BTreeSet<String>) {
    for layer in layers.iter() {
        match layer {
            DrawingLayerNode::Group(group) => used_by_others(&group.children, deleted, used),
            DrawingLayerNode::Boolean(boolean) if !deleted.contains(&layer_base(layer).id.to_string_owner()) => used.extend(boolean.children.iter().map(|child| child.to_string_owner()).filter(|child| deleted.contains(child))),
            _ => {}
        }
    }
}

/// ⚖️ `None` for a mutation kind a region job does not emit. A delete of a layer a Boolean took meanwhile is left out.
pub fn settle(base: &DrawingSnapshot, current: &DrawingSnapshot, mutations: &[DrawingMutation]) -> Option<Vec<PublicationStep<DrawingMutation>>> {
    let deleted: BTreeSet<String> = mutations.iter().filter_map(|mutation| match mutation { DrawingMutation::DeleteLayer(delete) => Some(delete.layer_id.to_string_owner()), _ => None }).collect();
    let recreated: BTreeSet<String> = mutations.iter().filter_map(|mutation| match mutation { DrawingMutation::CreateLayer(create) => Some(layer_base(&create.layer).id.to_string_owner()), _ => None }).collect();
    let fresh = |id: &str| recreated.contains(id) && !deleted.contains(id);
    let mut shared = BTreeSet::new();
    used_by_others(&current.layers, &deleted, &mut shared);
    let (mut old, mut new) = (BTreeMap::<String, Siblings>::new(), BTreeMap::<String, Siblings>::new());
    let mut steps = Vec::with_capacity(mutations.len());
    for (at, mutation) in mutations.iter().enumerate() {
        match mutation {
            DrawingMutation::DeleteLayer(delete) => {
                let id = delete.layer_id.to_string_owner();
                if shared.contains(&id) && !recreated.contains(&id) { continue; }
                for (document, lists) in [(base, &mut old), (current, &mut new)] {
                    if let Some(chain) = locate(document, &id, &mut usize::MAX) {
                        let parent = parent_of(&chain);
                        let position = position_in(document, &chain);
                        lists.entry(parent.clone()).or_insert_with(|| Siblings::of(document, &parent)).remove(&id, position);
                    }
                }
                steps.push(PublicationStep::Keep(at));
            }
            DrawingMutation::CreateLayer(create) => {
                let id = layer_base(&create.layer).id.to_string_owner();
                let from = create.parent_id.as_ref().map(|id| id.to_string_owner()).unwrap_or_default();
                let list = old.entry(from.clone()).or_insert_with(|| Siblings::of(base, &from));
                let index = create.index.unwrap_or(list.len()).min(list.len());
                let previous = index.checked_sub(1).and_then(|rank| list.at(rank).map(str::to_owned));
                let previous_base = previous.as_deref().and_then(|previous| known(base, previous, fresh(previous)));
                let original = previous_base.as_ref().and_then(|chain| position_in(base, chain));
                list.insert_after(previous.as_deref().map(|previous| (previous, original)), index, id.clone());
                let previous_now = previous.as_deref().and_then(|previous| known(current, previous, fresh(previous)));
                let to = previous_now.as_ref().map_or_else(|| from.clone(), |chain| parent_of(chain));
                let original = previous_now.as_ref().and_then(|chain| position_in(current, chain));
                let list = new.entry(to.clone()).or_insert_with(|| Siblings::of(current, &to));
                let placed = list.insert_after(previous.as_deref().map(|previous| (previous, original)), index, id.clone());
                let template = if deleted.contains(&id) { Some(id.clone()) } else if matches!(*create.layer, DrawingLayerNode::Boolean(_)) { None } else { previous };
                let mut moved = mutation.clone();
                if let DrawingMutation::CreateLayer(moved) = &mut moved {
                    if let Some(template) = &template {
                        if let (Some(before), Some(now)) = (known(base, template, fresh(template)), known(current, template, fresh(template))) { carry(&mut moved.layer, before[before.len() - 1], now[now.len() - 1]); }
                    }
                    (moved.parent_id, moved.index) = ((!to.is_empty()).then(|| to.as_str().into()), Some(placed));
                }
                steps.push(if moved == *mutation { PublicationStep::Keep(at) } else { PublicationStep::New(moved) });
            }
            _ => return None,
        }
    }
    Some(steps)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
```
`position_in` compares addresses, not ids. A created layer is found in the lists by `added_at`, never in the drawing.

`J/🔀️settle/🧪️tests/🔬️unit/🦀️.rs`
```rust
//! 🧪️ Settling again starts from the original mutations and gives the same result.
use super::*;
use crate::sources::{source_changed, Reads};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;

fn rect(id: &str) -> DrawingLayerNode {
    semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).unwrap(), id)
}

#[test]
fn settling_matches_the_shared_rounds() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
    let start: Vec<DrawingLayerNode> = fixture["layers"].as_array().unwrap().iter().map(|id| rect(id.as_str().unwrap())).collect();
    let base = DrawingSnapshot { layers: start.clone().into(), ..Default::default() };
    let original: Vec<DrawingMutation> = fixture["mutations"].as_array().unwrap().iter().map(|row| match row["delete"].as_str() {
        Some(id) => semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(id.into()),
        None => semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(None, Some(row["index"].as_u64().unwrap() as usize), rect(row["create"].as_str().unwrap())),
    }).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let mut layers = start.clone();
        for round in case["rounds"].as_array().unwrap() {
            if let Some(id) = round["insert"].as_str() { layers.insert(0, rect(id)); }
            if let Some(id) = round["change"].as_str() {
                for layer in &mut layers { if layer_base(layer).id.eq_str(id) { if let DrawingLayerNode::Shape(shape) = layer { shape.rect.as_mut().unwrap().width += 1.0; } } }
            }
            let current = DrawingSnapshot { layers: layers.clone().into(), ..Default::default() };
            let refused = fixture["sources"].as_array().unwrap().iter().any(|id| {
                let mut cursor = semio_plugin::PublicationCompare { position: 0, items: semio_plugin::PUBLICATION_COMPARE_ITEMS };
                source_changed(&base, &current, id.as_str().unwrap(), Reads::ALL, &mut cursor) == Some(true)
            });
            assert_eq!(refused, round["refused"] == true, "{}", case["name"]);
            if refused { continue; }
            let steps = settle(&base, &current, &original).expect("region mutations");
            let mut settled = current.clone();
            for step in &steps {
                let mutation = match step { semio_plugin::PublicationStep::Keep(at) => &original[*at], semio_plugin::PublicationStep::New(mutation) => mutation };
                semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut settled, mutation).unwrap();
            }
            let order: Vec<String> = settled.layers.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect();
            assert_eq!(serde_json::json!(order), round["order"], "{}", case["name"]);
        }
    }
}
```

### Edits, in the order they are applied

Everything in Rust here needs the framework batch (`PublicationDependency`, `Emit.depends`, `PublicationCompare`, `PublicationStep`, `PublicationResult`, the two hooks). The fixtures and both TypeScript twins with their tests can go in before it.

1. New: `J/🛂️sources/` and `J/🔀️settle/` with the files above.
2. `J/🦀️.rs`: add `#[path = "🛂️sources/🦀️.rs"] pub mod sources;` and `#[path = "🔀️settle/🦀️.rs"] pub mod settle;` beside `mod erase;`; add `sources: Vec<String>` to `Work` and `sources: Vec::new()` to `Work::new`.
3. Fill it where the jobs are gathered, each followed by
```rust
            if self.sources.len() > semio_plugin::PUBLICATION_SOURCES_MAXIMUM { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large").into()); }
```
   - eraser, after `for (id, step) in erasure.targets { … }`: `let targets = self.ids[self.ids.len() - workspace.jobs.iter().filter(|step| !matches!(step, Step::Glyphs(_))).count()..].to_vec(); self.sources = sources::sources(input.snapshot, &targets);` (the measured texts at the front of `ids` are read for the notice only);
   - simplify, after `(self.ids, workspace.jobs) = (ids, jobs);`: `self.sources = sources::sources(input.snapshot, &self.ids);`
   - general branch, after the `self.ids.len() > MAX_TARGETS` check: the same line.
4. Emissions:
   - the preview, cancel, superseded and empty-eraser returns: `Emit { depends: semio_plugin::PublicationDependency::Nothing, ..Default::default() }`;
   - simplify: `let mut emit = Emit::mutations(mutations);` eraser and the final region emission already hold `emit`; in all three, before the return: `emit.depends = semio_plugin::PublicationDependency::Sources(std::mem::take(&mut self.sources));`
5. Draw's `ArtifactEditor` impl, `publication_source_changed` (the frame is the colour session's), body:
```rust
        sources::source_changed(base, current, id, sources::Reads::of(verb), cursor)
```
6. Arm in draw's `rebase_publication`:
```rust
        "outlineStroke" | "offsetPath" | "flattenBoolean" | "erasePaths" | "simplifyPaths" => {
            if let Some(id) = emission.changed.first() {
                return PublicationRebase::Refused(Fault::from(match sources::refusal(base, current, id) {
                    sources::Refusal::Gone => "drawing.publication.source-gone",
                    sources::Refusal::Locked => "drawing.publication.source-locked",
                    sources::Refusal::Changed => "drawing.publication.source-changed",
                }));
            }
            match settle::settle(base, current, emission.mutations) {
                Some(mutations) => PublicationRebase::Settled(PublicationResult { mutations, effects: None, selection: None }),
                None => PublicationRebase::Unhandled,
            }
        }
```
7. The measuring verbs, `J/🦀️.rs`, before `self.complete = true;` after `finish_selection` (`:472`):
```rust
            if !workspace.jobs.is_empty() {
                let whole = matches!(input.command, DrawingCommand::FitArtboardToDrawing(_)) || input.snapshot.artboard.is_none();
                let ids = if whole { input.snapshot.layers.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect() } else { selected_ids(payload_ids(input.command).unwrap_or_default(), input) };
                let ids = sources::sources(input.snapshot, &ids);
                if ids.len() <= semio_plugin::PUBLICATION_SOURCES_MAXIMUM { emit.depends = semio_plugin::PublicationDependency::Sources(ids); }
            }
```
   (`let (mut emit, checkpoints)`; more than 4,096 sources stays `Strict`.) Arm in `rebase_publication`:
```rust
        "editSelection" | "fitArtboardToDrawing" | "setArtboardSize" => {
            if let Some(id) = emission.changed.first() {
                return PublicationRebase::Refused(Fault::from(match sources::refusal(base, current, id) {
                    sources::Refusal::Gone => "drawing.publication.source-gone",
                    sources::Refusal::Locked => "drawing.publication.source-locked",
                    sources::Refusal::Changed => "drawing.publication.source-changed",
                }));
            }
            if base.artboard != current.artboard { return PublicationRebase::Unhandled; }
            let top = |document: &DrawingSnapshot| document.layers.iter().map(|layer| layer_base(layer).id.to_string_owner()).collect::<Vec<_>>();
            let before = top(base);
            let whole = emission.sources.len() >= before.len() && emission.sources[..before.len()] == before[..];
            let now = top(current);
            if whole && now != before {
                let known: std::collections::BTreeSet<&String> = before.iter().collect();
                if now.iter().any(|id| !known.contains(id)) { return PublicationRebase::Unhandled; }
            }
            PublicationRebase::Settled(PublicationResult::unchanged(emission.mutations.len()))
        }
```
8. `combineBoolean`, `E/🧾️bounded-commands/🦀️.rs` after the `match input.command` (`:304`), and `"combineBoolean"` added to the pattern of the region arm in edit 6:
```rust
        if let DrawingCommand::CombineBoolean(payload) = input.command {
            let ids = if payload.ids.is_empty() { session.interaction.ids.clone() } else { payload.ids.clone() };
            emit.depends = semio_plugin::PublicationDependency::Sources(crate::region_job::sources::sources(input.snapshot, &ids));
        }
```
9. `📢️fault-notices`: add only these two (`drawing.publication.source-changed` is defined by the colour session):
   - `drawing.publication.source-gone`: "A layer this action was working on was deleted in the meantime, so nothing was applied." / "Eine Ebene, an der diese Aktion gearbeitet hat, wurde inzwischen gelöscht; es wurde nichts übernommen."
   - `drawing.publication.source-locked`: "A layer this action was working on was locked or hidden in the meantime, so nothing was applied." / "Eine Ebene, an der diese Aktion gearbeitet hat, wurde inzwischen gesperrt oder ausgeblendet; es wurde nichts übernommen."
