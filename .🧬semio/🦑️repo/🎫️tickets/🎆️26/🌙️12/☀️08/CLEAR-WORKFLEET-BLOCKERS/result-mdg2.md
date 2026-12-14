# MDG2: compile and run proof of manifestJudged (13 Dec 2026)

## Done
- No source fix was needed: the Rust written by MDG compiled and passed at the first run.

## Verified by (repo cargo, shared store, prototype, one crate at a time, after FLIGHT 75 LANDED 16:49)
- check --tests: semio-framework-replica-engine rc=0, semio-framework-replica-daemon rc=0, semio-framework-attest rc=0 (146 units); only pre-existing style warnings.
- test the_verdicts_of_a_replica_taken_back_give_the_plain_fold_of_the_journals_at_equal_cursors: ok.
- test a_state_without_a_proof_after_a_completed_refold_is_proven_again_and_never_refolded_a_third_time (lane M15, same run): ok.
- engine full test run: scenarios 128 passed, 0 failed, 11 ignored.
- daemon --lib: 42 passed, 0 failed.
- attest TS tests (repo test-file attest tests/🟦️.ts): 178 pass, 0 fail.
- Twins on the ⚖️judged.json fixture: Rust test (reads the fixture) passes and the standard-library oracle ⚖️judged.py reports 8 cases, 0 mismatches. There is no TS implementation of the engine fold; TS only compares the attested values (tested in attest tests).

## Not done
- Attest Rust tests and daemon integration tests (tests/📡️.rs tiers) were only compiled (check --tests), not run.
- Daemon install pending: manifestJudged is attested only after the install.
