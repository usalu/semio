# RS84 result (final, 17:40, 12/06)

## State at the last full precheck (17:36)
OK: LFbroker, LFwarden, MM2a3, MM2b3, MM2c4, MM1a7, MM1b7, MM1d4, MM1e10, MM1c-a10, JH2b10, HR2b2j (linear chain order, deps now set: MM1b7 after MM1a7, MM1d4 after MM1b7, MM1e10 after MM1d4, MM1c-a10 after MM1e10, JH2b10 after MM1c-a10, HR2b2j after JH2b10), A1n, A2g, G1o, H478h, H461j, CM1d, RT1h, JH2a8, MM1h1e.
Not OK:
- GI1k, LB1e: blocked by TG10, FX18h, GVF1c, FS1b (not landed). GI1k has 3 real conflicts (land gates retry/repeat, land tests, land overlay guard) that need the blockers' content first.
- FX9d: startup@FX7, upstream FX7/LT2d/JH1e conflict (SI1g is not mine). Not blocking the chain any more.
- F3b1b..F3b7b: the whole F3b chain conflicts again because F3k landed (bridge, writer, equation files). Needs one ordered --tip pass F3b1b, F3b2b, F3b3, F3b4b, F3b5, F3b6b, F3b7b. F3b7b itself passed its scratch cargo check earlier (before this churn).
- MM1d1, MM1f1: MM1d1 adds `daemons/🟦️.ts` and its schema as new files, but live has a newer and different version (live: 202 lines, `sample`/`runs` ports; stage: 159 lines, `lsof`/`ps` ports). MM1d1 looks superseded by landed work. Decision needed from the owner: drop MM1d1 and MM1f1, or rewrite them on live's version. I did not drop them.

## Merges and fixes done in this round
- MM1 chain: every stage re-merged onto the simulated tip in order. Hand resolutions: ledger/ticket/diagnose import lines, `capacity run` help lines (kept `--queued-since`), `+rawCredit` admit line together with `sessionLimited(waiter)`, `CapacityCommandContextV1` token merge (`onChildStart` added, `historyRoot` dropped), docstring of the host sample (kept both sentences), take-live for the pure-move hunks.
- FX9d (authority over blockers): 7 conflict hunks were moves already done in live (registry language, admission waits block, taxonomy import, unit-waits path, command imports, door main, test-file workspace); took live's. Then one more hunk in the capacity command (live dropped the `historyRoot` branch).
- MM2a3: ported the stage's `invocation` field and `sourceSizeMatchesV1` into live's `📒️learned-peaks/🟦️.ts` (live moved the types there) and updated the import and re-export in admission.
- F3b7b earlier: three facade-only conflicts resolved by migrating the tip content; four Cargo.lock conflicts resolved as a set merge (stage leaf crates plus live's `semio-framework-trace`).
- F3b1b, F3b2b, F3b5: pure facade-migration conflicts resolved by taking live and migrating (not re-verified after F3k).
- MM1h1e companion test: live's new seam path plus the stage's `pattern` import.

## MM2c4 failures that also fail on live
- Broker, 3 tests (grant starts at once, host spare holds a second unit, head unit bigger than the budget): the tests assumed a warden at `danger` still starts a unit that fits its grant. Live code (`availableAdmissionV1`: `granted` requires not shedding) and the language-agnostic fixtures say a warden at `danger` sheds. Stage `~/semio-wave-sp/1206/RS84/LFbroker`: test default is a non-shedding `guard` warden. 24 of 24 pass with it. Queued at the head.
- Warden jsonschema test: built one validator per record (0.19 s each, over 60 s). Stage `LFwarden`: one validator per record kind, 3 s. Queued at the head. The warden swap test passes on live now.
- Jobserver (3 failing tests, plus 2 skipped after the first): same on the unmodified baseline. They run `repo cargo build` inside a stage overlay (549 s), then abort with `Original Repo build caller required`. Harness/environment failure, not a code defect; not fixable from a test file. Needs a native `repo test` run with the original caller.
- Storage shard: fails on the baseline too, with an allocated-bytes value 16384 higher than the oracle's value (5632000 vs 5615616): a one-page drift of the image on this APFS volume between the two measurements. Not staged (relaxing the equality changes the law).
- host-capacity `deferred disk relief` and two `repo capacity status` tests: timeouts at 5 s under load; they pass on live when run alone.
- JH2a8 proof: the 3 failures were in the sandbox tests of a proof closure that mixed an older landed schema with live; the sandbox tests pass on live (23 of 23). The named job tests passed.

## Risks
Cross-lane edits (backups in ~/semio-wave-sp/1206/RS84/*.old): H447i, H440j, H445A0q, FX9d, A1n, G1o, H478h, A2g, MM1*, JH2b10, MM1g-a9r, CM2a2, F3b stages. CL4b2 cleared by itself after RT1h became OK.
The queue churns by the minute (F3k landed in this round and flipped the F3b chain); every OK above is a snapshot.

## Round 3 (18:30-19:05)

- Urgent chain JH1e, SI1g, LT2d, FX7, FX9d, FF1a, FF1c and LK1a: all OK at the last precheck (resolutions: SI1g `recentMs`, LT2d catalog `effect`+`needs`, FX7/FX9d startup budgets summed, FF1a job `bound`).
- F3b chain (F3f..F3b7b) and F1a3: OK; `🌎️hub/Cargo.lock` dropped from the stages because live no longer has it.
- MM chain re-merged in order (A2g, MM2a3, MM2b3, MM2c4, MM1a7, MM1b7, MM1d4, MM1e10, MM1c-a10, JH2b10, HR2b2j, RT1h): all OK. Hand resolutions: A2g/MM2a3 import line (live moved the waits import; keep the invocation import), MM1d4 `--json` line (helpers plus `orphanFactsV1`), JH2b10 `--json`-text line (both insertions), HR2b2j (reclaim functions of live moved into the stage's split `decision` file), RT1h (`phase("cli.action", .. action.call(..))`).
- MM1d1 and MM1f1 dropped from the queue (superseded by live's daemons module).
- LFbroker and LFwarden staged at the queue head.
- Not mine, still failing: H445A0q (CM4's stage, `no-base` on land, schema, batch, process-chain, tests), FX15b (RS83's, needs a rebase after FX7), GI1k and LB1e (wait for FX18h, GVF1c, FS1b).
- Environmental failures with no staged fix: jobserver baseline, storage shard (one-page drift).

## Round 4

- FX15b rebased after FX9d/FX7 (took the stage's hermetic child environment without the settle clock); precheck OK.
- Storage shard test (`🍎️image/🧩️shard/🧪️tests/🟦️.ts`, "two real shards are born lazily..."): the gap of 16384 bytes is neither page rounding nor allocated-vs-logical. The test compared the allocation the kick read at the end of shard A's cycle with an `lstat` taken after shard B's whole kick, so any later background write of the guest APFS to image A showed up as drift (flaky: 1 of 2 runs failed). Source fix: `kickNativeImageV1` now takes its final allocation sample after the disposal has settled (same settle poll as before the disposal, extracted as `settle`), failing-first test added in `👟️kick/🧪️tests`. Test fix: the shard test records, inside the port's `allocated` hook, the code's reading together with the Python oracle read at the same instant and asserts they are equal and that `afterBytes` is that reading; the equality is not relaxed. 3 of 3 runs green (32/32), kick test 13/13.
- Stage `LFshard` (queued after LFwarden), precheck OK. Live files were edited briefly to prove it and restored from HEAD.
- Jobserver harness limit left alone (CM4).
