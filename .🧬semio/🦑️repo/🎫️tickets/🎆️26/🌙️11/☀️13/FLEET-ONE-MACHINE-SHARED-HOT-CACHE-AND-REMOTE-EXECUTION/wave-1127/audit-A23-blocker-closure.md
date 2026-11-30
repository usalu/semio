# Audit A23: Blocker Closure After Lanes H260-H291 (wave 1127)

Read-only audit by lane A23. Refreshes the 49-row worker-blocker table of `audit-A20-worker-feedback-wave-6.md` and adds new blockers from H260-H291. Nothing was built, tested, landed or changed.

Data as of: `coordination.md` line 622 (17:34), `landings.md` last record 16:38 (no LANDED entry after 16:38 in coordination either), `result-H26*`, `result-H27*`, `result-H28*` (29 files), `status-1129b.md` trend sections (last snapshot 17:23), live store `S/origins/g1-*/ready.json` (mtimes 17:34-17:35).

## Conventions

- `T/` = ticket folder, `W/` = `T/wave-1127/`, `S/` = `/Users/Shared/semio-store/v1/`.
- A20 row ids kept (W1-W33, N1-N16). New rows are X1-X19.
- Status: **LIVE** (landing record), **STAGED-READY** (stage exists, not landed, typecheck or proof stated), **STAGED-RED** (stage not ready or red), **IN-LANE** (a lane H260-H291 is running on it now), **NOT-STARTED** (no lane, no landing, no stage), **USER-ACTION**.
- "Gone on fleet" uses only store evidence (`S/origins/g1-*/ready.json`, `refused.json`, `partitions.json`) or the 17:23 snapshot in `status-1129b.md`. `repo fleet status --json` was not run (read-only rule plus no builds; the store files are the same source).

## Live fleet at 17:35 (store, `ready.json`)

- Ready 9: g1-m03, m07, m10, m11, m12, m13, m14, m15, m16 (m16 carries a workspace stage record, attempts 7 in A21).
- Running 4: m01 (workspace), m02 (workspace), m05 (workspace, Windows), m08 (workspace).
- Backoff 2: m04 (native stage, attempts 37, `inputs-changed`, last refusal `stage-failed`), m06 (workspace stage, attempts 19, `stage-failed`).
- Absent 2: g1-m09 (never provisioned), g1-server (coordinator, no ready.json).
- Hostname: `Mac.fritz.box` still on g1-m13, m14, m15 (duplicate).
- Tree digest: all macOS workers in ready state share `b66e11417bbc...`; m04 and m05 carry other platform digests (expected, different platforms).

## 1. Status of the 49 A20 rows

| # | Blocker | A20 status | Now | Evidence (landing, stage, lane) | Gone on fleet? |
|---|---|---|---|---|---|
| W1 | Split the 230 MB wasm into framework and thin plugin | NOT-STARTED | NOT-STARTED | No lane in H260-H291; product ticket per A20 | n/a |
| W2 | Fail-fast harness for full-app mount tests | NOT-STARTED | NOT-STARTED | No lane; product ticket per A20 | n/a |
| W3 | Browser matrix as a maintained parallel suite | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W4 | Defender exclusion on m05 (elevation) | USER-ACTION | USER-ACTION | m05 still running, workspace stage, not ready at 17:35 | no |
| W5 | Host-wide cache budget, one LRU across purposes | IN-LANE | STAGED-READY | H219 chain READY 17:08 (`result-H262.md`, `SP/H219/stage-capacity` then `stage-ownership`); train slot after H282 | no (not landed) |
| W6 | Line-level debug info for test builds only | STAGED-READY | IN-LANE | H218 `stage-H90` landed 16:38 WITHOUT the line-tables half (dropped, live profiles debug 0, coordination 06:05 11/29); line tables re-entered in H287 (launched 17:16, "macOS line tables") | no |
| W7 | Preflight from build-telemetry peaks before a 2 h build | STAGED-READY | IN-LANE | Memory preflight LIVE 16:38 (`landings.md` H218/stage-H90, `preflight` before first compiler); seconds-preflight wiring (H98) is in the B3 bisect (17:34) | no (H98 unlanded) |
| W8 | Monitor and estimator fail open; failure-class registry, `repo doctor failures` | STAGED-READY | STAGED-READY | H91 stage 19:30 (`coordination.md:192`), land with `--rebase`; no landing; no lane in H260-H291 (see section 3) | n/a |
| W9 | Only affected tests for agents (import-graph selection) | STAGED-RED | IN-LANE | H272 stage-1 built 16:07, not proven ("all four proof slots taken", `result-H272.md`); H288 "finish H272 stages + runner detection by real imports" (17:34) | no |
| W10 | Fleet by default for `repo typecheck` and single-crate `repo cargo` | STAGED-READY | STAGED-READY | Typecheck half LIVE 16:38 (`stage-typecheck`, 18 files, ran on worker). Cargo half `H220/stage-cargo` not landed: stale base `catalog.json` at 16:38 | no for cargo (not landed) |
| W11 | Generated folders owned by the ticket; deleted only by ticket close | NOT-STARTED | STAGED-READY | H273 `stage-ownership` READY 16:50 (tracked-file and live-writer guard, `ticket-output-guard`, 324-case oracle; proven g1-m14/15/16); H273 is in train B (17:34) | no (not landed) |
| W12 | One heavy build per ticket (per-ticket build lease) | STAGED-RED | IN-LANE | H92 restaged inside H272 stage-1 (38 files); H288 (17:34) | no |
| W13 | Seal the whole graph read; plans stop restarting on edits | HELD | STAGED-READY | H283 stage-D READY ~17:20 (verifier loop as whole read, after H277 stage-C, after H271 A); H241 LIVE 12:40 (memory rule) | no (read 70770 still slow per H266) |
| W14 | Resident incremental graph, per-owner publication | NOT-STARTED | STAGED-READY | Slices A-D staged: H271 stage-A 16:20 (new files), H277 stage-E/B/C 16:40-16:44, H283 stage-D ~17:20; land order A, E, B, C, D | no |
| W15 | Sealed, gated tool snapshot | STAGED-READY | STAGED-READY | H94 `stage-H94` land check green 19:50 (`coordination.md:195`); no landing; no lane | no (not landed) |
| W16 | Smaller portable build units; host-probing scripts removed | STAGED-RED | STAGED-RED | H99: 297 of 381 scripts not portable (`result-H99.md:40-41`); not restaged; no lane | no |
| W17 | Self-repairing cache: verify on read, quarantine, `doctor --repair` | STAGED-READY | IN-LANE | H100 is in the H218/H98 batch whose rebase conflicts were retried; B3 bisect 17:34 (stage-H98 breaks suite-law platforms; repair partner H290; train B H291) | no |
| W18 | Native test layer, record and replay browser probes | NOT-STARTED | NOT-STARTED | No lane; typed panics and stall watchdog LIVE are different work | n/a |
| W19 | Declared file claims and per-agent output dir | NOT-STARTED | STAGED-READY | H273 `stage-claims` READY 16:50 (`file-claims`, fixed store path `v1/origins`); H278 `stage-verb` / `stage-writers` / `stage-warn` READY 16:55-16:59 (`repo claim` verb, MCP tools, writer registration) | no (not landed) |
| W20 | One capacity model; split the 96 GiB cache image; recompile alarm | IN-LANE | STAGED-READY | H219 chain READY 17:08 (H262 typecheck g1-m15; `result-H280.md`: H219 already holds the 32 GiB image cap and the capacity model) | no (not landed) |
| W21 | Tests assert what they observed; fewer, larger test binaries | STAGED-RED | IN-LANE | H272 `stage-observed` (259 files: H116+H119); H288 | no |
| W22 | One declaration for both sides of a saved-data format (grant and record codecs) | STAGED-READY | STAGED-READY | RCF stage in `handover-open-steps.md:1`, bases equal live 20:55; blocker N1 closed live 16:25 (see N1), so no longer blocked. Stage lives in another session's scratchpad: not checked here | no (not landed) |
| W23 | Speed-floor benchmark for a plugin's first open | STAGED-READY | STAGED-READY | Same RCF stage as W22; Rust probe needs N1 closed (now true) | no (not landed) |
| W24 | Declared runner per suite; file-first tests as default loop | STAGED-RED | IN-LANE | H191 s2, H228 s1 restaged in H272 stage-1; H288 | no |
| W25 | Planner memory model; plan service on larger machines | STAGED-READY | STAGED-READY | H185 READY 22:00 11/28 (`coordination.md:311`), typecheck never run; plan service wiring LIVE in H172 s4. Pre-dates H256/H263/H282 scheduler landings, needs rebase | no |
| W26 | Cache images at most 32 GiB; owner and age policy; eviction counts live lanes | STAGED-RED | STAGED-READY | H219 chain holds the 32 GiB cap and lane-held eviction (`result-H280.md`); H276 `stage-A` keep-value READY 16:34; m07 leaked 32 GiB image freed by H264 collect 16:36 (`landings`) | no (not landed) |
| W27 | Deadlock-free memory accounting; bounded waits; one queue command | STAGED-READY | STAGED-READY | H185 stage (as W25); H181 superseded | no |
| W28 | Two agents building the same target compile once | STAGED-READY | STAGED-READY | H183 restaged on live as H284 `stage-1` (in-flight dedupe), READY 17:16-17:25 | no (not landed) |
| W29 | Per-call trace, record and replay in a second engine | NOT-STARTED | NOT-STARTED | No lane; typed panics and stall watchdog LIVE are not the trace or replay part | n/a |
| W30 | Re-measure the shared compiled-unit store after the refill | NOT-STARTED | LIVE | Measured by A22 16:08 (`audit-A22-unit-store-remeasure.md`): unit reuse 19 % per 24 h, retention funds 6 h of 48 h target. Measurement only, no product change | n/a |
| W31 | API changes all-or-nothing; dependents gate for shared Rust crates | LIVE | LIVE | `landings.md` "Rust change gate" 06:02 | n/a |
| W32 | Build-graph cycles, narrow outputs, preparation steps | LIVE | LIVE | `stage-H179` 06:02 | n/a |
| W33 | Edit-time checks: Cargo.lock, derive, 80 % warning, unit ceiling | LIVE | LIVE | `stage-A` 06:13 | n/a |
| N1 | `semio-plugin-interpreter` over its source boundary (native build refused) | NOT-STARTED | LIVE | Closed on live before 16:25 without a split: crate 163 KB, `repo cargo check -p semio-plugin-interpreter` passes admission (`result-H270.md`, `landings` 16:29 note) | yes (check passes; no stage needed) |
| N2 | m04 rustup 1.29.2 vs pin 1.29.0; m04 tools stage failed | STAGED-READY | STAGED-READY | `rustup-1` LIVE 16:38; `rustup-2` not landed (rebase conflict in batch); H265 `stage-rustup-pin` READY 16:36 | no: m04 `backoff`, stage `native`, attempts 37 (17:35) |
| N3 | Worker disks: m02 disk-unfit, m12 ticket output, m07 leaked 56 GiB image | IN-LANE | STAGED-READY | Leaked image freed (m07 32 GiB at 16:36, `landings` 16:36); H238 sweep LIVE 12:52; H243 collect LIVE 15:01; H264 LIVE 16:26; CAS volume fix in H279 `stage-wire` (after H253) | partly: m07 leaked image gone; worker-disk-low still raised at 17:23 |
| N4 | m01 macOS consent prompt, m16 down, m05 Defender | USER-ACTION | USER-ACTION | m01 running, not ready at 17:35; m05 running; m16 ready again | no |
| N5 | Cache role never restarts on new code; SIGTERM not bounded | LIVE | LIVE | H244 LIVE 12:14 (bounded shutdown, stale-code doctor finding) | yes (cache median 0.21 s, `coordination.md:512`) |
| N6 | Content store 507 "retention full"; host CAS at cap | IN-LANE | STAGED-READY | Refusal fixed LIVE 09:08 (H234). Store relief not landed: H253 "evict instead of refuse" READY AGAIN 16:15, H267 sweep READY, H279 orphan release READY; manual `cas gc --unreferenced` freed 30.9 GiB 16:30 (not code) | no by code; CAS 46.2 GB of 108.4 at 17:23 (manual relief) |
| N7 | Scheduler and worker admissions disagree; memory refusals; one cool-down stops all | IN-LANE | STAGED-READY | H256 LIVE 16:20 (refusals 58 to ~12 per 15 min, H263 after-landing); H282 `stage-A` READY 17:01 (per-file need, pre-heartbeat charge); H285 pause port READY 17:34 (after H282 stage-A lands) | partly (refusals down) |
| N8 | Gates run on coordinator when no worker takes them | IN-LANE | IN-LANE | Typecheck routed to workers LIVE 16:38; B2 test-file gate still fell back 16:39 (`coordination.md` 16:39); H282 spreads batches; H289 readiness (17:34) | no |
| N9 | `repo fleet collect` gaps (dry run frees 0 B, unit-cache refuses) | IN-LANE | LIVE | H264 LIVE 16:26: leaked images found in every `.cache` folder, attached ones detached; m07 32 GiB freed 16:36 | yes for the m07 image (store ready.json shows m07 ready, no collect refusal) |
| N10 | Whole-graph read too slow (first wave 2,682 s; read 70770 past 3 h) | IN-LANE | STAGED-READY | Read slowness cause measured in H266 (host thrash: fseventsd 21 GB, swap full, 75 % system CPU; registry move repeated wave 1). H266 `stage-1` farm accounting READY 16:15; graph chain H271 A, H277 E/B/C, H283 D READY | no (not landed) |
| N11 | No idle worker for 30 min; fleet "no-idle-machine" blocks proofs | IN-LANE | IN-LANE | H265 per-worker readiness analysis; H289 readiness of m04/m01/m02/m05/m08 after B3 (17:34) | no: 9 ready, 4 running, 2 backoff |
| N12 | H203 worker slices red (`replica-behind`) | LIVE | LIVE | `SP/H203/s3` LANDED 09:15 | n/a |
| N13 | Land gate on coordinator; admission cannot get a grant | LIVE | LIVE | H232 08:37, H229 s2 08:48 | n/a |
| N14 | Compiler trees at broker killed as hung | LIVE | LIVE | `stage-H226` 09:12 | n/a |
| N15 | Land overlay lacks `.devcontainer` and tool pin files; overlay ENOENT | STAGED-READY | LIVE | H247 `overlay.inputs` carried by `rustup-1` LANDED 16:38 (7 files) | n/a |
| N16 | Worker-side `pkill -f` killed live roles | LIVE | LIVE | Rule recorded 00:10 | n/a |

Counts for the 49 A20 rows (W1-W33 plus N1-N16):

- LIVE 12: W30, W31, W32, W33, N1, N5, N9, N12, N13, N14, N15, N16.
- STAGED-READY 20: W5, W8, W10, W11, W13, W14, W15, W19, W20, W22, W23, W25, W26, W27, W28, N2, N3, N6, N7, N10.
- STAGED-RED 1: W16.
- IN-LANE 9: W6, W7, W9, W12, W17, W21, W24, N8, N11.
- NOT-STARTED 5: W1, W2, W3, W18, W29.
- USER-ACTION 2: W4, N4.

Check: 12 + 20 + 1 + 9 + 5 + 2 = 49.

## 2. New blockers from lanes H260-H291 (X rows)

| # | Blocker | Source | Now | Evidence and lane | Gone on fleet? |
|---|---|---|---|---|---|
| X1 | Host CAS unreferenced blobs: 62 % of 10-90 min objects unreferenced (13.6 of 22.1 GB), rlib/rmeta | `result-H279.md` (writers 16:30-16:50), `result-H267.md` (grower ~38 GiB/h) | STAGED-READY | H279 `stage` (orphan blobs released after 15 min unclaimed, cache-server release) READY ~17:00; H267 `stage` sweep READY 16:30; manual gc 30.9 GiB 16:30 | no (CAS 46 GB at 17:23 after manual gc, not code) |
| X2 | fseventsd holds 21 GB (17 GB compressed), coordinator swap 20.0/21.5 GB | `result-H266.md`, `result-H267.md` | USER-ACTION | Operator step: `sudo launchctl kickstart -k system/com.apple.FSEvents`. Code side: H279 `stage` moves CAS off the FSEvents log (`no_log` volume), STAGED-READY | no (coordinator swap 20.8 GB at 17:23) |
| X3 | Leaked scratch module `.cache/scratch` in `go.work` breaks repo-mcp build on every machine (m01, m02) | `result-H265.md` | STAGED-READY | H265 `stage-gowork` READY 16:29; new law test red on live on g1-m14 | no (not landed) |
| X4 | Toolchain test: writer-lock tests red on the rustup pin stage (fake rustup records extra `--version` call) | `result-H265.md` | STAGED-READY | H265 `stage-rustup-pin` READY 16:36 (toolchain test file 37/0 on a proof overlay); part of N2 | no (not landed) |
| X5 | Test-file gate charge flat 2304 MB vs 1.0-1.6 GB free on pinned peers; 1 test file fell back after 138 s | `result-H263.md` (after-landing 16:42) | STAGED-READY | H282 `stage-A` READY 17:01 (per-file need from file budgets, 60 % pre-heartbeat charge, unpinned first attempt; oracle 12/12 vs 7/12); pause port H285 READY 17:34 after it | no (not landed) |
| X6 | Path leaks: workspace root in proc-macro and dylib outputs (path-dependent 98 per 24 h); two checkouts differ | `result-H276.md`, `result-H281.md`, `result-H284.md` | STAGED-READY | H281 `stage-A` READY 16:58 (remap for proc-macro/cdylib/dylib, 14/14 incl. real rustc bytes); H284 `stage-2` READY 17:25 (remap all crate types, byte-identical on m07/m14/m15) | no (not landed) |
| X7 | key-incomplete: input manifest bound 512 files; big crates never keyable | `result-H276.md`, `result-H281.md` | STAGED-READY | H281 `stage-A` directory manifest entries (tree digest; fold above 512; manifest 5/5, directories 5/5) | no (not landed) |
| X8 | `env!(CARGO_MANIFEST_DIR)`: 1033 uses in 580 files keyed to root; cargo-home paths | `result-H284.md` (not refactored) | IN-LANE | H287 launched 17:16 (CARGO_MANIFEST_DIR refactor, cargo-home remap) | no |
| X9 | `upload-entry-gone` 8,346 per 24 h, taken as retention | `result-H276.md` | STAGED-READY | Not retention: one 13:40-13:54Z breaker burst plus one stale retirement sweep. Keep-value eviction in H276 `stage-A` READY 16:34 | burst over; fix not landed |
| X10 | Tree "diverged" from git-status view digest (m01, m11, m14, m15, m16) | `result-H268.md`, `result-H274.md` | STAGED-READY | Trees agree in code, manifest, head, index, guards. H274 `stage-view-verdict` READY (proven m10, 104/104 Python oracle). Store confirms the macOS ready digests are equal (`b66e11...`) | not a code blocker; verdict fix not landed |
| X11 | Duplicate LocalHostName `Mac.fritz.box` (m13, m14, m15), cosmetic | `result-H268.md` | STAGED-READY | H268 `stage-hostname` READY (land after H253) | no: still `Mac.fritz.box` on m13, m14, m15 at 17:34 |
| X12 | Self-check scratch ENOSPC refused every code update | `result-H260.md` | LIVE | H260 `stage-selfcheck` LANDED 16:26 (3 files, `scratch-full.ts`) | yes (ready refusals no longer listed) |
| X13 | Live suite-law red: playground-engines test in module-tests, 15K budget | `result-H251.md` stage-3 | LIVE | H260 `stage-suite` LANDED 16:20; H251 `stage-3` LANDED 16:26 | yes |
| X14 | Offload "cheap" decision counted queue and token wait as overhead (cheap 69 % of compiled units) | `result-H269.md` | STAGED-READY | H269 `stage` READY 16:25 (7 files, `offloadOverheadMillisecondsV1`, 8 oracle vectors; typecheck not run). `local-slot` open, see X15 | no (not landed) |
| X15 | `local-slot` declines on overloaded coordinator (capacity ceiling 2 per core, load 54 on 10 cores) | `result-H269.md` | NOT-STARTED | Explicitly left open by H269; no lane | n/a |
| X16 | B3 train reds: stage-H98 breaks suite-law on platforms; typecheck red with H271 A, H273 claims, H276; one lease-timing test | `coordination.md` 17:34 | IN-LANE | H290 repair partner 6; H291 train B (disjoint queue: graph chain, claims, H266 s1) | no |
| X17 | m04 native stage fails (attempts 37, `inputs-changed`); m06 workspace stage fails (attempts 19) | `S/origins/g1-m04/ready.json`, `g1-m06/ready.json` at 17:35 | IN-LANE | H289 (m06 regression since B2 16:38; m04/m01/m02/m05/m08 readiness after B3) | no |
| X18 | UDIF 32 GiB raw image fully allocated at create; `hdiutil compact` fails, so no space returned | `result-H280.md` | NOT-STARTED | Finding for image design; no lane. H279 mentions "sparse grow" but does not claim compact | n/a |
| X19 | Coordinator `.sinc/play` clone 132 GiB, at cap, untouched (grower candidate) | `result-H267.md` | NOT-STARTED | No lane | n/a |

Counts for the 19 X rows:

- LIVE 2: X12, X13.
- STAGED-READY 10: X1, X3, X4, X5, X6, X7, X9, X10, X11, X14.
- IN-LANE 3: X8, X16, X17.
- NOT-STARTED 3: X15, X18, X19.
- USER-ACTION 1: X2.

Check: 2 + 10 + 3 + 3 + 1 = 19.

## 3. Totals and still open and not in any lane

Totals for 68 rows (49 A20 + 19 X):

| Status | A20 rows | X rows | Total |
|---|---|---|---|
| LIVE | 12 | 2 | 14 |
| STAGED-READY | 20 | 10 | 30 |
| STAGED-RED | 1 | 0 | 1 |
| IN-LANE | 9 | 3 | 12 |
| NOT-STARTED | 5 | 3 | 8 |
| USER-ACTION | 2 | 1 | 3 |
| Total | 49 | 19 | 68 |

Changes from A20's own totals (49 rows, A20 to now): LIVE 8 to 12 (N1, N9, N15, W30 moved to LIVE); NOT-STARTED 10 to 5 (N1, W11, W14, W19, W30 left it); STAGED-READY 13 to 20; STAGED-RED 6 to 1 (W9, W12, W21, W24 moved to IN-LANE, W26 to STAGED-READY); IN-LANE 9 to 9 (left: W5, W20, N3, N6, N7, N9, N10; entered: W6, W7, W9, W12, W17, W21, W24); HELD 1 to 0 (W13 to STAGED-READY); USER-ACTION 2 unchanged.

Still open and not in any lane (H260-H291), by severity:

1. W1, W2, W3: wasm split, mount harness, browser matrix. Product tickets exist per A20, no wave-1127 lane.
2. W18, W29: native test record/replay and per-call trace. NOT-STARTED, no lane.
3. W15: sealed tool snapshot (`stage-H94`, green 19:50). Staged since 11/28, never landed, no lane.
4. W8: failure-class registry (`H91`, staged 19:30, land with `--rebase`). No lane.
5. W16: portable build scripts (`H99`, 297 of 381 not portable). STAGED-RED, no lane.
6. W22, W23: RCF grant/record codecs and first-open speed floor. Unblocked since N1 closed; stage lives in another session's scratchpad. No lane here.
7. W25, W27: H185 memory model (typecheck never run; stale against H256/H263/H282 scheduler landings). No lane.
8. X14: H269 offload overhead (typecheck not run). No lane.
9. X10: H274 view-verdict (proven on m10, not landed). No lane.
10. X11: H268 hostname stage (duplicate hostname still live on m13, m14, m15). No lane.
11. X3, X4: H265 `stage-gowork` (repo-mcp build breaks on every machine) and `stage-rustup-pin`. No lane; H289 covers readiness only.
12. X15: `local-slot` declines (H269 left open). NOT-STARTED.
13. X18: UDIF raw image cannot return space (`hdiutil compact` fails). NOT-STARTED.
14. X19: `.sinc/play` 132 GiB clone on the coordinator. NOT-STARTED.
15. W26 cap verification, W11 and W19 writers: H273/H278 stages are in train B, but `stage-warn` and `stage-writers` are not in any named lane. Confirm they are in the queue.
16. User actions with no code path: X2 (sudo FSEvents restart), W4 (m05 Defender), N4 (m01 consent, hostname apply).

## 4. Notes on disagreements

- W6: A20 said H90 carried the line-tables half. Landed H218 `stage-H90` dropped it (live profiles are debug 0). It is back only in H287 (launched 17:16, not landed).
- W10: typecheck routing is live (H220 16:38) but the cargo half is still a stage with a stale base.
- N3 and N6: worker-disk-low findings still fire (17:23). Only the leaked-image part is done.
- N10: read slowness has a host-level cause (fseventsd, swap) that A20 did not list. Fleet-level fix is X2 plus H279.
- Landings stop at 16:38. No LANDED entry appears in coordination after 16:38 either, so the fleet state after 16:38 is coordination plus store only.
