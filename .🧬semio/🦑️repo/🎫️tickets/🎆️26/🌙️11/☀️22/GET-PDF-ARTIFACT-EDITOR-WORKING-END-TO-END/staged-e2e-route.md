# Staged (graph-free) PDF browser e2e route

Status: the route WORKS end to end (build, descriptor, staging, sweep runs). The sweep itself is mostly red: 12/18 checks, 252/502 verdicts, 16 verified features (latest `🗑️generated/a-sVhmZy/report.json`, log `e2e-run-8.log`; 75 FAILED and 67 UNPROVEN feature rows).

## Commands that work (workspace root; one cargo at a time; everything through `repo cargo`)
1. `bun $T/describe-pdf-plugin.ts`: waits until no `bin/cargo|bin/rustc` runs, builds the plugin cdylib plus the three shard components in ONE `repo cargo --store=shared --configuration=prototype` call (93 min), reads `CARGO_TARGET_DIR=` from the gate output, runs `semio-plugin-describe describe` on the plugin wasm, settles the pair into `🌎️hub/…/📘️pdf/🧩️component/` (1,845,136 JSON / 925,615 pack bytes) and writes the wasm dir to `🗑️generated/wasm-dir.txt`. Components alone: `bun $T/rebuild-pdf-wasm.ts --components-only`.
2. `bun $T/build-native-transpile.ts` (2 min): binary in `.cache/b/r/m/u/l/p70922c/t-ce555540/prototype/semio-native-transpile`, exported as `SEMIO_NATIVE_TRANSPILE_BIN`.
3. `repo cargo … -- test --manifest-path 🌎️hub/Cargo.toml -p semio-hub-stdio-pdf --test committed_descriptor`: `1 passed` (17 min 54 s build). The gate then exited 1 in its epilogue ("Native Cargo owner preparation failed"), not a test failure.
4. e2e: `SEMIO_NATIVE_TRANSPILE_BIN=… PDF_ACCEPTANCE_WASM_DIR=$(cat 🗑️generated/wasm-dir.txt) PDF_ACCEPTANCE_DESCRIPTOR_DIR=🌎️hub/…/📘️pdf/🧩️component bun $T/acceptance.ts e2e` (about 30 min).

## Fixes made
- `…/7️⃣1.7/…/✏️editor/💾️native-save/🏭️factory.rs`: native Save `app_io` presented artifact id `"stdio.pdf"` while the kind is declared as `"s.stdio.pdf"` (hosted kind, schema `stdio.pdf.1.7`); the descriptor emitter refused it. Now `"s.stdio.pdf"`.
- `rebuild-pdf-wasm.ts` now `repo cargo` (no `--config`: the gate refuses overrides); `check-current-build.py` deleted. `describe-pdf-plugin.ts` takes the target dir from the gate output. New: `build-native-transpile.ts`, `probe-describe.ts` (unfinished, node cannot resolve the transpiled imports outside a staged module dir).
- `journey-kit.ts` `fieldSelector`: command form args are `role=treeitem` rows now; the selector targets the nested `input/textarea/select/contenteditable`. Effect: 75/183 -> 252/502 verdicts.

## Remaining red (first error per class, run 8)
- Browser death: many steps in every suite end `Error: close|waitForTimeout|evaluate: Target page, context or browser has been closed` (journey en, content structure/props/inline, document invalid/fixtures/encrypt, annotations create/objpane, views undo-rail/undo-keys/fail, protected rc4-retry); the first is usually a prior step's page crash; not diagnosed (likely renderer crash or the per-suite budget).
- views zoom-in/out, fit-*, set-query, next-hit... (48 verdicts): rendered page unchanged (`redHeight 98 -> 98`); console fault `error: [DEBUG lifecycle-stall] #0 edit.idle stage=Edit demand=Some(RetirementDemand …)` (app/runtime, substantive).
- content `insert-text: apply, undo, redo` (and 39 siblings): `rowOk true, canvasChanged true, undone false, undoRows false` (undo does not revert).
- document (65 verdicts, e.g. `en: clear author: applies visibly, undo reverts, redo reapplies`): `redoGap` non-empty after redo (redo does not reapply).
- journey `insert page, rectangle, text and rotation survive Save`: insert-page form has `arg.height=undefined` (new Insert Page height arg not filled by the harness).
- journey a11y-en/de, document large-en, views shell: `TimeoutError: waitFor: Timeout 30000ms exceeded`.
- content images-de: `click … framework.window.pdfTextLayer.engagement.toggle` timeout; views history-replay-de: `input[id$="framework.history.editor.input.info.title"]` timeout.
- oracle-* stages are unproven where no PDF was saved before the browser died.
- UNPROVEN rows: features whose verdict steps never ran (content-rail, clipboard, checkpoints/alternatives, details/snapshot values, annotations/resources, search palette).

## Notes for the owner
- `native-cargo.sh` / `build-connected-space.ts` were switched to `repo cargo` by the coordinator.
- Undo/redo and lifecycle-stall are app failures, not selector issues; the browser-closed class should be diagnosed first (host-0.log.err, console-*.log in the report dir).
