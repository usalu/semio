ready to land: /Users/ueli/semio-wave-sp/1204/FV2/stage-a (FV2a, after FV1a), stage-b (FV2b, after FV2a,FV1a,FV1b,WC1), stage-c (FV2c, after FV2b)

# FV2 (12/05): fleet test truth, stages 3 and 4 and FV1's gaps

Precheck: FV2a, FV2b and FV2c print OK. Stages hold 10, 13 and 5 files.

## FV2a (gaps)
- `remoteTruthStandingV1` in FV1a's `🧾️remote-truth` is the one predicate: `clear`, `remote-unproven` (aggregate failed, as in FV1a) or `local-unmet`. `testFileResultV1` uses it.
- A local skip for an unmet need (row skipped with `unverified`) now aggregates `incomplete` (exit 3, "not passed"), not passed. I chose `incomplete` over `failed` because the landing gates read exit 3 and the typed `notVerified` rows as non-red; `failed` would turn every overlay-gap file red in the land gate. A route that merely does not run on this host (skipped without a need) stays as it was.
- `remote-operation test-file` (`⌨️command`) now calls `remoteTruthV1` for its rows: zero executed cases and a Cargo row without a count are not verified (exit 1), with the typed en/de line before the JSON.
- Tests: new aggregate test with Python oracle (13 hand vectors plus 400 seeded runs); command test gains zero-case and no-count vectors with an Ajv oracle; FV1a's and the overlay-policy tests now assert the incomplete outcome. Red before: the aggregate test fails with "incomplete expected, passed received" on FV1a's core file.

## FV2b (stage 3: one complete status per remote test)
- Schema (checkout-test, schema-first): `Evidence`, `Status` (verdict, worker, source cut/file digests with snapshot wait and shared flag, toolchain declared/verified/unverified, executed cases, capacity delay, last progress, first failure). The test-file `Result` gains `remote[]` (a copy of `Status` with the refs resolved; a test asserts it equals the original).
- Client measures `Evidence` on its injected clock: snapshot wait, capacity delay (dispatch to EXECUTING), time since the last streamed chunk (null when none), digests. `remoteTestStatusV1` and the en/de line `remoteTestStatusLineV1` live in the truth module; the run prints it after `run.remote-done` (or at once for an unproven answer that returns the file here) and returns it on the result.
- Tests: verified, failed and unproven vectors with hand-written expected statuses, 300 seeded runs against a Python model, Ajv validation, en/de line, run-level result. Client evidence test with a fake clock and a streamed chunk (independent digest recomputation).

## FV2c (stage 4: one source proof per batch)
- `remote.prove(files)` takes one replica cut and the digests of all selected files before the first lane starts; the run prints one proof line and passes the proof to every selection. The port feeds the unchanged client a proof-backed replica (no client or schema edit, so it does not collide with PN1d). Drift of a file after the proof is a typed `unreadable-input` naming it en/de, never a new capture. Statuses report `shared:true` and snapshot wait 0; the single wait is on the proof line.
- Tests (fake replica with an exclusive capture lease as oracle): 4 parallel tests, 1 capture, 0 contention, 4 independent dispatches; without the proof 4 captures and contention; drift names the file and dispatches nothing.

## Proof (overlay, nice 15, direct bun, pinned Python 3.14)
- 90 pass, 1 skip, 0 fail over the touched tests plus neighbours (remote, truth, aggregate, status, evidence, batch, suite-remote, checkout-test main, overlay-policy, command). `remote-operation/🧪️tests` has 7 failures that are identical on live (before and after).
- Stage-restricted tsc over all 14 .ts stage files: 0 errors in stage files (3 existing errors in the command test fixtures, untouched lines).
- Merge simulation against PN1d (client, policy) and H445A0i (checkout-test schema): clean after I moved my edits off their lines.
- Overlay removed; live not edited (checked).

## Not done
- Not run on a real worker; no land check. `remote` evidence is optional on the port outcome so existing fakes still work; every real run supplies it.
