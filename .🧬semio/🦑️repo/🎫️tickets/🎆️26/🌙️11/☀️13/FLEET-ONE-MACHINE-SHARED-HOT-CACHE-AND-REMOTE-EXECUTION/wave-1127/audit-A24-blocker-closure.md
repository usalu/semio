# Audit A24: Blocker Closure at 21:40 (wave 1127)

Read-only re-audit by lane A24, refreshing `audit-A23-blocker-closure.md` (68 rows, data to 17:34). Nothing was built, tested, landed or changed. This file is the only write.

Data as of 21:40 (11/29):
- `coordination.md` lines 622-697 (17:34 to 21:39). The 17:35 stamp is not literal; 622 is the first line at 17:34 after the A23 cut.
- Newest lane results: `result-H317`, `H309`, `H315`, `H313`, `H310`, `H316`, `H312`, `H314`, `H305`, `H307`, `H303`, `H301`, `H298`, `H296`, `H294`, `H293`. `result-H295` does not exist (lane launched 17:38, no READY line since).
- Store: `S/origins/g1-*/ready.json` and `memory.json` (mtimes 21:38-21:40; g1-m09 and g1-server have no ready.json).
- `repo fleet status --json` ran in 23 s, 15 sources, none failed (`scratchpad/A24-fleet-status.json`).

Conventions as in A23. Status: **LIVE** (landing record, with time), **STAGED-READY**, **STAGED-RED**, **IN-LANE**, **NOT-STARTED**, **USER-ACTION**. "Gone on fleet?" uses only store, fleet status or coordination evidence. Nothing was re-measured.

## Live fleet at 21:40

- Ready 9: g1-m01 (new since 17:35), m03, m07, m10, m11, m12, m13, m14, m15. g1-m16 left Ready (running workspace, 12 attempts).
- Working 4 (fleet view): m02 (store: backoff, attempts 92, refusal dict), m04 (workspace, attempts 2), m08 (workspace), m16 (workspace).
- Silent 1: m05 (Windows, readiness record 405 s old, tree stale, workspace stage).
- Offline 1: m06 (no sign of life for 3.0 h, replica 12077 events behind, last hold `compressed`).
- Absent 1: m09 (never provisioned). g1-server has no ready.json (coordinator).
- Warden holds (store `memory.json`, mode enforce): m02 hold swap-free, m03 danger hold swap-free, m04 danger hold swap-free (swap 8859 MB), m06 hold compressed. m05 is in observe mode.
- Coordinator: memory warn, 6.3 GB available, swap 38.8 GB (was 20.8 GB at 17:23), load 28.
- Refusing for `no-headroom` (fleet attention): m04, m07, m08, m11, m13, m14, m16, and the coordinator.
- Host CAS: 83.65 GB used of 85.09 GB effective cap (98.3 %), above the 76.6 GB high watermark. Host free 81 GB.
- Duplicate hostname still reported on m03, m13, m14, m15, m16.
- Trees: `lagging` on m08, m11, m14, m16; `stale` on m05, m06.
- Fleet findings: `worker-memory-tight` (m03 danger), `worker-warden-intervened` (7 workers), `workers-missing` (m05, m06), `under-reserved` (whole read pid 43336 uses 5412 MB, 3072 MB admitted), `worker-disk-low` (5 workers).

## Landings since 17:34 (coordination, all LIVE)

- 18:03 B3: H265 stage-gowork, stage-server-row, stage-rustup-pin; H247 rustup-2; H274 stage-view-verdict; H271 stage-A; H276 keep-value.
- 18:13 B4: H282 stage-A; H289 stage-buildvcs.
- 18:50 H291 G1: H300 stage-E, stage-C.
- 19:04 B5: H290 stage-lease. The 19:13 admission landing (B5) broke live typecheck (47 errors).
- 19:45 H291: H273 stage-claims.
- 20:09 H291: H300 stage-B.
- 20:33 H291: H273 stage-ownership.
- 20:47: H312 stage-live-typecheck (fixes the 47) and H314 stage-requeue, landed together.
- 21:10 H291: H300 stage-D. 21:17: F (per coordination 21:31).
- 16:38 and earlier: unchanged from A23.

## 1. A20 rows (49)

| # | Blocker | A23 | Now | Evidence | Gone on fleet? |
|---|---|---|---|---|---|
| W1 | Split 230 MB wasm into framework and thin plugin | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W2 | Fail-fast harness for full-app mount tests | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W3 | Browser matrix as maintained parallel suite | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W4 | Defender exclusion on m05 (elevation) | USER-ACTION | USER-ACTION | m05 still silent 405 s, workspace stage, Windows | no |
| W5 | Host-wide cache budget, one LRU | STAGED-READY | STAGED-READY | H305 chain (stage-capacity, ownership, reclaim) READY 19:53, batch in train A B9; not landed | no |
| W6 | Line-level debug info for test builds only | IN-LANE | IN-LANE | H287 stage-3 HELD (not compile-proven, Y13); H309 fixes repo cargo in overlays | no |
| W7 | Preflight from build-telemetry before 2 h build | IN-LANE | IN-LANE | Memory preflight LIVE 16:38; seconds-preflight H98 is in H218 stage-H98 (READY AGAIN 17:53, H290 platforms row), not landed | no |
| W8 | Monitor and estimator fail open; failure classes | STAGED-READY | STAGED-READY | H293 stage-H91 READY 19:20 (3 reds fixed); not landed | no |
| W9 | Only affected tests for agents (import graph) | IN-LANE | STAGED-READY | H288 stage-1b READY 21:10 (H313, restaged on live; 10 test files green on workers); not landed | no |
| W10 | Fleet by default for typecheck and cargo | STAGED-READY | STAGED-READY | Typecheck half LIVE 16:38; cargo half H220 stage-cargo left out of B3 (stale base); cargo gate kind in H304 stage-1 and H309 | no for cargo |
| W11 | Generated folders owned by the ticket | STAGED-READY | LIVE 20:33 | H273 stage-ownership LANDED 20:33 (H291 C3, alone, 7 files) | not checked on workers |
| W12 | One heavy build per ticket (build lease) | STAGED-READY | STAGED-READY | Lease test fix H290 stage-lease LIVE 19:04; per-ticket lease itself in H288 stage-1 (H92), not landed | no |
| W13 | Seal whole graph read; plans stop restarting | STAGED-READY | IN-LANE | Graph chain: A, E, C, B (20:09), D (21:10), F (21:17) LIVE; G, H, K READY (H316) not landed; I, J not ready | no: fresh read at 21:23 still waiting on capacity |
| W14 | Resident incremental graph, per-owner publication | STAGED-READY | IN-LANE | Slices A, E, C, B, D, F live; G, H, K staged; I (edgesEnv) and J (fault boundary) not ready (H315) | no |
| W15 | Sealed, gated tool snapshot | STAGED-READY | STAGED-READY | H293 stage-H94 READY 19:20 (26/26 own tests); not landed | no |
| W16 | Smaller portable build units | STAGED-RED | STAGED-READY | H294 stage-A and stage-B READY 17:59 (not-portable declines modelled 595 to ~168); not landed | no |
| W17 | Self-repairing cache, verify on read | IN-LANE | IN-LANE | H218 stage-H100 left out of B3; new file exists live | no |
| W18 | Native test layer, record and replay | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W19 | Declared file claims and per-agent output dir | STAGED-READY | IN-LANE | H273 stage-claims LIVE 19:45 (claims store); H278 verb, writers, warn in C4 (verb red 19:45, repaired H310 20:07, writers READY 21:05, warn pending) | partly |
| W20 | One capacity model; 32 GiB image cap | STAGED-READY | STAGED-READY | H305 stage-capacity READY 19:53 (32 GiB cap and lane-held eviction); store cap still 256 GiB (capBytes) | no |
| W21 | Tests assert observed; fewer test binaries | IN-LANE | IN-LANE | H288 stage-observed (260 files) typecheck PASSED g1-m15 but its 30 tests never ran | no |
| W22 | One declaration for both sides of saved-data codecs | STAGED-READY | IN-LANE | H295 launched 17:38 for RCF stage; no READY line, no result-H295.md since | no |
| W23 | Speed-floor benchmark for plugin first open | STAGED-READY | IN-LANE | Same lane H295 (silent since 17:38) | no |
| W24 | Declared runner per suite; file-first default | STAGED-RED | STAGED-READY | H288 stage-1 / 1b READY (runner detection by real import statements), 9 touched tests green | no |
| W25 | Planner memory model; plan service | STAGED-READY | IN-LANE | H185 stage (typecheck never run, stale against H256/H263/H282); H295 launched for it, no output | no |
| W26 | Cache images at most 32 GiB; owner and age policy | STAGED-READY | IN-LANE | H276 keep-value LIVE 18:03 (eviction counts live lanes); 32 GiB cap is in H305 stage-capacity, not landed | no |
| W27 | Deadlock-free memory accounting; one queue | STAGED-READY | IN-LANE | H185 stage; H295 launched 17:38, no output | no |
| W28 | Two agents building same target compile once | STAGED-READY | STAGED-READY | H284 stage-1 (in-flight dedupe) READY 17:25; not landed | no |
| W29 | Per-call trace, record and replay | NOT-STARTED | NOT-STARTED | No lane | n/a |
| W30 | Re-measure shared unit store after refill | LIVE | LIVE | A22 16:08 (measurement only) | n/a |
| W31 | API changes all-or-nothing, Rust gate | LIVE | LIVE | `landings.md` 06:02 | n/a |
| W32 | Build-graph cycles, narrow outputs | LIVE | LIVE | stage-H179 06:02 | n/a |
| W33 | Edit-time checks: Cargo.lock, derive, warnings | LIVE | LIVE | stage-A 06:13 | n/a |
| N1 | semio-plugin-interpreter native build refused | LIVE | LIVE | Closed live before 16:25 (H270) | yes |
| N2 | m04 rustup 1.29.2 vs pin 1.29.0 | STAGED-READY | LIVE 18:03 | H265 stage-rustup-pin and H247 rustup-2 LANDED in B3 18:03; m04 now past the rustup failure, held by swap | yes for rustup, m04 blocked by swap (Y11) |
| N3 | Worker disks: m02 unfit, m12 ticket output, m07 leaked image | STAGED-READY | STAGED-READY | m07 image freed 16:36 (H264 collect LIVE); CAS volume fix H279 wire not landed | no: m01, m02, m03, m08, m13 disk-low alert at 21:40 |
| N4 | m01 consent prompt, m16 down, m05 Defender | USER-ACTION | USER-ACTION | m01 is Ready at 21:39 (prompt apparently cleared, not confirmed by user); m16 running; m05 silent | partly |
| N5 | Cache role never restarts on new code | LIVE | LIVE | H244 LIVE 12:14 | yes |
| N6 | Content store 507 "retention full"; CAS at cap | STAGED-READY | STAGED-READY | Refusal fixed H234 09:08. Relief H253 (train A B9), H267, H279 not landed; manual gc 19:33 freed 36.3 GiB | no: CAS 98.3 % of effective cap |
| N7 | Scheduler and worker admissions disagree | IN-LANE | IN-LANE | H256 LIVE 16:20; H282 stage-A LIVE 18:13; H285 pause and H296 x15 READY AGAIN 20:07, not landed | no: 8 workers refusing no-headroom (Y12) |
| N8 | Gates run on coordinator when no worker takes them | IN-LANE | IN-LANE | Typecheck to workers LIVE 16:38; requeue wait fixed H314 LIVE 20:47; fleet offload: fellBack 3172, no-idle-machine 187, queue-timeout 184 (cumulative) | no |
| N9 | fleet collect gaps | LIVE | LIVE | H264 LIVE 16:26 | yes for m07 |
| N10 | Whole-graph read too slow (7.6 h, not sealed) | STAGED-READY | IN-LANE | Graph chain partly live (see W13); fresh read 21:23 on new code is at owners 59/5491 blocked on capacity | no |
| N11 | No idle worker for 30 min | IN-LANE | IN-LANE | Fleet 9 Ready, 0 idle in fleet counts; H289 retired; H307 idle-grant cut staged | no |
| N12 | H203 worker slices red | LIVE | LIVE | SP/H203/s3 09:15 | n/a |
| N13 | Land gate on coordinator, no grant | LIVE | LIVE | H232 08:37, H229 s2 08:48 | n/a |
| N14 | Compiler trees killed as hung | LIVE | LIVE | stage-H226 09:12 | n/a |
| N15 | Land overlay lacks .devcontainer, tool pins | LIVE | LIVE | H247 rustup-1 16:38 | n/a |
| N16 | Worker-side pkill -f killed live roles | LIVE | LIVE | Rule 00:10 | n/a |

## 2. X rows from H260-H291 (19)

| # | Blocker | A23 | Now | Evidence | Gone on fleet? |
|---|---|---|---|---|---|
| X1 | Host CAS unreferenced blobs (rlib/rmeta) | STAGED-READY | STAGED-READY | H279 orphan release and H267 sweep not landed; manual gc 19:33 (48,780 objects, 36.3 GiB); gc running again 21:39 | no: intake continues (see Y5) |
| X2 | fseventsd 21 GB; coordinator swap | USER-ACTION | USER-ACTION | Coordinator swap 38.8 GB at 21:40 (was 20.8 GB), memory pressure warn; kickstart not done | no, worse |
| X3 | Scratch module `.cache/scratch` in go.work | STAGED-READY | LIVE 18:03 | H265 stage-gowork LANDED B3 18:03; m01 now Ready | yes (m01 Ready) |
| X4 | Writer-lock tests red on rustup pin stage | STAGED-READY | LIVE 18:03 | H265 stage-rustup-pin LANDED B3 18:03 | n/a |
| X5 | Test-file gate charge flat 2304 MB | STAGED-READY | LIVE 18:13 | H282 stage-A LANDED B4 18:13 (per-file need, pre-heartbeat charge) | partly: whole read now under-reserved 5412 vs 3072 MB (Y3) |
| X6 | Path leaks: workspace root in proc-macro, dylib outputs | STAGED-READY | STAGED-READY | H281 stage-A (READY 16:58) and H284 stage-2 (READY 17:25) not landed; H287 stage-3 HELD | no |
| X7 | key-incomplete: 512-file manifest bound | STAGED-READY | STAGED-READY | H281 stage-A directory manifest entries (5/5) not landed | no |
| X8 | CARGO_MANIFEST_DIR: 1033 uses in 580 files | IN-LANE | IN-LANE | H287 stages 63 refactored uses; HELD until compile-proven (Y13) | no |
| X9 | upload-entry-gone 8,346 per 24 h | STAGED-READY | LIVE 18:03 | H276 keep-value eviction LANDED B3 18:03; it was a 13:40-13:54Z burst, not retention | not re-measured |
| X10 | Tree "diverged" from git-status digest | STAGED-READY | LIVE 18:03 | H274 stage-view-verdict LANDED B3 18:03 | no label check: 4 trees lagging, 2 stale (fleet) |
| X11 | Duplicate LocalHostName Mac.fritz.box | STAGED-READY | USER-ACTION | H268 stage-hostname not landed; `repo fleet hostname apply` needs sudo on the machine | no: m03, m13, m14, m15, m16 still duplicate |
| X12 | Self-check scratch ENOSPC refusals | LIVE | LIVE | H260 stage-selfcheck 16:26 | yes |
| X13 | Live suite-law red: playground-engines test | LIVE | LIVE | H260 16:20, H251 stage-3 16:26 | yes |
| X14 | Offload "cheap" counted queue and token wait | STAGED-READY | STAGED-READY | H269 stage (7 files, 8 oracle vectors) READY 16:25, not landed | no: cheap 11287 declines (cumulative) |
| X15 | local-slot declines on overloaded coordinator | NOT-STARTED | STAGED-READY | H296 stage-x15 READY AGAIN 20:07 (repaired by H310); 5 % of 153k decisions above ceiling | no: local-slot 705 declines in 15 min |
| X16 | B3 train reds (stage-H98 suite law, H271 A, H273, H276, lease) | IN-LANE | LIVE | B3 18:03 landed H271 A and H276 keep-value; H290 lease 19:04; H273 claims 19:45; H98 platforms stage (H290) still not landed | yes for the B3 reds |
| X17 | m04 native stage fails; m06 workspace stage fails | IN-LANE | USER-ACTION | m04 native and go.work causes fixed (B3, B4); m04 now held by warden swap-free (8.9 GB swap, H301: a person must free swap). m06 is offline (Y10) | no |
| X18 | UDIF 32 GiB image fully allocated at create | NOT-STARTED | NOT-STARTED | Premise refuted by H296: raw sparse images reclaim on attach (248 MiB returned in H302). No action | closed, premise false |
| X19 | Coordinator `.sinc/play` clone 132 GiB | NOT-STARTED | USER-ACTION | Protected play clone; user decides (H317 launch note) | no |

## 3. New rows from 17:35 to 21:40 (Y, 15)

| # | Blocker | Now | Evidence | Gone on fleet? |
|---|---|---|---|---|
| Y1 | 19:13 admission landing broke live typecheck (47 errors, unitCeiling widened to string) | LIVE 20:47 | H312 stage-live-typecheck LANDED 20:47 (typecheck PASSED g1-m07). Gates ran in 6 min after | yes per coordination; not re-run |
| Y2 | Gate "unavailable: infrastructure, requeue" 19:40-20:06 (requeue window expires) | LIVE 20:47 | H314 stage-requeue LANDED 20:47 (queue-timeout 600 s). Fleet infrastructure 1762 and requeue 10 are cumulative, no 15-min window | not provable from status |
| Y3 | Whole read holds 13.9 GB vs 3072 MB grant; all coordinator gates time out on capacity | IN-LANE | Old read stopped by SIGINT 21:22 (manual, H315). Fresh read on new code 21:23 uses 5412 MB vs 3072 admitted (under-reserved alert at 21:40). H318 watches it | no |
| Y4 | Land batch not chain-aware (predecessor outputs and bases refused, chained batches red) | STAGED-READY | H317 stage-chain READY 21:5x, to land alone. Batches (C3, G2, G3) red until then | no |
| Y5 | CAS orphan intake: host free 138 to 75 GiB since 19:33 | STAGED-READY | H253 (train B9), H267, H279 not landed. Fleet at 21:40: host free 81 GB, CAS 98.3 % of effective cap, last collection 408 s | no |
| Y6 | Idle grants hold capacity | STAGED-READY | H307 stage-1 READY ~20:10 (idle grant cut, ad-hoc scripts yield 30 min). H311 proving it. Fleet: 7 grants, 2 waiters, unobservedGrants 1 | no |
| Y7 | Supervisor starvation (m06 launcher stalled 1331 s; m06 offline 3 h) | STAGED-READY | H307 items 1, 3, 5 (aging, warden heartbeat takeover). H303 says m06 starved, no stage for the machine itself | no |
| Y8 | m02 bindings throw on "not current" generation | STAGED-READY | H303 stage-bindings READY 19:25 (test fails without fix). m02 still backoff, attempts 92, failed 40 | no |
| Y9 | m04 make and buildvcs | LIVE 18:13 (buildvcs) | H289 stage-buildvcs LANDED B4 18:13 (launcher -buildvcs=false). stage-nomake (no system make) READY, not landed (conflicts). m04 now held by swap (Y11) | yes for buildvcs; m04 blocked by swap |
| Y10 | m06 offline: no life 3 h, replica 12077 behind, no stage | NOT-STARTED | Fleet attention; store refusal compressed; H303 "no stage". m06 still listed missing | no |
| Y11 | Swap-free warden holds (m02, m03, m04; coordinator swap 38.8 GB) | USER-ACTION | Store memory.json holds swap-free on m02, m03, m04; H301: person must free swap | no |
| Y12 | Eight workers refuse gate work for no-headroom | IN-LANE | Fleet attention at 21:40: m04, m07, m08, m11, m13, m14, m16, coordinator. H282 LIVE 18:13; H285, H296, H298 not landed | no |
| Y13 | Staged Rust cannot be compile-proven (repo cargo fails in overlays; Rust gate sees 2 of ~60 crates) | IN-LANE | H297 finding 18:48; H304 partial; H309 fixes in two stages, gate pending. H287 stays HELD | no |
| Y14 | Staged chains refused by stale bases; repairs restaged by hand | IN-LANE | C1, C2, C3, G2, G3 red; repairs H310, H313; tool fix is H317 (Y4) | no |
| Y15 | Gate capacity-grant timeouts (120 s) under memory pressure | IN-LANE | D red only on capacity timeouts (H310 20:58); C3 tests 245 s; H307, H317, H318 | no |

## 4. Counts (68 A23 rows, now 83)

| Status | A20 (49) | X (19) | Y new (15) | Total |
|---|---|---|---|---|
| LIVE | 14 | 8 | 3 | 25 |
| STAGED-READY | 12 | 5 | 5 | 22 |
| STAGED-RED | 0 | 0 | 0 | 0 |
| IN-LANE | 16 | 1 | 5 | 22 |
| NOT-STARTED | 5 | 1 | 1 | 7 |
| USER-ACTION | 2 | 4 | 1 | 7 |
| Total | 49 | 19 | 15 | 83 |

Changes against A23 (68 rows: LIVE 14, STAGED-READY 30, STAGED-RED 1, IN-LANE 12, NOT-STARTED 8, USER-ACTION 3): 11 rows left STAGED-READY or STAGED-RED for LIVE or IN-LANE. Landings since 17:34 closed or moved W11, X3, X4, X5, X9, X10, X16, N2 to LIVE. Trains moved others to IN-LANE. STAGED-RED fell to zero.

Workers Ready: 9 now, 9 at 15:47. Same count, different set (m01 in, m16 out).

## 5. Top 5 open blockers by development time lost

1. **Whole-graph read and capacity headroom (Y3, W13, W14, N10).** The old read held 13.9 GB against a 3 GB grant, so every coordinator gate timed out on capacity from about 19:33 to 21:22. The fresh read is already under-reserved (5.4 GB used, 3 GB admitted). Lost: most gate and proof time since 19:33.
2. **Stale-base refusals and red trains (Y14, Y4, Y15).** C1, C2, C3, G2, G3 and D all went red or were refused. Repairs were done by hand (H310, H313) and each costs a train cycle. H317 is the fix and is not landed.
3. **Rust staged work cannot be compile-proven (Y13, X8, W6, X6, X7).** H287 has been HELD since 17:44. Its 63 CARGO_MANIFEST_DIR refactors and line tables cannot land. Its fix is H309, still gated.
4. **Worker capacity lost to swap holds and offline machines (Y11, Y10, Y12, X17).** m02, m03, m04 are held by swap-free, m06 offline 3 h, eight workers refuse for no-headroom. Only 9 of 14 are Ready, and the swap fix needs a person.
5. **CAS store intake (Y5, X1, N6).** CAS is at 98.3 % of its effective cap. The relief batch (H253, H267, H279) is still not landed, so manual gc is the only relief. It has to be repeated.

## 6. Open with no lane

- **No agent lane:** W1, W2, W3 (product tickets), W18, W29 (product, per A20), Y10 (m06 offline, H303 "no stage").
- **Lane silent since launch:** W22, W23, W25, W27 (H295 launched 17:38; no READY line, `result-H295.md` absent at 21:40).
- **User action only:** W4 (m05 Defender), N4 (m05, consent), X2 (fseventsd restart), X11 (hostname apply, sudo), X17 (m04 swap), X19 (`.sinc/play`), Y11 (swap holds).
- **Closed by refutation:** X18 (premise false, H296).
