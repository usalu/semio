# LIFT3: lift after the publish gate (14 Dec 2026, 05:54 to 06:16)

## Result in one line
m15, m03 and m12 were lifted through the probation path (designed by LIFT2) and each was retired again within 4 to 10 minutes. None of the three re-retirements was a stale or regressive put: all were legitimate local edits or deletes of the machine's own agent, which the probation rule and the watch detector cannot tell from stale ones. No worker is lifted now. m14, m08, m17 could not be lifted. The retirement audit log works.

## Preconditions (checked 05:54)
- Attest digest 7d073714cf26 and `publishGround: ok`: g1-server, m01, m03, m12, m14, m15. m08 (0931664537ce, no publishGround) and m17 (db35dbfcb9f7, none) not.
- Stale-put cause fixed in the daemon m03 and m12 run: the sealed binary of 7d073714 (`bootstrap/code/7d073714cf26.../files/bin/repo-darwin-aarch64`) contains `stale_base_floor_milliseconds` and no `stale_base_horizon` (RVT: horizon removed, floor 1775575189000). audit-puts since 04:00 on m03/m12/m15/m14 while retired: only `new path` puts (m03 47, m12 4, m15 3, m14 1). Note: retired workers still publish new paths (local agent files); that is the design (`retired_put_verdict`: new-path admitted).
- lift-check at 05:54: m15 all met (disk 17.0 GiB soft); m03 all met; m12 findings blocked by `failures` kind health (2) that cleared by 06:08; m14 not liftable (below).

## Per worker
| worker | lift | outcome |
|---|---|---|
| m15 | 05:55:06 probation | files 473k, sync false (rebaseline 0 to 356k rows, repair-register), 05:58:55 put of `...warden/tests/nested-grants/🟦️.test.ts` (new file of m15's agent, 3768 to 4451 bytes, base = its own head c20de00f) differs from head: receivers m03 and m12 retired it at 05:58:56 (probation, no autoLift). Then queue 9, disk 15.4 GiB (below the 16 GiB rule): not lifted again |
| m14 | not lifted | sync false, queue 2 blob-missing heads (`CLEAR-WORKFLEET-BLOCKERS/result-aut.md`, `result-wmb.md`, sha 76123a94 / 17a607b9; older versions, blobs gone; BLB2 re-judge did not clear them), manifest digest differs, health failures 2 |
| m12 | 06:09:08 probation | drained to sync true 06:14; 06:14:58 three DELETE events of `.git/refs/codex/turn-diffs/checkpoints/...` (local codex housekeeping, each with base = head); lift-watch detector `DELETE` re-retired at 06:14:59 (`sw-retire.ts g1-m12`) |
| m03 | 06:01:02 probation | 06:07:37 put of `...fable-people-poses/people.ts` (36210 to 48374 bytes, base = head f2478ca8, a staffage agent edit) and prove.sh differ from head: receivers m14, m01, m12 retired it at 06:07:39 |
| m08, m17 | not lifted | no new attest (below) |
| m01 | stays retired | attests 7d073714 and publishGround ok now, unreachable concern unchanged, not touched |

## Finding: probation breaches on every legitimate edit
`ProbationPutCase` (`probation_put_verdict`): any put on a path with a head whose sha differs from the head is refused and the origin retired. A put whose `base` equals the head is the causal successor (a normal local edit) and is refused as well. Three of three lifts of machines with a working agent breached within 10 minutes. Same for the watch detector verdict `DELETE`, which retires on a legitimate delete with base = head. Suggested product fix (needs a flight, not done): admit a put/delete whose `base` equals the head sha (and whose stale-base evidence is clean), refuse the others; same for the watch. Until then probation only fits machines without a local agent. A plain `undo` plus the watch is the other way; I did not use it (not the designed path, and the watch only retires after the put is published).

## m08: why it does not attest (not solved, narrowed)
- Daemon pid alive, health code 7d073714cf26, failures 0, boot program 39 (floor 41), `attesterReady`, store writes of activity/converge/sidecars/mesh fresh every second. Last attest.json is 13 Dec 21:30 (daemon 09316645).
- Since daemon start (03:34, again after my `restart-replica` at 05:58:33, pid 56542 to 91700): `activity.json` stage pause done 0 of total 1,100,000 constantly, `resync` rebaseline true, resynced false. `refold_progress` returns (seed.rows, max(rows, 1,100,000)) while a seed from the newest snapshot runs (`seed::start` thread, `read_newest_snapshot`): so the seed has read 0 rows for 2.4 hours and again 3 minutes after the restart; m12 and m15 pass this stage in minutes. Checkpoint 241 MB is written after restart.
- Therefore the likely cause: the snapshot read of m08 never delivers (stuck or failing and retried), and the attester writes nothing while the register is not built. The exact reason is on m08 (no gate verb reads its log, no `fleet run` operation for it); needs the daemon log of m08 or a verb. Not proven why the attester stays silent during a seed (m12 attests during its compare).
- m08 `wants.json` still asks the two blobs of m14.

## m17
Gate status: `blocked` read of `/Users/ueli/Documents/semio/.cache/f/boot/beat.json`, no answer within 25 s, no daemon status, disk 60 GiB, boot 40. Same permission-prompt/iCloud hold as WRK found; needs a person on m17. Attest 4.7 h old (db35dbfc).

## Retirement audit log (RVT2): verified
`origins/<o>/retired.audit.jsonl` exists for m03, m12, m15 with rows from both writers: TS tool `sw-retire.ts` (kind `probation` with code digest of the TS module, kind `retire` for the watch re-retire) and the Rust daemons of the receivers (kind `retire` with the daemon binary digest 32bf6139... / a07efc6f9e70, by = the receiving origin, reason `probation: a put of ...`, no `autoLift`). Rows: m15 probation 05:55:06, retire 05:58:56 (m03, m12); m03 probation 06:01:02, retire 06:07:39 (m14, m01, m12); m12 probation 06:09:08, retire 06:14:59. This also answers the 19:13 mystery shape: every lift and retire is now attributable. Not exercised: kind `lift` (`sw-retire.ts undo`) and `arm`; I did not run undo or arm. Observation: one breach writes one row per receiving daemon (2 to 3 rows).

## State at 06:16
All of m03, m12, m15, m14, m08, m17, m01 retired. No watch running (the three ended with their re-retirement). Scratch (watch logs) deleted.
