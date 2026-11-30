# Reload-reopen hang: `reload-reopen:save` and `export-after-close`

Logs: `🗑️generated/reopen/` (probes `probe*.log`, rebuild `rebuild1.log`, acceptance `acceptance*.log`, native `native-*.log`). Driver additions: `reopen-probe.ts`, `reopen-grid-probe.ts`, load-progress sampler and a retrying grid check in `e2e-journey.ts`.

## 1. Where "114636 steps" comes from
It is not a history length. The number shown in `Loading document: X of Y` is the load's work counter (`ActiveDocumentArchiveLoad::status_with_decoded`): members + 1, plus the fold, the 8 replacement stages and the records the history decoder reports as copied items (`maintenance-ladder` `active.decoded`). It is sampled while the guest turns run, so its absolute value depends on turn grants and timing.
- Measured on the shell (wasm of 14:08): a Budget workbook with 0 edits loads as `[1516,1516]` and ends; with 1 edit `[270,273]`, with 10 edits `[1600,1612]`, with 1 Details edit `[270,273]`. The journey's full document later measures `[3115..3190, +20]`.
- No amplification of events or persisted history across runs was found: the browser session of every run is fresh, one `setCell` adds about 10 counter units, and the exported archive of the whole journey is 24 KB (parent SPR 20 KB). The 114636 of the failed run was a counter of a load that never finished (it kept re-counting its own retirement work) and does not describe the stored history.

## 2. Why the load never completes its last step
Reproduced with a single edit (`reopen-probe.ts <url> 1`): the document windows appear, the progress stays at `total-3` for ever, Save gives no download (the shell reports the transfer as busy while a load runs) and the closed document stays the export target (its instance never retires).
Root cause is in the retirement of the displaced store after the replacement commits, the same one behind the 3 native failures of `semio-s-artifact-stdio-xlsx-base --lib` (`history_edits_end_to_end`, `conflict_history_edits_end_to_end`, `closes_mid_reserved_commit`, "registered fixture did not reach its exact terminal-empty witness"): the retirement quote and the retirement step disagreed on the body bound. `RetirementSelection::step` quotes a child at its parent's body and narrows the grant to that quote; the store owners re-quoted at the narrowed grant (page-wise, deeper) so `retained_clone_grant_admits` never held and the step idled for ever, and `box_close_step` checked its depth with a body-less quote. Fixed at the source by the MediaIn agent (`claude-xlsx-mediain-stall.md`: store owners step and quote under `selected_body`, `box_close_step` checks `box_depth_at`, the producer-unfunded verdict counts only turns whose grant arrived untouched).
Verification: the wasm published at 14:08 hangs with 1 edit; the wasm rebuilt and published at 15:41 (`details-rebuild-publish.sh`, `🗑️generated/reopen/rebuild1.log`) loads the same document (`load 3s null`) and Save downloads (`probe1b.log`).

## 3. Save / Export after close
Both follow from 2: while the load is stuck the instance never retires, so `resolveSyncTargetSessionV1` keeps the spawned program as target and Save answers `transfer-busy`. With a completing load the instance retires, the target falls back to the Home and Export reports `shell.documentTransfer.no-document` (already covered by `🏛️ShellHost/🗄️shell-uri-documents/🔶️scope/🧪️tests`, "with every spawned instance retired the primary session is the target"). Browser result: `reload-reopen:save` PASS, `export-after-close` PASS (no download, no-document notice).

## 4. Regression tests
- Native, plugin/xlsx layer (already the guard of the root cause, now green): `semio-s-artifact-stdio-xlsx-base --lib` 50 passed, 0 failed (`native-base-lib.log`), including the three named tests; they reload an edited history under `INTERACTIVE_COMPONENT` and close to the terminal-empty witness.
- Native, retirement layer (new): `a_boxed_child_is_stepped_under_the_depth_it_was_quoted_at_for_the_same_body` in `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🧪️tests/🦀️.rs` (target `value-arc-root` of `semio-framework-value-tests`): a child whose depth is 2 under a roomy body and 4 without must step under a grant sized from the body quote, and be refused without the body.
- Browser: `e2e-journey.ts` now records `reopen:load-progress` / `reload-reopen:load-progress` and waits for the grid after a reload (the grid read raced the end of the load once under host load).

## 5. Results
Against 6073 with the wasm published at 15:41, run one after another:
- `journey-en`: 57 PASS, 0 FAIL, exit 0 (includes `reload-reopen:save`, `export-after-close`; two of the 57 are the informational `*:load-progress` records).
- `journey-de`: 57 PASS, 0 FAIL, exit 0.
- `features-en`: 94 PASS, 0 FAIL, exit 0. `features-de`: 94 PASS, 0 FAIL, exit 0.
- Native: `semio-s-artifact-stdio-xlsx-base --lib` 50 passed, 0 failed; `value-arc-root` 6 passed, 0 failed (new test included).
A first journey pair right after the rebuild failed only `reload-reopen:grid` (A5 read as null once, a read racing the end of the load on a loaded host); the passing runs above use the grid check that retries for 40 s. `gate-rs-test` in `status.tsv` still shows the stale 08:22 failure; it belongs to the MediaIn agent's rerun.
