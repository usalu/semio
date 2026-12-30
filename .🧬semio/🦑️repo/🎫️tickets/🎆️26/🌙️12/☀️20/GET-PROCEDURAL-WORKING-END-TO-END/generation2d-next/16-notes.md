# 📋️ 16: generation2d command arguments and graph clipboard (patch only)

`16-commands-and-clipboard.patch`, `patch -p1 -F0`, after the whole `apply-all.sh` list. `apply-all.sh` not edited: append `2d:16-commands-and-clipboard` at the end of its list.

## State checked (2026-12-23)
- `apply-all.sh --check` rejects today at patch 1 (`00`, one hunk of `🧠️neural/⚙️engine`); `170` rejects one hunk of the same file. 16 was checked by applying the list with those two hunks skipped, then 16: clean. None of 16's files is in either rejected hunk.
- **Nothing compiled or run.** Edited Rust parses with rustfmt.

## Already there
- Stack: 07 declares `removeWidget`, `connectMediaPorts`; 13b gives the graph rows `duplicate`/`paste`.
- Framework: `copy`/`cut`/`paste` with mod+c/x/v exist for every app; generation2d declared no clipboard media type, so they did nothing.

## Arguments
- Declared now: `moveMediaNode`, `addWidget` (all payload fields), `removeGeneration`, `renameGeneration`, `updateGenerationValues`, `selectGeneration`, `setShowMode`, `setActiveExample`, `setEvalOutputs`. Omitted optional texts sent as `""` count as absent.
- Law: `✏️editor/🧪️tests/🧫️command-arguments/🔣️.json` + Rust law (every command row is declared or exempt as input/chrome/runtime; each argument reaches the command) + `ajv` oracle.

## Clipboard
- `✏️node-graph-edit/📋️clipboard`: copy = selected nodes and the wires between them (also inside a cluster); cut = one edit; paste = one edit onto the top level, adjustments as en+de `Notice`s. Fixture `🧫️clipboard` + Rust law (edit, undo) + `graphlib` oracle; a law for paging, steps and drop.
- `nodeGraphEdit` has its own factory under `COMMAND_MAXIMUM_BYTES` (lifts the 8 192 B limit of 13). A single top-level paste places 64 nodes per step with progress preview and cancel.
- `paste` (mod+v) places texts up to 8 192 B itself; 8 193 B to 160 KiB it hands to that route in 4 000 B pages (`pastePages`); longer texts in one step.

## Open
1. The framework drives `copy`/`cut`/`paste` inside one guest call (`clipboard-instack`), hence the hand-over. Above 160 KiB a paste has no progress or cancel; copy and cut never have. Fix belongs in the framework (clipboard jobs across turns).
2. Not checked at runtime: the follow-up `DispatchAction` of the hand-over (window/focus gate, public action bounds), and whether the shell's `paste` action itself accepts a fragment string above 4 096 B (`PUBLIC_INVOCATION_STRING_BYTES`). An agent-lane paste above 8 192 B is refused (follow-up dispatch).
3. Only reading the paste into steps is chunked; parsing the text and diffing the result are one step each.
4. Paste always lands on the top level: the paste hook gets no selection.
5. `updateGenerationValues.value` is an `any` argument; a text-field form sends a string, numbers need a typed sender.
6. `setEvalOutputs` still always refuses; the verb should be removed or given a route.
7. Not tested: copy/cut inside a cluster; the editor hooks end to end.
8. Regenerate the generation2d descriptors (manifest args changed, one more tool factory).

## Shared with 3D
None of the files 16 touches. 3D still has no graph clipboard and was not checked for missing arguments.

## To run after applying
`repo` tests: generation2d editor unit/routes (command-surface laws), node-graph-edit laws; `bun test` of `🔬️command-arguments-oracle` and `✏️node-graph-edit/🧪️tests/🔬️oracle`.

## Review (2026-12-23, by reading; nothing compiled or run)
The stack list followed by the revised 16 applies to copies of the live files with no rejected hunk.

Fixed in the patch:
- Copy and cut inside a cluster did nothing, and a wire id picked there could name a top-level wire: the canvas sends targets as `cluster::inner` (`CLUSTER_LEVEL_SEPARATOR`), which was not parsed. `selection_of` now takes the level from the target; fixture case `targets-of-a-level-that-is-gone-touch-nothing-outside-it`.
- Removed an unused `ColdRetire` import in `📋️clipboard` (`FlowHostSnapshot::retire_cold` is inherent).
- Restored the `Copies`/`Clusters` region markers and the `adopt` docstring in `🧩️authoring`.

Traced:
- Open 2, large strings: `paste` accepts them. `FrameworkPasteJobFactory` admits `CLIPBOARD_PASTE_MAX_WIRE_BYTES`, and `validate_public_action_envelope`/`validate_public_command_envelope` (the 4 096 B string cap) have no production caller in the Rust sources. The shell applies a `dispatchAction` effect through `applyDispatchActionEffect`, gated on the current effect owner and document load.
- Undo: `cut` disconnects wires before it deletes widgets, so every inverse restores its own row and index.
- Paste inside a cluster still lands on the top level: the open path is view state of the canvas (`setClusterView`, which generation2d does not declare) and `paste_emit` gets no selection; `paste_placement` can only return anchor and position. Needs a framework hook or the declared cluster view.

Still open:
- generation2d's `interaction_topology` lists inner operators by bare id, not `cluster::inner`. Whether the framework keeps a prefixed target in the selection was not traced; if it prunes them, copy/cut inside a cluster answers "nothing selected".
