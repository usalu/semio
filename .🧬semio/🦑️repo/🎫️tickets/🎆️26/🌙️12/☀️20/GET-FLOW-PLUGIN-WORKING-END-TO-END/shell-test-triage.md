# 🧪️ Shell TypeScript tests still failing (2026-12-22)

Logs: `🗑️generated/ts/flow3/<n>.log`. Vitest runner for one suite: `sh vitest-one.sh <repo-relative file>` (config `vitest-one.config.ts`).

No failure below was caused by a Flow change, and no code or test was changed. `ShellHost/` is shortened to `…/`.

## Runner only (bun lacks a Vitest function)

| n | Suite | Vitest result |
| - | ----- | ------------- |
| 127 | `…/🏁️operation-settle/🧪️tests/🟦️.ts` | 5/5 pass |
| 128 | `…/🏗️dock-assembly/🧪️tests/🔗️refs.test.ts` | 1/1 pass |
| 131 | `…/📋️panel-hosting/🟠️mode-windows/🧪️tests/🟦️.tsx` | 1/1 pass |
| 113 | `…/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts` | **5/5 fail**, not runner only |

113: `naturalFileActionV1` reads `app.windowKinds.flatMap`; the test's app has no `windowKinds`. `📚️natural-file-action/` is untracked, written 2026-12-22 19:11 by another author. A real `AppDefinition` has `windowKinds`, so the mock is behind the new code.

113 and 127 are not in the React renderer's Vitest `include` list: no repository runner executes them.

## Cause

| n | Suite | Verdict | Cause |
| - | ----- | ------- | ----- |
| 122 | `…/🎮️focus-and-input/⌨️registers-and-context-menu/lifetime.test.ts` | Not a functional fault; code and test disagree since 2026-12-07 (both unchanged) | `createRetainedLifetimeV1` retires in `setTimeout(0)`; the test and its `asapScheduler` oracle wait one microtask. Measured: 0 retirements after a microtask, 1 after a task. Unmount does retire exactly once. |
| 143 | `…/🔎️command-bar/🧪️tests/🟦️.ts` | Not a fault; stale source-string test | `🔸️command` passes `injectActiveUtility(resolvedTargetViewState(target, true))`, the resolved view of the sync target; the test looks for `(session)`. The raw `viewState` is not passed. |
| 109 | `…/🎛️view-state-effects/🧪️tests/tool-notify.test.ts` | Half delivered | `notifyProgramToolChange` was never in committed code; test added 2026-12-11. |
| 125, 126 | `…/🏁️operation-settle/🧪️tests/handoff*.test.ts(x)` | Half delivered | Test and `OperationDocumentLoadBand` (2026-12-17) need `subscribe`, `snapshot`, `progress`, `markCancelling`; `createOperationDocumentLoadsV1` never had them. The band is mounted nowhere, so no runtime fault, but the handed-off load has no visible cancel. |
| 136 | `…/📝️staging/dialog-borders.test.ts` | Stale test | Dialog classes changed on purpose on 2026-11-25; the test is from 2026-11-21. |
| 156 | `…/🧱️built-node-stores/window-heads.test.ts` | Stale test | `windowUiBodiesV1` removed in `a4148354808d` (2026-12-17); callers use `publishWindowBodiesV1` with `mergeRecordPreservingIdentity`. |
| 68 | `♾️infinite/🎲️board/…/➕️normal/🗃️model/🧪️tests/🎟️admission/🟦️.ts` | Stale test | Not the SQLite layout: the one false check is a source string, `step(&mut self, scene, …)`; `step` now takes `admission: &mut OriginalConstructionAdmission` first. |
