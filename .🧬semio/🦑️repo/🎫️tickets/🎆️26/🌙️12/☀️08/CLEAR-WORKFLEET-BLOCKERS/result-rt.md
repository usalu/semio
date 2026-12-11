# Lane RT result (round 3, 12/11)

Run: every replica `🧪️tests` file, every sibling `🧪️tests` below `🔁️replica/` and the shared-worktree topology test, one `bun test` per file from the repo root (so the bunfig preloads apply). Baseline of this round: 866 pass / 9 fail in 110 files plus the files below that failed to load. Outputs in `🗑️generated/rt/r5/`.

## Fixed (root cause, code or test)
1. Canary churn (4 digests of 16): the sender rewrote the same path 16 times within 2 s on the real clock, so the churn gate (`createChurnGateV1`, uses `settings.now`) held the path. Test wrong: both replicas now run on the test clock (`now:()=>clock`), the edits get that clock as mtime. Canary watchdog timeout: the blocked-restart record of the test had no `judge`, `judgedByV1` never blamed the code, so the daemon never ended (120 s). Test wrong: it now writes the supervisor of the running code and records its sha256 as `judge`, plus a 4th row (older supervisor is not blamed). Code (`runningRoot` in `runV1`) was already right.
2. Chaos seed 10: the first divergence of this round was a false `sweep-drift f1.txt` error (an ignored path the manifest holds): `trustWalkV1` now skips missing paths the replica ignores. The remaining divergence (`d1/d2/sp ace.txt`) is the SW item below.
3. `sweepDisplaced`: the function existed but was not exported. Exported. The test asserted a "guarded remover" that exists nowhere (no such API); rewritten to the real contract (removes `displaced-*` even when read-only, keeps other private files, tolerates a missing directory).
4. Artifact root: bun preload `🏃️process/🧪️testing/🟨️bun/🧹️scratch/📜️script.ts` now sets `SEMIO_TEST_ARTIFACT_DIR` to the process scratch directory when the harness did not declare one (`repo test-file` still overrides). Zero touch for a plain `bun test` from the repo root. (From a module directory bunfig is not read at all, so run from the root.)
5. Older copy / echo revert (3 tests): the TS apply lacked both rules the Rust engine and the fixtures already have. `olderCopyV1` (+ `keepLost`, no local edit kept) and the echo restore (`echoRestores` consumed in `materialiseWork`, record/hold cleared, `echo-restored` event) in `🛬️materialise/🟦️.ts`. Rust twins exist and unchanged.
6. Compaction default: schema says off by default, `compactionDefaultsV1.automatic` is false and its test passes. The failing test was the topology test that asserts the committed fleet value; RB switched the committed `🗺️topology/🔣️.json` on deliberately (result-rb.md) and the test line was reverted by a stale write-back. Test line set to `automatic:true` (the Python oracle already says true).

## Also fixed (other red files found by the full run)
- `trust.ts`: `noteDriftV1` emitted a `blocked` event; the docstring, the test and the health text say `error`. Code wrong, now `error`.
- `🧯️delete-breaker/🗑️ledger`: the test imported `DELETE_TRASH_RETENTION_MILLISECONDS_V1` from the ledger (now re-exported) and used the pre-strict batch shape. Fixture ids now carry the 13 digit wall time (the ledger sorts and filters by id), machine/pid/reason added, `read` returns `{batch,rows}`, a damaged row ends the batch (strict read fails), oracle sorts by id. 4/4.
- Adopt: a rerun after `reported` threw `already-joined`, which broke `join --adopt` rerun (command test) and `relocate` continuing after a crash. A finished adoption now answers with its stored report (idempotent). Adopt 43/43 with relocate.
- `restart-directive.ts`: the dry import guard refused the swap because the temp worktree had no supervisor; the test now has one.
- `🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` removed: it tested `resolveHeldV1`, which does not exist; the module is superseded by `🧯️delete-breaker` (`🔗️replica.ts` has the same scenarios). The old module `🪤️deletion-guard` itself is now unreferenced (suggest DG retires it).
- Python-oracle tests that spawn `python3 -I` with the 5 s default timeout (durable, supervisor, converge, edit-health oracle) failed only under load 40; green when run alone.

## SW: request (needs ring logic, not touched)
Held stale puts never converge the publisher. `holdStalePuts` (replica `🟦️.ts`, ring verdict) drops the put before the fold, so
- no receiver marks `stales` / emits `stale-republish` / re-asserts its head with a fresh hlc (the pre-ring convergence), and
- the publisher keeps its own put (its hlc is newer than the head) while every receiver holds it: permanent tree + manifest divergence.
Evidence: chaos seed 10 (`SEMIO_CHAOS_SEED=10 SEMIO_CHAOS_MACHINES=3 SEMIO_CHAOS_STEPS=25`): g1-m02 chmods `d1/d2/sp ace.txt` (mode-only put, sha == base == older version) while the head moved; server and g1-m01 hold it (`held-stale.jsonl`), m02 ends with the old bytes + x, others the head. The same shape is the three red `⚖️clash` tests (`06:14 incident` x2, `reads the newer content and the stale republish in one batch`): tree divergence on `inc*.txt`, no `stale-republish` event. Needed: when a put is held by the ring, the holder re-asserts the head (state set to the held put with unknown stamp, as `keepNewer` does, clock merged with the held hlc) so a fresh-hlc republish of the head overrides the publisher, or the publisher learns of the hold; plus the Rust twin in the engine.

## Not mine (left red)
- `🚒️edit-health` TS lane: `editHealthTypescriptMegabytesV1` returns 4608 on an empty store, test expects the gate default 2048; the `capacity`/`typecheck` oracle tests time out under load. Capacity lane.
- `🧪️tests/🌿️git.ts` NFC/NFD test: ends on the decomposed bytes, expects the carried composed ones; case-guard / `variantOf` path (FV).
- `🗺️topology` `unresolved peer hosts ... STORE_ORIGIN: unbound variable` (provision script), unrelated.

## Verification
Final run of the touched files from the repo root: see the end of this file.

Final run of the touched files (canary, older-copy, echo-revert, trust, restart-directive, ledger, adopt command, relocate, deferred-sweep, backlog, watch-ignore, entry, topology) from the repo root: 161 pass, 1 fail (the unrelated STORE_ORIGIN provision-script test). Still red elsewhere: clash x3 and chaos seed 10 (SW), edit-health gate x1, git.ts NFC/NFD x1.

## Round 4 (coordinator follow-ups, 12/11)
1. Edit-health 4608 vs 2048: kept 4608. The two specs disagree (host-capacity gate default 2048; typecheck policy `compiler.heap.minimumMegabytes` 4096 + child start 512); the lane runs the compiler with a 4096 MB heap and `runEditHealthGrantV1` refuses a grant below that floor, so a 2048 MB cold reservation would admit a compiler that cannot run. Four peer tests in `typescript-memory.test.ts` pin 4608 as well. Aligned the three older expectations (`🟦️.ts` cold test, `🔣️capacity.json`, `🐍️capacity.py`, reserved grant) to 4608; no Rust twin exists for this sizing. Reverse the decision by changing `editHealthTypescriptBudgetV1` and those fixtures together.
2. `STORE_ORIGIN: unbound variable`: the topology test harness did not define the variables the real script derives before `fleet()` runs. `fleet()` in `🥾️provision/🐚️.sh` now refuses with an explicit en/de error naming STORE_ORIGIN, NFS_HOST and the `SEMIO_FLEET_GROUP`/`SEMIO_FLEET_STORE_ADDRESS` re-run; harness defines them; provision test asserts both texts. Topology 78+, provision 23 green.
3. Spawn timeouts: shared constant `testTimeoutMillisecondsV1` (120 s) set with `setDefaultTimeout` in the bun test preload (`🧹️scratch/📜️script.ts`), so every test, including every python3 oracle, starts above bun's 5 s; a file that needs more keeps its own. Verified with a 6 s test.

## Clean pass (108 replica test files, repo root, 4 parallel lanes, load ~38)
873 pass / 10 fail in the pass; 6 of the 10 (apply-stall, typescript-memory real child, edit-health x2 fixed after the pass, open-stall, agree) pass on rerun (81/0). Open: `🧓️stale-ring.ts` 3 fail (SW, ring in flight), `🌿️git.ts` 1 fail (FV NFC/NFD). Net 883 tests: 879 pass, 4 fail. Not in the pass: clash x3 and chaos seed 10 (SW).
