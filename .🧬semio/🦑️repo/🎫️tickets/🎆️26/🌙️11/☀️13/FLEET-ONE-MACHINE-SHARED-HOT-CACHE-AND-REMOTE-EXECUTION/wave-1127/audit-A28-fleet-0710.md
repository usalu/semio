# A28 audit: fleet state at 07:10 (12/01), after 12 landings

Snapshot 07:08 to 07:10 CET. Sources: `repo fleet status --json` (summary, workers, findings, fleet sections), `S/origins/<o>/ready.json` (state, updatedMs, refusal, reason), `S/origins/<o>/ready-log-*.txt` (last 60 min), `S/origins/g1-server/{attest,converge,pool,refused}.json`, `T/🗑️generated/H403/train.log`, `W/coordination.md` (LANDED and READY lines, wave-1201 table), `W/audit-A27-fleet-after-H415.md`, `hdiutil info`, `uptime`, `df`.

## Verdict

- **Not Ready. 6 of 16 worker origins are Ready (g1-m01, m04, m06, m10, m11, m13).** That is the same set as A27 (04:10, 6/16), and -1 against A25 (01:20, 7/16). Twelve landings since 01:15 have not moved the count.
- **Why Ready is stuck:** the two remaining Ready blockers are still not landed. (1) Memory-grant refusals `plan-grant-unfundable` (H416 chain, 80 hits on m03, m08, m11, m13, m16). H416 was refused at 07:05 and H425 reported a rebase conflict at 07:09; repair H426 is restaging it. (2) Partial dependency links `Complete qualified current dependency links required` (H409, 16 hits on m02, m12). H409 is still red (06:55 "NOT FIXED"); H427 owns it.
- **Coordinator is overloaded:** load 72.2 / 58.7 / 54.7 (1/5/15 min) on 10 cores; swap 10.4 of 11.3 GB used (824 MB free). It has no lane.
- **Regressions from landed stages: none found.** No "Current Graph record format" refusals in the last hour (H408). No live typecheck reds named (H412). Attached images are 21, below the 32 cap (H405). The remote-cache message `owner pool: the fleet cache did not answer` still appears on g1-server (H410, landed 06:34). I could not tell from files whether H410 is adopted there, so it is marked "check", not "regression".

## OPEN-NO-LANE (ranked by dev-speed impact)

1. **Coordinator load and swap (g1-server).** Load 72 on 10 cores, swap 92 % used, `memory.spareMegabytes` -6094, 56 active claims, 1 running scheduler job (pid 92856, inference 3811/5149, eta ~85 min, under-reserved: uses 15090 MB against 2764 MB admitted). Every gate and land check is slowed by this. No lane owns it.
2. **Stale cargo pid 24443 on the coordinator.** `repo fleet status` lists it as `running`, `who: -`, `what: cargo`, age 445016 s (about 5.1 days). It holds capacity and load, and nothing I read says who owns it. Needs an owner decision (kill is not my call here).
3. **g1-m04 (linux): deterministic workspace failure.** `Native terminal manifest bound exceeded`, raised 4 times in a row (reference c8c5e99e) and logged as deterministic in `ready-log-workspace-failed.txt`. It is `ready: true` but refusal `stage-failed`, retry count 7. Its adopted digest is 51e42b…, not the majority f445…, so it is also not on current code. No lane mentions this message.
4. **g1-m05 (windows): offline on old code, one command running for hours.** ready.json is fresh (10 s), but stage `tools` has `[repository:command] still running after 6199 s`. Digest 275e12… is old. Same open item as A27 #1, still with no lane. One of 16 workers is not usable.
5. **g1-m09 absent.** Only `fleet-auth.json` in its origin folder, no ready/attest/refused records, fleet state `absent`. Open since at least A27 #2. No lane.
6. **Worker memory and swap.** m02 9.0 GB swap (55 %), m04 7.5 GB (47 %), m14 5.4 GB, m16 5.2 GB, m13 6.0 GB; warden overhead and interventions on m01/m02. H424 cut warden tick cost (landed 05:22) but there is no lane for swap pressure itself.
7. **Stage process killed without an exit record (g1-m10, pid 91086).** The log says "a SIGKILL from a person or a program, the system under memory pressure, or a restart". Likely memory pressure. No lane.
8. **g1-server remote cache (pool).** `pool.json` (07:09): state idle, `lastError: owner pool: the fleet cache did not answer`, reason `nothing-fits` (needs 853 MB, 0 MB free above the 4096 MB floor). m01 counters show `upload-failed` 14685 and `upload-expired-down` 7856. H410 covers the remote-cache herd, so this is "check" (not adopted yet, or still down), not an uncovered lane.

## Live blocker census, last 60 min (06:08 to 07:08)

Excluded test-pollution text: `boom`, `secret implementation detail`, `different`, `ts.preProcessFile is not a function`.

| Class | Origins | Hits (60 min) | Covered by | Status |
|---|---|---|---|---|
| `plan-grant-unfundable` (slice load > broker grant) | m03, m08, m11, m13, m16 | 80 | H416 (funding decision), H418 (server plan producer), H420, H422, H428 | Queued. H416 refused 07:05, H425 RED 07:09, restage H426. None landed. |
| `Complete qualified current dependency links required` | m02, m12 | 8 (16 in a 50 min tail) | H409 (dependency links), H427 (finish H409) | Queued but stuck. H409 "NOT FIXED" 06:53 (reading test changed-link). |
| Capacity waits, "not enough free memory" / "holds its share" | m08, m10, m11, m15, m13 | several | H416, H422, H428 (plan memory); H407 landed for the wait-line spam | Covered by queued stages. m11 logs still show repeated wait lines. |
| Slice worker grows past plan cap ("cut smaller") | m15 (4228 MB > 3510 MB) | 1 | H416, H422 | Covered by queued stages. |
| `memory-low` refusal, 176 attempts | m02 | (state) | H416 | Covered by queued stage. |
| `Native terminal manifest bound exceeded` | m04 | 2 | none | **OPEN-NO-LANE** |
| `[repository:command] still running after 6199 s` | m05 | (state) | none | **OPEN-NO-LANE** (A27 #1) |
| SIGKILL of stage process (pid 91086) | m10 | 1 | none | **OPEN-NO-LANE** |
| Cache `did not answer` / upload-failed | g1-server, m01 | multiple | H410 (landed 06:34) | "check": adoption not verified |
| `changed on the live tree while it ran` | m03, m04, m08, m11, m16 | 7 | none needed | Informational snapshot notice, not a blocker. |

Regression check on landed stages: H408 (graph record format), H412 (typecheck reds), H405 (image cap, 21 images), H407 (wait-line spam): no evidence that any of them failed to fix its class in the last hour. H410: see "check" above.

## Coordinator g1-server

- Load 72.17 / 58.69 / 54.73 (1/5/15 min), 10 cores, uptime 5 d 54 h.
- Swap 10440 MB used of 11264 MB (824 MB free).
- Memory: 8982 MB available, floor 4096 MB, spare -6094 MB, pressure `normal` in the fleet summary, `warn` in the finding for the host.
- Attached images: 21 (`hdiutil info | grep -c image-path`), policy max 32. No full images.
- Disk: boot volume 139 GiB free (9 % of 926 GiB). `/System/Volumes/Data` 85 % used, 139 GiB free. Fleet storage: host free 149 GB against a floor of 16 GB.
- Land train (`T/🗑️generated/H403/train.log`): runner H425 (took over from H403 at 04:15). Landed since 01:15: H412, H405, H390, H408, H407, H415, H417a, H414, H424, H419-schema, H410 and H397 (12, per coordination line 07:08). Last events: 07:05 H416 refused (2 problems); 07:05 H400c started; 07:09 H425 RED H416 (rebase conflict, H426 restaging).

## Per-origin table (07:08 to 07:10)

Ready = `ready.json` `ready`. Heartbeat = age of `updatedMs`. Stage age = time since the last ready-log write (proxy; exact stage start is not recorded on disk). Digest = `ready.json` `digest` (majority f445… = current worker code; A27 majority was 8c779803).

| Origin | Ready | State / stage | Adopted digest | Heartbeat | Stuck / notes | Source |
|---|---|---|---|---|---|---|
| g1-server | no ready.json | coordinator | attest code 0ed24cdd | attest 07:09 | load 72, swap 92 %; pool `did not answer`; stale cargo pid 24443 | attest.json, pool.json, sidecar-code.json, fleet summary |
| g1-m01 | yes | ready, workspace (refreshing) | f445 | 1 s | warden cancelled foreign-git-read 5x in 15 min; workspace-failed 05:56 | ready.json, fleet workers |
| g1-m02 | no | waiting, dependencies, memory-low | f445 | 3 s | 176 attempts; "Complete qualified current dependency links" (H409); swap 9.0 GB | ready.json, ready-log-dependencies.txt |
| g1-m03 | no | running, workspace (adopted) | f445 | 5 s | last unfundable 05:16 (slice 2038 > 1536 MB); log fresh | ready.json, ready-log-workspace-failed.txt |
| g1-m04 | yes (refusal stage-failed) | ready, workspace failed, 7 attempts | 51e42b (old) | 2 s | `Native terminal manifest bound exceeded` x4 (OPEN); swap 7.5 GB | ready.json, ready-log-workspace-failed.txt |
| g1-m05 | no | running, tools (previous-failed) | 275e12 (old) | 10 s | `still running after 6199 s` (OPEN); stale tree | ready.json, ready-log-tools.txt, fleet workers |
| g1-m06 | yes | ready, workspace (refreshing) | f445 | 5 s | none | ready.json |
| g1-m07 | no | running, workspace (adopted, 22 attempts) | f445 | 1 s | none in last hour | ready.json |
| g1-m08 | no | running, workspace (adopted) | f445 | 32 s | last unfundable 05:14 (3323 > 2640 MB); queued capacity request 153 s | ready.json, ready-log-workspace.txt |
| g1-m09 | no | absent | none | none | no ready/attest/refused records; fleet `absent` (OPEN) | origins/g1-m09 |
| g1-m10 | yes | ready, workspace (refreshing) | f445 | 7 s | SIGKILL of stage pid 91086 (OPEN); run-many grow; capacity wait 52 s | ready.json, ready-log-workspace-failed.txt |
| g1-m11 | yes | ready, workspace (refreshing) | f445 | 4 s | capacity waits 122-239 s ("holds its share"); spam lines | ready.json, ready-log-workspace-stalled.txt |
| g1-m12 | no | backoff, dependencies, stage-failed, 69 attempts | f445 | 1932 s (32 min, stale) | "Complete qualified current dependency links" (H409); offline in fleet summary | ready.json, ready-log-dependencies-failed.txt |
| g1-m13 | yes | ready, workspace (refreshing) | f445 | 14 s | memory guard level; swap 6.0 GB | ready.json, fleet findings |
| g1-m14 | no | running, workspace (previous-failed) | f445 | 12 s | swap 5.4 GB; stalled 16 min | ready.json, ready-log-workspace-stalled.txt |
| g1-m15 | no | running, workspace (adopted) | f445 | 6 s | slice grew 4228 > 3510 MB, cut smaller; guard level | ready.json, ready-log-workspace.txt |
| g1-m16 | no | backoff, workspace, stage-failed, 25 attempts | f445 | 31 s | `plan-grant-unfundable` 3962 > 3439 MB (H416); swap 5.2 GB | ready.json, ready-log-workspace-failed.txt |

Ready delta: A25 (01:20) 7/16, A27 (04:10) 6/16, A28 (07:09) 6/16. Same six origins as A27. A25's seven were not re-checked in this pass.
Adoption delta: 13 of 16 workers are on digest f445… (A27: 15 of 17 on 8c779803). m04 and m05 are on old digests. m09 has no digest.
