# Lane R2c result (plugin test crates 13, 03, 19, 04-2)

## Status (run t2, `test --no-fail-fast`, all four crates)

All four crates COMPILE (tests-19 now too). Tests run; remaining failures are runtime-semantic, not compile errors:

| crate | passed | failed | root cause |
| --- | --- | --- | --- |
| tests-13 | 1 | 46 | `original work requires its original caller loan` at `tests/tool-run/rs:718` (toy target config dispatch outside an original caller turn); one shared helper fix covers ~43 tests |
| tests-03 | 9 | 4 | media: queued media close stalls (fuel), issuer birth/close and installed-snapshot assertions (`left==right`), need effect-funded close |
| tests-04-2 | 24 | 8 | dummy/transaction fixtures: `original typed fixture dispatch exceeded its authored work bound` (WorkLimit) in paired-apps-history-and-convergence-laws; `app.example.unknown`/instance-busy paths; cached-history in-place assertion |
| tests-19 | 5 | 20 | `window partition requires its original mounted initialization` (async `capture` no longer materializes partitions; need `ensure_partition` in an original turn, see `fixture_partition_authority`), plus `Option::unwrap` on `None` from `OriginalFixtureCaller` construction in registration/retained-window-* tests, `requires its original producer invocation` retire faults |

## Rewrite-not-delete decisions (tests-19)
- retained-window-config: constructor stale-authority/denied-axes/receipt law via `TypedWindowConfigStoreOwner::new` + `admit_begin`; context-identity law via `drain_returned_read!`.
- retained-window-input: fairness law via test-gated `laws_install_partition_disposer`, `laws_partitions_with_disposer`, `laws_born`, `laws_open_partition` (feature `protocol-laws` on `semio-plugin-window-transient`); `ErasedWindowTransientStoreOwner` is now `#[doc(hidden)] pub`.
- retained-pack-load: over-bound Pack asserts the exact current refusal `original Window load vocabulary or Pack bound differs` (InvalidValue); the turn-bound exhaustion is ported to denying each of the 5 grant axes and asserting `load admission never settled`. Old codes `window-config.capacity` / `window-config.load-bound` no longer exist.
- Partition materialization in pack-load/pack-identity now goes through `WindowConfigOwnerRegistry::fixture_partition_authority`; close helper calls `fixture_close()` first.

## Not finished
Run t3 (tests-19 only after the partition fix) was queued behind the repo install lock when this was written; see c/t files in generated/plugin-r2c. `pack-json-source-sink` rename was not observed broken in c9-c11 or t2, so no rename was needed.

## Update after coordinator follow-up (edits made, NOT yet verified by a run)
Per-crate counts are still those of run t2 (13: 1/46, 03: 9/4, 04-2: 24/8, 19: 5/20; pass/fail). Edits since:
- tests-13: `ToyFixtureCaller::in_original_loan` (tool-run/rs) wraps `config_store.dispatch` in `with_retained_loan(policy.preparation)`; `set_target` and the member `member_app` use it (cause: "original work requires its original caller loan").
- tests-19 registration: `admit_original_owner` returns `bool` (done); both tests now loop admit turns until done. window-config test reads `nativeGrant` (fixture key renamed from `originalGrant`). window-input custody test inlines the removed registry fixture constants (addresses, maximumPageBytes 4096, addressRepeat 17, owningCopies 2, taken from git history of the fixture).
- tests-04-2: typed-source stalled at `typed-source#admit-construction-unpaid` with capacity grant 65536; `dummy_fixture_caller` capacity raised to at least 1 MiB (the history/undo/convergence laws do not depend on the bound).
- Still open: tests-19 "requires its original producer invocation" retires (window-input x3, preparation, window-config context identity): helpers `funded`/`polled` use `bank_run` effects which carry no original invocation; they must run inside a caller turn via `close_original_effect_step`. tests-03 media closes not started.

## Tooling blocker
Run t4 with `SEMIO_REPO_SELF_REINSTALL=off` refused: "Repository Cargo cannot start natively ... capacity policy of the checkout is unreadable or no longer fits this repo binary (x-contract) ... reinstall repo (repo run repo-mcp:install) [stale-binary-contract]". Run t5 without the flag has waited 740+ s in "Waiting for the repo install" (queue of the fleet).

## Run t10 (first run with all follow-up edits, repo cargo, all four crates)
| crate | passed | failed |
| --- | --- | --- |
| tests-13 lib | 1 | 45 (+1 failing `read-only-run` test target) |
| tests-03 | 9 | 4 |
| tests-04-2 | 24 | 8 |
| tests-19 | 5 | 20 |

Findings: the `in_original_loan` wrapper did not fix tests-13 (still "original work requires its original caller loan" at the config dispatch; the store's work recipient is only attached by the actual typed/mounted path). Following the `♻️publication-retirement-authority` template, config writes now use `semio_plugin_testing_laws::with_authoring_identity!` (tool-run, tool-run-member, reclaim-ingest-pause-and-reconfigure). tests-19 retire failures ("requires its original producer invocation") are addressed by `original_turn`/`funded_original`/`polled_original` helpers in retained-window-config and retained-window-input (effects now come from a fresh original caller turn through `close_original_effect_step`). Run t11 (tests-13 + tests-19) verifies both; tests-03 media closes and the tests-04-2 WorkLimit/in-place-history cases are still open.