# Leftovers 2026-11-29 (lane MORPH-LEFTOVERS, macOS arm64)

Closes the three open items of `🧾️audit-2026-11-29.md` section 5. Helpers (inputs, kept): `run-mac.sh` (unittest through the native environment), `run-py.sh` (any python script in the same environment, `PYTHONPATH` = repo root), `retext-probe.py`, `retext-probe-full.py`, `retext-bisect.py`, `purity-order.py`, `purity-cmp.py`, `identity-spy.py`, `sources-watch.py`, `sources-list.py`. All through `repo capacity run --memory=<MB> -- timeout <s> ...`.

## 1. TS `cast-export` staffage test: GREEN, moved to the right level

- Why it was killed: `repo test-file` runs a vitest file at the `fundamental` level, whose budget is 15 s (`TEST_LEVEL_BUDGET_MS`: fundamental 15 s, quick 300 s, long 900 s, exhaustive 1800 s; `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🟦️.ts`). The file is not broken; most of it is heavy.
- Run to completion with the pinned vitest (not `test-file`), from the package folder:
  `repo capacity run --memory=4096 -- timeout 1200 repo tools exec --light --cwd=<staffage>/📦️packages/🟦️typescript vitest -- run --config ../../🧪️tests/🎚️config/🟦️.ts ../../🧪️tests/🎭️cast-export/🟦️.ts`
  Result: 1 file, **76 tests passed, 38.1 s** (tests 37.2 s). The slow ones: `develops the air before the first frame...` 9.2 s, the `🎭️ cast export` `beforeAll` (exports every fixture cast), `never writes a NaN...` 2.1 s, the two thinning tests 0.8 and 1.0 s, the process tests 0.65 to 0.9 s each.
- Fix (the way the repo does it elsewhere, `atTestLevel(it, "long")` in `🌐️site/🧪️tests`): `atTestLevel(describe, "quick")` on the `🎭️ cast export` block of `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎭️cast-export/🟦️.ts`. Below `quick` that block reports as skipped (never as a pass), the schema, command and cancellation blocks stay at `fundamental`.
- After: `repo test-file <file>` passes in 6 s (5.45 s vitest); `SEMIO_TEST_LEVEL=quick` runs all **76 tests, 36.1 s**. No code defect, no test weakened.

## 2. GH `live-snapshot` `test_tower_retired_note_does_not_reappear`: not a macOS defect, cured

- Reproduced: `AssertionError: 20 not less than or equal to 2 : [20, 27, 25]` (audit saw 18; the value moves because the real cause is a time offset).
- Not font rendering: `retext-bisect.py` (a text `retext` of a plain label against the plain render of the same label, same fonts): with no earlier play the first frame differs by 1 (`[1, 26, 26]`), after a single `FadeIn(total)` of 0.4 s at 3 fps it differs by 24 (`[24, 27, 24]`), identical on two runs (deterministic). A max of 27 is the ink value (`#1B1B1B`), i.e. the glyphs sit elsewhere, and the image shows them shifted right and smeared.
- Real cause: the canonical scene clock (`🎓️teaching/🧰️interop/🕐️clock/🐍️.py`, CONTRACT "absolute-grid clock") draws output frames on the absolute frame grid. The test plays 0.4 s, 0.4 s, 0.4 s at 3 fps, so the retext starts at authored 1.2 s but its first frame is grid frame 4 = 1.333 s, i.e. alpha 0.133 of the transition, not 0. `scene.play(...)` then compares a frame that is already mid-transition with the still of the source. It has nothing to do with macOS, fonts or the `🎞️full` import (the clock is installed by that import and by `🎨️visuals` alike; the pure arithmetic is platform independent). It was not seen earlier only because nobody ran this file on a host where it was checked after the clock landed.
- Proof of the diagnosis: same bisect at 5 fps (0.4 s = 2 frames, 1.2 s = 6 frames, on the grid): `[1, 24, 27, 27, 25]`, first frame 1 (anti-aliasing) against tolerance 2.
- Fix: in `🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🧪️tests/🗼️live-snapshot/🐍️.py` the test uses `frame_rate` 5 (every authored duration of the test lands on the grid) and a docstring says why. Tolerance (2) and the assertion are unchanged. Whole file after: `Ran 18 tests in 20.4 s, OK`.

## 3. FD-playback-2: cured in the presentation renderer

- Reproduced with `purity-probe.py 0.0 0.07 0.25 0.5` (preview profile, 480x270): `t=0.07 alone-vs-batch (99 px, max 24)`, `t=0.25 (8647 px, max 28)`; `t=0` and `t=0.5` exact. New probe `purity-order.py` showed the same timestamp differs between positions of one batch (`0.25` at positions 2 and 3: 8316 px; at 2 and 5: 0 px), i.e. not a cold browser and not batch state: it depends on how often the real browser painted.
- Metadata of two renders of the same packet differed in layout values (card heights 776.66 / 779.98 / 783.33 px, steps of one scaled layout px, border SVG offsets 1.5 to 3 px). The nested overviews are driven by `LayeredOverview`: with `pan="pointer"` the `camera` prop is followed through `follow()`, an exponential ease of 12 % per 60 Hz frame on the real `requestAnimationFrame` (`🔶️panes/🟦️.tsx` `run`, `🔸️move/🟦️.tsx` `follow`, `followStep`), landing within 1e-4 cell. In the capture, `page.clock.runFor(1000)` and the settle loop (`runFor(34)` repeated until the border compositor is not pending, a number that depends on real paint timing) decide how far the follow got and which positions the `BorderCompositor` measured last. Frames whose camera is already at rest (t = 0, 0.5, 0.999, 1) have no gap to close and are exact; the cursor-travel frames (0.07, 0.25) have a gap. A first attempt (run the fake clock a fixed 2 s until the follow has landed, prove it with one more frame) removed the strip motion but not the border hysteresis, so it was dropped: the history of the border compositor is part of the path, a landed follow is not enough.
- Fix: the capture app is a still of its packet, so its overviews must not animate towards the camera. `🌐️browser/🟦️.tsx` passes `reducedMotion="always"` to its `LayeredOverview` (the documented API: "then nothing pans and a page is simply there"; the `camera` effect paints the target at once, `useLayoutEffect` in `🟠️pane-styles`). One attribute; `🟨️render.mjs` and `🧰️tools.mjs` are unchanged (no extra settle code, an image-decode settle I tried was not needed and was removed).
- After (`purity-order.py 0.07 0.07 0.25 0.25 0.07 0.25`, three runs): every repeated timestamp **0 px, max 0** at any position.
- Tests:
  - New fast static guard `CaptureMotion.test_every_layered_overview_of_the_capture_app_pans_without_motion` in `🧪️tests/⏱️purity/🐍️.py`: fails with the attribute removed (verified, then restored), passes with it.
  - The real-pixel test `BrowserFramePurity.test_frame_rendered_alone_equals_the_same_frame_inside_forward_reverse_and_shuffled_batches` (`SEMIO_TEST_BROWSER=1`, 6 timestamps alone vs forward, reverse and shuffled batches): failed before with 2 subtests (0.07 and 0.25, audit), **OK after (123 s)**.
- Environment note: the real-pixel test needs a quiet tree. It checks that no source of the UI changed during a capture; another lane edits `🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json` (reached by the playwright adapter bundle, 3062 files in the identity) and the check raised `Presentation UI sources changed during handoff capture` three times until that file stood still (`sources-watch.py`, `identity-spy.py`, `sources-list.py` found it). Not a defect of this change.

## Regression runs

See the section "Presentation suites" below.

## Presentation suites (after the fix, `run-mac.sh` / `retry-run.sh`)

Two batches, 21 and 107 tests (all presentation test modules: browser, hierarchy, chapters, interaction, posters, surface, geometry, stream, diagnostics, purity).

| Result | Test | Cause |
| --- | --- | --- |
| OK | everything else, `CursorNativeFrameTest` re-run alone: 4 tests OK (123 s) | |
| ERROR then OK | `CursorNativeFrameTest...adjacent_boundary_pixels` | the foreign source change described in section 3; re-run green (`retry-run.sh` retries only that error) |
| FAIL, unrelated | `RecursiveChapterBrowserContract.test_actual_choreography_has_exact_adjacent_lca_pixels_and_content_only_endpoint` (`93 not less than or equal to 1`, the solid content-camera endpoint) | fails identically (93) with `reducedMotion="always"` removed, so it is not caused by this change; open for the presentation owner |
| FAIL, unrelated | `Hover.test_effective_owner_changes` (`🖱️hover/🟦️.ts`: `0 !== 1`, a JSDOM test of `shared-border.ts`, unchanged since 2026-11-25, independent of the capture app) | pre-existing, open for the owner of `🗂️WindowChrome` |

## Files changed

- `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🎭️cast-export/🟦️.ts`
- `🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🧪️tests/🗼️live-snapshot/🐍️.py`
- `🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🪟️presentation/🌐️browser/🟦️.tsx`
- `🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🪟️presentation/🧪️tests/⏱️purity/🐍️.py`
- ticket folder: this file, `FUNDAMENTAL-FIXES.md` (FD-playback-2 closed), `run-py.sh`, `retry-run.sh`, `retext-probe.py`, `retext-probe-full.py`, `retext-bisect.py`, `purity-order.py`, `purity-cmp.py`, `identity-spy.py`, `sources-watch.py`, `sources-list.py`
