# INV: Inventory of pending items (fleet-blocker wave, 12/12 afternoon to 12/13)

Read-only audit. No source edited, no cargo, no ticket changes. Scope: coordination.md sections "Wave 12/12 Afternoon" and "Wave 12/13 Morning" plus result-*.md of the listed lanes. FLY (flight69-final, /private/tmp/claude-501/s/flight69-final/FILES.txt) excluded; overlaps are noted.

Important: T/🗑️generated was deleted at ~07:00 (coordinator). Everything whose only copy was there is marked LOST. Live status compares against /Users/ueli/Documents/semio via cmp/grep. Sub-agent results were taken as reported; dry-runs and suites listed as "green" are the lane's own claims unless marked "checked".

## Table (sorted by fleet impact)

| # | Lane | Item | Fleet fix | Path (survives?) | Live | Verified | Status |
|---|---|---|---|---|---|---|---|
| 1 | WMB-17 | Boot 37 + mesh probe (ping, 15 min login probe, roster without virtual adapters), gate v7, entry self-test race fix, open/flags for daemon.lock | Names blocked m17 daemon.lock; m05 roster address; no sshd visibility | /private/tmp/claude-501/s/wmb37 (survives, 12 files); T/mesh-probe-boot37.diff (survives, partial: no entry/mesh open-flags) | no (live entry boot 36) | green in scratch: probe 4/0, mesh-logins 2/0, mesh 22/0, healer 25/0, replica main 90/0; entry 55/1 (known load flake); Rust gate twin and ping rows unrun | APPLY NEXT (needs tree seal, no flight) |
| 2 | WMB flight 70 | Below-hard futile loop backoff, stuck state, refusal reason `stuck` (warden/disk admission) | Stops warden churn below hard mark; builds refused at once instead of 30 min waits | /private/tmp/claude-501/s/wmbbo2 (whole host-capacity folder, survives); /private/tmp/claude-501/s/wmbbo; T/below-hard-stuck.diff (survives) | no (wmbbo2 vs live DIFF on controller, real, watermark, schema, disk) | green in scratch: 41 host passes in 600 s vs at most 8; watermark 40/0; disk 19; mesh 22 | APPLY NEXT after dry-run against live; drop its mesh part if item 1 lands; needs product freeze (warden files) |
| 3 | AUT-20/21/22 | Shared directory index (walk 17 s to 4.8 s; 5 consumers 100 s to 89 ms; 426 B/dir) | Graph refresh time, first-owner memory | /private/tmp/claude-501/s/155220182336/scratchpad/aut/set-directory-index.patch (survives, 11 files) | no (2 of 326 lines) | green in scratch: index 6 pass, shared holder 3 pass; indexed-manifests unrun (live-only) | APPLY NEXT (dry-run clean per auditor; run live-only tests first) |
| 4 | AUT-17/18/19 | set-owner-records.patch: owner plus selection in record name; second selection no longer re-infers all owners (A,B,A,B red 12x4, then 12,12,0,0); fixes 3 live-failing suites | Graph re-inference cost; live-red suites | /private/tmp/claude-501/s/155220182336/scratchpad/aut/set-owner-records.patch (survives, 55 files) | no (6 of 479 + lines live) | green in scratch: corpus 3, retirement 2, closure-repair 10, restart-reuse 6/6, leaf-race 9; custody-bound suites (ledger, storage, refusal, optional-cache, native-scope, stopped-wave) UNRUN | APPLY NEXT after the unrun custody suites pass |
| 5 | AUT-18b | set-observation-peer-races.patch (replaces observation-settle.patch) | Leaf-replaced restart race | /private/tmp/claude-501/s/155220182336/scratchpad/aut/set-observation-peer-races.patch (survives) | no (observation module 0 of 13) | green in scratch (leaf-race 9) | NEEDS WORK: user go required for observation file |
| 6 | FLY overlap | flight70 items vs flight69-final | see row 9 | | | | not inventoried (FLY) |
| 7 | HLT FIX-flight70 | Journal gap that cannot heal (terminal state, back-off), case-twin delete, small files before large on a short disk | Workers with cursor below compaction loop forever while sync true; short-disk staging stops at no-room | /private/tmp/claude-501/s/flight70-set (5 files, survives), flight70-base, hlt-f70.py (survives? in T only as flight70-check.py; hlt-f70.py not found in T listing), T/flight70-check.py (survives) | no (settle_gaps absent) | UNRUN (3 tests appended, uncompiled) | NEEDS WORK: 3-way merge with flight69-final on 3 engine files and journal texts |
| 8 | BUD-8 sets 2-5, 8, 9, BUD-10 | bud-flight68-set2..set5, set8, set9; bud-flight69-set10: claim lane after grant (2), graph-plan lending (3), in-place partial growth (4), patient head / blocked growth (5), three product gaps (8), holder custody processHolderV1 (9), Cargo registry writer lock (10) | Serial install, lane-pool refusal, dead-holder deadlock (4,281 MB held), growth starvation, tokio .cargo-ok EEXIST | T/🗑️generated/bud/* LOST. Partial survivor: /private/tmp/claude-501/s/f69int (sets 2,3,4,5,8,9 applied per log; processHolderV1 present) and /private/tmp/claude-501/s/155220182336/scratchpad/bud5 | no (live = set 1, sets 6, 7 only) | green in overlays per lane (TS and Rust lists in result-bud); f69int integration: 2006 pass, 37 files red (6 overlay artefacts) | LOST as set dirs: NEEDS WORK, reconstitute from f69int with diff against live; set10 status unknown |
| 9 | GXA work-debt | MAXIMUM_ATOMIC_WORK_QUOTE / WorkDebt / funds and overdraft (live) plus job-layer hook (not live) | Geometry fuel-1 stalls; TSA group A (43 test failures) | hook: /private/tmp/claude-501/s/155220182336/scratchpad/stage2/tree (6 files, survives) | hook no; first part yes | UNRUN (uncompiled) | NEEDS WORK: compile and run; then apply hook |
| 10 | AUT-3/6/8/9/10 | charge-settle-final, hard-run-library, hard-run-process, warden-hard-run, worker role (workerBuildCaches false) | gc dry-run quoting; bounded hard run; workers clear only temp areas | T/🗑️generated/aut/* LOST; live (charge-settle 02:40, process 03:08; library 03:40 and worker keys 04:10 may be after flight 68 seal) | yes | green live (opening 21, cache-gc 35, watermark 40, deferral 49, within 5); real gc --dry-run never run; dispatcher-missing finding unwritten | LIVE (lost patch not needed); verify gc dry-run |
| 11 | AUT-1 | cache-refusal-backoff (retired-origin 401 on m08) | Worker cache 401 loop | T/🗑️generated/aut LOST; live 208 of 208 lines | yes | green (fleet 21, fleet-status 55, Rust 4/4) | LIVE; cache daemon restart not confirmed |
| 12 | AUT-13/14/15 | farm-background-grant, service-batch-priority, farm-fixture-startms | Farm bound, batch priority | /private/tmp/claude-501/s/155220182336/scratchpad/aut/ (survive) | yes (35/35, 26/26, 4/4) | green (farm 30) | LIVE |
| 13 | BUD-1..7, BUD-3b/4 | bounds-under-grant, lto schema, rule enum (lane-loan), trampoline pin, growth holder, graph-state ask, bud5 top-mark, set 1 (installed 03:06), set 6, set 7 | Serial install, grant bounds, hang, 19200 MB ask | T/🗑️generated/bud LOST (set 1, 6, 7 live) | yes | green in result-bud | LIVE |
| 14 | TSA groups C/E/F and umbrella tree_probe | constructor arity, FILE_SCHEMA header, evaluator case-insensitive bounds, LENGTH reset; tree_probe mount | 10 of 82 ifc test failures; 14 compile errors in stdio-ifc-4x3 --tests | source in live (all_attributes evaluator.rs:1317; machine-domain.rs:57) | yes | UNRUN (no compile after writing) | NEEDS WORK: compile and run the five ifc crates |
| 15 | TS1 / TSA splits | mvd, rules, evaluator etc. split crates | Source boundary | live | yes | check --tests green; tests 42 pass / 82 fail (cause: GXA group A, DEC group B, TSA C-F) | LIVE; tests need work |
| 16 | DEC round 4 | transition-refusal test, sync-tests-2 failure printing; history-record-decode 15/16, sync-tests-2 36/41 | Diagnosability of remaining os reds | live | yes | UNRUN (round 4); round 3 green native-io 16/16, store-command 5/5, command-tests 70, spr-laws 73 | NEEDS WORK |
| 17 | TS3 | 13 crates still over limit; splits reverted; boundary enforcement still report (64 over) | Source boundary; blocks enforcement refuse | live | n/a | n/a | NEEDS WORK (decision; 64 crates over) |
| 18 | TS4 | 8 seam splits open; semio-os-run-base unverified; unit-hashes 1, command-tests 3, os-inference 9 failures | Source boundary | partly live | partly | partly | NEEDS WORK |
| 19 | FMB/FMC/FMD | 2D and 3D command_cost ceilings still red | Interaction cost bounds | live | yes | red, not rerun | NEEDS WORK |
| 20 | UPL | repo cargo reruns admission-wait failures (hooks test) | Stuck cargo runs | live | yes | scheduler 26/26, TS suite pass; hooks Rust test UNRUN | LIVE; run the hooks test |
| 21 | EXC | Rust twin git-shared policy, test git_shared_matches_fixture | Stops refs/codex, refs/copilot replicating | live | yes | UNRUN | LIVE; run test |
| 22 | RVT | Rust receiver stale-resurrection guard | Stale puts over deletes | live | yes | engine scenarios cover indirectly | LIVE |
| 23 | RPB | replica-git-made.patch (one line, cfg for non unix/windows) | wasm build of replica-git | T/🗑️generated/rpb LOST; the line itself is absent live | no | UNRUN | NEEDS WORK: recreate one line |
| 24 | RPB / RPC / RPA | 8 os test crates compile; host-winit World A retirement; restore_fixture_window_config migration; five more crates; sqlite helpers | Repair tickets | live (RPA crates.tsv LOST, not needed) | yes | check green; most tests unrun | LIVE; run tests |
| 25 | GXA custody | custody WouldBlock fix (custody-wouldblock.patch LOST, live) | repo cargo dying with bare Custody(WouldBlock) | live | yes | green: capacity-ledger 45, repo-capacity-command ok | LIVE |
| 26 | TMP | ComputeOriginalCaller, typecheck pin fix, diagnostics count line 50 | compute_pool tests, repo typecheck | live (scratch diffs in T/🗑️generated/tmp LOST) | yes | compute_pool 6/0, typecheck 44/0; diagnostics unrun | LIVE |
| 27 | PF2 / PF3 | wfc 2d/3d stale tests; fem 2d/3d; draw | Repair tickets | live | yes | fem 3d green; fem 2d editor_app unrun; draw unrun; 3d wfc unrun | LIVE; run |
| 28 | GTE / XSP | session import (live, check exit 0), xlsx snapshot model | Compile | live | yes | central_diff_owner 24/7 (drift per GXA) | LIVE; tests need work |
| 29 | REV | historic-revert scan: 135 files restored, 71 ambiguous and 11 delete resurrections left | Lost work | T/result-rev.md, rev-actions.md (survive) | partly | unrun | NEEDS WORK (decision) |
| 30 | NAT / FLW | native publication, boot adoption | Old workers | superseded by WMB-15/16 | | | 7 workers (m02 m07 m10 m11 m13 m16 m18) still need operator install (operator-actions-1212.md) |
| 31 | HEL, LOO, PBR, BTS, SUP, BND, CAP, CP2, CP3, SP2, DLK, LNF, ENF, NAT, FMA-FMD | older install requests | | live | yes | green per own results | LIVE (install requests superseded by flights 60-68). ENF enforcement still report |
| 32 | HLT apply hang (flight67), stage B, hlt.patch, LFT-2/3b/3c/4/6, LFT-1 | landed flights 66-68 | | live | yes | green per result-lft/hlt | LIVE. flight67-set, flight68-final, lft5-set superseded by flight69-final |
| 33 | LFT-5 | missing_shared_rows counts | Attested gap | live | yes | green with flight 68 | LIVE |
| 34 | FLY flight69-final | excluded; 36 of 46 identical to live, 7 differ (attest, engine), 2 at different paths | | | | | FLY owns |
| 35 | folder-watch FSEvents | 3 files | Watch correctness | live (folder-watch-fsevents.diff survives in T) | yes | crate lib 8/0; third red test not run | LIVE |
| 36 | rust-attach.patch, rust-volume-scaling.parked.patch | parked Rust patches in T | | T root (survive) | no | unknown | not traced to any lane; out of scope |

LOST (only copy was in T/🗑️generated, deleted ~07:00): bud-flight68 set dirs (set 1 live, sets 6-7 live, sets 2-5, 8, 9, bud-flight69-set10 not live); aut patches cache-refusal-backoff, charge-settle-final, hard-run-library, hard-run-process, warden-hard-run, elastic-charge-settle (all live or superseded); gxa custody-wouldblock.patch (live); tmp diffs (live); rpb replica-git-made.patch (NOT live, recreate); hlt/hlt.patch (live); wmb/*.patch (live); lft2/apply-lft2.py (live); rpa/crates.tsv (not needed); bud/bud5 bundle (applied; scratch copy in scratchpad/bud5).

Surviving copies found: /private/tmp/claude-501/s/155220182336/scratchpad/aut (set-owner-records, set-directory-index, set-observation-peer-races, farm patches, service-batch-priority); scratchpad/stage2/tree (GXA hook); scratchpad/b34a (boot 34, live); /private/tmp/claude-501/s/f69int (bud sets applied); /private/tmp/claude-501/s/wmb37, wmbbo, wmbbo2, wmbsn, wmbcas, wmbwm, wmbre; /private/tmp/claude-501/s/flight70-set and flight70-base.

Missing and not recoverable from anything found: scratchpad/aut/charge-settle-final.patch (applied live, not needed), scratchpad/bud5cargo (absent), T/result-ts2.md (never written), DRW result (never written), hlt-f70.py (not found).

## Recommendation

Apply next (verified green, not live, high impact):
1. WMB-17 boot 37: /private/tmp/claude-501/s/wmb37 (dry-run against live first; tree seal, no flight).
2. WMB below-hard stuck (flight 70): /private/tmp/claude-501/s/wmbbo2, diff T/below-hard-stuck.diff (drop mesh part if item 1 lands; product freeze).
3. AUT-20/21 directory index: /private/tmp/claude-501/s/155220182336/scratchpad/aut/set-directory-index.patch (run indexed-manifests live-only test first).
4. AUT-17/18/19 owner records: /private/tmp/claude-501/s/155220182336/scratchpad/aut/set-owner-records.patch (after custody-bound suites run).

Needs work:
- BUD sets 2-5, 8, 9, BUD-10: LOST as set dirs; reconstitute from /private/tmp/claude-501/s/f69int diffed against live; set 10 status unknown.
- HLT flight-70 set: /private/tmp/claude-501/s/flight70-set; unrun; 3-way merge with flight69-final (engine proof, follow, journal texts).
- GXA work-debt hook: /private/tmp/claude-501/s/155220182336/scratchpad/stage2/tree; compile and run first (TSA group A 43 failures depends on it).
- AUT observation peer races: user go needed.
- TSA groups C/E/F and tree_probe; DEC round 4; FMB/FMC/FMD ceilings; RPB replica-git one-line patch (LOST, recreate).
- TS3/TS4 boundary: 64 crates over limit, enforcement still report.
- REV historic-revert decision (71 ambiguous).
- Operator: 7 non-mesh workers still need install (operator-actions-1212.md).
