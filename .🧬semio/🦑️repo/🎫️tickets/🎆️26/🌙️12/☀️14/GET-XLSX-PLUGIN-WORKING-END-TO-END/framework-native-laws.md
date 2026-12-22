# Framework native laws

State on 2026-12-22, after run 4 finished.

| Law | Native result |
|---|---|
| Mounted owner (`semio-plugin-mounted-owner`, lib) | Passed: 24 of 24 native tests (run `20261222T040129907Z-38774-toht8i`). The TypeScript oracle passed 20 of 20 against those results. |
| Inline interaction reservation (`semio-plugin-tests-14-2`) | Never compiled, never run. |

## Membership
`repo cargo --store=shared --configuration=prototype --parallelism=2 -- metadata --locked --offline --format-version=1` exited 0 (run `20261222T011350219Z-48029-a27dwx`). `semio-plugin-mounted-owner` is a member of the root workspace and its library test target resolves. The membership blocker recorded in `verification.md` did not reproduce, and no manifest was changed.

The reservation laws belong to `semio-plugin-tests-14-2` (`🧷️companions/🧵️tests-14-2`), which mounts `plugin_builder_contract_tests_4`.

## Cause of the 5 mounted-owner failures
Run `20261222T012841745Z-70924-ekgk6r`, exit 101. All five tests panicked at an `.expect` on a missing environment variable:

| Test | Variable |
|---|---|
| `complete_portable_mounted_turn_corpus` | `SEMIO_MOUNTED_OWNER_RESULTS` |
| `original_actor_capture_uses_full_grant_and_retains_cancellation_custody` | `SEMIO_MOUNTED_OWNER_RESULTS` |
| `original_mounted_alias_custody_measures_each_final_backing_payload_and_shell` | `SEMIO_MOUNTED_OWNER_RESULTS` |
| `nested_job_receipts_preserve_original_scheduling_debit` | `SEMIO_MOUNTED_OWNER_NESTED_RESULTS` |
| `mounted_original_context_receipts_preserve_every_independent_axis` | `SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS` |

No file in `🧰️framework` sets these variables. The package runner only checked that they, and `CARGO_TARGET_DIR`, were present, so neither plain `cargo test` nor the package target was zero-touch.

Fix: the Rust tests and the TypeScript oracle now use the repository convention, `SEMIO_TEST_ARTIFACT_DIR` with the temporary directory as fallback, under `mounted-owner/{verdicts,nested,context,actor,alias}.json`. The runner no longer demands the four variables.

Verified by run 4 and by `SEMIO_TEST_ARTIFACT_DIR=<dir> repo tools exec bun -- test ./…/🏇️mounted-owner/🧪️tests/🟦️.ts`. An earlier `repo test-file` attempt exited 75 ("The tooling publication did not get 2048 MB in 300 s and is deferred.").

The oracle also had one stale source-text test, `runtime policy forwards original extension retirement currencies into the reactor receiver`. The extension ingress had moved into its own crate under `⚛️reactor/🔄️turn/`, while the test read only `🔄️turn/🦀️.rs`. It now reads the turn subtree.

## Reservation law
The existing `interaction_select_job_completion_publishes_interaction_view_on_leftover` already asserts that an unrelated occupied slot survives a dispatch. The fixture `🔣️inline-reservation.json` (70 selections, 0 reservations after each, then `shell.windowActivate`) had no consumer.

Added `inline_interaction_selections_release_every_operation_reservation`, which reads that fixture, checks that 70 exceeds the 64 live output slots, asserts no reservation after every selection, and notes the follow-up command. It has no third-party oracle yet and has never been compiled.

To run both laws once no other build of this work is waiting:

```sh
bash "<ticket>/framework-native-laws.sh" law-reservation.txt -p semio-plugin-tests-14-2 --lib -- interaction
```

## Cargo.lock
Concurrent manifest edits twice left `Cargo.lock` stale while a build was queued ("cannot update the lock file … because --locked was passed"). `repo cargo … -- update --workspace --offline` added the 7 missing path-dependency edges and moved no version. `framework-native-laws.sh` runs that command before each attempt.

## Capacity and gate messages
- Typical wait: "[capacity] waiting 850s for cargo: an earlier request has priority for the next reservation (need 2112 MB; …); behind cargo 366776 (waiting ahead, 1 job(s), 3075 MB), cargo 1331f8 (waiting ahead, 1 job(s), 1873 MB); past the wait limit of 300s".
- One admitted build failed without a code error: "[admission-tempfail] [unit-cache] semio_framework_diagnostic: waited 125 s (limit 120 s) for local admission while Cargo holds its unit locks". `repo cargo` then retried inside the same process.
- "Repository Cargo ingress unavailable: the checkout contract or environment is not admitted." came from a defect in `framework-native-laws.sh`, which changed to the directory above the checkout. It is fixed and was not a gate fault.

## Still pending
The reservation law: compile and run it, and add a third-party oracle for its fixture.
