NOT READY (12:00): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H236/stage-H92 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H236/stage-2 (after h92-affected) -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H236/c-1b (after stage-2): bases = live 11:57 (chain-drift 0), typechecks passed on a worker (H92 alone, H92+stage-2; cumulative with c-1b = tcD pending), but only 1 of the 10 touched test files has passed: the gate port answers `unavailable: infrastructure` (content store 507 retention-full, then 'cache endpoint unreachable') since ~11:20. When all 10 pass: READY (typecheck by the train's gate if tcD never ran).
NOT READY (native lanes): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H236/stage-1 (stand-alone: 8 test files + typecheck passed on workers, bases = live; Rust/Go lanes failed on a worker, baseline comparison never completed; superseded in the chain by c-1b)

# Result H236 (11/29)

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad ; scripts T/🧰️scripts/H236 (rebase.py three-way restage onto live + virtual earlier stages; resolve-command.py; fgate.sh, sweep.sh, native-lanes.ts); raw output W/🗑️generated/H236 (delete when landed).

## Order (a real finding)
stage-1 makes `environment` required on the Vitest owner/selection types. The affected tests of H92/stage-2 (`🎯️affected/🧪️tests/🟦️.ts`) build selections without it: cumulative typecheck of H92+stage-2+stage-1 FAILED (5 errors, tcC). Fix is in SP/H236/c-1b (environment "node" in the test loader and in the expected owner). So: land H92 -> stage-2 -> c-1b. Stage-1 alone is fine on live, but landing it BEFORE H92 would make H92's tests red, so c-1b (not stage-1) is the one to hand the train after stage-2. Cumulative re-typecheck with the fix: tcD (pending).

## Proof table (where: fleet worker through the gate port, overlay of the staged files, one process per file)
| what | where | result |
|---|---|---|
| stage-1: runner law test (whole tree, TS vs Python oracle), main test, needs, remote, suite-remote, store-full, tool-binding | g1-m07/m11/m15 | pass |
| stage-1: overlay-policy test (H232's, landed after H228) | g1-m11 | FAILED first (a staged file without a runner import is now refused by the rule) -> staged test file imports bun:test; rerun pass |
| stage-1: land typecheck (overlay, no live edit) | g1-m11 | FAILED first (4 errors in main test: selection literals lacked environment) -> fixed; rerun PASSED g1-m07 |
| main test rerun after fix | worker | pass |
| H92 alone typecheck (tcA) | g1-m07 | passed |
| H92 + stage-2 typecheck (tcB) | g1-m07 | failed once (duplicate `affected` port in gates from my union merge: sync + async), fixed, rerun passed |
| H92+stage-2+stage-1 typecheck (tcC) | worker | FAILED (see Order), fixed in c-1b; tcD pending |
| touched tests of H92, stage-2, c-1b (10 files) | cumulative stage cum-all | sweep running; ticket-build test passed so far |
| Rust (resident-root.rs) and Go (path_test.go) lanes of stage-1 | workers | both FAILED: Go "cannot load module ...tickets/packages/go listed in go.work" (overlay lacks a go.work member), Rust "Undeclared original Repo build selection"; same two files on the live baseline: native-live pending (a 507 retention-full infra refusal came first) |
| whole-tree "every test file resolves to one rule", TS vs Python | in the runner law test (worker) | pass on the current tree |

## Not covered
- Rust/Go lanes unless the baseline shows the same failure (then they say nothing about stage-1).
- Real landing path (`repo land` with --rebase) was never run; no `repo land check`.
- Typechecks ran through the gate port on workers, not through the land function on a hand-built overlay with a staged budgets table (not needed: the port builds the overlay from the changeset).

## Notes
- SP/H228/stage-H205 dropped: SP/H205/stage landed 09:45 (landings.md). H92/stage-2 were rebased on the landed state; H92's `after` removed.
- Stage-1 bases = live at 09:20; chain-drift shows no drift.

## Handover (12:00)
- Running, mine: chain3 (pid 5964; sweep of the 10 touched test files on SP/H236/cum-all, rows W/🗑️generated/H236/sweep-CA.tsv, exit 0 = pass; r-<id>.json has failures), chain4b (typecheck tcD of cum-all after it, tcD.json), native-live (pid 21460; the Rust/Go files on the live baseline, native-live.txt). All retry on `unavailable`. Do not duplicate; if dead: `zsh T/🧰️scripts/H236/sweep.sh cum-all W/🗑️generated/H236/tests-all.txt CA` (cwd = checkout) and `fgate.sh <out.json> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H236/cum-all typecheck -`.
- Next: (1) read sweep-CA.tsv and tcD; red file: read failures of its r-<id>.json; (2) native lanes: compare native.txt/native-stage1.txt (stage-1) with native-live.txt; identical failure on live => environmental (Go: go.work member missing in overlay; Rust: 'Undeclared original Repo build selection'), say so; (3) on all green mark READY with order stage-H92 -> stage-2 -> c-1b (c-1b = stage-1 + affected-test environment fix; stage-1 itself must not land before H92); (4) re-run `python3 T/🧰️scripts/H228/chain-drift.py <stages>` right before handover (a build-surface.json fixture drifted at 11:50 and was re-merged with `--also SP/H74/stage-final`); (5) delete W/🗑️generated/H236.
- Rebase tool: `python3 T/🧰️scripts/H236/rebase.py <stage> <out> [--virtual <earlier stage>...] [--also <stage with old base content>...] [--resolve h92|stage-2]`; old base bytes come from ~/Library/Caches/semio/land/*/rollback/*/before, earlier stages or `--also`.
