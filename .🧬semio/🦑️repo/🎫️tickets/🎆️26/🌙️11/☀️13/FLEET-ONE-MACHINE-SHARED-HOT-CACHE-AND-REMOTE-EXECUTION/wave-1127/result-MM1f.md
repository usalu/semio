ready to land: MM1f1 + MM1f2b queued (precheck OK, MM1f2b after JH2b); NOT done: native-vs-TS field parity (MM1f3), see section below; Windows collector unproven on a real host.

# MM1f result

## Before / after
- Windows helpers: before listed unattributed and never retired; after attributed by pipe ownership (collector emits owner pid serving the repo's fsmonitor pipe), clients counted from git.exe rows, retired through the same typed model (daemon, sample, verdict, retire loop) as macOS/Linux. The `replica.ts` platform guard is removed.
- Rust status reader: before printed no helpers and the schema change forced the TypeScript reader; after it builds `helpers` and `retirements` itself (census twin in `daemons/🦀️.rs`, wired in `command.rs`/`status.rs`, schema requires both members) and prints the same lines in en/de. No TypeScript fallback was added for them.
- tsc: stage-restricted run over MM1d+MM1f files shows 0 errors in those files.

## Stages
- MM1f1 (7 files, TS: daemons module, schema, tests, python oracle, shared fixture, replica.ts, README), after MM1d1,MM1d2.
- MM1f2b (6 files, Rust + status schema/test; replaces MM1f2), after MM1f1,MM1d2,JH2b. status/🦀️.rs and status/🧪️tests/🟦️.ts are rebased onto JH2b's tree blobs (rs merged clean, test conflicted in 2 hunks: imports and the final else branch, both resolved to keep JH2b's owner-tag assertions and my helpers/retirements assertions).

## Proof
- TS daemons tests 12/12 incl. fixture-driven Windows tables/scenarios, failing collector, mutation checks; fixture checked against an independent Python oracle.
- Rust scratch crate 8/8 over the same fixture, no warnings, mutation caught; repo-cli lib check clean, `repo` binary built.
- d2 helpers test 1/1.
- Native-vs-TS status test: `helpers` and `retirements` matched. Remaining diffs are pre-existing Rust reader gaps unrelated to helpers: `queue` (MM1b), `unitWaits` (wait facts), `reachableMegabytes`/`observedMegabytes`. Stripping those still fails at `unitWaits`, so the native test is not green.

## Caveats
- Windows collector (PEB cwd read, pipe owner probing) has not run on a real Windows host; only parsing and the model are proven with fixtures.
- `policy_holds` kept as the stale-binary guard in `try_run`.
- Unqueued JH2b also touches `📋️status/🦀️.rs` and its test; the precheck says OK.
- Layering in the proof overlay was approximate (stale chain files, G1/MM1c conflicts); `gate/🟦️.ts` duplicate identifiers are chain-only.

## Follow-up status (12/05)
- Overlay `boot-MM1f` and `🗑️generated/MM1f` are deleted (verified). Coordination line was written.
- Native-vs-TS parity (MM1f3): NOT done, not green. Static baseline evidence: `reachableMegabytes`, `queue`/`backfill`, the foreign-grant liveness shrink of `observedMegabytes` exist only in unlanded stage trees (A1 `📏️decision`, `🔭️backfill`, `🫀️liveness`; H445A0 gate; N2 liveness), not in live TS and not in any Rust file, so a native reader without my stage differs identically; the diff is not caused by helpers.
- A faithful Rust twin needs: HostQueueNotes + decideBackfill and the `runsAhead` queue-order refusal in `📏️decision/🎫️queue/🦀️.rs` (changes verdicts), `evaluation.reachableMegabytes`, the tree-footprint shrink and owner verdict of N2 liveness in `gate/📖️status/🦀️.rs`, and the unit-wait liveness (`unitWaits` is 0 natively against 1 in the TS oracle, cause not isolated). JH2b also edits `📏️decision/🤲️lend/🦀️.rs`, and the live TS decision already moved past the A1 tree (exclusiveKey, occupied), so this port must be stacked after A1, N2, H445A0i and JH2b land and verified in a freshly rebuilt overlay; I did not stage unverified Rust.
