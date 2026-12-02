# 🔎 Audit A25: Worker Blockers Inventory, Wave 9 (12/01 ~01:20)

Read-only audit. Sources: `repo fleet status --json` (run at 01:2x 12/01, saved to the A25 scratchpad), `S/origins/*/ready.json`, `refused.json`, `ready-log-*.txt`, `service-failure-*.txt`, `W/worker-feedback-wave-8.md`, `W/status-1130-progress.md`, `W/coordination.md` (line 950 onward), `T/landings.md`, `W/result-*.md`. Age figures are measured against `ready.json` `updatedMs` at audit time.

Short answer: the live fleet has 7 ready workers (m01, m04, m06, m10, m11, m13, m16), 6 working, 2 offline (m05, m15), 1 absent (m09). Four blocker families are still visible on live workers and have no lane: the graph record-format failure (new, 12/01 00:34 to 01:17), the dependencies re-run loop on a missing runtime provider (m02, m12), the BUILD_OWNER_FAILED family (last log 11/30 10:37), and the cold-rebuild cost after digest changes. All lanes that were open at 20:52 (H380 train) were restaged or are in flight under the 01:20 wave (H403 to H407). Their status is unchanged by this audit.

---

## 1. OPEN-NO-LANE blockers (ordered by dev-speed impact)

| # | Blocker | Live evidence (still on fleet?) | Sources | Why no lane |
|---|---|---|---|---|
| 1 | **Graph record format refused**: `Current Graph record format required; run repo-cache-reset:cache-reset-graph`. Workspace stage fails, then backs off. | YES. m16 ready, `stage-failed` in workspace (log 12/01 01:16). m08 backoff, `stage-failed` (log 12/01 01:17). m07 log 12/01 00:34 (not in current ready state). m11 log 11/30 19:19. | `S/origins/g1-m16/service-failure-56c061ee.txt`, `S/origins/g1-m08/service-failure-56c061ee.txt`, `S/origins/g1-m07/service-failure-56c061ee.txt`, `S/origins/g1-m11/service-failure-56c061ee.txt` ("unexpected failure 8 times in a row"). | grep for "record format" finds only unrelated older lines (`W/coordination.md:176`). H383 (bounded graph read, landed 18:22, `T/landings.md:10182`) is the nearest change; causal link not established. Needs a reset on each worker, or a lane that makes the stage self-heal. |
| 2 | **Dependencies stage loops on a missing runtime provider.** `Required declared runtime provider missing {"package":"@semio-tech/print","range":"workspace:*"}`. Each tools failure re-arms a dependencies re-run; the re-run state is in memory and is lost on sidecar restart. | YES. m02 dependencies `stage-failed`, attempts 163, tail in `bun:dependency-storage` (log 01:09). m12 dependencies `stage-failed`, attempts 59 (log 01:16). | `S/origins/g1-m02/ready.json`, `S/origins/g1-m12/ready.json`; `W/result-H396.md` "Real causes" 3 and "Open items" 1 (the fix is named there, not staged). | Only mentioned as an open item inside H396's result. No lane owns it. |
| 3 | **Cold full rebuild per worker after each digest change.** 16 workers started the workspace stage together at 10:36-10:37. Successful runs cost 1623-3310 s. Failed runs are repeated from zero (`restoredLocal` 0 in most retries). Remote cache `192.168.178.70:6094` was unreachable for m04, m11, m16. | Partly. Live ready/working workers are still re-running workspace (m03, m07, m14, m16). | `W/result-H396.md` "Real causes" 4 and "Open items" 2 (stagger, partial-unit store, cache address). H398 and H400 cover cache waits and churn only, not staggering or partial storage. | Staggering the first run per origin and storing partial units are not in any lane. |
| 4 | **BUILD_OWNER_FAILED** (`invalid build.closure.provider-generated-import {"port":"cargo-workspace","targets":"@semio-tech/ui-rs:generate"}`; `Build owner workspace cannot be inferred`; `3 build owners cannot be inferred ... @semio-tech/norm-din4108 [invalid]`). | NOT in current ready.json tails. Last log writes: m15 11/30 10:37, m01 11/30 10:29. Earlier m02, m07, m12, m14 (11/27). Recurrence unknown. | `S/origins/g1-m02/service-failure-68668396.txt`, `S/origins/g1-m02/service-failure-5f3a6227.txt`, `S/origins/g1-m14/service-failure-c108a3ff.txt`, `S/origins/g1-m14/service-failure-8cae88fb.txt`, `S/origins/g1-m01/service-failure-5014cec7.txt`, `S/origins/g1-m15/service-failure-9d178463.txt`. | `grep BUILD_OWNER W/coordination.md` returns 0. The only landing mention is wave 1125 (`T/landings.md:8830`, typed-fixture route). |
| 5 | **Plan memory grant overrun.** Variants: `graph-plan needs at least 2048 MB, but the enclosing grant holds 768 MB` (m07, m03); `plan-grant-unfundable: slice load measured 2962-5298 MB, broker can give at most 2132-4446 MB` (m08, m10, m11, m15); `Slice load grew past the memory it was granted` (m04, m06, m08, m10). | Not in current tails. Logs for m08 and m15 are recent but the stage was restarted after the H383 landing. | `S/origins/g1-m07/service-failure-3f021e7c.txt`, `g1-m03/service-failure-b930a1d7.txt`, `g1-m08/service-failure-6b111d7e.txt`, `g1-m10/service-failure-d8453640.txt`, `g1-m11/service-failure-5c04e0a5.txt`, `g1-m15/service-failure-3f9e9c9a.txt`, `g1-m04/service-failure-bfaed18c.txt`, `g1-m06/service-failure-bf17bf87.txt`. | H383 (bounded read) landed (`T/landings.md:10182`) and addresses the graph-plan budget. The "grew past the grant" case and the grant-vs-broker mismatch have no lane. Verify after the next workspace run. |
| 6 | **Closure proof stamp mismatch**: `Closure reference proof leaf changed`; `Closure proof leaf descriptor stamp mismatch (ctimeNs)`. | Not in current tails. | `S/origins/g1-m02/service-failure-cda1a84b.txt` (11/29 16:21); `S/origins/g1-m07/service-failure-28a8aaa9.txt`. | No lane. |
| 7 | **Unclassified slice and script faults**: `Cannot find module '/Users/ueli/Documents/semio/...'` (Slice worker exited with code 1); `job is not a function`; `TypeError: ts...`; `Original Script process terminated`. | Not in current tails. | `S/origins/g1-m12/service-failure-984cb17b.txt`, `g1-m13/service-failure-b59066ee.txt`, `g1-m13/service-failure-7bdd76ff.txt`, `g1-m03/service-failure-947f25d7.txt`, `g1-m03/service-failure-4424fb20.txt`, `g1-m12/service-failure-fc05716a.txt`, `g1-m14/service-failure-a4605e03.txt`. | No lane. |
| 8 | **Windows (m05) module resolution and build faults**: `BUILD_SOURCE_UNPARSEABLE` with `Cannot find module 'C:\semio\...\typescript...'`; `Private Nx engine import missing`; `Slice worker exited with code 1`. Windows code has not been executed since 11/30. | Machine offline (see 2.2). | `S/origins/g1-m05/service-failure-55afe81b.txt` (11/27 20:55), `g1-m05/service-failure-cbec67e0.txt`, `g1-m05/service-failure-39b8d8a6.txt`; `W/coordination.md:793` ("Windows code unexecuted"). | No lane for Windows path resolution. |
| 9 | **Later-wave worker proposals**: editor behind one boundary and split Draw/CAD/requester wasm; browser-mirroring native harness; stable UI test contracts; generated test client; loosened-assertion audit; `acceptance.sh` as repo target; graph-free build as repo target; Windows content-addressed cache; `run`/`run-many` frozen snapshot follow-up. | Not applicable (design work). | `W/worker-feedback-wave-8.md:9` (run/run-many follow-up), `:40-42` (later waves). | Explicitly deferred in wave 8. Low dev-speed impact now. |

---

## 2. Fleet readiness (live, 12/01 ~01:20)

### 2.1 Per origin

Source columns: `ready.json` for the worker, `refused.json` for refusal history, fleet status `workers.rows` for stage and attempts. `hb` is the age of the last `ready.json` update.

| Origin | Ready | Stuck in stage | Refusal / reason codes (live) | hb age | Notes and sources |
|---|---|---|---|---|---|
| g1-server | n/a (server, no `ready.json`) | n/a | fleet attention `refusing`, `no-headroom` | n/a | `S/origins/g1-server/refused.json`. Not a worker. |
| g1-m01 | yes | none | none | 111 s | Historic `BUILD_OWNER_FAILED` (11/30 10:29). `S/origins/g1-m01/ready.json`. |
| g1-m02 | **no** | dependencies (exit 1, attempts 163) | `stage-failed`; provider loop (blocker 2); `backoff`, `tree ok`, swap 6997 MB | 30 s | warden cancelled 9 ops in 15 min. `S/origins/g1-m02/ready.json`. |
| g1-m03 | **no** | workspace (`adopted`, attempts 8) | `adopted`; memory level `danger` (3321 MB available) | 4 s | warden cancelled ops. `S/origins/g1-m03/ready.json`. |
| g1-m04 | yes | none | none | 103 s | Historic `RunStart` and fetch faults. `S/origins/g1-m04/ready.json`. |
| g1-m05 | **no** | tools (`stalled`) | `stalled`; `tree stale` | 1043 s (offline) | `S/origins/g1-m05/ready.json`. Machine off, asleep or restarted (fleet finding `worker-offline-down`). |
| g1-m06 | yes | none | none | 38 s | `tree diverged`. `S/origins/g1-m06/ready.json`. |
| g1-m07 | **no** | workspace (`adopted`, attempts 20) | `adopted`; `tree diverged`; memory `danger` | 2 s | Graph record-format line 00:34 (blocker 1). `S/origins/g1-m07/ready.json`. |
| g1-m08 | **no** | workspace (`stage-failed`, attempts 5) | `stage-failed`, `adopted`; disk 23.96 GiB free (`worker-disk-low`); `tree lagging` | 26 s | Graph record-format (blocker 1, 01:17). `S/origins/g1-m08/ready.json`. |
| g1-m09 | **absent** | n/a | no `ready.json` | n/a | User action (section 2.2). |
| g1-m10 | yes | none | none | 11 s | `S/origins/g1-m10/ready.json`. |
| g1-m11 | yes | none | none | 29 s | Graph record-format last 11/30 19:19 (historic). `S/origins/g1-m11/ready.json`. |
| g1-m12 | **no** | dependencies (exit 1, attempts 59) | `stage-failed`; provider loop (blocker 2) | 9 s | `S/origins/g1-m12/ready.json`. |
| g1-m13 | yes | none | none | 5 s | `S/origins/g1-m13/refused.json`: `ENOSPC` refusal in history. |
| g1-m14 | **no** | workspace (`adopted`, attempts 1) | `adopted`; disk warn | 5 s | `S/origins/g1-m14/ready.json`. |
| g1-m15 | **no** | workspace (`previous-failed`, attempts 3) | `previous-failed`; heartbeat 8.2 h old; replica 19246 events behind | 29524 s (offline) | `S/origins/g1-m15/ready.json`. |
| g1-m16 | yes (`refreshing`) | workspace (`stage-failed`, attempts 21) | `stage-failed`, `refreshing`; graph record-format (blocker 1, 01:15) | 1 s | Ready is kept during refresh since H396 (landed 19:02). `S/origins/g1-m16/ready.json`. |

Totals match `repo fleet status --json`: ready 7, working 6, offline 2 (m05, m15), absent 1 (m09). `fleet.attention` lists `refusing no-headroom` on g1-server, m02, m03, m08, m11, m14. m07 is `idle` with `pressure warn`.

### 2.2 Items that need a person (USER-ACTION)

- **m05 offline.** Heartbeat 17+ min, last record `running`, stage `tools`. Fleet finding `worker-offline-down`. Needs power, network, sleep check. Also needs the Windows Defender exclusion (`W/status-1130-progress.md:64-70`). Live status: still down.
- **m15 offline.** Heartbeat 8.2 h old, replica 19246 events behind (`repo fleet status` finding `replica-backlog`). Needs power or network check, then a replica catch-up.
- **m09 absent.** Run `wave-1125/prompt-g1-m09.md`, or provision it as g1-m17 (`W/status-1130-progress.md:68-70`). Live status: absent.
- **Host name duplicates.** Finding `worker-host-name-duplicate` for m03, m06, m13, m14, m15, m16 (all carry `uelis-mac-mini-2` or similar). Run `repo fleet hostname apply` on each machine. No lane found in `W/` or `T/landings.md` (`landings.md:8609` is the command, not a run).
- **macOS consent for fleet services** on each worker (Network Volumes, Documents). Listed as user action in `W/worker-feedback-wave-8.md:42` and `W/status-1130-progress.md:70`. Note: `W/result-H398.md` states the m04, m11, m16 cache warnings need "NO USER ACTION". Both claims exist; the audit cannot resolve which is current.
- **H378** waits for a Bash permission approval in the app (`W/status-1130-progress.md:65`).
- **m08 disk.** 23.96 GiB of 228 GiB free; cache images 126.55 GiB; largest consumer 76 GiB (fleet finding `worker-disk-low`). H391 s2/s3 landed; H393 (tool store outside images) is staged, not landed.

---

## 3. Status of every worker-reported blocker

Status key: LIVE-FIXED (name in `T/landings.md` or a coordination LANDED line), STAGED (stage path, landed or not), OPEN-NO-LANE, USER-ACTION. Items marked "still visible" were seen on a live worker in section 1 or 2.

### 3.1 Worker feedback wave 8 (`W/worker-feedback-wave-8.md`) and progress list (`W/status-1130-progress.md`)

| Blocker (worker words) | Status | Landing or stage evidence | Live |
|---|---|---|---|
| Fleet store full (507), builds refused | LIVE-FIXED | H253, H267, H279, H324, H367 (`status-1130-progress.md:9`); H391/s2 store-image cap exemption landed 18:33 (`landings.md` "H391-s2", `coordination.md:1041`). CAS now 53.7 GB used of 62.5 GB effective cap (fleet status, no overBytes). | no 507 seen in current tails |
| CAS never collected (fills in ~45 min) | LIVE-FIXED | H395 landed 18:04 (`landings.md:10176`, `coordination.md:1036`). A stopgap `cas-tick` loop was run by the 11/30 coordinator (`coordination.md:1025`). | n/a |
| Overlays are full copies (disk full) | LIVE-FIXED | H379 landed 16:12 (`landings.md:10167`, `coordination.md:1027`). | n/a |
| Test sandbox > 256-char paths | LIVE-FIXED | H366 (`coordination.md:937`). | n/a |
| Rust build cache silently off (wrapper > 2000 files) | LIVE-FIXED | H362 s2 (`coordination.md:923`). | n/a |
| Gates wait blind 600 s for a worker | LIVE-FIXED | H355 stage-2 (`landings.md`, 07:29, 16 files). Stages s1 and s3 are in the lane queue (section 3.2). | not verified |
| Rust gate skipped plugin crates | LIVE-FIXED | H351 (`status-1130-progress.md:15`). | n/a |
| Live-red tests block every landing | LIVE-FIXED | H363 baseline gate, 3 stages (`coordination.md:917,921`, `landings.md` H363). `repo land baseline` also in the queue (brief). | n/a |
| Land refused chained stages | LIVE-FIXED | H317 (`status-1130-progress.md:17`). | n/a |
| Concurrent edits void long builds; own lock writes | LIVE-FIXED | H332 landed 09:25 (`coordination.md:924`). run/run-many follow-up open: blocker 9. | run-many capacity lines still in logs |
| Identical builds run twice; no priorities | LIVE-FIXED | H333 landed 10:32 (`coordination.md:946`). | n/a |
| Crate size found only at landing | LIVE-FIXED | H340 landed 08:29 (`coordination.md:904`). | n/a |
| Logs inside replicated tickets; open-ticket output deleted | LIVE-FIXED | H336 landed 12:20 (`coordination.md:980`, `landings.md` "H374 H336"). | n/a |
| Graph read restarts / owner fact digests machine-bound | LIVE-FIXED | H337 wire landed 11:50 (`coordination.md:975`); H356 I/J landed 11:05 and 11:17. | n/a |
| Graph read 12 h, no resume, small plans wait | LIVE-FIXED | H383 landed 18:22 (`landings.md:10182`, `coordination.md:1040`). | partly (blocker 5) |
| m05/m04/m12 readiness loops | LIVE-FIXED for the loop; new loop on m02/m12 | H345 (10:18), H346 (10:27), H360 (10:47) (`coordination.md:945,946,949`). The provider re-run loop is still live (blocker 2). | **still visible** on m02, m12 |
| One agent's half edit breaks `repo` for all | STAGED | H381 sealed release, READY 15:5x (`coordination.md:1028`); not in `landings.md`. | n/a |
| Half-landed edits replicate; nobody knows who broke it | LIVE-FIXED (part 1) | H382 edit-health landed 17:35 (`landings.md:10170`, `coordination.md:1034`). H382/stage-2 READY 17:37 (`coordination.md:1033`), conflicted after H390 (`coordination.md:1037`), needs restage. | n/a |
| Replica conflicts silently lost | STAGED | H390 STAGED 15:45 (`coordination.md:1018`), RESTAGED on H399 20:4x (`coordination.md:1057`). Not landed. | n/a |
| Test timeouts count capacity waits | STAGED | H384 READY 15:35 (`coordination.md:1015`), RESTAGED H399 19:4x (`coordination.md:1053`), RED at 01:19 by H403 (`coordination.md:1072`). Not landed. | n/a |
| `repo cargo -p <crate>` unknown crates | LIVE-FIXED | H386 landed 18:46 (`landings.md:10191`). | n/a |
| Taxonomy missing `📜️run-record`, canonical Go build fails `undefined: RunStart` fleet-wide | LIVE-FIXED | `H396-go-run-record-member` landed 18:48 (`landings.md:10194`). Last `undefined: RunStart` in a log: m11, 11/30 17:07 (`S/origins/g1-m11/ready-log-workspace-failed.txt`). None after the landing. | n/a |
| Readiness flapping: a failed refresh evicts a verified worker | LIVE-FIXED | H396 ready-refresh landed 19:02 (`landings.md:10197`). m16 now `ready` with `refreshing`. | n/a |
| Warden pause instead of kill, measured claims, grant inheritance | STAGED | Warden chain and H339 rev 2 (`result-H339.md`, READY). Not in `landings.md`. | m02, m03, m12 warden events still firing (fleet finding `worker-warden-intervened`) |
| Orphaned cargo after parent dies | STAGED | H335 READY (`result-H335.md`), not landed. | n/a |
| Typed waits naming the stuck step (173 prose waits) | STAGED | H342 and H347 READY (`result-H342.md`, `result-H347.md`), not landed. | n/a |
| bim test crates 259 to 15 binaries; per-file Rust tests | STAGED | H334 (709 files, READY, `result-H334.md`), H369 stage A READY (`result-H369.md`). Not landed. | n/a |
| Fail-fast mount tests | STAGED | H331 READY (`result-H331.md`), H343 READY (after H331). Not landed. | n/a |
| Kill/decline ledger, per-agent identity, scratch dir | STAGED | H385 STAGED 15:4x (`coordination.md:1020`). Not landed. | n/a |
| Dependent test crates silently drifting | STAGED | H387 STAGED 15:5x (`coordination.md:1024`). Not landed. | n/a |
| Leased dev server per agent | STAGED | H389 STAGED 15:4x (`coordination.md:1019`). Not landed. | n/a |
| Fleet yields to release builds; overlay cleanup | LIVE-FIXED | H391 s1 (18:21), s2 (18:33), s3 (18:42) (`coordination.md:1038,1041,1043`). | n/a |
| Tool store outside disposable images | STAGED | H393 STAGED 15:37 (`coordination.md:1017`); bun, bazel, rust, Nx stay in the image. Not landed. | m08 disk still low |
| Debug / TEMPDIAG prints | STAGED | H341 rev 2 READY (`result-H341.md`), restaged H392 (`coordination.md:1008`). H388 NOT READY (`result-H388.md`). | n/a |
| Safe proof overlays (`repo land proof`) | STAGED | H349 READY (`result-H349.md`). Not landed. | n/a |
| Per-variant minimal launch | STAGED | H344 READY (`result-H344.md`), after H337 (landed). Not landed. | n/a |
| `repo test-file` ~100 s Vitest config load; dry-runs 6 min | STAGED | H394 STAGED (`result-H394.md`), RED at 17:25 (`coordination.md:1031`). H394b and H384b in flight. | n/a |
| Rust gate refuses big blast radius (> 400) | STAGED | H373 RESTAGED H399 (`coordination.md:1050`); RED 19:04 (`coordination.md:1048`). H355 s1/s3 and the r285 chain refused by load 19:25 (`coordination.md:1051`). | n/a |
| Fleet takes Rust gates (one-job need, zero-touch endpoint) | STAGED | H355 s1/s3 not landed (see above). | n/a |
| Fleet first, offload by default, learned capacity | LIVE-FIXED (stage 2) / STAGED | H355 stage-2 landed (07:29). Stage 1 and 3 STAGED. | n/a |
| Merge identical runs, priorities | LIVE-FIXED | H333, see above. | n/a |
| Measured memory reservations (2.6 GB asked, 0.5-1.4 used) | LIVE-FIXED (gates) / STAGED (warden) | H355 stage-2 (gates). H339 warden STAGED. | n/a |
| Crate size/memory budget at edit time | LIVE-FIXED | H340 (see above). | n/a |
| Compiler wrapper over 2000 files (cache off) | LIVE-FIXED | H362/s2 (see above). | n/a |
| Build output/logs outside the replicated tree | LIVE-FIXED | H336 (see above). | n/a |
| Overlay folders on full copies | LIVE-FIXED | H379 (see above). | n/a |
| Frozen source snapshots: run/run-many open | OPEN-NO-LANE | `worker-feedback-wave-8.md:9` marks run/run-many as open follow-up. | run-many capacity wait lines in logs |
| Raw debug prints (wave 8 H388) | STAGED | H388 NOT READY (see above). | n/a |
| Test sandbox 32-image cap leaked by dead owner pid 92302 | STAGED | H405 (sandbox sweep) in the 01:20 wave, no result yet. Stopgap sweep loop `T/🧰️scripts/sg-sweep/run.sh`. `/private/tmp/sg` is currently empty (0 entries), so the cap is not blocking now. | n/a |
| Land gates run on the coordinator, not fleet workers | STAGED | H406 (wave 1201), no result yet. Live workers refuse gates with `no-idle-machine` and `queue-timeout` (`repo fleet status` findings). | n/a |

### 3.2 Lane queue at 01:20 (from `W/coordination.md:1060-1073`, `W/brief-wave-1201.md`)

These lanes carry stages and are not landed. Each entry lists the stage, its state, and the live red it hit most recently.

| Lane | Stage | State | Latest event |
|---|---|---|---|
| H397 | baseline-aware typecheck gate (`scratchpad/H397/stage`) | READY 19:54 | RED 01:19 (rebase conflict in `land/🔬️gates/🟦️.ts`), repair partner H404 (`coordination.md:1071`) |
| H384 | test budgets count running time (`scratchpad/H399/H384`) | RESTAGED 19:4x | RED 01:19 (rebase conflicts), H404 (`coordination.md:1072`) |
| H400 | cache server churn (`scratchpad/H400/stage`) | STAGED 20:05 | RED 01:20 (rebase conflict in `remote-execution/🛰️sidecar/🟦️.ts`), H404 (`coordination.md:1073`) |
| H398 | fleet cache wait (`scratchpad/H398/stage`) | READY 19:2x | not yet attempted (in queue) |
| H373 | Rust gate sharding (`scratchpad/H399/H373`) | RESTAGED 19:2x | RED 19:04 earlier (conflict), not retried |
| H355 s1/s3 and r285 chain | fleet Rust gates | refused by load | RED 19:25 (`coordination.md:1051`) |
| H381 | sealed repo tool | READY 15:5x | not attempted |
| H387, H389, H385, H393, H394 | see section 3.1 | STAGED | not attempted |
| H407 | capacity wait spam, old-format grant rows | Sonnet lane, 01:19 | in progress |

The lander for this queue is H403 (`coordination.md:1064`). Repair partner H404 restages H397, H384 and H400 on live (`coordination.md:1071-1073`). Result files for H403 to H407 do not exist yet.

### 3.3 Other blocker sources

- **Historic progress list** (`W/status-1130-progress.md:58-62`): "Main obstacles today" items 1 to 3 are covered by H380 queue and H384 (item 1), H253/H355 and the 3-slot land limiter (item 2), and the readiness fix H396 (item 3). Item 3 is verified only for m16 and m06 by the live state.
- **H396 result open items** (`W/result-H396.md`, open items 1-3): item 1 (provider loop) is blocker 2 (OPEN-NO-LANE). Item 2 (stagger and partial storage) is blocker 3 (OPEN-NO-LANE). Item 3 (evicted machines return to Ready only after a successful stage) is OPERATIONAL. m01 and m07 had no successful stage for 83 h at 19:03; both are ready or running now.

---

## 4. Notes for the coordinator

- Stage paths for H355 through H407 live under `/private/tmp/claude-501/...` (scratchpad). The memory note "Scratchpad Wiped On Process Restart" applies. If a restart clears them, all READY and STAGED entries above lose their stage. A durable copy under `/Users/ueli/semio-wave-sp/1201/` (brief) should be used for every new stage.
- The fleet-status `findings` array contained 8 alerts and 22 warnings. Only the first 9 were printed in the JSON output at audit time; the remainder were not inspected.
- No command was run that modifies source, the fleet, or any worker. Only `repo fleet status --json` was executed. The `repo-cache-reset:cache-reset-graph` command named in the errors was NOT run.
