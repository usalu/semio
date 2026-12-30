# Early window: can the importing instance draw itself? (2026-12-23, read from source, nothing built)

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `I` = `P/🧵️instance`, `H` = `…/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime`.

## Result
1. **Drawing between fuel turns: possible in the plugin today, blocked in the browser host.**
2. **The partial document cannot reach edits, history or saving, if the preview is kept out of the store. But nothing refuses commands or saving during an import today.** That gate is missing.

Both gaps are small and have an existing mechanism to extend.

## 1. Drawing
- One kernel turn advances the import (`drive_natural_source_format`, `plugin_continue_typed_operations`) and then calls `render_dirty_surfaces`, same instance, same turn: `P/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`.
- `render` (`I/🪢️members/📥️staging/🖼️render-surface/🦀️.rs`) does not test for live operations. It hands their progress to the painter and takes its document from an overlay chain, so drawing a snapshot other than the committed one is an existing concept (tool runs, time travel).
- Measured support: the memory harness saw 10 to 240 turns with surface patches between the last page and publication.
- **Blocker, browser host.** `H/🚚️handle-turn-drive/natural-source-exchange.ts`: `cross("complete")` runs its whole loop inside `port.serialize`, which holds the actor's command lane until the import is published. Its `yieldTurn` does not run the calls waiting beside the holder (`drainIngressBoundaryRunsV1`, used by the settle, command and job drivers). Only the operation cancel verb asks to run beside a holder at all; view commands and UI refreshes queue. A window opened early would get no scroll, zoom, first refresh or in-window cancel until the decode ends. The lane belongs to the actor. **Correction:** the browser host gives every window its own actor (`${pluginId}#${instanceId}`, `H/🧩️module-loader/🟦️.ts:116`), so an import blocks its own window only, not other windows of the plugin as first written here.

## 2. Reachability
- Save, archive, history and export read `stores.store` only (`document_archive`, `document_archive_window`, `document_pack`, `document_text`). A snapshot that exists only as a render overlay cannot reach them.
- The import publishes through `begin_original_genesis_replacement` (`I/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs`), which refuses if generation or content revision changed ("lost its original document frontier").
- **Gap.** `document_loading_refusal` (`I/📄️docs/🦠️envelope/📥️staging/🧷️command-routes/🦀️.rs`) refuses every verb except view and interaction with `document.loading`. It is asked in the action, command and typed-command paths and in `input_refusal`. It counts archive loads only, not natural-file imports. Today an edit during an import would be accepted on the empty placeholder document and would make the import fail at publication. A save would write the empty document.
- **Trap.** The overlay chain `render_snapshot_or` is also read by `P/⏪️time-travel/🧵️instance/📖️ref-reads/🦀️.rs`. The preview must be applied at the render seams only (`render-surface`, `I/🖼️render/📥️staging/🪟️projections`), not inside that chain.

## Smallest framework change
| # | Change | Where | Size |
| --- | --- | --- | --- |
| 1 | The natural-source loop runs waiting calls at its step boundary | `H/🚚️handle-turn-drive` (`yieldTurn` of the ingress lane) | a few lines |
| 2 | View commands, UI refresh and cancel may run beside a natural-source holder | same, `runCommandIngress` and the refresh path | small |
| 3 | `document_loading_refusal` also counts a live import operation | `I/📄️docs` command routes, state from `ToolOperations` | a few lines |
| 4 | Save, archive and media export return the same refusal while an import runs | the instance's save entry points | small |

With 1 to 4 the window is safe and responsive. They are useful without a preview: 3 and 4 close a data-loss gap, 1 and 2 matter once a window is visible during the import. The feature itself then adds: a render-only preview snapshot offered by the decoder through the operation's completion cell (`take_preview`, default none), and the shell publishing the window before `commit`.

## Not verified
- That turns of another call inside the held natural-source call keep effects and acknowledgements apart (`results`, `call`, `settle` are per lane). Needs a TypeScript test before change 1 is trusted.
- Which PDF view verbs (scroll, zoom, page) clamp against the committed document, which is empty during an import. Commands decide over the committed document by design.
- Whether window view state survives the genesis replacement, so that scroll and zoom are kept.
- That `keepProgramDocument` (storage) can run after the window is already shown; today `commit` does both in order.
- Cost of building a growing snapshot per redraw. It depends on the shared pixels.
- `decl-surface` has 281 bytes of room after the small-fuel patch: one call in the job, everything else elsewhere.

## Package C, the two open points (read from source, 2026-12-23)

Correction: the placeholder of a new PDF instance is **one blank 612 × 792 page**, not a document without pages.

**1. Scroll, zoom and view mode survive the switch: yes, by reading.**
- Page, zoom mode, camera revision, layers and search live in the per-instance app transient. The genesis replacement resets window transients only (`🪜️maintenance-ladder/🦀️.rs:635-668`).
- The live camera is client-side and kept while the camera revision is unchanged. No handling of a changed incarnation was found in the renderer.
- `publishOpenedProgram` reuses the entry when the early window has the same instance id.
- Object selection made on the preview does not survive: interaction topology is built from the stored document.
- Open: a redraw that unmounts the canvas during the import would lose the client camera. Needs a browser run.

**2. View commands work while the import runs: no, not as it is.**
- `ViewCommandWork` computes over `input.snapshot`, the stored document. Going to a page above 1 is refused, next and previous stay on page 1, and every scroll report sets the painted range to page 1, so the preview would **stop drawing later pages while the user scrolls**. Search, links and hit testing see the blank page.
- Fit and actual size, layer toggles and client-side pan and zoom work.
- Pointer gestures are declared as mutations; package A refuses them during an import, so a click would raise the loading message each time.
- No panic or division by zero was found.

**Smallest change.** View and interaction verbs, presence and interaction topology read the preview while one exists; mutations never do. The command request carries the document as a separate `snapshot` beside its store read, so this is one choice where the command roots are captured, not a change per verb. This replaces the assumption that commands decide over the committed document. It is safe because package A refuses every publication of document changes during an import, whatever document the command looked at.

Also needed:
- The PDF document index is reused when revision, layers and **page count** match (`🖼️page/🗂️index/🦀️.rs`). A one-page preview and the one-page placeholder match in all three. The key needs a preview revision, as does the memo of the interaction topology.
- Clicks on the preview must be ignored quietly, or select only, instead of raising the message each time.
- History, media export and agent reads keep reading the store.
