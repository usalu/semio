# Replica divergence: workers held an old `play/project.json` while reporting `sync` (2026-12-19)

## 1. Cause (found, not what the first reading suggested)

No apply was lost and no cursor lied. The journal itself holds the stale content as its newest event of the path:

- `🏢️semio-tech/🎡️play/📋️project.json`: g1-server put `250dbafe` (108 847 B) 12-18 04:05; **g1-m04 then put `4c64294b` (41 202 B, `base: null`, no `reassert` mark) 12-18 17:24** (hlc `1797611083431-000007-g1-m04`). By last-writer-wins that blind put is the head of the plain fold.
- A replica decides per incoming put whether to hold it (`hold_stale_puts`: ring of replaced contents, stale-writer guard; held rows in `.cache/f/held-stale.jsonl`). The verdict is a local judgement. g1-server and g1-m02 held m04's put (the server row names head `250dbafe`); the workers applied it, because their ring did not contain the content (a replica that folded the history in bulk or restarted has no ring), and a receive-only or rebaselining replica never holds (`admit`: `receive_only || rebaseline_active()` skips `hold_stale_puts`). Both sides then sit at the same cursors and report `sync: true`.
- `manifestDigest` covers the live path set only; the head difference is in `manifestHeads`, which the fleet report names as an informational warning and which is compared against the plurality (here the wrong side).
- Existing repairs missed it: `replica quarantine` ranks the Git HEAD content as the oldest version (`staleContentVerdictV1`), HEAD holds the current file, so it reported 0 candidates; the coordinator's authority republish (`🏛️authority`, healer `↩️restore`) only read journal events with `"reassert":true`, and m04's put is blind.
- Scope: not only project.json. On the coordinator 126 paths had a journal head that was a put the coordinator held and whose disk bytes were the held head (origins m03 92, m04 21, m05 10, m20 2, m12 1). A sample on workers: g1-m02 differed in 11 of them, g1-m03 in 32. Root `📜️script.ts`, `📋️build-owners.json` (read by the remote-operation pins) and the play site module files were among them.
- The workers wrote the old content "themselves" (mtimes 11:47 to 12:21) when they rebased/restarted receive-only and folded the store.

`rebaseline` would not have helped: it takes the journal head of every path (recent engine change `prove_heads`/`release_stale_holds`), and the journal head is the stale put.

## 2. Remediation done

1. Authority republish of all 126 (script `reassert-held-stale.ts` computes them: newest journal event is a put the coordinator held, row hlc and content equal, held row head equal to the disk bytes; applied through a batch in `.cache/f/authority/`, the supported path; my first attempt through `reassert-queue.jsonl` was not consumed by the running daemon, its rows were removed again). Result: g1-server journal 12-19 14:50, put `250dbafe` on base `4c64294b` (and the other 125).
2. Verified with `repo fleet mesh call <w> read`: project.json sha256 `250dbafeb670...`, 108 847 B on g1-m02, m03, m07, m11, m13 (after a few minutes), m14, m15 (all equal to the coordinator). Random sample of 60 tracked files (incl. root `package.json`, project.json, `📜️script.ts`) on m03, m07, m11, m13, m14, m15: all equal except `📋️build-owners.json` (2.5 MB, over the 1 MB limit of the `read` verb: no sha returned, not a mismatch) and one norm plugin file with the same outcome on every worker.
3. One-shot blind sweep of the whole journal of g1-m04 (`blind-repair.mjs`, dry run): 4 728 blind puts read, 50 superseded (already answered), none left that is older content over newer coordinator content; the rest is applied identically.

## 3. Fix of the class (code)

Schema-first, coordinator side (the healer runs only on g1-server, so no native rollout is needed):

- `🧷️sidecars/🚑️healer/🩹️held-release/🧬️schema/🔣️.json`: `Policy.maximumBlindChecks` (500), definitions `BlindVerdict`, `BlindCase`, fixture field `blindCases` (72 vectors).
- `↩️restore/🟨️.mjs`: `heldRestoreBlindVerdictV1` and the journal reader now also yields blind puts (`base: null`, no reassert mark, `blind: true`); in the round a blind put becomes an authority republish only when the coordinator's file holds other content, the event is the newest of its path and the journal proves the file content was put before it and the event content before that (older). First puts, new content, applied puts, local edits, ignored and lock files are never answered. Bounded per round, the overflow is carried.
- Independent oracle `🧪️tests/🐍️oracle/🐍️.py` (standard library) generates and checks the vectors (0 mismatches); Rust twin `held_blind_verdict` in `🏛️authority/🦀️.rs` plays the same fixture (`🏛️authority/🧪️tests/🦀️.rs`).
- Tests `🧪️tests/↩️restore.ts`: 17 pass (new: blind vectors, blind regression answered with one request without touching the file, 7 non-regressions, bounded checks); `🧪️tests/🟦️.ts` 14 pass.
- The publisher guard already exists (`blind_republish`: a no-base put of content an older event carried over a newer head); m04 published with an older binary. A receiver can not decide this locally and deterministically (ring), so convergence is now guaranteed by the authority answer, which is an ordinary put with a newer hlc that every receiver applies.

## 4. Follow-up round (2026-12-19 afternoon)

1. Healer restart: the `fleet-mesh` sidecar (pid 86122) got SIGTERM and the supervisor started pid 81122 on the new code; one restore round ran afterwards (`.cache/f/held-restore.json` written, log line "re-asserted regressions: 8 new event(s), 0 restored, 0 deferred, 2 skipped"). The blind verdict is live.
2. Honest `sync` (schema-first, no compat layer):
   - `🩺️attest/🧬️schema/🔣️.json`: `HeadAuthority.const.origins = ["g1-server"]`, field `manifestHeads` in `Field`; `🩺️attest/🟦️.ts`: `headAuthorityV1`, `FleetFieldV1` gains `manifestHeads`.
   - `judgeFleetV1`: a live worker is `diverged` in `manifestHeads` when its heads differ from the authority's inside the same fold group at equal cursors, or when it holds stale puts back (`driftAudit.holding > 0`, each one keeps it on an older head than the fleet). The authority, not the plurality, is `expected`; at unequal cursors the old `manifest-heads` warning stays but also names the authority's value. `report.ok` is false while any worker is diverged.
   - Readiness/`run`: `🔬️checkout-test/🧭️replica/🟦️.ts` (`inspect`, used by `peers`/`refused` for every remote operation) moves origins that the fleet report judges `diverged` in `manifestHeads` from eligible to refused (fault `replica-diverged`); the report is read at most every 20 s, an unreadable report names nobody.
   - Tests: `🩺️attest/🧪️tests/🟦️.ts` 194 pass (new: plurality does not decide, equal vs unequal cursors, holding, report schema); checkout-test replica tests 15 pass. Not covered: the `inspect` refusal itself has no test (needs a store with attestations); no Python oracle for the new rule (TS only).
3. Receive-only hold: `⚙️engine/🦀️.rs` `admit` no longer skips `hold_stale_puts` for `receive_only`; a rebaseline still skips it (its contract is to take the journal head, then `release_stale_holds(true)`). New engine test `a_receive_only_replica_holds_a_stale_put_like_an_active_one`.

## 5. Open

- Engine test run result, native promotion and `repo-mcp:install` (the engine changed) and the worker refresh: see section 6.
- Heads at unequal cursors can still only warn; the check is exact only when the two attestations carry equal cursors.

## 6. Verification and rollout state (end of round)

- Engine: `repo cargo ... test -p semio-framework-replica-engine --tests`: 185 passed, 0 failed, 11 ignored (incl. the new receive-only hold test). Attest 194 pass, healer restore 17 pass, authority crate 4 pass.
- Promotion (`SEMIO_REPO_SEAL=promote repo doctor --only=tools`): exit 0, snapshot `af0137ca09b9` promoted. `fleet collect --all --what=implementation` and `--what=implementation-refresh` ran; failures: g1-m17 (another agent's half edit, missing export `cargoProfileConfigurationV1`), g1-m22 (no repo binary), earlier g1-m06/m21.
- project.json on g1-m03 and g1-m14 still 108 847 B `250dbafe`.
- Native daemon: the engine `admit` change needs `repo run repo-mcp:install`; it was still compiling (release build under load, log `🗑️generated/install.log`) when this round ended, so the workers still run the old daemon. After it publishes, workers adopt it on the updater/promotion path described in `replica-daemon-rollout.md`. The TS-side changes (healer, fleet verdict, readiness refusal) are live on the coordinator and reach workers through the refreshed implementation.
