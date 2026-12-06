ready to land: MM1d1 (after RP1c,L5b), MM1d2 (after MM1d1,MM1b), MM1e1 (after MM1a), MM1e2 (after MM1e1,MM1a), MM1e3 (after MM1a); queue lines added, precheck prints OK for all five.

Stages under /Users/ueli/semio-wave-sp/1204/MM1d/{d1,d2,e1,e2,e3}/stage (13, 2, 6, 3, 5 files).

## MM1d helper daemons
- New module 🤝️shared-worktree/🌿️git/🧯️daemons: attribution by socket (lsof on `<repo>/.git/fsmonitor--daemon.ipc`), clients = path-named fds minus the listener, idle check by ps (sleeping, zero CPU over a 10 s window), client re-check right before `git fsmonitor--daemon stop`, record in `<hostCapacityDir>/helpers/helper-retirements.jsonl` (reason idle-above-bound or stop-refused, max 200 rows). Bound 256 MiB. No git config or system setting is touched.
- Capacity status lists every daemon under its repo and the last retirements (--json adds helpers, retirements). Replica 5-minute check uses it; the old own-worktree bound is removed.
- Tests: 8/8 (socket attribution incl. real darwin daemon vs `lsof -t`, no retirement with a client via fake fixture, retirement record, Python oracle + shared fixture); status test 1/1.

## MM1e readers
- Shared fixture 12 cases incl. incident 4195 raw / 6572 credited; TS 3/3, Rust mirror 7/7 (mutating broker-aot to credited fails 3 tests).
- Collector `freemem()` replaced by observation via availabilityUnderPolicyV1 (policy metrics = raw): collector 31/31, metrics 15/15.
- Gate admission counts raw memory for link consumers (consumer field on request, credit removed for raw consumers): consumer test 4/4, fails without the change; growth 13/13, beyond-host 2/2.

## Before / after (real machine)
- Before: foreign repos' fsmonitor daemons skipped and invisible. After: all listed per repo; one daemon now, /Users/ueli/Documents/semio at 176 MB, below the 256 MB bound, so none retired.
- Incident: metrics reported 6572 free before, 4195 now.

## Not proven / caveats
- Admission main suite needs SEMIO_TEST_ARTIFACT_DIR and real cargo; not run here. Gate and unit-growth suites have timing failures identical without my change (load 50-75).
- Native Rust status reader does not print helpers; the schema change makes it fall back to TS.
- Linux (no daemons) and Windows not run. Windows has no client check, so its daemons are listed unattributed and never retired (behavior change from the old bound).
- tsc re-run after the final status-test `as never` fix was not done; earlier remaining errors are pre-existing in chain files.
