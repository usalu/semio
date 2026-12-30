# Product drift against afa6 — 2026-12-29 17:19 UTC

Read-only SHA-256 comparisons of live checkout with /Users/ueli/.l/3f08/s/repo, the previous afa6 cut, in 20261229T171600295Z-78659-qq4dx0, 20261229T171712348Z-81728-kryp85 and 20261229T171852312Z-86199-d39l1z. These are point-in-time file comparisons, not proof of the next capture.

- Editor-input (7 files) and pane-folds (3 files) matched. History tree had a newer TSX owner and fixtures; its action version-1 guard remains present.
- World3dHost had changed production and test files including the main host, mesh transfer, texture and geometry, instance node, status rail and scene lanes.
- Process editor Workpiece subtree matched all 13 files; Process Workshop-named subtrees matched all 4 files. This is not a native compiler result.
- Static site routes and boot changed; pack matched all 11 files.

Focused live verification:

- History shortcut and terrain HUD: 5 passed, run 20261229T171831425Z-85337-ll2k78. The jsdom terrain canvas diagnostic was nonfatal.
- Status rail: 5 passed with existing pinned Chromium, run 20261229T171755358Z-83745-6oojdv.
- Extension textures: 7 passed and 42 assertions with Bun, run 20261229T171736830Z-83033-bwkwq6.
- Four established World interaction files: 34 passed and 2168 assertions, run 20261229T171831424Z-85335-u4yffc.
- Static route and boot: 35 passed and 107 assertions, run 20261229T171901648Z-86630-f9l7f1.

The initial mixed Vitest invocation 20261229T171712342Z-81727-um6vuy incorrectly loaded a Bun test and used the empty default Playwright browser cache. Both failures cleared using the appropriate Bun runner and existing pinned browser path above; they do not establish a product failure. No product files were edited. These focused checks do not replace a compiled Release, native Workpiece execution or installed-site acceptance.

## Exact 1e6b capture check, 17:25 UTC

The active Release child runs from /Users/ueli/.l/3f08/s/repo. Its adjacent repo.receipt.json identifies sha256:1e6b955f5cd941d54fea0432d7c72d81dfc8d4027453febbc391f43dd1e2489a, generation 845 and 236076 files; receipt was unchanged after these tests.

Point-in-time SHA-256 comparison 20261229T172314233Z-97554-1sd7ay found no live-to-cut differences in editor-input (7), tree-windows history (8), pane-folds (3), World3dHost (407), static routes (4), static boot (18), and Process editor Workpiece (13). This comparison was after the live tests and does not prove unrelated dependencies or every historical test input matched.

Exact-cut run 20261229T172329962Z-98208-f0ks0w passed 42 tests and 149 assertions across static routes, boot, and texture fallback. An exact-cut Vitest history and status rail run with pinned Chromium, 20261229T172338016Z-98473-nbw0yc, produced no result after approximately 50 seconds under shared load and was cancelled (exit 137) to bound resource use. Live equivalents passed earlier; no exact-cut Chromium or history pass is claimed. No compile, source edit or release command was performed.

## 17:31 UTC exact reruns with direct working directory

The four World interaction files passed 34 tests and 2,168 assertions from the captured working directory (`20261229T172906233Z-12106-567w11`). Separate Vitest runs used the capture as their actual working directory and passed the 4 history-shortcut tests (`20261229T172929053Z-13248-8xx1jg`) and the 5 status-rail tests including pinned Chromium (`20261229T173017899Z-15025-elpk5l`). These successful scopes replace the corresponding coverage missing from the previously cancelled combined invocation. The terrain HUD was previously run live only. Together with the exact boot, route and texture runs, this cut has 85 focused passing tests so far. The lane digest was re-observed from its receipt during the final checks. This is source-level coverage. Native and compiled-site verification still follow the Release run.

The terrain HUD also passed in a separate exact-cut invocation (`20261229T173124413Z-18785-xi0nb2`), bringing this cut to 86 focused passing tests. jsdom emitted the existing nonfatal canvas-context diagnostic before the test completed.
