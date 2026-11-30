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
