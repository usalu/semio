# Functions, recursion and errors in the program

Audit rows 2 and 3 of `goal-gap-audit.md`. Both gaps were confirmed in the code. No Rust was built or run here.

## Errors

- One engine rule: `ChannelSpec.accepts_errors`. A wire into such a channel delivers the source's failure as a value (`message`, `source`) instead of refusing the node. Both evaluation paths apply it. No operator has a special case. Variadic channels and inputs of functions do not accept errors. Cancellation is not a failure and is never delivered.
- Logic operators `try` (value, fallback), `isError`, `errorMessage`.
- Every engine refusal carries `$fault` (code and arguments). `FL/🖥️host/🧯️error-words` words it in English and German, with a generic sentence for an unknown code. Operator and extension texts stay as they are. Two hook lines in node-facts `host-glue`.
- Level view and outline rows inside a cluster still show the English message (they read the evaluation JSON, not the node facts).

## Functions

- Every cluster at any depth is a function; a `call` node names it by id. `derive_call_contracts` gives callers their ports, port names and title on every projection, so renames and port reorders need no edit of callers. A deleted function leaves ports and wires, and the caller shows `unknownFunction`.
- Insert: command `addWidget` kind `call`, `nodeGraphEdit` insert (also inside a cluster), canvas search, palette, context menu ("Call <name>", "Reuse as function").
- Choose or change: context menu, inspector section "Function" / "Funktion", `patchFlowWidgets` field `function`, `setNodeParam`. Wires to ports the new function lacks are removed.
- Go to definition: double-click, an outline button, a context menu row and an inspector row. The two rows send `setClusterView` with `{path, open: true}` to the main window; its scene names the path as `capabilitiesJson.openLevel`; the surface steps there and answers with its view, which clears the request.
- Recursion: the cycle refusal no longer covers calls. Wire cycles and a cluster pasted into itself are still refused. The depth limit is 256.
- Paste and duplicate point copied calls at copied functions. Undo and redo are the inverse leaves, with nothing special for calls.
- `compute_dirty_set`: when a function changed or was removed, every node that calls one is dirty. Without this, deleting an unwired function left the callers' old values.

## Performance agent's indexed functions

- `compute_dirty_set`: it does not depend on `accepts_errors`. Recursion cannot loop it (it walks the static tree). The function-change rule above was missing; added with a Rust test.
- `insert_conversions`: it walks the static tree and skips function nodes. All catching channels today accept any type, so no converter is put in front of one. A typed catching channel would report the converter `<node>~<port>` as the source of the failure.

## Tests

- TypeScript run: engine functions 51, logic 143, error words 6, document functions 6, cluster level 12 and 2, outline 6, call renames 4. All pass.
- Eight other `NodeGraph` test files do not load: `🧰️framework/🔨️modules/📡️replication/🟦️.ts` imports `🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts`, which is not there. This task did not touch replication.
- Rust written, not run: error words, call rename and paste, caller dirtying, logic and function fixtures.
- Not covered by a test: the context menu rows, the inspector section and the palette section.

## Where a compile error is most likely

`✏️editor/📞️calls`, `🙈️internal-actions-and-context-menu/📞️functions`, `🛍️catalogue/📞️functions`, `node-graph-edit` (new `library` argument), `catalogue::render` (new `widgets` argument, three callers updated), `derive_call_contracts*`.

## Review doubts 3 and 4 (both were real)

- 3, copies of nested functions: `calls::rename_functions` renames the functions defined inside a copied cluster (neuron ids, synapse ends, placement keys) and retargets every call in the copy that names a copied function. Calls of functions outside the copy keep their target. It replaces the text replacement `retarget_calls`. Used by `ContentEdit::paste` (duplicate, paste, templates) and `replica_unique`. A nested function that was held before an edit keeps its id, so dissolving a cluster does not break outside callers. "Make reusable" only inserts a call and copies nothing. `contains_itself` compares bodies with ids replaced by places.
- 4, mode change: `calls::reshape` derives the ports of a call (and writes them) or of a cluster and removes the wires of ports that are gone, in the same edit, so one undo restores them. Used by `set_function`, `patchFlowWidgets` (`mode`) and level `setNodeParam`.
- Open: removing a port inside a function (not a mode change) still leaves the callers' wires, shown as `name ?` ports on the canvas.
- Shared cases `E/📞️calls/🧪️tests` (pastes, modes, switches, new calls, derived contracts): TypeScript 15/15; surface requests 4 cases, cluster-level tests 10 and 2 pass. Rust tests written, not built or run.
- Most likely compile spots: `calls::rename_tree`, `flow.nodes` rekeying, `retained_typed_window_config_target` in `flow-play-app`, `📌️panels/🔍️inspection/📞️functions`.

