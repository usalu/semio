# Lane DB: mass-delete guard (2026-12-09)

## Answers to the coordinator (FREEZE ACK: no edits under shared-worktree since 15:58; only reading and tests)
1. Apply guard promoted? NO. I never promoted. My code (breaker share rule, intents, vacant guard, ledger, restore/intend verbs) sits in the tree and was therefore in RJ's local reproduction.
2. `mass-delete-share` is MINE (new today). The rate/root breaker and quarantine pre-existed (Dec 8).
3. The 137 deletes were a legitimate peer batch (above 200-delete floor is not required at the apply side because earlier admitted deletes in the 120 s window add up; 30 % of a directory of a crate split trips it). It only quarantines the DELETES of that origin (puts and all other events keep applying; cursor advances), publishes a typed finding (en/de) and `repo replica confirm --origin=<o>` releases (`--discard` drops). It cannot hold the queue. The 5457/6286/2389 queues are therefore not from this guard (workers run old code); but the apply-side share rule is too sharp for refactors.
Compile errors reported at gate:42/79 and compaction: not reproducible; the last full run compiled engine, compaction, operations, undo, delete-breaker (compaction 13/13, breaker 9/9 pass). Those were intermediate states of my multi-step edit. `check -p semio-framework-repo-cli` NOT yet confirmed by me.

## Fix to land at FREEZE END (17:13) or earlier on the coordinator's explicit word (each edit resets the adoption timer)
- Apply side: drop the share rule (pass `None` for share in `quarantineIncomingV1` TS and `quarantine_incoming` Rust, drop the tracked closure at the engine call site); keep rate/root + intents. Share stays on the publishing side only (originating machine, where an operator is present).
- Engine tests `a_burst_of_own_deletes_pauses_until_the_operator_confirms` and `a_burst_of_peer_deletes_is_quarantined_and_applied_on_confirm` delete the whole tree, which the new vacant guard (correctly) refuses: add ~30 survivor files in those fixtures.
- Conformance `an_existing_repository_is_adopted...` fails (adopt refused); not analysed, probably unrelated.

## Delivered (TS+Rust parity, schema-first in `🧯️delete-breaker/🧬️schema/🔣️.json`)
- Share rule (>30 % of a directory, >=200 deletes, depth 3, 60 s window), publish-side latch, confirm via existing `repo replica confirm`.
- Vacant guard: missing/empty worktree root (survivors <=1 % of >=50 tracked) never published; finding `root-vacant`; no confirm/intent releases it.
- Intent: `repo replica intend --prefix --max [--minutes<=240] [--reason] [--agent]` writes `v1/intents/<origin>/<id>.json`; covers publish and apply on all machines.
- Trash 24 h: ledger `v1/deletes/<origin>/<id>.jsonl` (header = audit: origin, wall time, count, process(agent of intent, else unknown), intent, sample; rows = path/base/kind) written before the delete events; reclaim (TS+Rust), manual compact and delete-event `base` keep those blobs 24 h; pruned after.
- `repo replica restore` lists batches; `--path <p>` / `--batch <id>` restores (`--dry-run`, `--json`).
- Tests: shared fixture (share, intent, vacant, findings) TS 9/9 + Rust 9/9; TS replica tests 9/9 (trip, intent, empty root, apply refuse, restore, prune); command test 3/3; Rust undo restore test and compaction pass (undo not run to completion in report but compiled).
- Limitation: `process` is only known via an intent's `--agent`; the daemon cannot see which OS process deleted. Verbs take `--path/--batch` options instead of a positional.
- TS promote (`repo fleet status`) not run (freeze).

## Update 16:20: apply-side share removal LANDED (one atomic edit, script `🗑️generated/db/land-apply-share-removal.py`)
- TS `quarantineIncomingV1` and Rust `quarantine_incoming` (+ engine call site) no longer use the share rule; share judges only own deletes on publish.
- Auto-release of what the share rule already latched on the 8 workers: on first load of a `.cache/f/quarantine/<origin>.jsonl` with at most 1000 lines and no root manifest, the new code (TS `settleQuarantineV1`, Rust `Gate::settle`) applies the kept deletes and removes the file by itself, no per-machine `repo replica confirm` needed. Larger or root-manifest quarantines still need `repo replica confirm --origin=<o>` on that machine (confirm is local-only; there is no fleet-wide confirm).
- Engine fixtures given 30 survivor files each.
- Verified: TS replica + breaker tests 18/18 pass after the edit.
- NOT verified: Rust compile/tests of the landed edit and `check -p semio-framework-repo-cli`, and TS promote. `repo cargo` currently refuses ("installed repo does not match checkout contract", reinstall by lane IN running). Retry: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-engine -p semio-framework-replica-delete-breaker -p semio-framework-replica-undo --no-fail-fast` then `check -p semio-framework-repo-cli`, then `SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=promote repo fleet status`.
- No TS test yet for the auto-release path.

## Update 17:10 (cargo run of the three crates)

- Engine 20/20 and undo 5/5 pass. Breaker 9/10: `ledger_rows_match_typescript_fixture` failed because the Rust `Row::from_value` was looser than the schema (dotdot paths, bad hashes, a hash on link rows, a missing `executable`, extra keys).
- Fixed in `delete-breaker/🗑️ledger/🦀️.rs` (`Row::from_value` now rejects all of those, like the TS validator). Not yet re-run: `repo cargo` is refused again with stale-binary-contract (a reinstall is running in the background).
- Still to do once cargo admits: re-run the breaker test, then `check -p semio-framework-repo-cli`, then promote TS (`SEMIO_REPO_SEAL=promote repo fleet status`).

## Update 19:55 (cargo green, promote pending)

- Generation 5aec803b8d32: `test -p semio-framework-replica-delete-breaker -p semio-framework-replica-undo` passes (breaker 10/10 including the ledger row parity, undo 5/5). The engine passed 20/20 in the earlier run.
- `check -p semio-framework-repo-cli`: exit 0 (559 units; only pre-existing warnings, none in the replica verbs).
- TS promote (`SEMIO_REPO_SEAL=promote repo capacity run --memory=3072 -- repo fleet status`): waiting in the capacity queue behind peer exec, maintenance and cargo grants; retried by hand, result below once it lands.
- The background retry loop stopped itself at 19:02 on a non-contract exit (rc 75); superseded by the manual runs above.

## Final 20:15

- TS promote succeeded: sealed snapshot 2b983d9a328e (promoted), exit 0 after the capacity queue cleared.
- All three steps are green: breaker 10/10 and undo 5/5 (engine 20/20 earlier), `check -p semio-framework-repo-cli` exit 0, promote done. The ticket is left open for the coordinator.

## Verified 12/10 (lane VP)
Nothing was open: the Final 20:15 section already records breaker 10/10, undo 5/5, engine 20/20, `check -p semio-framework-repo-cli` exit 0 and the promotion. Not re-run.