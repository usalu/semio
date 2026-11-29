# Report: Cure Red Presentation Contract and Hover Tests

Both red tests from `🧾️leftovers-2026-11-29.md` are cured and green.

## 1. `Hover.test_effective_owner_changes` (outdated test, code is right)

- `BorderCompositor.pointer` in `shared-border.ts` was refactored: a hover change is a state-only repaint (`scheduleState`, not `schedule`), and ownership is decided by `hoveredBox`, a box found in `boxElements`. `boxElements` is filled by the paint pass.
- The JSDOM test still replaced `schedule` and never painted, so `boxElements` stayed empty, `box` was always `null`, nothing counted (`0 !== 1`).
- Fix (test only, contract unchanged): the test now counts `scheduleState` and sets `boxElements` from the registered windows, as a paint would. The expected counts in `🔣️.json` (1, 2, 4, 5) are unchanged and hold. Code unchanged.

## 2. `RecursiveChapterBrowserContract...content_only_endpoint` (real code defect)

- At content-camera progress 1 the capture app zooms so that the video body fills the viewport (`🧪️tests/🔣️.cases.json`: `bodyChromeVisible: false`). The opened window keeps its title chip and shared-border overlay inside the body rect, so they stayed visible over the content (max error 93). The Python shortcut that copies the snapshot only applies when its size equals the output size, so it hid the defect in the 1600x900 case.
- Fix in `🌐️browser/🟦️.tsx` `contentCamera`: at progress 1 the app gets `data-presentation-content-only`, a rule hides `[data-window-frame-chip]`, `[data-window-frame-border]` and `[data-shared-border-overlay]` (visibility, geometry stays). Max error 93 -> 4.
- Remaining 4: the left and right edge columns were only 86 % covered (image edge filtering at deviceScaleFactor 0.3, letterboxed image). At progress 1 the rendered transform now overscans the target by 1 CSS px per side (`grow`); the reported `scale`/`translation`/`target` metadata is unchanged, so the camera maths test still holds. Result: max error <= 1.

## Proof

- `Hover` green (bun/JSDOM, `PASS effective-hover-owners`).
- `RecursiveChapterBrowserContract` 3 tests OK.
- All 19 presentation test modules (browser, hierarchy, chapters, surface, geometry, interaction, posters, stream, diagnostics, purity, hover, camera, ...), 124 tests: 123 OK, 1 skipped (by design), 1 setUpClass error in `LayeredBrowserOracleTest` (`assert(initialBorders.some(Boolean))`, a node oracle that does not use the capture app). Re-run alone: 4 tests OK. Treated as load-sensitive/foreign-edit flake; not touched by this change.
- "Presentation UI sources changed during handoff capture" occurred (three retries on the full run), handled by `retry-run.sh`.

## 3. `LayeredBrowserOracleTest` setUpClass error in the full suite (cured)

- Reproduced in the full run: three `layered-*` work dirs, each `run.log` ends with `assert(initialBorders.some(Boolean))` at `🥞️layered/🟨️.mjs:63` (node oracle exited non-zero, `run_command` raised in setUpClass).
- Cause: `page.clock.install()` only fakes the clock, time still flows in real time. The shared border compositor marks its root `data-shared-border-pending` and clears it in a `requestAnimationFrame` commit. The oracle then reads that attribute with a separate `page.evaluate`. Under load (the full suite runs Manim/ffmpeg/Chromium next to it) the fake rAF fires before that evaluate, the pending flag is already gone and the "initially pending" assertion fails. Alone the machine is idle, so the evaluate wins the race. The oracle already advances all time with `clock.runFor`, so natural flow was never needed.
- Cure (no assertion weakened): `🥞️layered/🟨️.mjs` now `clock.install({time:0})` then `clock.pauseAt(1000)`, so time only moves through `runFor` (deterministic, load-independent). Standalone oracle PASS 3x.
- Harness cure: `🧪️tests/🐍️.py` `LayeredBrowserOracleTest.setUpClass` registers `addClassCleanup(shutil.rmtree, work)` right after `mkdtemp`; the old `tearDownClass` never ran when setUpClass failed, which leaked the `layered-*` dirs. Removed the now redundant `tearDownClass`.

## Proof

Full presentation suite (19 modules, 128 tests) three consecutive runs, each `Ran 128 tests ... OK (skipped=1)` (the one skip is by design); retries only on "Presentation UI sources changed during handoff capture" (run 1: 1, run 2: 5, run 3: 0 retries). Scripts: `prove.sh`, `retry-run.sh` (`ATTEMPTS` env), `run-all.sh`.
