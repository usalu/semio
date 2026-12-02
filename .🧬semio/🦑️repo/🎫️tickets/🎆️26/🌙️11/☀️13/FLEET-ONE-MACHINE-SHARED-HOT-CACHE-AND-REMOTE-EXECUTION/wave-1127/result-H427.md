ready to land: /Users/ueli/semio-wave-sp/1201/H427/stage (READY, proven by real runs; train checks the rest)

# H427 - H409 finished (changed-link red)

## Real cause (found by running)
Overlay = clone of live framework + node_modules (links retargeted into the overlay, no link into live) + the stage files, bun test in it (script mk-overlay.py in /Users/ueli/semio-wave-sp/1201/H427).
Reading test `current links cannot hide active selected generation`, row `changed-link`: the test swaps the first link at the 3rd `context.recheck`. Printing the recheck call sites showed the 3rd recheck sits inside `inspectJavascriptDependencyInputPlansReadV1`, i.e. BEFORE the reader observes (retains) any link. On live the swapped link (pointing to a vanished target) gave the owner scope no generation and its dependent scope threw `Current external Source owner ready custody required`: the row passed by accident of that fault. H409 deliberately reports a vanished target as not current and demotes dependents of a not-current owner (the partial-link repair), so the same swap is now an accepted, not-current answer (exactly what the stage's own vanished-target test asserts). The reader code is right; the test did not exercise a mid-read swap.

## Fix
Test only: the swap now fires at the 7th recheck (first recheck after the first scope's links are retained: the receipt read), so the link observation `check()` refuses it with `Current dependency binding observation changed`, which is what the row means. Fixture row `changed-link` stays accepted:false, `mixed` stays accepted:true. Reader/ready code unchanged from H423/H409d.

## Proof (ran, nice -n 10, one process at a time; load 50-65, above 45 for the whole hour, waited 35 min for a dip that never came; single small bun files only)
- Live baseline in the same overlay: row changed-link passes (refused via custody error).
- Stage: reading test file 85 pass / 0 fail / 7 skip (92 tests, 90 s).
- provider-name test 2/2; provider-missing test 10/10 (incl. Python oracle vector test); oracle `--check` passes.
- Ready member tests: tests/🟦️.ts 59/59, refresh 13/13, failure-log 8/8, resume 8/8, bootstrap-refusal 5/5. status-invalid fails identically on LIVE ready code in the overlay (missing .cache/scratch origins dir of my overlay): overlay gap, not the stage.
- Stage-restricted typecheck (tsc, 5 staged ts files + their imports, overlay): 0 errors in dependencies/storage and sidecar/ready; 5 errors elsewhere from overlay gaps (import.meta.vitest types, a storybook path, an .mjs declaration), none in staged paths.
- Not run: whole-suite gates, suite-law, `repo land check` (rule), real m02/m12 runs.
- Stage freshness: stale.py all OK against live at 07:55.
