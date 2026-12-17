# Layout selection and PNG export fixes (2026-12-15)

## Summary

| # | Bug | Root cause | Fix | Live now |
|---|-----|-----------|-----|----------|
| 1 | Escape does not clear the selection | The docked-panel Escape surface (rank 1) ran before the app `clearSelection` binding and closed an open panel (Inspection) first. Escape only reached the selection after every panel and pane was closed. | `useExclusivePanelDispatchV1` takes a `selectionPending` predicate. A docked panel gives up Escape while the shell's interaction state holds a selection. | Yes (TS) |
| 2 | Plain tree click adds to the selection | The wire intent was already `replace` and the guest selection was right (inspector read "Selected 1"). The tree painted each row from the guest presence marks (which are never retired for rows that lose the selection) and from the leftover overlay (sticky `vortex` mirror), so it showed the union of every row ever clicked. | A pick tree (a tree with an `interactionDomain`) now paints its rows from the shell's interaction selection for that domain, through a new port. Modifier clicks (Meta toggle, Shift range) still work. | Yes (TS) |
| 3 | PNG export takes about 2 minutes with no progress | Two causes, below. | TS: the export is listed in the Tasks panel with cancel. Rust: bigger fill step. | TS partly, Rust needs a restart |

## 1. Escape

Evidence (`claude-layout-escape-trace.mjs`): with Inspection docked and `frame-1` selected, Escape 1 closed the Inspection panel and left the selection. Escape 2 cleared the selection.

The Escape arbiter (`window-pane-exclusivity`) is rank ordered: pane 0, panel 1. The shell's own `handleAppKeydown` (which dispatches the framework `clearSelection` binding on `escape`) only sees the key when no surface took it.

After the fix: Escape 1 clears the selection with the panel still open. Escape 2 and 3 close the panels. Panes (rank 0) still close before the selection is cleared on purpose (popups, then panes, then selection, then panels).

Not covered: the wgpu shell has its own Rust Escape routing (`Shell/targets/wgpu`).

## 2. Tree click

Probe with `claude-layout-tree-click-trace.mjs` (plain clicks on three rows): the guest said `Selected 1` each time, the tree showed `[clicked]` plus every earlier row. Meta click toggled correctly, Shift gave a range.

Two stale sources fed the row state:

- guest presence marks: each turn carries one `selected: true` mark for the new row and never a `selected: false` mark for the rows that lost it (the Rust `retire_dropped_presence` ledger works in the unit test with one long-lived app but not between the live turns; I did not find why, so the TS fix does not depend on it);
- the leftover overlay: `interaction_selection_snapshot` copies the selection into a synthetic `vortex` domain only once while it is empty, so it keeps the first selection forever.

The fix reads the one authority the shell already has, the decoded interaction state per domain (`localInteraction`), instead of either of them. After it: plain clicks give `[frame-1]`, `[frame-text-1]`, `[frame-image-1]`, `[frame-1]`. Meta click adds, Shift extends.

Open follow-up (Rust, not needed for the symptom): why the presence ledger loses its keys between turns, and the sticky `vortex` mirror. Both only matter for other consumers of the presence marks and of the leftover overlay.

## 3. PNG export

Measured with `claude-layout-png-trace.mjs`: the download arrives about 115 s after the click. The Tasks panel stays at "No task is running" the whole time (`claude-layout-png-tasks-trace.mjs`).

Causes:

1. Speed. `encode_one` allowed 16 pixel samples per encode step (`PNG_FILL_WORK_PER_STEP = 16`) and the job loop publishes a preview every 16 work units and a checkpoint every 64. A page is hundreds of thousands of pixels per covering shape, so a page cost about 2 000 host publications per shape. Now 4096 samples per step (one row span), so a page costs about 256 times fewer steps and publications. Cancellation is still checked every step.
2. No progress and no cancel. `exportPng` is a migrated interactive job. The palette routed it to `plugin.handleCommand` (no typed operation tracking, no cancel). Another agent is moving these commands through the input funnel (`commandRoutesThroughInputFunnelV1` third argument, ticket note `palette-operation-routing.md`); I did not touch that. Through the funnel the admission output carries the typed operation id. `dispatchProgramAction` now lists every started typed operation as a task in the Tasks panel (the existing `operation` lane, title from the declared command label, elapsed time) and its Cancel sends the framework `cancelTypedOperation`. The row ends on the real completion frame (`settleOperation`), not on the 30 s settle watchdog, and when the owner retires.

Not done: a determinate progress bar. The operation progress frames carry only `uiScope` and `historyPatch`, no counters. A progress value would need a new field on that wire. The Tasks row shows elapsed seconds.

## Files

TS:

- `engine/elements/ShellHost/panel-exclusivity/index.ts` (selectionPending)
- `engine/elements/ShellHost/shell-core-state/index.ts` (pass the predicate, register the interaction selection port, end the operation task on settle)
- `engine/elements/Interpreter/element-host-registry/index.ts` (interaction selection port)
- `engine/elements/Interpreter/node-tree/index.tsx` and `Interpreter/tree-windows/index.ts` (pick trees paint from the domain selection)
- `engine/elements/ShellHost/operation-settle/tasks/index.ts` (`trackOperationTaskV1`, `endOperationTaskV1`)
- `engine/elements/ShellHost/shell-actions/input-funnel/program-dispatch/index.ts` (list the started operation as a task)

Rust (needs a dev-server restart):

- `layout/.../engine/export/validate-plan-and-svg/rs` (`PNG_FILL_WORK_PER_STEP` 16 to 4096, now a module constant)

Tests:

- `ShellHost/panel-exclusivity/tests/component`: Escape leaves the panel open while a selection is pending (4 pass).
- `Interpreter/element-host-registry/interaction-selection.test.ts`: the port reads null, forwards changes and retires (2 pass).
- `export/tests/fidelity/rs`: `one_png_encode_step_spends_a_full_page_row` (guard for the step size; run status below).

Probe: `claude-layout-acceptance.mjs` A8 now creates a different selection first (`frame-text-1`), plain clicks `frame-1` and asserts the selection is exactly `[frame-1]`, opens Inspection, presses Escape and asserts frames are cleared with Inspection still open. The canvas menu fallback is gone.

## Results

- `repo test-file` panel-exclusivity component test: 4 pass.
- `repo test-file` interaction-selection test: 2 pass.
- Probe A1 and A8 (strict): pass.
- Full probe `A1 A2 A3 A4 A5 A6 A7 A8 A9 A11` against `http://127.0.0.1:60001/?plugin=layout`: pass=10 fail=0 (A8 strict: replace, select all, Escape with Inspection open, delete, undo; A9 PNG export still takes about 2 minutes until the Rust change is live). A10 was not run (persistence belongs to another agent).
- Rust test `one_png_encode_step_spends_a_full_page_row`: started with `repo test-file` on the fidelity test file; the cargo build was still compiling under the machine load when this report was written, so it has not been confirmed.

## Restart

A dev-server restart is needed for the Rust change (PNG step size). Everything else is TS and live on reload. After the restart, re-time `claude-layout-png-trace.mjs`.

## Follow-up: export still slow after the restart (port 52076)

Timings: before any change about 115 s (click to download, port 60001). After the coordinator's restart about 124 s for `exportPng` (A9 phases), `exportPdf` about 52 s, `exportSvg` about 34 s.

1. The restarted server did not contain the Rust change. The staged component `.cache/b/p/m/browser/prototype/modules/layout/semio_hub_layout_component.core.wasm` (instance `f7bd98f3b16ae290`) is dated 10:00:46, hours before my edit and before the 15:49 server start, and the dev log says `0 of 1 components staged`. A server restart only restages prepared components. The wasm has to be rebuilt first with `repo run @semio-tech/framework-os-dev:activate-layout-react-prototype`. So the 4096 constant was never measured, and the unchanged 124 s says nothing about it.
2. Profile of the current (old) wasm with `claude-layout-png-worker-profile.mjs` (raw CDP, 20 s window during the export): main thread 21 of 22 s idle, the Layout component worker 20.4 of 22 s busy. Not throttled and not waiting. Of the busy time, wasm is 14.7 s spread flat over thousands of functions (the hottest is 7 %), component-model glue (`AsyncTask`, `createSubtask`, `_lowerImportBackwardsCompat`) about 3.8 s and the clock `now` about 1 s. A flat profile with that much glue means per-step overhead dominates, not the rasterizer.
3. Second root cause found in the source and fixed (Rust): the Fill state advanced past one shape per step. For every pixel row the encoder walked every paint shape of the page, and each shape that misses the row cost a full step (commit, grants, clock reads). That is rows times shapes steps, independent of the 16 or 4096 pixel budget. `encode_png_one` now skips all non-covering shapes in one step, paying one fuel unit per skipped shape and returning when the budget is spent.
4. TS cannot help: the time is inside the component worker, the host side is idle.

Probe fix: A6 typed `NaN` into `input[type=number]`, which Playwright refuses. The step now clears the field and types `e` (the browser's own invalid number), so the guest gets an empty value instead of a thrown fill error.

Restart: a component rebuild (`activate-layout-react-prototype`) and then a server restart are needed for items 1 to 3. Re-time with `claude-layout-png-trace.mjs` afterwards. Expected: far fewer steps, not yet measured. Rust test status: the fidelity test build failed in an unrelated crate (`semio-plugin-actor-input-decoder`), so the Rust tests are unconfirmed.

## Rust test attempt (claude-1214)

- Added `png_row_skip_keeps_bytes_and_drops_steps` to `export/tests/fidelity/rs`: drives a PNG export step by step, asserts the bytes equal a differently sliced headless run, decode to 64x48, prints `PNG_STEPS`. The step-count bound is not asserted yet (needs one measured value).
- Command: `repo cargo --store=shared --configuration=prototype --language=en -- test -p semio-s-artifact-layout-layout-engine-export png_row_skip -- --nocapture`.
- `repo` refused with the stale-binary contract error until the reinstall finished, then cargo failed to build unrelated crates mid-edit by peers (`semio-plugin-actor-host`, `semio-plugin-decl-app`, `semio-plugin-instance-docs`, `semio-plugin-reactor-extension-ingress`; kernel and actor API changes). No error was in the Layout export crate or `semio-plugin-actor-input-decoder`. Result: 0 pass, 0 fail, nothing confirmed. Logs: `🗑️generated/claude-1214/test*.log`.
