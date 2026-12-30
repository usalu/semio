# Flow frame drag membership can change between preview and commit

Read-only live-source audit; no candidate browser, production test, or build was run. Existing `saved-history-interaction-audit.md` already covers undo after restored history, and `graph-outline-keyboard-audit.md` covers the separate outline pager gap. This finding is a graph-interaction consistency issue, independent of replay/archive custody. It is source-established under the stated concurrent-update interleaving, not yet an observed running two-user browser failure.

## Reproduction as a precise interleaving

1. A graph contains frame F and node N with N’s centre inside F. Actor A presses the pointer on F’s drag handle; A’s preview captures F and N as the moving members.
2. Before A releases, actor B moves N outside F and A’s underlying document view receives B’s edit. A has not released its pointer.
3. A drags and releases F. The renderer’s cached preview membership still contains N. The released command contains only F’s ID and displacement; at command handling, the current content has N outside F, so `frame_members` excludes N. The committed frame moves without the node the drag began with. The inverse case (N moved inside after pointer-down) may commit a node absent from A’s original preview.

The key condition is that a newer child view reaches command handling between pointer-down and release. This is not a claim that the current site has already demonstrated two-user synchronization or that any particular network timing occurs. If such a view is prohibited or a gesture is automatically cancelled by a higher owner, that must be established by a running owner-level test before treating the repro as proven in the app. A single-client harness can deterministically stage the two snapshots around a drag and verify the protocol mismatch without a live collaboration service.

## Production chain and evidence

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🗒️annotations/🖱️layer/🟦️.tsx:134-150` computes and stores `annotationMembers(...)` on pointer-down, then emits `annotationMoveOperation(target, rounded dx, rounded dy, token)` at release. The cached set drives the preview at `:153-165`; it is not passed into the emitted row.
- `.../🗒️annotations/🟦️.ts:76-83,170-173` defines membership by centre/containment and encodes a frame move through `frameMoveOperation`, not the cached IDs. The source comment explicitly calls membership the geometry when dragging starts. `.../🪝️canvas/🟦️.tsx:30-38,69-71` wires the real scene and `nodeGraphActions.edit`.
- Flow’s `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs:73,351-359,555-572` reads the child from the command’s `ArtifactView` and builds move records by calling `frame_members` on that current content; the wire row carries `gesture_id`, frame ID, `dx`, `dy`, but no captured members or revision. `.../🧬️schema/🗒️annotations/🦀️.rs:64-84` derives membership from those current positions. There is no comparison here to a pointer-down membership.
- Existing renderer fixture `.../🗒️annotations/🧪️tests/🟦️.test.tsx:49,146,165` covers static membership and emitted frame rows; the Flow schema’s `.../🗒️annotations/🦀️.rs:112-117` checks static member cases. Neither referenced test establishes that a changed document between pointer-down and release preserves the same set. Existing `two-tab-release-scenario.md` describes an opt-in candidate diagnostic, not observed validation of this frame gesture.

## Owner and test plan

Use a neutral schema-first fixture with two content revisions, explicit node/frame coordinates and a remote change between down and release, plus the converse boundary crossing and deletion. Check the existing renderer captures the proposed set and compare it with the command owner’s selection under those revisions using an independently implemented geometry oracle. A passing change must define one coherent authority: either commit the captured, bounded set with a document/gesture revision and a well-defined treatment of concurrent deletion/movement, or explicitly detect changed membership and cancel/repreview before committing. Do not silently use two different sets, trust unauthenticated arbitrary IDs, or turn the operation into an unbounded copy. The renderer gesture owner and Flow command/tool transaction owner must change together, preserving one undoable gesture and normal multi-user rebasing/validation. Add a real browser two-context test with a held pointer, observable second-actor update and final positions once candidate synchronization is available, plus undo/redo of the accepted frame move and independent actor changes.

## Executable neutral preparation

`frame-drag.schema.json` and `frame-drag.cases.json` describe seven paired down/release states: same membership, node crosses in/out, movement within the frame, node deletion, frame deletion, and inclusive boundary. The fixture’s `commit`/`refuse` result is a **proposed** membership-drift policy, not production behavior. It assumes a nonempty captured frame and equality of member identities; it does not settle concurrent edits to the same member, revision authority, or input bounds.

`frame-drag-check.ts` validates the fixture with third-party Ajv and calls the **live renderer** `nodeBoxes`, `annotationMembers`, and `annotationMoveOperation`. It confirms both membership snapshots and the actual move row, which contains no member set. A separate `frame-drag-oracle.py` implements the geometry independently and checks the same expected sets and proposed policy. Both checks passed all seven cases. They execute no UI, Rust handler, persistence, or browser. Reproduce from workspace root with the installed repo binary:

```text
repo tools exec --light bun -- <ticket-site>/frame-drag-check.ts
repo tools exec --light python -- <ticket-site>/frame-drag-oracle.py
```

The current Flow command returns `Result<Emit<FlowMutation, NoConfigMutation>, Fault>` and already uses `Fault` for command refusal (`.../🎮️commands/✏️node-graph-edit/🦀️.rs:439-468,551-587`), but this trace establishes no existing dedicated membership-drift refusal type or revision check. The drag owner’s `.../🎭️modes/✏️edit/🛠️tools/✋️drag/🦀️.rs:32-45` packages a release as one composite child group when command authority is present; its comment establishes intended transaction grouping, not a passing multi-actor undo/redo proof. An implementation should first define authenticated bounded membership/revision authority and a typed refusal/repreview path across renderer and guest, then verify the exact accepted single undo group through real owner and browser tests. No production protocol or refusal was introduced here.
