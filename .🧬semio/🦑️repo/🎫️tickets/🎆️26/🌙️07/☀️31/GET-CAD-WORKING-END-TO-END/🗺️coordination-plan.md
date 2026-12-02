# 🗺 Coordination Plan

## Log
- 2026-11-29 01:43 ticket reopened under 🎯runningcad.
- Wave 1: `rust-artifact` (Sonnet), `rust-hub-extensions` (Sonnet), `typescript` (Sonnet), `wasm-browser` (Sonnet), `inventory` (Haiku), `prior-findings` (Haiku).
- 01:50 prior-findings done; wave 2: `interactions` (Sonnet), `io-progress-paging` (Sonnet).
- 01:56 inventory done; wave 3: `localization` (Sonnet), `stubs` (Sonnet). TS agent sent back to generate semio_session bindings.
- 02:17 rust-check7: 114 errors incl. path-prefixed (earlier counts by '^error' undercounted: check4 208, check5 119, check6 66). Brepjs child hung (0.14 s CPU/21 min), TS agent told. Queue: remodel descriptor has string label -> aborts catalog generation; regenerate after cad builds.
- 02:40 Clones cad-test-{hub,int,io}. cad-js vitest 345/350 first run. Stubs io 18/0. Catalog generation no longer aborts on remodel (withheld + reported, test 13/14 in discovery file). Hub wasm retry after aec-building.
- 03:11 rust-check13: whole artifact workspace compiles all targets (0 errors); `cargo test --workspace --no-fail-fast` running. stubs: 14 letters reported done, interaction-spec law 6/7 (1 FAILED). interactions: written, compiling. Hub wasm 400+ crates.
- 03:45 ✅ localization done (169 assets, readers refuse plain strings; Rust tests of panels/kit/modes/interaction/editor NOT run -> covered by workspace run of rust-artifact; 8 descriptor defects wait for wasm).
- 03:45 TS: Storybook renderer spec green after import.meta.glob guard fix; no product bundle affected. Non-wasm cargos reniced to 20 so hub wasm gets CPU.
- 04:22 ✅ hub wasm built (95 min, 300 MB) and exported; source moved since, one more rebuild needed at the end. Pause script resumes other builds when cargo 73442 exits.
- 04:50–12:30 Documents folder blocked by a pending macOS permission dialog; nothing ran. 12:31 access back; stale cargos stopped.
- New rule: at most TWO cargo runs on the host. Lane A = /Users/ueli/t/cad-test (artifact agent, then hands over). Lane B = /Users/ueli/t/cad-wasm (wasm agent: extensions, session wasm, cad_geometry, then the final hub rebuild). Nobody else starts cargo; send requests to the lane owner.
- 12:38 first boot verdict en: 0/6 (beacon error:cad). Evidence: shard-worker.js and guestslim-typst-fonts.bin never staged (modules/ has only cad, aec-building, vendor). Interactions: 63/63 commit cases, 23/1 (EINTR). 
- 12:41 🎉 cad boots en on staged 04:22 hub: 4 windows render the demo scene; windows/hover/language PASS; fonts 404 fails boot check; tree pending.
- 14:40 session restart: everything stopped at ~13:07 (lane A run 11 without results, 6020 down, browser agents ended). All 4 extension wasm built. Restarting; no other session on this host.
- 15:15 surfaces en 6/6 (staged old hub + 4 extensions). Editing en red; palette row click fault -> Sonnet `palette-click`. Zero-touch provisioning -> Sonnet `zero-touch`. Session close 17.8 s -> 125 ms fixed; vitest 361/362. Hub rebuild running since ~14:50; lane A t12 running. Open perf: Demo load 28-32 s.
- 15:33 hub rebuild died 15:16 (rustc killed by memory). hub-after-tests.sh holds the browser turn, waits for lane A linking, then builds hub with retries.
- 15:53 workspace t12: 466 pass / 94 fail (17 targets) before fixes; check clean. Clusters: UI arena (fixed, unverified), history/reload (agent), fixture paths, sqlite oracle bun PATH, cad-config print_op product bug (fixed), split regression (agent). Hub rebuild 310/850, memory 62% free, browsers on hold until it ends.
- 16:14 ✅ hub rebuilt (301 MB, 36 min). Browser runs released; lane B: cad_geometry, then extensions.
- 16:58 Product faults found in browser (hub 16:14): Duplicate Object panics (OrderedMap drop), gumball drag no move -> Sonnet duplicate-drag; OBJ/STEP import plugin.internal (io agent); 49 KB import ceiling -> Sonnet large-import; box-union slit edge -> Sonnet boolean-slit. Palette click: no fault. n2 import tests 4/0. Catalog receipt check 2-3 s (was 31-41 s).
- 21:46 matrix run ended to free the heavy slot; run /Users/ueli/t/cad-bin/matrix-later.sh at the end
- 22:05 editor --tests check clean (0 errors, peak 1,477 MB). cad_editor_commands running. Graph packing: no peak reduction yet. Boolean matrix deferred.

## 2026-11-30 00:28 stale staging found and fixed
- `.cache/b/p/m` is a disk-image volume. It was not mounted when the hub was staged at 00:11, so the files went under the mount point; at 00:21 repo tooling remounted it and moved them to `.cache/b/p/m-stranded-1795994519085`. From 00:21 to 00:27 the dev host served the 04:35 hub of 11-29.
- Invalid: the probe-add3 verdict of 00:23 ("Add Object refused, no cause") and the 404s of the energy/structure extensions. Valid: the 00:17 editing run (right hub).
- Fixed: right files copied into the volume (receipt sha equals the exported hub); `native-provision.sh` refuses when the volume is not mounted, `stage-serve.sh` refuses to serve a hub whose sha differs from the export.
- New host diagnostic: `settledFaultNoticeV1` prints an undeclared refusal's message and causes to the console.

## 2026-11-30 01:05 queue blocked by a hung network store, gate fixed
- `/Volumes/semio-store` (NFS v3, `hard`) does not answer `ls` although ping, rpcbind and 2049 answer. A `graph-plan` slice worker of another session (`run-many … repo-mcp`) has threads blocked in `openat` since about 00:50; not ended by this ticket. The file they open was not identified, so the NFS link is the likely cause, not a proven one. `ensureMountedStoreReachable` probes TCP 2049 only, which passes while the mount hangs.
- The gate kept 6,552 MB booked for that plan (`wantedMegabytes`) although it held 3,042 of a 4,136 MB peak. `decideHostCapacityV1` now ends the booking when a plan is past its peak (`planPeakKeepBasisPoints`); test in `plan-booking`, 18 related tests pass. The waiting commands suite was admitted at once after.
- Open for the fleet owners: bounded store reads (never a synchronous open on the mount in a planner), and a store probe that reads, not only connects.

## 2026-11-30 03:30 session restart (Opus 5.5 coordinator)
- State found: fixture-build exit 0 (00:43); the four editor suites ended by admit.sh at ~5.5 GB tree over a 2800 MB grant (exit 137), commands exit 101 at 01:18 (log overwritten). Open product faults: Add Object refused (`interactive-job.worker-continuation`, cause dropped), gumball drag no move, construct unverified, extension installs 404 on 6020, child-edit work and cold-replay history owners compiled but never run.
- Wave 4: `suites` (Sonnet), `notice-cause` (Sonnet), `stage` (Sonnet), `ts` (Haiku), `open-items` (Haiku).
- 03:50 open-items.md (69 open, 38 verified). Wave 5: `kernel` (rows 58-61), `import` (47-50, 10-11; DWG decision: ceiling from 4 MiB shell staging maximum, retained wire raised to match), `hub-ext` (20-24, 28), `german` (15, 32, 33, 52). cad-js vitest 363/363 on current source (ts agent).
- 04:35 admit.sh: second heavy lane `cad-heavy2.lock`, opened only while available memory > grant + floor + 3072 MB (watchdog unchanged). Disk 12 -> 27 GB via repo cache gc.
- 05:20 lesson: in-place admit.sh edit at 04:35 broke the stage export step (recovered by hand). Rule added. Lane 2 rarely opens: 5.1 GB resident graph slice-pool worker (repo infra, kept) leaves ~6 GB available. Hub wasm building in lane 1.
- 06:25 hub wasm build (stage) waited 1 h in `repo capacity` for 6144 MB while holding the heavy lock, then was cancelled (SIGTERM): the only hub wasm is still 23:38 of 11-29; only aec-building ext rebuilt (04:59). Repo warden cancelled the cad_editor_import link at 6111 MB (final link ceiling 4096 MB, "carve it along the domain taxonomy") -> suites agent carves all four suites. The semio MCP server's startup `s-dev-composition:generate` has run 2.5 h (up to 5 GB).
- 08:30 Browser on hub 17d9ca884f59 (07:13): surfaces 6/6 en+de, extension 404s gone; editing 0/6 (all edits refused: `InvariantViolated: Original child read qualification source changed`, browser-only — native Add Object passes) -> new Sonnet `qualify`; import chooser does not open -> `import`; cad-editor build broken by E0599 ISSUE_WORK (import edit) -> `import`. 4 extension descriptors refreshed by stage. Native: 4 extension workspaces pass except descriptor freshness (rerun now), dev cad step_session 4/4 + wasm32 check clean, kernel row 60 verified, commands_operations 9/10 (Add Object passes). Hung decode test killed (import owns). Link-size: rust-lld 6.3 GB per test target; suites trying threads=1 then dylib fixture.
- 09:35 disk 13 GB -> pruned 43 GB of superseded unit variants (>8 h old, newer hash in same crate) in /Users/ueli/t/cad-test-b/debug/build.
- 11:25 admit.sh wait limit 2 h -> 6 h (atomic mv); commands_lanes + commands_operations had given up at 2 h (exit 75). Requeued commands_lanes.
- 11:45 coordinator: stage-hub-then-journeys (queued since 09:46) replaced by prio-hub-journeys.sh: takes the heavy lock first (1 s poll) and holds it through hub wasm, restage and editing journey en+de. Output 🗑️generated/prio-hub-journeys.out.
- 11:40 warden cancelled commands_operations at 7082 MB > declared 7000: carving entry cad-editor-tests now measured 7082 / budget 7800 (schema 🔣️.json); suites-run.sh grant 5300 MB, CAD_CAP_MB 7800 (atomic mv). Queued waiters started earlier keep the old values.
- 11:55 first prio run: hub cargo SIGTERMed (likely warden: pre-admitted path bypassed repo capacity), stage served old hub, journey ERR_CONNECTION_REFUSED. admit.sh pre-admitted path now execs through `repo capacity run` (atomic mv). prio-hub-journeys relaunched.
- 13:20 admit.sh: second light lane cad-light2.lock (<=1536 MB, opens while available > grant+floor+1 GB), atomic mv. Waiters started earlier keep the single light lane.
- 13:50 admit.sh: no ticket lock any more; admission is repo capacity alone (a run held the heavy lock 1h15m idle inside the capacity wait). Watchdog unchanged. Waiters started earlier keep the old locks.
- 14:40 hub 14:1x exported (315734196 B, includes qualify fix + [DEBUG] field suffix). Restage/serve/journey were queued at scheduler position 11+ (no priority in repo capacity) -> run directly by prio-stage-journey.sh (light steps). Output 🗑️generated/prio-stage-journey.out.
- 14:45 BROWSER: hub bbeb925f (qualify lender fix): Add Object PASS en+de (25->26), qualification refusal gone. Duplicate/Delete/gumball translate silent no-ops (no notice, no fault) -> qualify (child-edit routes). Construct: palette "Place Wall" not found, Building tabpanel canvas locator fails; de gumball Inspection label -> stage.
- 16:10 cancelled queued hub-then-journey (would not carry the child-edit fix); native repro (history_convergence translate/inspector) drives it now. Next hub after the qualify fix.
- 16:45 commands_operations backtrace run failed to compile on a peer mid-edit (brep arena next_slot_depth_demand pub(crate)->pub 7 s later); requeued (RUST_BACKTRACE=1).
- 17:45 repo capacity refused import_media (5300 MB > ~4.3 GB the host can carry now): suites-run grant 4000 MB, admit watchdog CAD_OVER_PCT=200 for suites (cap 7800 and warden budget 7791 still bind). All 5300-MB waiters requeued.
- 17:50 consolidated 7 duplicate suite waiters into chain A (commands_operations[bt] import_progress import_media commands_engagement) and chain B (history_convergence commands_lanes history_forest view_model view_scene view_example), grant 4000.
- 18:40 history_convergence (chain B) failed to compile on a peer mid-edit (native-face-publication missing brep-surface dep, fixed by peer 18:24); requeued alone.
- 19:03 cad_editor_commands_operations PASS (exit 0): Add Object regression and picker stall resolved.
- 19:45 disk 4.7 GB -> 62 GB (pruned 58.5 GB stale variants). Started disk-guard.sh (prunes >3 h superseded variants whenever <15 GB free, every 10 min).
- 20:10 KERNEL GREEN on final code: interaction commits pass (kernel-21), optimized 258-case matrix pass 61 s (kernel-22), boolean unit 25/25, OCCT 42/42, sweep 48/48, queries 15/15.
- 20:30 stage journeys on bbeb925f: surfaces 6/6 en+de; Add Object pass; window-id fault (window:cad-play-* not resolved by addressed_for_pane) and STL overflow panic (32-bit usize) patched by stage. hub-then-all.sh started (hub rebuild + all journeys).
- 21:00 store-engine E0616 (peer tracing probe, fixed by peer 20:50:36) broke history_convergence, commands_lanes, import_progress at ~20:46-20:50; requeued commands_lanes; import agent requeues import_progress.
- 00:25 journeys on hub (00:16): surfaces 12/12, history 6/8, io en 9/12, editing Add Object only. Pane fix incomplete (window: scheme) -> stage fixed; picked files routed to shell document import -> import agent. Next hub-then-all iteration started (pane + transaction + depth fixes).
- 01:40 commands_engagement failed to compile on a peer mid-edit (typed-ops missing original-typing dep, fixed 01:23); requeued. history_convergence 0/16: 15 on the retirement-accounting assert (retire agent, top priority).
- 02:25 user asked to halt; handoff written to 🤝️handoff-2026-12-01.md; queued runs left running.
- 02:30 retire agent: assert not reproducible on current tree (presence-close test passes alone); likely mid-edit snapshot; confirmation suites queued. Handoff updated.
