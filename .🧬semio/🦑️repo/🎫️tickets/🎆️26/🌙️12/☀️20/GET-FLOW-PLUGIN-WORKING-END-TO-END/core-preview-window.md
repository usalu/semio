# Flow edit-mode preview window

## Shared implementation
New crate `semio-os-flow-preview` (`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖼️preview`): items, drawing projection, meshes, mesh table,
tessellation receive/request/retention, selection rule, scene payloads, language-neutral selection cases + TS oracle.
Procedural 2D/3D use it (moved, not copied). `PREVIEW_GEOMETRY_EXTENSION_ID` replaces the gen3d constant.

## Flow app
- Window `flow-preview` (Preview/Vorschau) in the default edit layout between graph and DSL. 2D for drawings only, 3D as soon as any geometry is shown
  (drawings become XY wires).
- Shows selected nodes, otherwise all with preview on. Toggle: context menu (en/de, existed) and key `P` (all NodeGraph apps, `setPreviewOff`).
- Selecting a shape selects its node (Canvas2dHost `pickSelect`, 3D domain `graph`), and the reverse.
- Tessellation: converged evaluation retains live meshes, issues `tessellate`, then claims handles (`extension.claims`); dropped handles are released by the
  next claim. Answers arrive on the new command `flowTessellateResolve` (retained factory `FlowTessellateJobFactory`, progress text en/de, cancellable close).
  The old picture stays until the new mesh is resident (mesh history).

## Follow-up
- Direct `flow-eval-tick` path removed; the command answers `flow-eval-tick-requires-original-job`. Its on-demand activation requests moved into `evaluate_result`.
- Preview reads the main window config (`linked_render_window`), so preview on/off applies in the same frame; the ephemeral `preview_off` memory is gone.
- Event-sourced main-window settings `preview_display` and `preview_quality`, command `setPreviewMesh`, empty-canvas context menu (en/de).

## Limits (read, not proven)
- wgpu renderer twin has no `pickSelect`.
- Cancelling an evaluation is owned by the evaluation-cancel work; tessellations already in flight still fold.

## Item 7: "preserves a typed extension fault"
The schema `ExtensionInvocationFaultV1` and the fixture lacked the field, and the test compared raw pack integers. The wire form of `Fault` always carries `retainedProgress` (Rust `Fault.retained_progress` is required, `encodeFaultPack` writes zero counters); the shared
fixture `🔣️extension-invocation.json` predated that field. Fixed schema, type, fixture, and the test now reads the fault through `decodeFaultFromWire`.

## Open / not mine
- `🌎️hub/🧩️compositions/🌊️flow/🧩️component/🔣️.json` (generated manifest) needs regeneration: new window kind, command `flowTessellateResolve`.
- Command retirement (1 pass) and editor source contract (exit 0, run with bun) suites pass with `flowTessellateResolve`; `every_command` now also lists
  `FlowEvalCancel` and follows the declaration order. Extension invocation suite: 32 pass under vitest.
- Canvas2dHost: `local-select` 8, `gesture-sample-lane` 15, `local-drag` 9, `paint-count` 3 pass (the last two with `TreeRenameInput` stubbed: the source
  `🌳️Tree/✏️rename/🟦️.tsx` imported by `🪢️views` is missing).
- Failing, not caused by the click change: `original-cap` and `scene-cache` call a `disposeOriginals` the session does not have; `image-custody` (1 pass, 2 fail)
  uses a fake canvas without `ownerDocument`, which `🌓️forced-colors` reads; `capture-cancel` expects `pointerleave` to cancel, which the uncommitted
  palm/touch work in `🖼️canvas/🎨️react-renderer` changed. A duplicated `let touched`/`let tap` pair there (syntax error) was removed.
- No Rust was compiled.

## Evaluation while a control is held (Rust not built)
- The overlay already existed for documents, but dropped the shares of owned children, which is all Flow edits. `provisional_values` now appends them as `ProvisionalChildLeaf`.
- The retained evaluation and resolve jobs accept them: `set-node-param` rows are laid over the composed child (`FlowComposedSourceWork::hold`, `apply_provisional_params`); the scene cache keeps the committed scene.
- `pending_effects` arms one tick per new overlay generation and does not sync the committed graph while values are held. One tick is one slice and captures the newest overlay.
- Release and Escape move the generation; the session's incremental cache decides what re-evaluates.
- Cases `🖼️preview/🧫️fixtures/🫳️hold`, oracle `🔮️hold-oracle` (5 pass).
- To verify in a running app: that a flow tick dispatched during a press leaves the press open, and that `pending_effects` is polled after each tick of the press.

## Held values between people and the provisional mark (Rust not built)
- Presence `heldRows` (mutation `set-held-rows`): published by `flowEvalTick` (lane now `Presence`; Flow gained the presence preparation factory) when the own held rows change, empty after release or Escape; a disconnected peer leaves the roster.
- Overlay order: peers (by id), then own. Release commits only the own document edit; nothing new is persisted.
- Framework: `peer_overlay_fingerprint` and `ArtifactPendingView::peer_overlay`, so a poll re-evaluates exactly when a peer's held rows change.
- Mark: `capabilitiesJson.evaluation.provisional` (held nodes and all they feed), `NodeGraph/✋️provisional`: dashed frame on a value, dashed rule under a title, dot otherwise; one polite status en/de.
- Cases: `🫳️hold` (`peers`, 5 pass), `✋️provisional` (2 pass). The wgpu renderer draws no mark.
