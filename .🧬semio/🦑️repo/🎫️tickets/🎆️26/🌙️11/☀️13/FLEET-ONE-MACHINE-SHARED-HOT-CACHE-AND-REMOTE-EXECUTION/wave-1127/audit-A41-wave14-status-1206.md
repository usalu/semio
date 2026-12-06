# Audit A41: Wave 14 (plus 13 and 12) Theme Status, Wave 1206

Read-only audit, 12/06 02:45 local. Sources: `worker-feedback-wave-14.md`, `worker-feedback-wave-13.md`, `worker-feedback-wave-12.md`, `result-*.md` in this folder, `coordination.md` (tail), `../🧰️scripts/H403/queue.txt` (206 lines; position = line number, 1 = head), `../🗑️generated/H403/train.log` (last line 01:47:49, batch B014749 start), `../landings.md` (2,151 KB, its newest entries are wave 1203 / 12/03 to 12/05, none from 1204 or 1205), and `/Users/ueli/semio-wave-sp/1205/*` stage directories.

## Train state

- The train is stopped. The last train-log event is `01:47:49 START B014749`, and `land-B014749.txt` ends with `Cancelled; nothing was applied`. No `END` line followed. At 02:44 no `runq`/`land` process was visible.
- Cancelled batch B014749 took six stages out of the queue (TG4, RS49/OV1b, SW1, DG1/a, GR1/s1, N4/stage). None of them was requeued, so they are gone from the queue and not landed.
- Stages with no `after` have never been picked: FX21 (position 2), SC1s1c (91), SC1s2g (92), SC1s3b (93), RR2 (99), TX1a (116), SH1a (177), RE1 (179), FI1 (184), DG2f (198). `runq.sh` starts the first line whose `after` ids have landed, so these should already be running if the train were up.
- No wave-13 or wave-14 lane id appears in `landings.md`. Nothing from 1204 or 1205 has landed by that route.
- Root cause of most blockage: `batch-end.py` requeues only capacity, infra, crash and overlap outcomes. A red (`rc=1 Refused ... red`) stage is dropped from the queue and never requeued. Its dependents then wait forever on an id that is neither queued nor landed (see "Dangling after-ids").

## Status table

Columns: theme | lane | stages (queue position) | state | blocker | unowned follow-ups. "Unowned" means no queued stage, no result file and no coordination line names the follow-up. Items marked "(verify)" were not checked in full.

### Wave 14 (`worker-feedback-wave-14.md`)

| theme | lane | stages | state | blocker | unowned follow-ups |
|---|---|---|---|---|---|
| FI1 freeze implementation | FI1 | FI1 (184, no after) | queued, never picked, no result-trace; result-FI1.md present | none; only queue position and the stopped train | 1. FI1-4 resident hosts keep the boot digest (N1 open item): no stage. 2. FI1-3 graph lost-start retry for `half-edited-module`: FI2 item 5 says "re-measure", no stage. 3. FI1-2 digest mode for `run`/`run-many`: overlaps SC1-8, no stage names it. |
| FI1 continuation | FI2 | FI2a, FI2b, FI2c dirs (22:58); not queued; result-FI2.md says NOT READY | staged, not queued | FI2 proof needs AW1b, which is not queued | FI2 items 1 (live-load gap in sealed trampoline/store/promoter, door script), 3 (Rust fast paths dead under sealed), 4 (host live branches), 5 (re-measure graph start). Items 2 (delete `live`/`execute`) are gated on SI1. |
| AW1 atomic publication | AW1 | no queue entry; AW1a/AW1b dirs `/Users/ueli/semio-wave-sp/1205/AW1/{a,b}` (21:18, 21:21), `.merged.json` (21:51) | staged, not queued, no result-AW1.md | not queued; FI2 names AW1b as a required overlay input | Whole lane unowned. FF1-3 (refusals name writer and phase) is blocked on AW1. |
| FQ1 fleet qualification | FQ1a, FQ1b (180, 181); FQ2a/b/c (203-205, no result file) | queued, never picked | FQ1a after FV1b, PN1d, FV2b3, CB1b; FQ1b after FQ1a, FS2d, N5f, N6c, CB1b | FO1e (refused, dangling) via FV2b3 and CB1b; FS2a (refused, dangling) via FS2d; TG4 (dangling) via PN1d to GVF1b to FX18h; SR2j (refused, dangling) via GVF1b to FX18 to LR2b; N4e (dangling) via TT1c to N4b3 to FV1b | 1. FQ1-1 re-advertise qualification when the toolchain appears (waits on SL1 and CB2b). 2. FQ1-2 FV2b3 Status should carry `kind` (executed/skipped/refused). 3. FQ1-3 `remote-operation` (cargo `run <target>`) does not call the placement check. 4. FQ1-4 verification not run: `repo stage chain`, real worker, `repo land check`. FQ2 has no result file. |
| CM1 capacity from measurement | CM1a (178); CM1b-e (193-196, lane CM3) | queued, never picked; result-CM1.md and result-CM3.md present | CM1a after A1l and H447h; CM1b-e chain after CM1a | A1l (52) waits on A2f, which waits on TC1o (dangling), and on H445A0p (waits on TC1o and on H444d, which waits on H440i, refused); H447h (39) waits on H445Bd (HOLD-PV3) | CM1 items 1-4 map to CM1b-e and are owned. From CM3: 1. test-file and tsc gates need their own bound class (unowned). 2. foreign `RUSTC_WRAPPER` capped where the wrapper chain is built (partly CM1e; no stage). 3. Rust scheduler learns the cap as an env value (unowned). 4. `repo stage chain CM1e` verification (no owner). |
| CM2 one memory and disk model, one status view | none | no queue entry, no result file; `/Users/ueli/semio-wave-sp/1205/CM2` has a/ (22:35), boot.sh, chain.ts (21:24) | never started (partial dir only) | not started | Whole lane unowned. Wave-1206 brief names it as an executor. |
| FF1 fail fast and visibly | FF1a (191), FF1b (192) | queued, never picked | FF1a after FX9c (16), which waits on FX7 (15), which waits on LT2c (14). LT2c waits on SI1g (1) and on HOLD-RS71; SI1g waits on JH1d | JH1d (refused 00:38, dangling); HOLD-RS71 on LT2c | FF1-2 widen law scope to resident client, about 336 graph sites, caching bootstrap (FF1b covers only the law gate). FF1-3 refusals name writer and phase (blocked on AW1). FF1-4 stall deadline by phase or progress. FF1-5 result line for refusals. FF1-6 first line and result for resident service and MCP. |
| DG1 disk hygiene | DG1a (dropped); DG2b (197); DG2f (198); DG3 dir, no result | DG1a was in cancelled batch B014749 and is not in the queue. DG2b waits on DG1a. DG2f has no after and is runnable, but has not been picked. | DG1a lost; DG2f queued | DG1a dangling; DG2b also waits on SI1g and H445A0p | DG1c (cache images at 32 GiB or less), DG1d (snapshot per-generation leases), DG1e (bounded read-only disk diagnostic). result-DG2.md says "DG1c, DG1d, DG1e untouched". DG2 item DG1f2 (yield image shared-read lease). SH1 asks DG1 to collect `<cache>/semio/state/<hash>` for vanished overlays. DG3 has a dir and no result. |
| SH1 self-healing launcher | SH1a (177, no after), SH1b (187), SH1e (188); SH2 label in coordination | queued, never picked | SH1a runnable; chain SH1b to SH1e fine | none (queue position) | SH1c doctor `state` area (dir /1205/SH1/c exists, nothing queued). SH1d install-free health path for light checks (dir exists, nothing queued; needs LT2c, which is held). SH1f Rust machine-state default (dir exists, nothing queued). SH1h dir exists, no result. |
| RE1 survive reboot | RE1 (179), RE2a (189), RE2b (190) | RE1 runnable, never picked; RE2 chain queued | none for RE1 | queue position | RE1-1 install the login agent on a machine (human or coordinator, no owner). RE1-2 `ticket_open` and the MCP enqueue the session automatically (no owner). RE1-3 progress events from client hooks (RE2a claims hooks; verify). RE1-7 unattended-resume permission flags (policy, no owner). RE1-4 is refused by design; RE1-5 is covered by RE2a; RE1-6 by DG. |
| TU1 test units sized from library | TU1a (185), TU1b (186) | queued, never picked | TU1a after SA1i; TU1b after TU1a, SA1i, FX21, CL4c | SA1i (51): HOLD-RS69 plus U6e (29), which waits on TC1o (dangling); CL4c (176) to CL4b to CL4a2 to FX20b to SI1g to JH1d | TU1-1 Rust twin of `repo limits` (no stage). TU1-2 land gate fails near-limit crates (no stage). TU1-3 ratchet lib row after CL4 (no stage, depends on CL4). TU2 dir exists with no result and no queue entry. |
| WD1 watchdogs that act | WD1a (182), WD1c (183) | queued; result-WD1.md calls the second stage WD1b (naming drift) | WD1a after FX9c; WD1c after A1l, G1n, WD1a | FX9c chain (LT2c, SI1g, JH1d); A1l chain (TC1o) | WD1-1 warden cancels by pid (verify WD2). WD1-2 graph-host liveness calls `cancelStalledV1`. WD1-3 `repo scheduler stall <ticket|pid>`. WD1-4 Rust tick twin has no `stalled` cause. WD1-5 print `outcome.stalled` in CLI failure line. WD2a-d (199-202) are queued with no result file and no coordination line, so their owner is unclear. |

### Wave 13 (`worker-feedback-wave-13.md`)

| theme | lane | stages (queue position) | state | blocker | unowned follow-ups |
|---|---|---|---|---|---|
| 1 snapshot end to end | SC1, SC2-SC5 | SC1s1c 91, SC1s2g 92, SC1s3b 93; SC2s1b 102, SC2s2 103, SC2s3f 104, SC2s4 105; SC3s1 120, SC3s2f 121, SC3s3d 122; SC4s1e 137; SC5s1 146, SC5s2e 147; SC1b 80 (HOLD-RS70) | queued, never picked; SC1 result present | SC3s3d waits on LT2c (HOLD-RS71; SI1g; JH1d dangling). SC1b held by HOLD-RS70 | SC1 item 6: typecheck invocation scope (no stage). SC1-4..SC1-9 are not named by stage id; they map loosely to SC2-SC5 (verify). |
| 2 one memory model | MM1a5 89, MM1b6 90, MM1c-a8 111, MM1c-b6 112, MM1d1/d3 106/107, MM1e1/e2/e8 108-110, MM1f1/f2c 129/130, MM1g-a7/b5 134/135, MM1h1d/h2e/h3d 141/142/155 | queued, never picked | root A1l (52) and A2f (85) wait on TC1o (dangling); H445A0p (7) waits on TC1o and H444d (refused H440i) and HOLD-PV3 | TC1o orphan; H440i refused; HOLD-PV3 on H445A0p | MM1 items 3 and 4 were plans MM1c and MM1d (queued in part). Rust twins of memory readers: queued as MM1e1/e2 (verify). Idle fsmonitor daemon (rank 10): no stage. |
| 3 compiler forecast by invocation | MM2a2 94, MM2b2 95, MM2c3 96 | queued, never picked | A2f waits on TC1o; MM2a2 waits on A2f and H447h | TC1o orphan | none new |
| 4 verified resumable outputs | RR1b 100, RR2 99 (A), RR2c 101, RR3ab 118, RR3c 119, RR4d 144 | RR1 refused 12/05 18:30 (wasm-build tests red); RR1b re-queued unchanged (no after) | RR1b likely red again (no restage logged); RR4d waits on MM2c3 | MM2c3 chain to A2f to TC1o | RR2 not-done: bind fonts, map tiles, support bundle, Vite bundle; lane retention by reservation (no stage). RR3 "component pass: not done" is covered by RR4 (verify). |
| 5 durable job handle | JH1d (refused), JH2a7 127, JH2b8 128, JH2c 140 | JH1d refused 12/06 00:38 (tests red, B194547), dropped | JH2 chain never starts | JH1d dangling (also blocks SI1g, the queue head) | JH1 known limits: detached child output log not capped at 256 MB; a signal without a cancel marker leaves the job `lost`, not `cancel`. JH2a covers MCP tools. |
| 6 fleet test truth | FV1a2 97, FV1b 98, FV2a3 113, FV2b3 114, FV2c2 115 | queued, never picked; WC1b landed 12/05 18:30 | N4b3 (50) waits on N4e (dangling); TT1c (76) waits on N4b3; FV2b3 waits on FO1e (refused) | N4e dangling; FO1e refused | FV1 local skip stays "passed" (owner decision), but FV2a covers it. FV2 "not run on real worker" (verification, no owner). |
| 7 policy hot reload | HR1c 11, HR2ab 12, HR2b2h 123, HR2b3b 124, HR2b4d 125, HR2g 126 | queued, never picked | HR1c waits on FO1e (refused); HR2ab waits on HR1c, H445Bd, H445A0p | FO1e refused; HOLD-PV3 chain | HR1 follow-ups HR2c (compiler broker and capacity gate, `HostGrantV1`) and HR2d (`repo cache status` shows generations) have no stage. Restart watch still sees pin-budget closure (no owner). |
| 8 early cheap gates | SA1i (51; name SA1d in wave 13, dir SA1h) | queued | HOLD-RS69 on SA1i; U6e waits on TC1o | HOLD-RS69; TC1o | Name drift SA1d to SA1i not recorded in result files. |
| 9 test-named crates | TC3 (audit only); N9b 46 | TC3 read-only audit done 12/04 23:23 (result-TC3.md); N9b queued | N9b waits on N9c (46 waits on 28), which waits on L2e (refused stale, dangling) | L2e dangling | TC3 carve list (value-testing-effect-bank, allocator, job-testing-caller and the rest) has no stage. |
| 10 idle fsmonitor daemon | in MM1 | none | none | none | No stage; attribution only. |
| 11 light-command health path | backlog | none queued (SH1d dir exists) | SH1d needs LT2c (held) | HOLD-RS71 | Unowned in the queue. |
| 12 package carving | product owners | none | none | none | Not tracked. |

### Wave 12 (`worker-feedback-wave-12.md`)

| theme | lane | stages (queue position) | state | blocker | unowned follow-ups |
|---|---|---|---|---|---|
| 0 train throughput | TR, K1 | TR and K1 landed (K1e 12/03 21:09; TRc and L13d, L14 landed 12/04 19:29 to 21:48) | landed | none | none |
| 1 admission backfill | A1 (A1l 52; A1Rf 70) | queued, never picked | A1l waits on A2f (85), H445A0p (7), N2f, G1n, L5c | A2f to TC1o (dangling); H445A0p to TC1o and HOLD-PV3 | A1-era items not tracked elsewhere (verify). |
| 2 compiler memory forecast | A2 (A2f 85) | queued | waits on TC1o (dangling) and H461i | TC1o orphan | none new |
| 3 real Cargo width | J1 (J1c 53) | queued | waits on A2f and H445A0p | TC1o orphan | none |
| 4 source-admission preflight | SA1 (SA1i 51) | queued | HOLD-RS69; U6e to TC1o | HOLD-RS69; TC1o | none new |
| 5 native test runner | N4b (N4b3 50) | queued | waits on N4e (dangling) | N4e dangling | none |
| 6 fleet readiness diagnosable | FR1 (FR1e 55) | FR1e queued, never picked (log: 3 train events, verify) | waits on TC1o | TC1o orphan | none |
| 7 first diagnostic receipt | D1 (D1 48) | queued | waits on N4e (dangling), U5 (landed), R7d (landed 12/04 11:17) | N4e dangling | none |
| 8 test-only crates | N9b (46) | queued | waits on N9c (28), which waits on L2e (refused stale, dangling); N9c itself refused 12/04 07:32 | L2e dangling | none new |
| 9 portable compiler-unit keys | S1 | S1c landed 12/05 04:07 (B021118); later stages not queued | partial | none | rest of S1 not queued (verify) |
| 10 phase receipts and resumable release | H460 | H460b landed 12/02 18:09; result says "unwired" | partial | none | wiring of phase receipts into Hub, components, browser: no stage |
| 11 selected-generation graph read | N7 (N7f 47) | N7f queued, held by HOLD-RS69 | waits on N7g (refused red 12/06 01:47, dangling) | N7g dangling | none |
| 12 fleet CAS write reserve | U2 | U2 landed 12/03 16:29 | landed | none | none |
| 13 route inventory | none | none | backlog | none | Unowned. |

## Dangling after-ids

Dangling means: the id appears in some `after` list, is not in the queue, and has no `(id ...)` landing in `landings.md`. Train-log trace is in brackets.

| id | train-log trace | status | needed by (queue position) |
|---|---|---|---|
| JH1d | refused 12/06 00:38:31, batch B194547, red (tests) | dropped, not requeued | JH2a7 (127), SI1g (1) |
| FO1e | refused 12/06 00:38:31, batch B194547, red (rust, tests) | dropped | CB1b (24), FV2b3 (114), FX5c (154), HR1c (11) |
| FS2a | refused 12/06 00:38:31, batch B194547, red (rust) | dropped | CS1b (19), FS2d (18), SP1a (20) |
| SR2j | refused 12/06 00:38:31, batch B194547, red | dropped | LR2b (5), RT1g |
| TG4 | in cancelled batch B014749 (01:47:49) | dropped | FX18h (22) |
| OV1b | in cancelled batch B014749 | dropped | H448a11 (queued), ST1 (13) |
| DG1a | in cancelled batch B014749 | dropped | DG2b (197) |
| TC1o | START 12/06 00:38:52 solo, no END line, never requeued | orphan, not in queue | A2f (85), FR1e (55), H445A0p (7), LR1b (38), U6e (29) |
| N4e | no train-log trace; RS41 result says fixed and precheck OK | not in queue, status unknown | D1 (48), N4b3 (50) |
| L2e | refused 12/05 18:30 (stale, restage needed) | dropped | N9c (28), H476d (32) |
| N7g | refused 12/06 01:47:33, red | dropped | N7f (47) |
| CL1b | refused 12/06 01:47:33, red | dropped | CL2b (CL2 chain) |
| H440i | refused 12/06 01:47:33, red (batch B094316) | dropped | H444d (6), FX13c |

Also in the queue: `F1a2` was requeued (206, "capacity 1/3"). `H388f4c` was requeued (167) after 07:32. Both are queued, not dangling.

Other held or missing references:
- `HOLD-RS69` still on SA1i (51), N7f (47), GI1j (33), TY2g (35), N3g (87). RS71 removed it only from TY1h, A1Rf and FX9c.
- `HOLD-RS71` on LT2c (14). This blocks FX7, FX9c, SC3s3d, SC5 chain, FF1, WD1 and SH1d.
- `HOLD-RS70` on SC1b (80).
- `HOLD-PV3` still on H445A0p (7), H445Bd (9), H448a11 (10), WM1 (25). Coordination says RS66 was started to release these at 19:50, but there is no RS66 result file and no RS66 line in coordination.
- `HOLD-F4` on F3f (57).

## Never-started themes

- AW1 (wave 14, FI1 chain): no queue entry and no result file. Stage dirs AW1a and AW1b exist under `/Users/ueli/semio-wave-sp/1205/AW1/` (21:18 to 21:51) and FI2's result says they are staged but not queued. It is staged, not started.
- CM2 (wave 14): no queue entry, no result file. Only a partial dir `/Users/ueli/semio-wave-sp/1205/CM2` with a/, boot.sh and chain.ts.
- SH1c, SH1d, SH1f, SH1h (follow-ups of SH1): dirs exist, nothing queued, no result.
- DG3, TU2: dirs exist, no queue entry, no result.
- WD2a-d and FQ2a-c: queued with no result file and no coordination line.
- H447d and SA1d: names in the wave-13 table that no longer exist. The queue has H447h and SA1i.

## Key findings

1. Single root blocker: JH1d refused at 12/06 00:38 and dropped. It makes SI1g (queue head) and everything behind it unlandable: LT2c, FX7, FX9c, FF1, WD1, SC3s3d, CL4, TU1, DG2b.
2. Second root: TC1o was started alone at 00:38:52 and never ended and never requeued. It blocks A2f, A1l, FR1e, H445A0p, U6e and so the memory, A1, J1, SA1 and CM1 chains.
3. Third: N4e is missing from the queue. It blocks N4b3, FV1a2, FV1b, FV2*, FQ1*, D1.
4. Dropping refused stages (red) without requeue is structural in `batch-end.py`. Dependents never see a result and never start.
5. Cancelled batch B014749 removed six stages with no requeue.
6. Several wave-14 lanes (AW1, CM2, FI2) are staged or partly staged but not queued, so the wave cannot close.
