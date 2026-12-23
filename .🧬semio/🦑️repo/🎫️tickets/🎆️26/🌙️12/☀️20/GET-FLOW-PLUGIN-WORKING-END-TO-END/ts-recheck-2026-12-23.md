# 🧪️ TypeScript recheck around the Flow node canvas (2026-12-23)

One file at a time, `sh ts-tests.sh <log-name> <file>`. No cargo, builds or dev servers.

**Result:** 93 files, 1204 tests pass, 3 fail. 88 suites pass, 1 fails, 4 files declare no test (2 assert scripts, 1 source-text helper: exit 0; 1 `register*` helper whose aggregator passes 26/26). NodeGraph: 30 files, 234 / 0.

## 🕰️ Why the canvas-original test hung for 17 hours

`…/🏛️ShellHost/🧵️backbone-worker/🖼️canvas-original/🧪️tests/🟦️.ts` is a Vitest suite. It was run with `bun test`:

1. ts-dom.ts installs jsdom's `EventTarget`, which refuses bun's `MessageEvent`; `vi.advanceTimersByTimeAsync` does not exist in bun.
2. `bun test` waits synchronously inside `expect(p).rejects`. With fake timers the code that would advance them never runs, so the process spins (measured 98.8 % CPU) and no test timeout fires.
3. The time limit did not help: `repo tools exec` starts the test in a new process group, so `killpg` left it alive, orphaned. Reproduced, then killed (only my own processes).

The test itself is right: 14/14 under Vitest (`🔗️store.ts` 1/1, `🪢️wire.ts` 1/1).

## 🛠️ Fixed

| File | Cause | Fix |
| --- | --- | --- |
| `bounded.py` (new, ticket) | Time limit missed detached process groups | Kills the whole process tree; used by `ts-tests.sh` and `vitest-one.sh` (which used `alarm` on the launcher only). Checked with a forced timeout: no survivor. |
| `ts-tests.sh` | Vitest suites ran under `bun test` (`vi.hoisted`, `waitFor`, `stubGlobal`, `importOriginal` missing; hang above) | Suites importing `vitest` run under Vitest; a suite that does not load reports `fail=none`, not 0 |
| `E/🧪️tests/🖼️icon-svg-preview/🟦️.ts` | 1 / 3: jsdom `Blob` has no `text()`/`arrayBuffer()`; the code runs in a worker | `@vitest-environment node`; 4 / 0 |
| `E/🧱️elements/🕸️NodeGraph/🧪️tests/🫱️interaction-publication/eval-sync.test.ts` | 3 / 1: jsdom `URL` cannot resolve a `file:` module URL | `@vitest-environment node`; 4 / 0 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/🧪️tests/🟦️.ts` | 142 / 1: template name `logic.template.rangeChoice` counted as an operator | Template keys left out of the operator comparison; 143 / 0 |

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## ❌️ Still failing

`🧰️framework/📦️packages/🟦️typescript/🧪️tests/📤️module-package-surface/🟦️.ts`: 4 / 3. `@semio-tech/schema-ts` exports `🤖️generated/🏷️entity-kinds/🟦️.ts`, which is not on disk (generated output; generating it was out of scope). Not a canvas fault.

## 📌️ Also

- The 🫧️blob module exists now: `🔌️keyboard-connection` loads and passes 4 / 0.
- Canvas ownership, including "icon pack", passes 10 / 0.
- Not run: Rust, TypeScript typecheck, browser tests, on-demand activation (known 21 / 1), brep extension suites, `IconRenderHost` suites, the other `🏪️store/👷️worker/🖼️canvas-original` suite, the rest of the repository. No palette-only TypeScript suite was found (command census is Rust).

## 📋️ Every file

Row 26 is shown after the fix (the full run had 3 / 1).

| pass | fail | file |
| --- | --- | --- |
| 11 | 0 | `E/🧱️elements/🕸️NodeGraph/⌨️flow-keys/🧪️tests/🟦️.test.tsx` |
| 37 | 0 | `E/🧱️elements/🕸️NodeGraph/⌨️keymap/🧪️tests/🟦️.test.ts` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/⏳️evaluation/🧪️tests/🟦️.test.tsx` |
| 3 | 0 | `E/🧱️elements/🕸️NodeGraph/♿️outline/🧪️tests/🐘️scale.test.tsx` |
| 6 | 0 | `E/🧱️elements/🕸️NodeGraph/♿️outline/🧪️tests/🟦️.test.tsx` |
| 19 | 0 | `E/🧱️elements/🕸️NodeGraph/🎛️operator-inputs/🧪️tests/🟦️.test.tsx` |
| 14 | 0 | `E/🧱️elements/🕸️NodeGraph/🎥️camera/🧪️tests/🟦️.test.ts` |
| 3 | 0 | `E/🧱️elements/🕸️NodeGraph/📋️templates/🧪️tests/🟦️.test.ts` |
| 0 | 0 | `E/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/🧪️testing/📖️source-text/🧭️wasm-graph-surface/🟦️.ts` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/📺️displays/🧪️tests/🟦️.test.tsx` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/🔌️keyboard-connection/🧪️tests/🟦️.test.tsx` |
| 3 | 0 | `E/🧱️elements/🕸️NodeGraph/🔤️canvas-labels/🧪️tests/🟦️.test.ts` |
| 10 | 0 | `E/🧱️elements/🕸️NodeGraph/🗂️cluster-level/📞️functions/🧪️tests/🟦️.test.ts` |
| 14 | 0 | `E/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧪️tests/🟦️.test.ts` |
| 2 | 0 | `E/🧱️elements/🕸️NodeGraph/🗂️cluster-level/🧪️tests/🟦️.test.tsx` |
| 2 | 0 | `E/🧱️elements/🕸️NodeGraph/🗒️annotations/🧪️tests/🐘️scale.test.tsx` |
| 12 | 0 | `E/🧱️elements/🕸️NodeGraph/🗒️annotations/🧪️tests/🟦️.test.tsx` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/🗒️annotations/🧹️tidy/🧪️tests/🟦️.test.ts` |
| 3 | 0 | `E/🧱️elements/🕸️NodeGraph/🧩️extension-texts/🧪️tests/🟦️.test.ts` |
| 2 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🔬️unit/✋️provisional/🟦️.test.ts` |
| 9 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🖱️hover/async-pointer.test.ts` |
| 9 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🖱️hover/🟦️.test.ts` |
| 8 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🖱️scroll-gesture/🟦️.ts` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🤏️pinch-wheel/🟦️.ts` |
| 2 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🧩️suite/🟦️.ts` |
| 4 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🫱️interaction-publication/eval-sync.test.ts` |
| 20 | 0 | `E/🧱️elements/🕸️NodeGraph/🧪️tests/🫱️interaction-publication/🟦️.ts` |
| 8 | 0 | `E/🧱️elements/🕸️NodeGraph/🧲️placement/🧪️tests/🟦️.test.ts` |
| 5 | 0 | `E/🧱️elements/🕸️NodeGraph/🪟️view-tools/🧪️tests/🟦️.test.ts` |
| 8 | 0 | `E/🧱️elements/🕸️NodeGraph/🪢️wire-drop/🧪️tests/🟦️.test.ts` |
| 4 | 0 | `🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧪️node-graph-row-ownership/🟦️.ts` |
| 7 | 0 | `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🧪️tests/🪛️utility-icons/🟦️.ts` |
| 0 | 0 | `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🧪️tests/🪛️utility-icons/🔎️declarations/🟦️.ts` |
| 1 | 0 | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🧪️cluster-level/🟦️.ts` |
| 1 | 0 | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️node-graph-edit/🧪️tests/🧪️cluster-replicas/🟦️.ts` |
| 14 | 0 | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️cluster-ports/🧪️tests/🧪️ports/🟦️.ts` |
| 5 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🔤️text-edit/🟦️.tsx` |
| 4 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/✨️effects/🟦️.ts` |
| 3 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️pointer-type/🟦️.ts` |
| 1 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/⌨️modifier-keys/🟦️.ts` |
| 8 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🔤️text-overlay/🟦️.tsx` |
| 1 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️drawing-surface/🟦️.tsx` |
| 9 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎥️camera-commit/🟦️.ts` |
| 4 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎨️colour-space/🟦️.ts` |
| 3 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/paint-count.test.ts` |
| 8 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🫥️scope-composition/🟦️.ts` |
| 8 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️keyboard-cursor/🟦️.ts` |
| 8 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️touch/🟦️.tsx` |
| 10 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🧭️navigation/🟦️.test.ts` |
| 1 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎡️wheel-intent/🟦️.ts` |
| 13 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️local-select/🟦️.ts` |
| 6 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/📌️viewport-anchored/🟦️.ts` |
| 2 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️pick-select/🟦️.test.ts` |
| 4 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🌳️outline/🟦️.tsx` |
| 20 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎨️paint/🟦️.ts` |
| 10 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🖋️ink/🟦️.ts` |
| 15 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️gesture-sample-lane/🟦️.ts` |
| 5 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🌓️forced-colors/🟦️.ts` |
| 12 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️context-pick/🟦️.tsx` |
| 42 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx` |
| 5 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/🎛️gesture-bar/🟦️.tsx` |
| 5 | 0 | `E/🧱️elements/📐️Canvas2dHost/🧪️tests/💤️idle-hover/🟦️.test.ts` |
| 1 | 0 | `E/🧱️elements/📐️Canvas2dHost/🎯️local-select/🧪️tests/🔬️path-hit/🟦️.ts` |
| 4 | 0 | `E/🧪️tests/🖼️icon-svg-preview/🟦️.ts` |
| 3 | 0 | `E/🧪️tests/🕸️node-graph-runtime-contract/🟦️.ts` |
| 7 | 0 | `E/🧪️tests/🔤️wgpu-runtime-assets/🟦️.ts` |
| 0 | 0 | `E/🧪️tests/🧶️node-graph-hosts/🎚️graph-pick-channels-and-slider-accessibility/🟦️.ts` |
| 3 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🧪️tests/🖼️canvas-runtime-assets/🟦️.ts` |
| 1 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🌱️seeds/🧪️tests/🟦️.ts` |
| 1 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/🟦️.ts` |
| 2 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/🔭️levels/🟦️.ts` |
| 11 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/🪜️fault-path/🟦️.ts` |
| 27 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/⚖️input-law/🟦️.ts` |
| 52 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/🧩️functions/🟦️.ts` |
| 12 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/♻️reuse/🟦️.ts` |
| 3 | 0 | `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🔌️port-sides/🟦️.ts` |
| 10 | 0 | `🧰️framework/🔨️modules/🖼️canvas/🧪️tests/🧱️ownership/🟦️.ts` |
| 0 | 0 | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️source-contract/🟦️.ts` |
| 180 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/🧪️tests/🔬️oracle/🟦️.ts` |
| 178 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/🧪️tests/🔮️oracle/🟦️.ts` |
| 5 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/🧪️tests/🔬️oracle/🟦️.ts` |
| 1 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/🧪️tests/🟦️.ts` |
| 2 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/🧪️tests/🧮️oracle/🟦️.ts` |
| 2 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🔬️oracle/🟦️.ts` |
| 143 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/🧪️tests/🟦️.ts` |
| 1 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/⏱️retained-math/🟦️.ts` |
| 2 | 0 | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/🔮️oracle/🟦️.ts` |
| 4 | 3 | `🧰️framework/📦️packages/🟦️typescript/🧪️tests/📤️module-package-surface/🟦️.ts` |
| 34 | 0 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🧾️publication/🟦️.ts` |
| 14 | 0 | `E/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🖼️canvas-original/🧪️tests/🟦️.ts` |
| 1 | 0 | `E/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🖼️canvas-original/🧪️tests/🔗️store.ts` |
| 1 | 0 | `E/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🖼️canvas-original/🧪️tests/🪢️wire.ts` |
| 26 | 0 | `E/🧪️tests/🧶️node-graph-hosts/🟦️.ts` |

## Follow-up

`module-package-surface`: the export `./generated/entity-kinds` of `@semio-tech/schema-ts` pointed at a hand-written facade in a `🤖️generated` folder, which is not shared between machines. Nothing imports it, so the export was removed.

The export `./retirement/support/tests` of `@semio-tech/value-ts` started tests on load and had no importer: entry and forwarding file removed, the test itself stays.
