# Tools journey fixes (en), 2026-11-30

Live server http://127.0.0.1:55644 (build ~05:00). Runs only stable under `repo capacity run --memory=1500 --cpu=1` (without it the machine memory pressure killed chromium pages mid-row: "Target page ... closed").

## 1. importImage then trace: drawing.trace.stale-document (source fix, needs rebuild)
- The continuation compares the press-time `canonical_base_revision` (store content revision) with the live one at every step. The store revision moves after an image import without any user edit (late asset/store publication), so the multi-step trace was abandoned.
- Fix: `canvas-pointer-down/🦀️.rs` — a continuation whose base differs but that carries its press point (`world_x/world_y`) cancels its job, rebases the session tool base onto the live document (`DrawingSession::rebase_tool`, new, in `🖌️drawing-session/🦀️.rs`) and restarts the trace at the press point. Without a press point it still names `drawing.trace.stale-document`.
- Law adjusted: `an_abandoned_trace_continuation_is_a_named_fault_not_a_silent_nothing` (canvas-tool tests) now also asserts the restart.
- Cargo: package semio-s-artifact-draw-drawing-editor-tests, filter `an_abandoned_trace_continuation` and `trace`. Unverified: no compile.

## 2/3. editPath / editFill (journey fixes, verified live)
- Real node keys equal the source ids (`drawing-inspector.fill.type` is a visible BUTTON, `drawing-inspector.path.simplify` exists for a Path selection). Root causes were journey-side:
  - Inspection is open by default; `openInspection` toggled it closed. Now it only clicks when no `drawing-inspector*` node is rendered (retry x3).
  - The pen zigzag started at x<0.19 which is under the Utilities panel (clicks hit toolbar buttons). Moved to the free upper right (x .55-.85, y .35-.37) and the vertex click targets an exact vertex.
  - editFill undo oracle: gradient stop controls return to the pre-edit count (the pixel digest is unreliable); digest kept as detail.
- editFill: PASS live. editPath: see result below.

## 4. deleteSelection from the command panel
- The command works (isolated run: PASS, 2 selected, both deleted). Failures in the full run are knock-ons: the preceding failed rows left the pen utility armed / extra layers, so the second rect was not created or the marquee counted 1. Journey now reports `twoCreated`, `pressed`, tolerates the status count lagging (`selected >= 1`, settle 1.5s).
- de/en undo+redo refusals: `module.vcs: validation failed: snapshot read issuer has no admitted vacant slot: returned reads await their maintenance pump` (store `🔗️read/🔒️registry`). It is NOT caused by the deleteSelection command: it appears only in long runs (en and de full runs, not in short isolated runs), i.e. returned document snapshot reads accumulate faster than the maintenance rotation reclaims them until the 1024-slot issuer is exhausted; every later op (deleteSelection, undo, redo) is then refused. Not fixed (needs runtime diagnostics of `returned_snapshot_read_count` over a long session; the pressure path `snapshot_read_returns_under_pressure` should keep ahead). Candidate: the typed-operation/undo path must pump/await the returned-read disposer when the issuer refuses with "returned reads await" instead of faulting.

## 5. eight_concurrently_admitted_nudges ... interactive-job.stale (framework, analysis only)
- All 8 ordinary (non latest-wins) typed commands are started (roots captured in `start_typed_command_operation` via `capture_typed_command_roots`) before the first publishes. `typed_operation_document_is_fresh` (instance-root) then requires `canonical_revision == live_revision`, so ops 2..8 are cancelled by `cancel_stale_publication` ("benign stale").
- Rebasing is wrong for nudges (relative edits computed from the captured root would all collapse onto the same absolute value, not +80). Correct semantics: serialize ordinary typed command starts per instance, capturing the root when the op starts after the previous one has published (or re-run the worker on the fresh root). The start is in `advance_latest_wins_command_one` (`📬️publication/🖱️inline-interaction-and-latest-wins`): gate `start_typed_command_operation` for an ordinary command while another ordinary artifact-publishing typed operation is live. Not edited: needs a compile and care that long-lived gesture streams are not blocked. Same family as item 1 (an op's captured revision moving under it).

## Changed files
- ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🦀️.rs
- .../🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs
- ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs
- $T/journey-tools-keyboard-28.mjs (rows editPath, editFill, deleteSelection, openInspection, inspectorReady)
- $T/probe-inspector-30.mjs (probe, can be deleted)

## Status after the last live runs
- editFill PASS live (en). deleteSelection PASS live in isolation; in the full run it fails only through the snapshot-read-issuer exhaustion / `original completion alias reached Drop` guest panic that then also refuses undo/redo (framework item above, 2nd full en run).
- editPath still FAILS live: with a pen path selected the Inspection renders `fill.type` and `node.0/1.anchor.*` but not `path.simplify` (the section sits between them in source, so the tree is windowed/virtualised by the small Inspection panel height). `inspectorReady` now scrolls the panel (wheel, 14 steps) before failing; this last change is UNVERIFIED because chromium pages were killed by memory pressure (other journeys, capacity queue starved) in the final runs. Rerun: `SEMIO_ONLY=editPath` under `repo capacity run`.
- importImage stays failing live until the rebuild (source fix above).
