# Retained-path coverage: 2D editors

Read-only audit, 2026-12-23. Nothing compiled or run; every statement is from reading code. "Live" = worktree today; "stack" = `generation3d-next/apply-all.sh` list applied with `patch -F0` to a scratch copy. Line numbers are live-tree.

**65 operations, 34 with gaps.**

## Stack state

`apply-all.sh` does not apply to today's tree: 1 of 2 hunks of `00-result-notices` (`🧠️neural/⚙️engine/🦀️.rs`) and 1 of 6 of `140-sheet-booleans` (`⏱️operation-jobs/🦀️.rs`) reject. The script stops in its dry run at `00`, so no patch lands. All `generation2d-next` patches in the list applied on the scratch copy.

## Scope

- `🖍️draw/🗿️artifacts/🖍️drawing` is a separate 2D drawing app: generation2d depends on the stdio semio drawing model and the flow draw extension, not on it. **Out of the 2D procedural workflow**, not tabulated.
- The semio drawing editor shares only the drawing model with generation2d (export). Its retained and direct paths call the same `snapshot_edit_emit`; its gaps are missing edits, not retained refusals.
- generation2d: retained and direct share the handlers except `nodeGraphViewport`, generations (stepped work), flow-eval and export.

## Gaps, most likely met first

1. **Generations stop working above 30 widgets** (add, remove, rename, set values, select). Only the retained path refuses. `🧵️retained-commands/🦀️.rs:429`. The demo has 6 widgets, so tests do not see it. Stack: unchanged.
2. **Visible graph gestures are refused**: Duplicate, Rename, Ungroup, group, reconnect, wire-drop insert, insert inside a cluster, paste. The node graph offers them (`editable: true`); `✏️node-graph-edit/🦀️.rs:58` refuses. Stack: unchanged.
3. **Typed operator inputs are refused** (live). `setNodeParam` is fixed by stack patch 07 (number/text/boolean; Reset still refused), which cannot land while the stack rejects.
4. **Export**: live offers SVG only (stack adds PDF/PNG/DXF); waits without end without a proven preview; exports the base document even in generate mode.
5. **Large extension/text answers**: editor caps `flowEvalResolve`/`flowDrawTextResolve` at 8192 B, unlike the 2D viewer and the 3D editor. Preview would fail on a big answer; sizes not measured.
6. Palette `removeWidget`, `connectMediaPorts` (live) and `moveMediaNode`, `removeGeneration`, `renameGeneration` (live and stack) declare no arguments and fire with empty ids.
7. No copy/cut/paste; no drawing file import; `params:in` drops unmatched keys silently.
8. `setEvalOutputs` can never succeed (agent-only).
9. Semio drawing: 8 of 17 mutations (drag, rotate, scale, reorder, group, ungroup, flatten, unflatten) are unreachable from its editor.

## Not verified

Undo/redo replay through the store; batch publication of dependent leaves; byte sizes of real extension answers; export wait with no preview window (inferred from `ExportEvaluationProof::authorizes`, `🫀️foundation/🧵️retained-source/🧵️export-input/🦀️.rs`); per-turn copy grant against large mutations.

## Table

Paths are relative to the generation2d `✏️editor/` or the semio drawing subset `🖊️drawing/`.

| gap | operation | retained accepts | refuses / partial | file:line | missing |
|---|---|---|---|---|---|
|  | graph: connect | ≤256 rows, one batch | host refusal (incompatible/cycle) refuses whole batch; wire >8192 B | 🎮️commands/✏️node-graph-edit/🦀️.rs:58; 🧵️retained-commands/🦀️.rs:44 | — |
|  | graph: disconnect wire | yes, also unresolved document wire | unknown wire id | 🎮️commands/✏️node-graph-edit/🦀️.rs:40 | — |
|  | graph: insert port | yes | host refusal refuses batch | 🎮️commands/✏️node-graph-edit/🦀️.rs | — |
|  | graph: delete selection (nodes + wires) | yes, cascade ≤1025 inverse rows | wire >8192 B | 🧵️retained-commands/🦀️.rs:44; 🗑️delete-widget schema | — |
|  | graph: drag-move nodes | relative `move-nodes`, one tool transaction | unknown ids skipped silently | 🎮️commands/✏️node-graph-edit/🦀️.rs | — |
|  | graph: set slider | absolute leaf; scrub gesture kept | non-slider / same value: no-op | 🎮️commands/✏️node-graph-edit/🦀️.rs | — |
| **yes** | graph: set operator param (setNodeParam) | live: nothing. Stack (07): number, text, boolean | live: always refused. Stack: Reset (null) refused | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | live: whole operation; stack: param reset |
| **yes** | graph: duplicate (outline "Duplicate" button) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `duplicate` leaf builder |
| **yes** | graph: makeCluster (group) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `makeCluster` leaf builder |
| **yes** | graph: dissolveCluster (outline "Ungroup") | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `dissolveCluster` leaf builder |
| **yes** | graph: renameCluster (outline "Rename") | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `renameCluster` leaf builder |
| **yes** | graph: reconnect (drag a wire end) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `reconnect` leaf builder |
| **yes** | graph: insertWired (drop wire on empty canvas, pick operator) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `insertWired` leaf builder |
| **yes** | graph: insert (add inside cluster path bar) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `insert` leaf builder |
| **yes** | graph: paste (graph paste) | nothing | refused: "the graph has no operation" (live and stack) | 🎮️commands/✏️node-graph-edit/🦀️.rs:58 | `paste` leaf builder |
|  | addWidget | 5 declared kinds; catalogue drag passes neuronKind | palette has no neuronKind/format/action (neuron defaults to math.add) | ✏️editor/🦀️.rs:316 | — |
| **yes** | removeWidget | by id | live: palette declares no argument, sends "" and is refused. Stack (07): raw id text field | 🕹️play-app-editor/🦀️.rs:240 | live: args; stack: picker instead of raw id |
| **yes** | connectMediaPorts | by four ids | live: palette sends "" ids. Stack (07): four raw id fields | 🕹️play-app-editor/🦀️.rs:241 | live: args; stack: picker |
| **yes** | moveMediaNode | nodeId, x, y | no declared args: palette sends "" and is refused; widget without stored position refused | 🕹️play-app-editor/🦀️.rs:238; 🎮️commands/🚚️move-media-node/🦀️.rs:32,34 | command args; placing an unpositioned widget |
|  | reorganize | all widgets, constant extent (no size cap) | — | 🧵️retained-commands/🦀️.rs:67 | — |
| **yes** | addGeneration | graph of ≤30 widgets | graph of 31+ widgets: "retained command exceeds semantic work capacity" (extent = 2×(widgets+2) > 64); direct dispatch has no cap | 🧵️retained-commands/🦀️.rs:429 (:52); framework `🧵️retained-command-job/🦀️.rs:597` | extent independent of widget count (or stepped work) |
| **yes** | removeGeneration | graph of ≤30 widgets | graph of 31+ widgets: "retained command exceeds semantic work capacity" (extent = 2×(widgets+2) > 64); direct dispatch has no cap; no declared args, palette sends id "" | 🧵️retained-commands/🦀️.rs:429 (:52); framework `🧵️retained-command-job/🦀️.rs:597` | extent independent of widget count (or stepped work) |
| **yes** | renameGeneration | graph of ≤30 widgets | graph of 31+ widgets: "retained command exceeds semantic work capacity" (extent = 2×(widgets+2) > 64); direct dispatch has no cap; no declared args | 🧵️retained-commands/🦀️.rs:429 (:52); framework `🧵️retained-command-job/🦀️.rs:597` | extent independent of widget count (or stepped work) |
| **yes** | updateGenerationValues | graph of ≤30 widgets | graph of 31+ widgets: "retained command exceeds semantic work capacity" (extent = 2×(widgets+2) > 64); direct dispatch has no cap; value over 8192 B wire | 🧵️retained-commands/🦀️.rs:429 (:52); framework `🧵️retained-command-job/🦀️.rs:597` | extent independent of widget count (or stepped work) |
| **yes** | selectGeneration | graph of ≤30 widgets | graph of 31+ widgets: "retained command exceeds semantic work capacity" (extent = 2×(widgets+2) > 64); direct dispatch has no cap | 🧵️retained-commands/🦀️.rs:429 (:52); framework `🧵️retained-command-job/🦀️.rs:597` | extent independent of widget count (or stepped work) |
|  | nodeGraphViewport | window-config mutation (retained only special case) | needs window context | 🧵️retained-commands/🦀️.rs:81-93 | — |
|  | setShowMode | any string ≤128 B | longer refused; config actor >64 B refused | 📬️store-preparation/🦀️.rs:220,283 | — |
|  | generate | sets show mode | — | 🎮️commands/🧬️enter-generate/🦀️.rs | — |
|  | setActiveExample | "" or demo; load effect + config | unknown id ignored; only one example | 🎮️commands/🎨️set-active-example/🦀️.rs | — |
| **yes** | setEvalOutputs | nothing | retained falls through to direct handler, which always errs: `generation2d-set-eval-outputs-requires-retained-route` | 🧵️retained-commands/🦀️.rs:96; 🎮️commands/📤️set-eval-outputs/🦀️.rs:19 | a retained arm, or remove the verb |
|  | canvasPointerDown | accepted, empty emit (both paths) | — | 🎮️commands/ (canvasPointerDown) | no handler behaviour in editor (not a retained difference) |
|  | canvasPointerMove | accepted, empty emit (both paths) | >8192 B of samples refused | 🎮️commands/ (canvasPointerMove) | no handler behaviour in editor (not a retained difference) |
|  | canvasPointerUp | accepted, empty emit (both paths) | — | 🎮️commands/ (canvasPointerUp) | no handler behaviour in editor (not a retained difference) |
|  | canvasWheel | accepted, empty emit (both paths) | — | 🎮️commands/ (canvasWheel) | no handler behaviour in editor (not a retained difference) |
|  | preview: flowEvalTick | one hop per window kind, async over turns | unknown window kind | 🧵️retained-commands/🦀️.rs | — |
| **yes** | preview: flowEvalResolve (extension answer) | answer whose command is ≤8192 B | larger refused at factory admission; 2D viewer admits COMMAND_MAXIMUM_BYTES (8 MiB), 3D editor 64 KiB. Live: an operator fault also fails as generic "flow evaluation reported a fault"; stack shows it | 🧵️retained-commands/🦀️.rs:44 vs `👁️viewer/🌐️flow-eval/🏭️factory.rs:12` | own flow-eval wire cap (answer sizes not measured) |
| **yes** | preview: flowDrawTextResolve | text reply ≤8192 B | same shared cap; reply size not measured | 🧵️retained-commands/🦀️.rs:44 | own cap or paging |
|  | preview: flowDrawTextScan | window ids | — | 📝️text-preview/🔎️scan | — |
|  | setContributions | paged, 8 MiB wire | — | 🎁️contributions-route/🦀️.rs:27 | — |
| **yes** | exportDocument (file) | live: SVG only. Stack (01+09): SVG, PDF, PNG, DXF; several drawings, depth ≤32 | direct dispatch refuses by design. Waits with no end until a document preview proved this revision (none attached / headless). Always exports the committed document, not the selected generation | `🚪️io/📤️export/🗂️formats/🦀️.rs:34`; `📤️svg-file/📥️source/🦀️.rs:117`; `🔎️selector/🦀️.rs:8` | export requests its own evaluation; export of a generation |
| **yes** | import: params:in (reserved job) | `{sliderId: number}`; also intrinsic payload (direct: structured only) | other widgets, non-numbers, unknown keys dropped silently; min/max not enforced | `🎞️reserved-import/🦀️.rs:67-100`; `🕹️play-app-editor/🦀️.rs:475` | notice for skipped keys; no file import (SVG/DXF/drawing) exists on either path |
| **yes** | media ports drawing:out / artifact:out | direct `export_media` only | drawing:out evaluates with empty generation values | 🕹️play-app-editor/🦀️.rs:455 | generation values |
|  | undo (mod+z) | framework reserved; app supplies one inverse per leaf | none in app code (replay not exercised) | ✏️editor/🦀️.rs:349 | — |
|  | redo (mod+shift+z) | framework reserved | none in app code | ✏️editor/🦀️.rs:350 | — |
| **yes** | copy / cut / paste | — | editor implements no clipboard fragment methods | 🕹️play-app-editor/🦀️.rs (absent) | graph clipboard |
|  | semio drawing: create-layer | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🧭️edit-rules/🦀️.rs:19 | — |
|  | semio drawing: delete-layer | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🧭️edit-rules/🦀️.rs:20 | — |
|  | semio drawing: create-node (insert child) | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | non-group parent, index past end | 🌳️node-edits/🦀️.rs:76 | — |
|  | semio drawing: delete-node | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | layer root refused | 🌳️node-edits/🦀️.rs:96 | — |
| **yes** | semio drawing: move-node (`at`) | text and image only | path/group nodes have no move | 🌳️node-edits/🦀️.rs:109 | move for paths/groups (catalogue) |
|  | semio drawing: replace-path (`segments`) | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🌳️node-edits/🦀️.rs:109 | — |
|  | semio drawing: replace-fill | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🧭️edit-rules/🦀️.rs:15 | — |
|  | semio drawing: change-stroke-color | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🧭️edit-rules/🦀️.rs:16 | — |
|  | semio drawing: change-stroke-width | one mutation per snapshot edit, ≤16 MiB wire, ≤1 MiB per operation | — | 🧭️edit-rules/🦀️.rs:17 | — |
| **yes** | semio drawing: drag-nodes | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: rotate-node | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: scale-node | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: reorder-nodes | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: group-nodes | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: ungroup-node | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: flatten-node | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: unflatten-node | no editor edit raises it | refused as unsupported path on both paths (not retained-specific) | 🧭️edit-rules/🦀️.rs:12-21; 🌳️node-edits/🦀️.rs:117 | editor rule or command |
| **yes** | semio drawing: moveValue / renameKey, other fields (layer name/visible, text value, opacity, add style) | — | refused: no kind expresses it (both paths) | 🧭️edit-rules/🦀️.rs:12-21 | mutation kinds |
|  | semio drawing: replaceSource (import text) | whole document load, ≤16 MiB, no history row | parse errors | 📇️registry/🧬️contract/✏️editing/🧰️editor-traits-and-retained-copies | — |
|  | semio drawing: setActiveExample | "sketch" only, ≤8192 B | "", "demo", unknown refused (both paths) | ✏️editor/🦀️.rs:85,108 | — |
