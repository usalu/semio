# Renderer test files not run since 26 December, run 28 December

Run with `repo test-file` in the live checkout (the runner refuses the frozen tree: launcher pin mismatch). Live differs from `check` in the renderer folder, so a result holds for live.
Failures were then rerun with the workspace vitest under jsdom (scratch config, not the project's runner), because the runner sends these files to `bun test`.

Runner result: 41 passed, 7 failed, 0 not run. After fixes all 7 pass under jsdom (63 of 63). `📏️document-size` passed in the runner.

Open: the runner gives DOM tests no DOM (5 files cannot pass there). Fix belongs to the repo runner's suite selection.

| file | runner | cause |
|---|---|---|
| `🧪️tests/💾️saved-state/📏️document-size.ts` | passed (10 / 0) |  |
| `🧪️tests/♿️language-choice/🟦️.ts` | failed (9 / 2) | 2 of 11 failed. **Product**: 15+ places wrote English for any language that was not German (CLAUDE.md: no default language). Fixed in all three trees; passes (dom run). |
| `🧱️elements/🌐️World3dHost/⌨️keyboard/🧪️tests/🟦️.test.ts` | passed (7 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/☀️lighting/🟦️.ts` | passed (7 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/✂️component-split/🟦️.test.ts` | passed (5 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🌳️box-tree/🟦️.test.ts` | passed (2 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🎯️drawn-instance/🟦️.ts` | passed (1 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/📐️glb-outline/🟦️.ts` | passed (11 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/📮️gumball-commit/gumball-commit.test.ts` | passed (4 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/member-pick.test.ts` | passed (2 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/nudge.test.ts` | passed (2 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/panel-tab.test.ts` | passed (1 / 0) |  |
| `🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/gumball-target.test.ts` | passed (5 / 0) |  |
| `🧱️elements/🎁️sample-offer/🧪️tests/🟦️.test.ts` | passed (15 / 0) |  |
| `🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🧪️tests/🧩️component/🟦️.tsx` | passed (6 / 0) |  |
| `🧱️elements/🏛️ShellHost/🆕️new-document/🧪️tests/🆕️create/🟦️.ts` | passed (9 / 0) |  |
| `🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/🟦️.ts` | passed (9 / 0) |  |
| `🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧱️dock-model-and-persistence/🧪️tests/🟦️.test.ts` | passed (1 / 0) |  |
| `🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🧪️tests/♻️descriptor-cache/🟦️.ts` | passed (3 / 0) |  |
| `🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🧪️tests/🪟️activation/🟦️.tsx` | failed (0 / 1) | test environment: `document is not defined` under `bun test`. Passes under jsdom. |
| `🧱️elements/🏛️ShellHost/📓️shell-notes/🧪️tests/📤️outbox/🟦️.ts` | failed (6 / 3) | test environment: `vi.advanceTimersByTimeAsync` does not exist under `bun test`. Passes under jsdom. |
| `🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🧪️tests/🟦️.test.ts` | passed (1 / 0) |  |
| `🧱️elements/🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/🟦️.tsx` | passed (6 / 0) |  |
| `🧱️elements/🏛️ShellHost/🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx` | failed (0 / 11) | runner: no DOM under `bun test`. Under jsdom 6 of 11 then failed: **test** (its shell mock lacked `onAction` and `sessionRef`). Fixed; passes. |
| `🧱️elements/🏛️ShellHost/🖼️shown-example/🧪️tests/shown-example.test.ts` | passed (5 / 0) |  |
| `🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component/🟦️.tsx` | failed (13 / 1) | runner: needs a DOM. Under jsdom 1 of 14 failed: **test** (it expected the old refusal of deleting the open copy; the product now removes it on the next page). Rewritten; passes. |
| `🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🟦️.test.ts` | passed (11 / 0) |  |
| `🧱️elements/🏛️ShellHost/🫸️first-save/🧪️tests/🟦️.ts` | passed (4 / 0) |  |
| `🧱️elements/📐️Canvas2dHost/🧪️tests/📈️chart-readout/🟦️.tsx` | failed (11 / 1) | test environment: `document is not defined` under `bun test`. Passes under jsdom. |
| `🧱️elements/📐️Canvas2dHost/🧪️tests/🤫️chart-quiet/🟦️.ts` | failed (0 / 5) | test environment: `vi.stubGlobal` does not exist under `bun test`. Passes under jsdom. |
| `🧱️elements/🕸️NodeGraph/✍️edit-rows/🧪️tests/🟦️.test.ts` | passed (2 / 0) |  |
| `🧱️elements/🕸️NodeGraph/🎯️fit-graph/🧪️tests/🟦️.ts` | passed (7 / 0) |  |
| `🧱️elements/🕸️NodeGraph/🏷️marks/🧪️tests/🟦️.test.ts` | passed (11 / 0) |  |
| `🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🧪️tests/🧩️component/🟦️.tsx` | passed (1 / 0) |  |
| `🧱️elements/🕸️NodeGraph/🫱️interaction-publication/🧪️tests/🔁️selection-replies/🟦️.test.ts` | passed (7 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🎨️shading/🧪️tests/🟦️.test.ts` | passed (2 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/📏️measure/🧪️tests/🟦️.test.ts` | passed (6 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🖌️brush/🧪️tests/⭕️outline.test.ts` | passed (4 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🖌️brush/🧪️tests/👁️preview.test.ts` | passed (1 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🗺️overlays/🧪️tests/🏷️contour-label.test.ts` | passed (4 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🚦️load-status/🧪️tests/🟦️.test.ts` | passed (5 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🧭️legend/🧪️tests/🟦️.test.ts` | passed (4 / 0) |  |
| `🧱️elements/🗺️WorldTerrainLayer/🧵️tile-stream/🧪️tests/🟦️.test.ts` | passed (6 / 0) |  |
| `🧱️elements/🛠️ShellHelpers/⏯️tool-run-window/🧪️tests/🧩️component/🟦️.ts` | passed (30 / 0) |  |
| `🧱️elements/🛠️ShellHelpers/🎛️command-registry/🧪️tests/🏷️category-names/🟦️.ts` | passed (6 / 0) |  |
| `🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🟦️.ts` | passed (46 / 0) |  |
| `🧱️elements/🛠️ShellHelpers/🧪️tests/🚪️engagement-line-order/🟦️.ts` | passed (2 / 0) |  |
| `🧱️elements/🧭️TiledMapHost/🧪️tests/🎨️theme-wheel-cluster/🟦️.ts` | passed (11 / 0) |  |

## Second run: tests beside the files changed for the language fix

54 files. jsdom/vitest first; the 21 files that need `bun test` or did not load there went to `repo test-file`: 17 passed, 4 failed. None of the failures is in code this change touched, as far as the messages show (not bisected):

| file | failure | reading |
|---|---|---|
| `📥️document-load-effects/🧪️tests/🟦️.ts` | 1 of 19, "a long import says so…", no detail | open |
| `🚪️guest-callers/🟦️.ts` | 1 of 3, `exportDocumentArchive` caller list differs for `📤️document-transfer-tabs` | product or list drifted, open |
| `📚️DocumentLibrary/🧪️tests/🌍️browser/🟦️.ts` | 2 of 2, `store.setThumbnail is not a function` | open |
| `🔗️launch-link/🧪️tests/🪝️hook.test.tsx` | 3 of 3, `window is not defined` | runner gives no DOM |
