# Draw browser acceptance, 2026-12-14

Served the already staged prototype (wasm receipt sha b2f84991..., built 2026-12-11; no rebuild: capacity ledger had no memory for a 4.2 GB build grant) with
`SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 repo capacity run --memory=1500 --cpu=1 --jobs=1 -- sh T/serve-draw-native.sh` (http://127.0.0.1:53610/).

Acceptance (per locale, ~45 s):
`PLAYWRIGHT_BROWSERS_PATH=$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright DRAW_NATIVE_BUILD_MODE=prototype repo tools exec --light bun -- T/draw-native-dev.ts G browser-<l>-d14 "✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts" browser-acceptance --serve http://127.0.0.1:53610/ --locale <l> --output G/journey-d14-<l>`

| Journey | en | de |
|---|---|---|
| browser-acceptance (13 steps boot..reload) | PASS | PASS |
| io-viewer | PASS | PASS |
| layers-arrange | 36/38, FAIL 32, 33 | not run (capacity queue) |
| tools-keyboard | 21/26 after harness fix | not run |
| attest/viewer/matrix | queued behind capacity, not run | |

Root causes:
- tools-keyboard: harness patched program-dispatch source expecting 2 `awaitOperationSettle` sites; source now has 1. Fixed expectation in journey-tools-keyboard-28.mjs (settleCount !== 1).
- layers 32/33 (product, stale wasm): after step 30 (keyboard copy/paste/cut/undo/undo) a later Mod+v of Teal Bars creates TWO layers (ids layer-497d..., layer-cedb...), undo removes one; step 33 cascades. Reproduces with `--only 30,32`; passes with 32 alone or after 20/31/34. Suspect clipboard paste job identity/ordinal or history after cut+undo (editor/clipboard/job rs). Not fixed; needs component rebuild.
- tools remaining failures: pen Escape does not cancel draft (8 -> 9 layers), editPath simplify inspector node missing, deleteSelection command then undo/redo (cascade of pen draft). Not diagnosed.

## tools-keyboard root causes (later on 2026-12-14)

Status: source fixes and tests written; NOT built or browser-verified. `repo cargo` refuses (stale binary contract) and native `cargo` refuses (compiler ingress requires the launcher), so no Rust test ran and the wasm was not rebuilt. The en/de journey reruns are pending.

1. Pen Escape (product defect, shell). Probe `journey-tools-keyboard-28-esc-probe.mjs` (ESC_WAIT=0, 1500, 2500 all fail; every action audited) shows `canvasEscape` is never dispatched. The ShellHost keydown handler (`ShellHost/.../document-transfer-ref/🟦️.tsx`) consumes Escape to clear the active utility (`SET_ACTIVE_UTILITY ""`) before the app keybinding loop, so pen is deselected (no utility `aria-pressed` after Escape) and the draft is never cancelled. Enter then still commits it. Fix: the shell leaves Escape to the app when the app binds it (`appBindsChordV1` in `window-scope/🟦️.ts`; Draw binds `escape` to `canvasEscape`). Regression: fixture `appBinds` rows in `fixtures/window-scope/🔣️.json` asserted in `tests/window-scope/🟦️.ts` (runs green via `run-window-scope-test.ts`, a vitest shim, because `repo test-file` hit an unrelated cad Vitest config error). The Draw side (`drafting on Escape => idle`) was already correct. The harness is not stale for Escape; a wait was not needed.
2. editPath simplify (product defect, per `inspector-simplify-diagnosis-2026-12-12.md`): the input was a direct child of a tree section, which the renderer never mounts, and `args-bridge` rejected `simplify`. Applied the prepared `inspector-simplify.patch` (bases verified): tree-item row wrapper, bridge accepts `simplify` as `tolerance`, plus hierarchy and bridge tests (properties `selection` test, args-bridge test and fixture). Unrun.
3. deleteSelection/undo/redo: cascade of (1) (the extra pen layer broke counts); no separate defect found, to be confirmed on rerun.

Still to run once cargo works: `cargo test -p semio-s-artifact-draw-drawing-editor-interaction-tests node_mode_and_simplification_controls_dispatch_semantic_edits`, `-p semio-s-artifact-draw-drawing-editor-tests-2 args_bridge_tests`, then `component-granted-30.sh`, stage, and the tools-keyboard journey in en and de.

## Layers 32/33 double paste: investigation (blocked on tooling)

Status: not fixed, not reproduced. `repo cargo` refuses (`stale-binary-contract`; self-reinstall fails) and native `cargo` refuses (compiler ingress requires the repo launcher), so no Rust run was possible.

Evidence (e2e-d14-layers-en/report.json): one Mod+v yields two layers at once (step 32: `layer-497d...` plus `layer-cedb...`, both Teal Bars; step 33: two Orange Wedge), so the duplication is at paste time, not undo grouping; one undo then removes only one.

Rust reading: paste identities are `(document id, source id, ordinal)` and skip ids already present or removed; a single-root fragment emits exactly one `create_layer`, so the Rust job alone does not duplicate. The second layer's id is the ordinal-1 id, i.e. a second paste job ran after the first was committed.

Regression test added (unrun): `paste_after_copy_paste_cut_undo_undo_adds_exactly_one_layer_and_one_undo_removes_it` in `editor/clipboard/tests/runtime/rs` (crate `semio-s-artifact-draw-drawing-editor-tests-2`): copy/paste/cut/undo/undo on layer A, then copy/paste layer B; asserts +1 layer, +1 edit, one undo restores.

TS suspects (unverified): (1) `dispatchProgramAction` re-dispatches the whole action on `interactive-job.stale` (up to 8 times); safe only if stale means unapplied. (2) the keyboard paste path leaves the native `paste` event un-prevented for staged-form paste (`document-transfer-ref`: `if (action !== "paste") event.preventDefault()`), while the wgpu browser host also listens for `paste` on the canvas and enqueues a `paste` text input; a second paste source after step 30's cut+system-clipboard write would fit.
Next: run the new test once `repo cargo` works; if green, fix on the TS side and rebuild wasm + rerun `--only 30,32` in en and de.

## Layers 32/33 double paste: ROOT CAUSE FOUND AND FIXED (TS)

Probe (`DRAW_ARRANGE_PASTE_TRACE=1 ... --only 30,32`): every Mod+v keydown reached BOTH the app keybinding handler (`document-transfer-ref`, `app-arm`/`app-dispatch`) AND the command palette's keydown handler (`command-bar/command`, `palette-match`). Paste is the one chord whose app handler must not `preventDefault` (the native `paste` event carries the system clipboard), so the palette's `event.defaultPrevented` guard did not see it and ran the same `paste` command a second time (second layer gets the ordinal-1 identity; one undo removes one). Copy/cut were safe because the app handler prevents them. Whether the duplicate survived depended on the clipboard/system-text state, hence the order dependence on step 30.

Fix: `claimKeyboardEvent`/`keyboardEventClaimed` in `keyboard-chords` (WeakSet per event); the app handler claims paste keydowns (both routes); the palette handler returns on claimed events. Keyboard and palette/context paste both still work (palette still handles chords the app does not bind).
Files: `ShellHelpers/window-panes/keyboard-chords`, `ShellHost/document-transfer-tabs/document-transfer-ref`, `ShellHost/command-bar/command`.
Test: `tests/keyboard-claim/` (TS + JSON corpus, 3 rows + per-event claim), green with vitest 7/7 incl. escape-ownership (run with a scratch vitest config because `repo test-file` currently fails on an unrelated `cad` vitest config load warning).
Probe after fix: one `app-arm`/`app-dispatch` per Mod+v, no `palette-match`; `--only 30,32` PASS.
Stale retry: `interactive-job.stale` is raised only in ingress commit validation (before commit) and for rejected ephemeral publications, so the retry in `dispatchProgramAction` is idempotent; no change needed.
- journey after fix: layers-arrange en 38/38 PASS; de 37/38 (step 33 Backspace-undo failed once in the full de run, passes twice in isolation; delete-selection area, not paste).

### wgpu twin and follow-ups (unbuilt, unrun)
- wgpu Escape: the Rust Shell had the same idle-Escape-deactivates-utility rung (`pointer/keyboard-and-palette/keyboard`). Added `app_binds_chord_v1` (+ `DocumentState::app_binds_chord`) in `docs/window-actions-and-commands`, guarded the rung, and test `an_app_bound_bare_chord_is_left_to_the_app` reads the shared `window-scope` `appBinds` rows.
- wgpu claim semantics: the Rust loop is sequential with early returns, so no chord runs twice, but the palette block ran before the app binding, so a palette command sharing an app chord (paste) won over the app, the reverse of React's claim. Added `key_owner_v1`/`KeyOwnerV1` (app beats palette) gating the palette block; test `a_keydown_has_exactly_one_owner_across_app_and_palette` reads the shared `tests/keyboard-claim` corpus.
- layers-arrange de step 33: `--only 33` passed 3/3; a full de run against the live TS (claim fix active) passed 38/38 with delete trace on. The earlier failure matches the double-paste duplicate layer (d14 log: "paste settles with just its new layer" shows two new layers), which the keyboard claim removes; no independent delete/undo race found.

### Verification attempt (managed cargo)
`repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-draw-drawing-editor-tests-2 args_bridge` waited 2900 s on the capacity ledger and hit my 3000 s timeout: the request needs 3607 MB while the host could provide only 3112 MB even with other runs suspended (floor 3276 MB), so it cannot be admitted until memory frees. A private-target plain-rustc run was abandoned after the shared disk filled (ENOSPC, another agent's writes included). Nothing ran; the Rust tests, wasm rebuild and the en/de journey matrix remain pending. Only the TS window-scope law (green) and the live layers-arrange de run (38/38) are verified.

Rust regression test run (plain rustc under capacity grant): paste_after_copy_paste_cut_undo_undo_adds_exactly_one_layer_and_one_undo_removes_it PASSES (1 passed). The Rust clipboard job and history are correct; the double paste was the TS keydown double owner (fixed above).

## Final state of my slice (wasm sha 7599734b7ee9a4c9cf68d66cff4137e828c53f172903df70703604b6f95cc1aa, run h14)

Tests (plain rustc under `repo capacity run --memory=2000`, `cargo-granted-test.sh`): green: `node_mode_and_simplification_controls_dispatch_semantic_edits`, args_bridge 11/11 (incl. simplify override and non-finite rejection), wgpu `an_app_bound_bare_chord_is_left_to_the_app`, wgpu `a_keydown_has_exactly_one_owner_across_app_and_palette`; TS window-scope law via `run-window-scope-test.ts`.

Rebuilt component, staged, served (pipeline-31 h14). Journeys on the new build (`🗑️generated/e2e-h14-*`): layers-arrange en 38/38, de 38/38; io-viewer en/de exit 0; attest, viewer, blank-switch matrix exit 0; tools-keyboard en 21/26 and de 21/26 (same five rows; browser-acceptance not rerun separately).

Remaining tools failures with new evidence:
- editPath simplify: the input now mounts and changes geometry (fix confirmed), but one undo does not restore it (`undoRestored:false`): history grouping of the simplify edit.
- pen Escape still 8 -> 9 on the h14 build. The TS shell fix (`appBindsChordV1` in ShellHost) is in the served source; the probe against the new server did not finish before wrap-up, so whether `canvasEscape` is now dispatched is unconfirmed. Hypotheses: the keybinding route for `escape` resolves to `unowned`/not window-declared (canvasEscape is only an input event action); or Escape arrives while the gesture owner is idle. Check `audit` for `canvasEscape` with `journey-tools-keyboard-28-esc-probe.mjs` (ESC_WAIT=1500, SEMIO_ONLY="pen Escape").
- deleteSelection: `interactive-job.cancelled` (latest-wins) refusal of canvasPointerMove/deleteSelection during the create-rect setup; mod+z/redo rows cascade.

Files touched: ShellHost `window-scope/🟦️.ts`, `document-transfer-ref/🟦️.tsx`, fixture `window-scope/🔣️.json`, test `tests/window-scope/🟦️.ts`; wgpu docs `window-actions-and-commands/🦀️.rs`, `keyboard-and-palette/🦀️.rs`, pointer `keyboard/🦀️.rs`, `shell-pointer/🦀️.rs`, `shell-tests-chrome-3/🦀️.rs`, `window-scope-laws/🦀️.rs`; simplify patch files (properties panel, args-bridge, their tests and fixture); stale clipboard test compile fixes (`📋️clipboard/🧪️tests/🪟️runtime` undo! macro, `🔬️unit` lines 151/158).

## Tools-keyboard owner pass (Escape fixed; simplify and delete diagnosed, not fixed)

Result on wasm 7599...: tools-keyboard en 22/26, de 22/26 (was 21/26). Pen Escape now passes in both (probe 8 -> 8 layers).

1. Pen Escape: ROOT CAUSE the document-level Window pane Escape arbiter (`onEscapeKeyDown`, capture phase) claimed the key for the pane/panel surfaces and `stopPropagation`ed it before the app's `canvasEscape` binding ran. Not the shell utility rung. Fix: new `ESCAPE_RANK_INTERACTION_V1 = -1`; a winning interaction surface means the app owns Escape and the arbiter does not consume. ShellHost registers it for the focused app via pure `appOwnsEscapeV1` (app binds the chord, key on an editor surface, no override). Files: `window-pane-exclusivity/🟦️.ts` (+ escape-surface cases/schema, component test), `framework-exports` and `packages/typescript` exports, ShellHost `window-scope/🟦️.ts`, `document-transfer-ref/🟦️.tsx`, fixture `window-scope/🔣️.json` (`escapeOwner`), `tests/window-scope/🟦️.ts`. Tests: exclusivity 12 passed, window-scope law passed.
2. Simplify undo: geometry change and one-edit behavior are correct (one undo keeps the layer, second removes it). The journey check compared canvas digests, which include selection overlays; step now records layers after undo and re-picks with selectDirect before the digest. Still fails the digest comparison; undo of point selection is interaction state, not history, so likely harness noise or a product decision (restore point selection on undo). Unresolved.
3. deleteSelection cascade: ROOT CAUSE located, fix not made. Not latest-wins admission (the cancelled op is a single marquee pointerMove; the later `interactive-job.cancelled` rows are a consequence). Trace (`journey-tools-keyboard-28-trace.mjs`, `aud.json`/`console.json`) shows, during the marquee drag, `typed-operation progress refresh failed ... original-turn.native-return-refused: snapshot read issuer has no admitted vacant slot: returned reads await their maintenance pump` (`store/read/registry`, capacity 1024). The in-flight pointerMove never settles for ~30 s, the actor goes `actor-poll.terminal`, and every later input (hostEvent, deleteSelection, undo, redo) is refused. So returned snapshot reads are not drained by the maintenance pump during the long journey (leak/starvation in `snapshot_read_headroom` / `advance_snapshot_read_returns_one`, `docs/envelope/staging/ingress`). Next: count returned reads per pointerMove in the marquee path and drain them inline; needs a wasm rebuild and a Rust regression test.

Files only in this ticket: `journey-tools-keyboard-28.mjs` (simplify step), `run-tools-30b.sh`, `journey-tools-keyboard-28-{delete-focus,simplify-focus,trace}.mjs`.

## Simplify undo verdict (harness bug, product correct)

Verdict (b): harness bug. Simplify is exactly one history entry and one undo restores the exact geometry.

Evidence (tools-keyboard journey, only the simplify step, served build 56207):
- The old step pressed `mod+z` after `canvas.focus()`. The canvas is not focusable, so focus stayed on the simplify `INPUT` (`focusBefore: INPUT|drawing-inspector.path.simplify`) and the first keypress never reached the app (`undo` was not dispatched). The second press did dispatch undo, which made it look like two entries. A plain coordinate edit through the inspector behaved identically, so the cause is not simplify-specific.
- Exactly one `editPath` dispatch/started/settled was audited for one simplify commit (no double commit).
- Pressing undo with the input blurred restores the geometry in one step; the history panel showed a single `Edit path` entry.

Step rewrite: the digest comparison is replaced by a semantic read of the document model through the Inspection nodes list (`drawing-inspector.node.N.anchor.x/y` input values plus the window total, helper `pathGeometry`). The step asserts 7 nodes before, 2 after simplify, then blurs the focused input, presses one `mod+z`, re-reads and requires the geometry string to be identical to the pre-simplify one, with the layer count unchanged.

Result: en PASS, de PASS (nodes 7 -> 2 -> 7, `undoRestored:true`). No product code changed, so no new Rust/TS tests.

Files: `journey-tools-keyboard-28.mjs` (simplify step and `pathGeometry`), `run-simplify-dec14.sh` (serve plus simplify-only en/de run). Note: other steps that use `focusCanvas()` then a keyboard chord after an input commit carry the same non-focusable-canvas weakness.

## Drawing canvas as a keyboard focus target (Dec 14)

Defect: the drawing canvas was not focusable, so after editing an Inspection value the keyboard could not return to the drawing for mod+z, Delete or Escape.

Fix, in the domain-neutral layer: `WasmCanvas` (`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer`) takes an optional `label`. With a label the canvas is `role="application"`, `tabIndex=0`, carries the `aria-label` and a `focus-visible` theme ring (`outline-ring`), the same shape `TiledMapHost` already uses. `Canvas2dHost` passes `ui.host.canvasSurface` (en "Drawing canvas", de "Zeichenfläche"; `content-hosts` dictionaries and the I18n schema). Unlabelled canvases (node graph etc.) are unchanged.

Escape and Enter semantics kept as the existing law: Enter in a single-line inspector field commits and keeps focus (`restoreFocusAfterCommitV1`), Escape reverts the draft (`uiTextInputKey`, corpus text-controls). Neither was changed, so the Escape arbiter (`ESCAPE_RANK_INTERACTION_V1`, `appOwnsEscapeV1` over `data-surface-role="editor"`) is untouched. A keyboard user reaches the canvas by Tab/Shift+Tab; a clean field already yields history chords to the editor. `role="application"` is not in `controlOwnsKeyboardEvent`'s owner list, so bare keys and chords on the focused canvas reach the app bindings.

Tests: corpus fixture `🖱️ui/🧪️tests/🧫️fixtures/♿️canvas-surface/🔣️.json`; `🖱️ui/🧪️tests/♿️canvas-surface-labels` (en/de dictionaries equal the fixture); `🖼️canvas/🎨️react-renderer/🧪️tests/♿️focus-target` (real React DOM: `focus()` makes the canvas `document.activeElement`, role, tabindex, label per locale, an unlabelled canvas is not a tab stop). `repo test-file`: 2 files passed (13 vitest cases in the renderer file).

Journey `journey-tools-keyboard-28.mjs`: `focusCanvas()` now uses real focus and throws unless `document.activeElement` is the canvas; new step "the drawing canvas is a keyboard focus target with a localized name"; the simplify step moves focus from the inspector input to the canvas (no `blur()`) before mod+z.
- en: pass=24 fail=3; de: pass=24 fail=3. New focus step and simplify (undo from real canvas focus) pass in both.
- The 3 failures per locale are deleteSelection, mod+z undo and mod+shift+z redo, awaiting the wasm rebuild (dispatch-failed).
- Dev server on 127.0.0.1:56207 and its 1.5 GB capacity grant stopped.

Rust store changed (Dec 14, retained-clone box/option/record quoting, reply-scope `is_recorded`, snapshot-read cold return): if the draw wasm was built before this change it needs another rebuild.

Rust changed after the k15 build started (Dec 14/15, retained-clone close depth): `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/📋️field/🦀️.rs` (`close_demands` no longer adds one depth level per nested field) and the test `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧬️retained-clone/🦀️.rs`. The box/option/record engine files were touched with temporary debug prints that were removed again (content identical to before, new mtime). If the draw wasm links the retained-clone engine, k15 may predate this change and needs another rebuild.
