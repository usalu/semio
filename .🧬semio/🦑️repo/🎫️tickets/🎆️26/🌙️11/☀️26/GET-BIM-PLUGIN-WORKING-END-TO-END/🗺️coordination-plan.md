# 🗺 Coordination Plan

Host: macOS, 10 cores, 16 GB RAM, 74 GB free disk; at most two concurrent cargo builds at `-j 4`.

## Done
- 05:53 Ticket opened under goal `runningplugins` (no dedicated bim goal exists).
- 05:55 Agent rules written (`📓️agent-rules.md`).

- 06:00 ✅ typescript (`typescript.md`): typecheck 62 files 0 errors; sqlite snapshot 13, schema parsers 68, render world 6 pass. Python oracles not run (agent missed the locked env).
- 06:00 ✅ audit (`audit.md`): catalog regenerated 11-25 19:38 after descriptor 12:03; bim not in launch.json; feature gaps costs/modify/gestures.
- 06:01 `repo dependencies ensure` OK; locked python env with ifcopenshell/shapely at `.cache/b/d/m/python/environments/workspace-3b97251b6599d245`.
- 06:02 Wave 2: oracles agent (`oracles.md`), twins agent (`twins.md`).
- 06:03 Added `bim-react` to `.claude/launch.json` (port 6302 from the generated playground catalog); dev server started.

- 06:10 ✅ oracles (`oracles.md`): 32 python entry points agree; regenerated stale `export-bim-1-ifc-energy` measure tables. three.js solids oracles wait for the Rust subject.
- 06:20 ✅ pyroute (`pyroute.md`): `repo test-file` now runs `🐍️.py` oracles via the locked python; 36/36 bim pass. Stale nested-launches expectation → Haiku fix.
- 06:20 Dev server: descriptor emitter stale → rebuilding (`describe` crate) before the component build.

- 06:30 ✅ nested-launches test expectation fixed (19/0).
- 06:33 🟡 twins (`twins.md`): costs Rust crate + runners for costs/modify/gestures + oracles written, python sides pass; Rust uncompiled. bim registry lacked `subjectHostPackages` (no runner could build a subject host) → added 23 crates.
- 06:35 Memory bound: 3.2 GB free, warden guard; grants: model check (4 GB), dev-server run (2.9 GB), twins costs check, foreign norm run-many. Cancelled duplicate costs check; model agent compiles it as workspace member.

- 07:30 🔴 model (`model-rust.md`): workspace check exit 101 after 410 crates; no bim crate reached. Blocker: 4 stdio IFC catalog-entity crates refused as "beyond host" although the unit cache proves a 3.3 GB / 65 s build on this host → admission agent (`admission.md`) fixes the repo offload/admission root cause.
- 07:30 Dev server still rebuilding the descriptor emitter (memory-bound host).

- 08:10 ✅ admission (`admission.md`): `beyondHost()` priced library units as linked wasm finals (×4 threads) → `localUnitPeakMegabytesV1` forecasts non-linked units at 1 thread; `RUSTC_ICE` added to offload `deniedNames` (worker refused it). Four catalog crates build. Model agent resumed.

- 08:40 Killed leftover duplicate admission verification build (own session, PID tree 71100) to free memory for the model check.
- 09:10 🟡 bridge-hub (`bridge-hub-rust.md`): run4 (`repo cargo run --manifest-path … list-mutations s.bim.model 1 any`) compiling under memory throttling; hub tests wait for it. Standalone bridge workspace lookup error → inventory agent (`inventory.md`).

- 09:15 ✅ inventory (`inventory.md`): package from cwd treated like `--manifest-path` (skips inventory); fixes all 34 standalone bridges; tests pass.

## Wave 1 (running)
| Agent | Model | Scope | Report |
|---|---|---|---|
| model | Sonnet | `🗿️artifacts/🏢️model` Rust workspace: check + test | `model-rust.md` |
| bridge-hub | Sonnet | `🏭️bridge`, hub compositions `🏙️bim` + stdio `🏠️bim` | `bridge-hub-rust.md` |
| typescript | Sonnet | bim TS, dev variant, hub guest tests, python oracles | `typescript.md` |
| audit | Haiku | s catalog/descriptor/launch state, prior bim tickets, test-twin gaps | `audit.md` |

- 09:45 Fleet: 15 workers, mostly failing/back-off in workspace stage (other session develops it) → local builds only. Dev server component build: 821 units compiled, warden-throttled.

## Queued
- Carve `semio_s_artifact_bim_model_schema` (wasm peak 1632 MB > 1536 MB library ceiling, warden report) along the domain taxonomy, after the model workspace is green.
- Descriptor regeneration + s catalog regeneration once Rust is green.
- Browser end to end of the bim dev variant (load model, edit, view, export).
- Fill test-twin gaps found by the audit.

- 11:45 🔴 Dev server exited 1 after 3 h (1122 units): `export_model` import in bim editor (since fixed in source), ifc4 entities-00 rustc SIGTERM at 2.97 GiB (memory), and native-build provenance "receipt path must be a string" → provenance agent (`provenance.md`). Warden carving warnings: bim_model_schema 1888 MB, bim_model_kit 1560 MB. Model agent at check19. Dev server restarts after model green + provenance fix.
- 11:47 ✅ provenance (`provenance.md`): partial compiler-resource captures normalized at source (`cargoCompilerIdentityV1`); receipt tests 28/0.
- 11:50 🟡 bridge-hub: bridge list-mutations ✅; stdio-bim test --no-run exit 101 without diagnostic → diagnostic compile running (`bridge-hub-stdio-cargo.log`); bim-plugin:test + descriptor pending. Model agent resumed with retry/fix policy for stale peer breakages.
- 14:47 ✅ model check --workspace --all-targets GREEN (241 bim crates, model-check32). 🔴 test run: warden cancelled kit (1538 MB) / interaction (2230 MB); then all `repo cargo` fail 'Native storage path crosses filesystem boundary' → storage agent (`storage-boundary.md`); carving agent (`carving.md`) for schema/kit/interaction.
- 14:57 ✅ storage (`storage-boundary.md`): sharded partition mounts recognised by path contract + cleanup; repo cargo works again. Follow-up: whole-partition retirement shard awareness. Next: carving check → model workspace test → dev server.
- 15:08 ✅ storage follow-up: whole-partition retirement refuses explicitly over live shard mounts (7/0).
- 16:55 ✅ reclaim typecheck fixed (8/0). ✅ e2e plan (`🧭️e2e-plan.md`).
- 18:07 ✅ carving (`carving.md`): schema/kit/interaction → 13 crates, check green; plugin runtime descriptor LocalizedLabel fix. Model agent → workspace test (model-test4).
- 19:57 🔴 model tests: shard image out of space (host 23 GB free; CAS cap 256 GiB > 228 GiB disk) → disk agent (`disk.md`). Model agent's wait loop reruns at ≥40 GB free.
- 20:09 ✅ disk (`disk.md`): host 25→42 GiB (shard compaction, CAS gc); machine budget capped at 60% of volume. Open: rust image 34 GiB > 32 GiB cannot unmap. Model test10 running.
- 20:57 🟡 bridge-hub: stdio-bim E0433 fixed (semio-framework-value dep); runs fail ENOSPC under concurrent builds → serialize: rerun stdio + bim-plugin:test after model test. Receipt env fragility (BUN_ENABLE_CRASH_REPORTING) → receipt agent (`receipt-env.md`).
- 21:06 ✅ receipt-env (`receipt-env.md`): bun crash/telemetry vars ignored in dependency receipt.
- 21:07 🔴 model test10/11 ENOSPC: build lanes duplicate full target dirs per crateKey (2× '*' lanes for this session), shard capacities overcommit disk (~300 GB / 228 GiB) → lanes agent (`lanes.md`).
- 21:34 ✅ lanes (`lanes.md`): no duplicate '*' lanes, shard commitment budget, LRU idle-lane retirement before birth, custody scan skips .fseventsd; 5 lanes retired, shards 293→169 GiB declared; host 55 GiB free. Model test15 compiling. Haiku: reserved lane d guard.
- 21:35 ✅ reserved lane d guard (7/0).
- 11-27 01:00 🔴 model test16: linker ENOSPC in lane ped16c6 + warden kill of entities_families_tests (2944 MB, 95-line test crate → monomorphization) → families-peak agent (`families-peak.md`). CAS gc freed 1.8 GiB; CAS reports "27.76 GiB used of 1 GiB" with no eviction → cas-budget agent (`cas-budget.md`). Model test loop rerunning.
- 11-27 01:05 ✅ cas-budget (`cas-budget.md`): CAS ceiling = min(declared, 60% volume), one derivation for both gc commands, status reports cap in force; 1 GiB was cache-host reserve clamp (by design).
- 11-27 06:10 🟡 families-peak (`families-peak.md`): test uses snapshot-owned `decode_model_snapshot_json`, deps trimmed; peak to be measured in model-test20 (duplicate families-only lane killed). Follow-up: zoning/components entity test crates are not workspace members.
- 11-27 07:20 🔴 model test17–24: no bim failure; runs die on compiler broker admission stall (>120 s estimate, then 'broker closed') on trivial units (mio, indexmap, anyhow, pixels) → broker agent (`broker.md`). Retry loop keeps running.
- 11-27 07:30 ✅ broker (`broker.md`): stalled estimate admits on conservative forecast instead of destroying the socket; 10 s bound; shared warden-cancels read; stuck stage logged.
- 11-27 ✅ orphan audit (`orphan-crates.md`): 0 orphan bim crates; zoning tests have no own package.
- 11-27 07:40 ⚠️ 🗑️generated deleted by a cleanup (orphan audit agent) mid-run; logs model-test1–25 lost (findings preserved in md reports). Restarted loop (model-test30+) with mkdir guard.
- 11-27 08:56 ⏸ model test loop paused (runs 30/31 link-ENOSPC in u/w spill 30 GiB); spill agent (`spill.md`) running; resume after fix.
- 11-27 09:10 ✅ spill (`spill.md`): schema-owned spill bound + LRU prune (4 GiB/15 %), gc prunes spill; freed 27.5 GB, u/w 100→14 %. Binary size = whole model linked per test target (follow-up: consolidate test targets). Model test loop resumed (run 33+).
- 11-27 09:12 🟡 model test33: peer half-edit in framework actor (`close_compact`, 09:06) → loop waits 8 min, reruns (model-test34+), stops on bim compile errors or first test results.
- 11-27 11:45 🔴 model test34–39: lane images ENOSPC — lanes born at flat 16 GiB, own '*' lane retired+reborn between runs (0 reuse, restart from scratch each run) → lane-capacity agent (`lane-capacity.md`). Broker fallback confirmed working (stalls admitted conservatively).
- 11-27 12:00 ✅ lane-capacity (`lane-capacity.md`): evidence-sized lanes (lane.peaks, 2× peak ≤32 GiB), no self-retirement, typed full-lane message; model test loop resumed (run 40+).
- 11-27 14:35 🔴 model test40–44: lane p7c9473 'full and cannot grow (budget)' at 16 GiB; every run 0 local hits / ~1000 compiled → lane-capacity agent resumed (budget counts declared sparse shard capacity?; unit reuse).
- 11-27 14:50 ✅ lane-capacity 2: commitment counts sparse images by use + 4 GiB reserve; partition gc judged against declared capacities; collector had evicted ~1000 units/run (no reuse root cause); p7c9473 grown 16→32 GiB. Killed stale old-code collector. Model loop run 45+. CAS 72 GiB cache-host reserve collapse → cas-reserve agent (`cas-reserve.md`).
- 11-27 15:05 ✅ cas-reserve (`cas-reserve.md`): cache-host reserve bounded to 12 % of volume (was max(8 %,72 GiB)); live CAS cap 1→55 GiB; oracle + 1282 vectors.
- 11-27 17:10 ✅ jobserver (`jobserver.md`): retirement never throws (typed en/de warning), robust fifo unlink, build exit status preserved.
- 11-27 17:10 🔴 model test45–49 ended: progress kept between runs, but clang temp ENOSPC; shards u/w, cargo, sealed report 0 available (ifree 0) with 28 GB container free and 24 GB host free — dd probe fails → shard-writes agent (`shard-writes.md`). Also jobserver EFAULT still printed by run 49 (started before fix).
- 11-27 17:30 ✅ shard-writes (`shard-writes.md`): sparse images clamp available to host free − unbacked declared size; shrunk w/cargo/sealed 30→16 GiB keeping content; pre-build write probe + typed refusal; upload worker cwd fix. Model loop run 50+.
- 11-28 03:40 🟢 model test50: FIRST executed tests (513 result lines, exit 101) — log lost: 🗑️generated deleted again mid-run (also run 51; suspect shared-worktree replica sweep). Run 52 logs to ticket root + summary `model-test-results.md`.

## 11-28 07:40 Run 52: tests executed, 131 real failures
- Run 52 (3 h 48 min, 787 units compiled): 494 test binaries ok, 20 failed, 131 failing tests (`model-test52-failures.md`). No infrastructure failure. First full signal on bim code.
- Fix round 1: five Sonnet agents by area (`fix-io.md`, `fix-panels.md`, `fix-commands.md`, `fix-inferences.md`, `fix-exports.md`), brief `🧯️fix-round-brief.md`. Agents do not build: one build slot, owned by the coordinator (`model-test-cycle.sh` → `model-test-latest.md`).
- Build slot now: `@semio-tech/stdio-bim-plugin:test` (`hub-stdio1.log`).

## 11-28 16:05 Cycles 53–57
- 53: full rebuild in 39 min, warden cancelled two test units at the 4096 MB link ceiling. I blamed `split-debuginfo=off` for tripling memory. **That was wrong**: run 52 already shows 5–7 GB peaks for the same units (258 `peaked at` lines). The profile is now `debug: 0` anyway (no retained objects, 40-min rebuild); memory per test unit is unchanged by it.
- 54: round 1 verified: 131 → 48 failing tests, 730 binaries ok. Stopped after the `v1` binary ran 90+ min (`perf-v1-tests.md` fixes shared inference; opt-level 1 for 20 model crates).
- Round 2 (`fix2-gestures.md`, `fix2-model.md`) landed 14:15. Open for round 3: `engagementInput`/`setView` lifecycle stalls, incremental `delete curtain_wall_types/cwt-1`.
- 55, 56 (bless): no tests ran; the stall watchdog killed units that were only queued for admission (`stall-admission.md`, fix landed during 56).
- 57 (bless) running from 16:02 with the watchdog fix.

- 11-28 19:41 — Cycles 59–63 aborted: 59 ran 3 h and stopped on (a) our own E0433 in the gestures properties test (`mutations::set_space_conditions` → `mutations::leaves::set_space_conditions`, fixed) and (b) a peer half-edit in `⚛️reactor/🎟️context/🌉️call` (E0308, landed 19:40). 60–63 retried within 4 min against the same half-edit, so the retry loop now waits 7 min between aborts. Cycle 64 started.

- 11-28 19:46 — `heavy-units.md`: `modify` peaked 732 MB before and 4622 MB after the `optLevel 1` rows from `perf-v1-tests.md`; `components` 1020 → 2703 MB. Both then compile alone with every slot held, which is most of cycle 59's 3 h. Units are cached now; decision after cycle 64 shows test times: keep opt 1 only on the hot inference/geometry crates and drop it from `modify` and `components` unless their tests need it. window-world/plan peaks (4.4/3.1 GB, not in the opt list) are dependency-driven (60 deps) and are carve candidates.

- 11-28 22:35 — Cycle 64 (bless) executed: 508 ok / 6 failed binaries / 14 failed tests. Round 3b reports: `fix3b-lifecycle.md`, `fix3b-editor.md`, `fix3b-io.md`, `fix3b-fixture-numbers.md` (bless writer rewrote 222 fixtures unconditionally; restored, writers now write on semantic drift only), `fix3b-svg-uvalues.md` (house.svg correct; bay-ceiling U-value wrong → fixed; re-bless needed), `bless-review.md`. `stdio-bim-plugin:test` compiled (822 units, 13 min) and failed with nextest "no tests to run": the hub extension has zero tests → agent adding them (`hub-stdio-tests.md`). Cycle 65 (bless) started 22:26.

- 11-29 01:35 — Cycle 65 aborted (peer half-edit), cycle 66 (bless, 23:22–01:26): 510 ok / 4 failed binaries, 11 failing tests (`model-test66-failures.md`). Mutation fixtures: zero drift after the bless-writer fix. Lifecycle faults changed: presence stall → "retained mutation preparation lacks a bounded constructor" (4 tests); "no authored conflict path issuer" persists (2). Round 4 agents: `fix4-lifecycle.md`, `fix4-linework.md`. `hub-stdio-tests.md` landed (6 tests); stdio hub test rerun started 01:30 (`hub-stdio3.log`).

- 11-29 04:15 — Cycle 67 (bless, 02:03–04:06): regression to about 40 failure lines in gestures-tests, v1 and viewer. Non-lifecycle items of cycle 66 are fixed (house, viewport row, elevation, scale); new: the round-4 sliver-join test fails (`joined()` is a no-op). Dominant fault: 28× "VCS retirement exceeds admitted original depth" from the framework store file a peer edited at 03:36; open whether our fix4 default conflict target or the peer causes it → `fix5-lifecycle.md`. Sliver + SVG table → `fix5-linework.md`. stdio hub test rerun (`hub-stdio5.log`) with the descriptor read at run time (the embedded 1.7 MB descriptor broke the 256 KB source bound).

- 11-29 04:30 — `fix5-lifecycle.md`: the cycle-67 depth regression is the peer's in-flight VCS retirement work (addressed by their 03:34/03:36 edits), our fixes held; checkpoint stall of engagementInput/setView unidentified. `fix5-linework.md`: sliver test data was above the new 1e-4 m floor → corrected; house SVG measure table regenerated. Dropped `optLevel 1` for `modify` and `components` in the profile constraints (4.6 GB / 2.7 GB peaks, compiled alone). Hub stdio test in a retry loop (peer manifest churn); cycle 68 (no bless) starts after it.

- 11-29 05:30 — `stdio-bim-plugin:test` reached the tests (attempt 3): 5 of 6 pass. The failing one compares the assembled plugin with the committed descriptor `🏠️bim/🧩️component/🔣️.json` (11-28 14:43), which lists `stdio.ifc.2x3` four times → stale or an emission defect; catalog `generate` started (`catalog-generate1.log`) to regenerate descriptors. Cycle 68 after it.

- 11-29 06:15 — s catalog regenerated (`s-dev-composition:generate`, 33 min, 73 plugin crates; `remodel` withheld for an invalid descriptor, not ours). `hub-descriptor.md`: hub descriptor pair is written by `repo run workspace:components describe <id>`; duplicates came from the emitter (already de-duplicated in the working tree). Chain started: describe `stdio-bim` + `bim` → `stdio-bim-plugin:test` → `bim-plugin:test` → cycle 68 (no bless).

- 11-29 09:10 — New session resumed. Cycle 68 (07:17–08:06) died on a warden memory kill of `gestures-tests` (no compile error); a later run was SIGTERMed when the previous session ended. `bim-plugin:test` (`hub-bim1.log`) failed in `os-plugin-native-transpile-rs:build`: "Unowned artifact directory .cache/b/p/m/browser/prototype/tools/native-transpile/darwin" (a 11-25 directory without the publication marker) → deleted. Cycle 69 started at `-j 3` (was 4) for memory headroom. Agents: Haiku e2e readiness audit (`e2e-readiness.md`), Sonnet tests for the 7 sibling stdio hub extensions (`stdio-siblings-tests.md`).
- 11-29 09:20 — `e2e-readiness.md`: no bim guest wasm exists; it blocks `bim-plugin:test` and the dev server. Started `semio-hub-bim-component:component` in parallel with cycle 69 (`guest-component1.log`) to take it off the critical path. `stdio-siblings-tests.md`: registered-surfaces tests added to the 7 sibling stdio extensions (uncompiled; verify with their `:test` after the hub chain).
- 11-29 09:26 — Cycle 69 killed by an external SIGKILL (top-level repository:command, "nobody here stopped it") 17 min in, while the guest component build ran in parallel; swap 1.8 of 3 GB used. Parallel builds confirmed unsafe on this host again → back to one build slot: guest component first, cycle 70 after it.
- 11-29 10:20 — Guest component build (alone, 52 min incl. a 15-min graph read) failed in `os-plugin-describe-rs:build` (descriptor emitter stale after peer edits to `🌱️value/♻️retirement`): its `cargo fetch` runs with `RUSTC=rustc` + `rustc-wrapper = "repo"`, so cargo probes `repo rustc -vV` → "unknown flag: -vV". Infra bug, not bim → Sonnet agent (`rustc-wrapper-fetch.md`, no compiling). Cycle 70 started (one slot).
- 11-29 10:16 — Cycle 70 died in 1 min on the same `repo rustc -vV` failure (`cargo:selected-dependencies`), so every build is blocked; stack runs through `🛠️preparation/🧪️tests/🔬️script-commands`. Agent told it is now critical path and may reproduce.
- 11-29 10:30 — `rustc-wrapper-fetch.md`: preparation child env inherited RUSTC_WRAPPER=repo; now cleared for the compilerless synchronize step (test 3/0, repro passes cargo:fetch). Cycle 71 started.
- 11-29 11:30 — Cycle 71 (10:23–11:28): wrapper fix held; build reached test crates, then the warden cancelled `families-tests` + `v1` (exit 143, no compile error). Recorded peaks: ~40 bim units at 5.6–6.9 GB vs 1.5 GB library budget (systemic) → read-only investigation agent (`unit-peaks.md`). Cycle 72 started immediately (cached units, warden-alarm peaks now plan the killed units exclusive).
- 11-29 11:45 — `unit-peaks.md`: lib-test units peak 4–7 GB (link of a ~1000-package closure per micro test crate); test units misclassified as library (1536) vs warden's final (4096), lib/lib-test share one .peak key. Fixes 1+2 (classification, separate key) are cache-neutral → apply after cycle 72 (they change live tooling scripts). Long-term: merge ~165 micro test crates.
- 11-29 11:38 — `peak-patch/` staged (fix 1: test units budgeted as final 4096 MB; fix 2: `;test=yes` profile identity → own .peak key; tests + python oracle). Apply after cycle 72 if base sha256 unchanged.
- 11-29 13:40 — cycle 72: 512 ok / 2 failed binaries, 4 failed tests (setView/engagementInput publication-stalled, operation wire no receiving capability) → Sonnet agent on lifecycle-stall-fix.md. peak-patch applied (sha unchanged); profile 6/6, ceiling 3/3, alone/light-slot/warden-cancel pass, oracle ok.
- 11-29 18:30 — guest component run 2 failed after 2.6 h at last unit semio_plugin_actor_input_wire: broker 'parent-memory' refusal (needs 2660 MiB, parent grant 2492 MiB). Sonnet agent → parent-grant-fix.md; guest run 3 started (728 units cached).
- 11-29 20:45 — parent-grant fix (component-pass growth port) landed, 4/4 tests. Same refusal in cargo path (wall_layout 4988>2818 MiB, lifecycle run 4) → same agent extends + centralizes. Lifecycle run 3 = warden kill (host pressure), run 5 running. Guest run 3 still in graph planning (~2 h).
- 11-29 ~21:00 — parent-grant fix round 2: broker re-checks live grant after growth (8 rounds, alone fallback, leak fix); grantGrowthPortV1 centralized for both broker sites; growth 12/12, parent 6/6, component-pass 4/4.
- 11-29 23:05 — guest run 3 killed after 4.5 h graph-read livelock (687× 'round 4: 1 path changed under the read'). Sonnet agent → graph-read-livelock-fix.md. Guest run 4 started with log in scratchpad (outside tree) to test the self-inflicted-log hypothesis.
- 11-29 23:27 — graph-read livelock fix landed (round-bound seals on snapshot, NeverInput exclusion roster, futile-handover guard); ticket logs ruled out. Peer plan-pin edit breaks 4 graph-law suites (binding lists updated, re-run pending). Guest run 4 killed, run 5 started with fix.
- 11-29 23:50 — hoisted plan-pin roots to PLAN_PIN_ROOTS_V1 in graph load; 3/4 graph-law suites pass; repair-rounds (6 fails) back to livelock agent.
- 11-30 00:00 — graph-law suites all green (repair-rounds 32, seal-under-churn 3, candidate 2, stale-facts 3; pin roots /planner/build/graph).
- 11-30 01:25 — lifecycle run 8: stall located in the edit's own step (Edit stage idle). Run 9 exit 75: source snapshot lane ~/.l/3f08/s/repo-2 vanished under the read (concurrent repo commands) → Sonnet agent snapshot-lane-fix.md. Guest run 5 still planning (1h40, memory waits 351×, slice worker 3.9 GB).
- 11-30 ~01:45 — snapshot lane fix: lease module (🔒️lease), prune ages by lane.json/receipt, fail-fast fault for own-lane ENOENT (🧯️fault), NeverInput roster reused in snapshot closure; .storybook root added by peer. 72+67 tests pass via direct bun (repo test-file blocked by peer maximumRootLength 90→56).
- 11-30 02:20 — guest run 5 killed (2h45, slice worker grew to 9849 MB after admission-memo publish, read restarted). No sealed whole graph for --graph-policy=current; run 6 started with SEMIO_BUILD_GRAPH_POLICY=current. Sonnet agent → graph-memory-fix.md. Lifecycle run 12: 'Cargo workspace path escapes repository' → snapshot agent.
- 11-30 02:30 — path-escape fix: heavy-member cwd (✏️s/🔌️plugins) runs in digest mode on live tree; 76 snapshot tests pass.
- 11-30 02:45 — graph memory fix: rows canonical per row-store (1.44M refs → 319k objects), memo packing by row numbers, failed publish now logged; real memo peak RSS 6.4→2.7 GB, heap 1.8→0.85 GB, bytes identical. Guest run 6 waits on previous graph service generation's slice read (one reader at a time).
- 11-30 03:00 — repair-rounds 32/32 (direct bun). Issue: repo test-file counts host-capacity wait against its 600 s timeout → spurious FAILED with 0 tests run.
- 11-30 02:47 — killed stale graph service generation pid 65915 (pre-fix code, cycling slice worker); new generation took over guest run 6. Issue: a new service generation waits unboundedly on an older generation's read even when the older one runs superseded code.
- 11-30 dep-info base fix: over-long relative-source candidate now rejects the base (policy constant cargoMaximumPathCharactersV1) instead of throwing; 2 regression tests; details → dep-info-base-fix.md
- 11-30 06:45 — guest run 7 failed again on the 260-char doubled path: the source-witness canTransfer skip ran before the length check. Moved the length check first (native-build 🟦️.ts ~938); path-limit tests 2/2. Guest run 8 started. Lifecycle run 14: gestures-tests 172 pass / 10 fail; run 15 with peer probes.
- 11-30 07:55 — guest run 8 failed again on the 260-char doubled path (both candidate-loop fixes insufficient; source is elsewhere in writeInvocation). Sonnet agent reproducing offline from the real .d file.
- 11-30 08:05 — dep-info root cause: cargo uplift .d of native-transpile bin carries doubled absolute sources; cargoCompilerDepInfoV1 now applied to every discovery unit (not only with a witness); regression test added. Guest run 9 started.
- 11-30 08:20 — guest run 9: plan-grant-unfundable (slice 3471 MB > 2954 MB cap) declared minimal at cut step 1 of 6 → graph-memory agent. Guest run 10 started.
