# Layer panel (2026-12-22)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. **No Rust was compiled or run.**

## Confirmed in source before the change

- Tree rows were only flagged draggable: no drag payload and no drop binding.
- No group or ungroup command, and no merge of a selection.
- The tree has no keyboard multi-selection (it ignores modified keys).
- Hosts emit only `before` and `after` for row drops, never `inside`.

## Changes

| Where (under `X`) | What |
| --- | --- |
| `✏️editor/📌️panels/🗿️artifact` | Rows listed top of stack first; drag payload on every row; drop dispatches `moveLayer`; drop row in empty groups |
| `✏️editor/📌️panels/🔍️inspection` | Group, ungroup, up, down, merge rows for the selection |
| `✏️editor/🗣️terminology` | EN and DE labels |
| `✏️editor/📌️panels` `Cargo.toml` | `pack-json` moved to dependencies |
| `✏️editor/🎮️commands/🗂️arrange-layers` (new) | Planner and 10 commands (group, ungroup, step, ends, select, extend); TypeScript twin, fixture, tests |
| `✏️editor/🎮️commands/🧲️merge-layers` (new) | Command, retained work in the new crate `…-raster-editor-merge`, TypeScript twin of admission, fixture, tests |
| `✏️editor/🎮️commands/🚚️move-layer` | `before` now means above (higher document index); `…:empty` row means inside; fixture swapped accordingly |
| `✏️editor/🖱️selection`, `🧰️scene-helpers` | Selected roots, merge admission, multi-select effect, empty-group row id |
| `commands-2`, `editor-commands`, `🔁️action-bridge`, `🔌️app-assembly`, `🧵️retained-commands`, `🖥️app` | Registration of 11 commands, keybindings, routes, proofs |
| `📢️fault-notices` | 4 new EN/DE notices; backdrop notice no longer says "two" |
| raster `Cargo.toml`, `Cargo.lock` (by hand), `📜️script.ts` | New crate registered |
| `shortcuts.json`, publication-authority fixture, wire laws (59 commands), panel unit tests | Updated |

Keys: `alt+up/down` select, `alt+shift+up/down` extend, `mod+shift+up/down` move (into and out of groups), `mod+alt+up/down` to ends, `mod+g`, `mod+shift+g`, `mod+e`.

## Proved by a test run

Bun, 4 files, 58 pass, 0 fail: fault-notice coverage, shortcut declarations, the arrangement vectors against the TypeScript planner with `d3-hierarchy`, and merge admission plus merged pixels against `sharp`. These prove the fixtures and the TypeScript twins, not the Rust.

## Only read, not run

All Rust: planner, merge work, panel, wiring and the Rust tests. The drag contract was read in the React host; the wgpu path was not re-checked here. Sizes by file sum: `editor-commands` about 258,000 of 262,144 bytes without the companion test file, app about 256,600.

## Not met or limited

- Dropping onto a group row puts the layer beside the group. Into a filled group: drop next to one of its children.
- Merge takes only adjacent siblings (or one group) that are visible, normal blend and unlocked. Anything else is refused.
- Merged pixels equal the composite view is tested only with alpha 0 or 255. Ancestor group transforms follow the same compositing path as merge-down and have no vector of their own.
- Ungroup drops the group's opacity, blend mode, mask and visibility, so appearance can change.
- Concurrency: a layer another user adds to a group while it is being ungrouped is deleted with the group. Fixing it needs a mutation that dissolves a group.
- Merge preview shows stage text only, no pixels. Its last step (asset release and mutations) is not ledger-funded.
- `MergeLayersWork` repeats much of `LayerBakeOwner`. Folding it in by letting that owner take a sibling range is better; its folder belonged to another agent.
- No end-to-end run in the app; no Rust test drives `MergeLayersWork` through a job or cancels it.

## Coordinator

Compile `semio-s-artifact-raster-raster-editor-session`, `-editor-commands-2`, `-editor-commands`, `-editor-merge`, `-editor-panels`, `-editor`. Test `-editor-commands-2` (arrange, move-layer), `-editor-merge`, `-editor-panels`, the wire and mounted laws, and the fault-notice laws.

## Round 2

Supersedes these lines of "Not met or limited": dropping onto a group row, alpha 0 or 255 only, ungroup appearance, ungroup concurrency, `MergeLayersWork` duplicating `LayerBakeOwner`.
`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.

### Ungroup never deletes a layer
- New mutation `ungroupLayer` (`X/🧬️schema/🧬️mutations/📤️ungroup-layer`): JSON schema, descriptor (binary tag 23), Rust, TypeScript twin, fixtures; added to the enum, GraphQL, proto, binary, text, grammars, oracle manifest, Python implementation and feature. Host retained apply in `X/../../../🔨️modules/🏠️host/🧰️owned/🧩️mutation-candidate/🫧️ungroup`.
- Replay results: a layer added before the ungroup is lifted out with the group transform folded in; a layer added after it lands at the root top (`create-layer` falls back there when its parent is gone, also after a concurrent group delete); a move into an already ungrouped group is refused and the layer stays; a moved group takes its children along, or the move is refused; the second of two ungroups is refused and has no inverse. Undo restores transforms and mask placements only where no peer changed them since.
- Related changes: tree apply lifts moved rows before removing subtrees; inverse/absorb strips moved descendants from reinserted subtrees; inverse lists are applied reversed in `undo_raster_mutation_json`, the raster mutate test and the Python oracle.
- A non-neutral group (opacity, blend mode, enabled mask, hidden, or blend modes and adjustments inside) raises an EN/DE notice naming each change and saying that undo restores the group.

### Merge pixels
- `RasterStackJob::anchor` (framework compositing layers) samples a range on the pixel grid of the whole view (`raster_view_origin`, media bridge). Merge and merge-down use it, so geometry matches for fractional placements too. Exception: exact texel boundaries with offsets that are not binary fractions may differ by floating-point rounding.
- `LayerBakeOwner::over_range` bakes any admitted sibling range. `MergeLayersWork` is now a wrapper of about 6 KB around `LayerBakeWork`.
- An exact match is impossible for semi-transparent results, because the merged layer is stored as 8-bit straight alpha and composited again. Nothing below the range: identical. Opaque backdrop: at most 1 per channel. Translucent backdrop: alpha at most 1, premultiplied colour at most 2 (measured 1.31 on the fixture); straight colour can differ by more where the resulting alpha is small (measured 10). Layers above the range with non-normal blend modes or contrast adjustments can amplify the difference; no bound is claimed there.
- Refusals (non-normal blend, hidden, adjustment, locked, not adjacent) still raise their existing notices.

### Drop into a group
- Group rows carry `TREE_ROW_NEST_MIME`; the React tree, its node-tree controller and both wgpu paths accept the middle half of such a row as `inside`; the top and bottom quarters stay `before` and `after`. `move-layer` appends at the top of the group.
- Keyboard: the inspector offers "Move into <name>" / "In <name> verschieben" for up to 16 groups. Raise and lower still enter neighbouring groups.

### Run
Bun: arrange, merge, ungroup, fault notices, shortcuts, tree row nesting: all pass (arrange + merge + ungroup 67, notices + shortcuts 9, nesting 7). Python ungroup oracle passed on the fixture (stubbed test module).

### Not run
No Rust and no TypeScript type check. No end-to-end drag in either renderer. No host test compares retained and cold ungroup. No Rust test drives `MergeLayersWork` through a job or cancels it (the fidelity test drives the owner).

### Coordinator: compile and test
`semio-ui-contract` (component crate), tree-drop crate (`semio-ui-wgpu-light`) and its drag-drop tests, wgpu engine and renderer interpreter, framework compositing layers, raster `mutations-layers`, `mutations` and its companion tests, `host-owned`, `io-media-bridge`, `io`, `editor-commands`, `editor-commands-2`, `editor-merge`, `editor-panels` with tests, `editor`, the editor companion tests (now with the merge fidelity tests, dev-dependency on `editor-merge`), `mutate-raster-1`. Type-check the React tree and node-tree. `Cargo.lock` was edited by hand. Size by file sum: `editor-commands` 259,416 and app 256,853 of 262,144; `editor-commands-2` 31 of 32 files.
