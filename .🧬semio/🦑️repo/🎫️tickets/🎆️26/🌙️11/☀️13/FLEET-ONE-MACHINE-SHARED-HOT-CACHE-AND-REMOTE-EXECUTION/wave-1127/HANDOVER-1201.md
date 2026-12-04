# 🧭 Handover Wave 1201 (12/02 02:00)

Resume prompt for a new coordinator session:
> Continue the goal "workfleet ready end to end, fast for development, worker blockers gone" from `wave-1127/HANDOVER-1201.md` in ticket 26/11/13 FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION. Read brief-wave-1201.md (all addenda), this handover, status-1201-progress.md and the tail of coordination.md, then keep the landing train and one repair partner running and close the remaining blockers.

## Machinery (keeps running without agents)
- Queue runner `T/🧰️scripts/H403/runq.sh` pid 732 (queue.txt, slots.sh cap 2 / 1 when swap free < 1 GB, overlap.py, land1.sh). Logs `T/🗑️generated/H403/train.log` + `land-<id>.txt`. Never start a second runner.
- Stopgap (forbidden as a solution, delete when H441 lands): `T/🧰️scripts/cache-rss-guard/run.sh` (pid in `T/🗑️generated/cache-rss-guard.pid`). H434 is withdrawn; H441 replaces it. `T/🧰️scripts/sg-sweep/run.sh` ended (H405 live).
- Stage roots: `/Users/ueli/semio-wave-sp/1201/<LANE>/` (durable); older OLD stages backed up at `/Users/ueli/semio-wave-sp/old-VO2sOR`.
- Lanes alive at handover: H438 (lander), H439 (repair partner). Lane table + ids: coordination.md section "01:20 (12/01) WAVE 1201".

## Landed in wave 1201 (20)
H397, H412, H405, H390, H408, H407, H415, H417a, H414, H424, H419-schema, H410, H429, H416, H400c, H433, H409, H387d, H418e, H428c. Effects: landings unblocked (image cap), workers adopt code again (H415), no manual graph reset (H408), dependency loop gone (H409), Linux retirement (H429), single builder (H410), plan funding (H416), store 507 gone (H414), bounded graph-server read (H433), memory release (H428), warden 4x cheaper (H424).

## Queue (priority) / open stages
H441 (cache server leak root fix, replaces withdrawn H434; no self-restart) → ready chain H420 (landing 01:45) → H422 → H430 (tools stage; workers keep print+dotnet) → H437 (stage-death attribution, m05 replica-held disk) → H406 (fleet gates per file) → H384 (`H436/H384`), H373 (`H436/H373`), H398, H394, H341, H388 (`H436/H388`), H382s2, H381, H421a/b, H417b/c, H419-policy, H413, r285 chain → `repo land baseline`.

## Fleet state (A29 15:00 12/01)
Ready 5/16 (m01 m03 m04 m10 m11). Main blocker: memory in the readiness workspace stage (~8 GB plan on 16 GB workers) — cures H420/H422 (+H418, H428 landed) in the train. Next census: run a Haiku audit like A29 after H420/H422 land.

## Open problems
1. Fleet cache server leak (~11 GB footprint / 30 min) — H441 (root fix); H442 graph read heap retention (replaces H433 checkpoint-restart).
2. Coordinator OS daemons: fseventsd 50 GB, mds_stores 24 GB footprint (swap 56/57 GB) — fixed at the source by H440 (user rule 12/02: restarting is never the solution). Root cause is file churn from land overlays/clones; consider moving land overlays to a separate volume without fseventsd logging (needs design lane).
3. Plan read memory per owner (8.3 GB / 621 owners; 15.7 M strings) — measure on an idle machine below load 40 (H428/H433 scripts).
4. Landing throughput: 25–50 min per land on the coordinator until H406 lands.

## User actions (non-blocking)
g1-m05 power/network + Defender exclusion `C:\semio` + free C:; g1-m09 never provisioned (`wave-1125/prompt-g1-m09.md` or retire); g1-m12 offline; duplicate host names (m03 m06 m13 m14 m15).

## Lessons (also in memory)
- Measure memory with `footprint -p`, not RSS (cache server leak hid in swap).
- Old-format capacity grant rows can pin GBs forever (`~/Library/Caches/semio/host-capacity/grants/`).
- Landers/repair partners end their turn unless told explicitly to keep polling; retire them at ~225k context with a handover.
- Lanes running their own land checks starve the train: the train's land is the check (addendum 02:15).
- Self-matching `pgrep -f` waits never end.

## Update 12/02 04:30 (weekly usage 92 %, no new lanes started after this)
- New user rule (brief addendum 02:35): restarting is never the solution; memory bounded by construction at any uptime. H434 withdrawn.
- Landed since 02:00: H420, H422 (worker plan chain complete).
- Alive at 04:30: H443 (lander), H439 (repair partner), H441 (cache server leak root fix, replaces H434), H444 (fleet git object-store maintenance: 307k loose objects/251k dupes, 13 GB .git, `git status` > 90 min → GitKraken/staging hang), H449 (graph row/string interning; lead: 4.8 M objects vs ~277k distinct rows).
- READY in the train (order/after-ids in queue.txt): H440 (fsmonitor off, unindexed scratch volume, foreign-baseline admission, narrow watches + lint), H442 (removes H433 checkpoint-restart), H445 A0→A1→B (typed waits + lint; supersedes H342/H347), H446 stage-a (hermetic tests; replaces H421b), H447 (median-per-kind predictions; after H445), H448 a (edit-time owner registry; after H382s2) and b (os-mcp:e2e), H430 (title fix pending H439) → H437, H384 (restage pending H439).
- Worker feedback wave 9 mapping: worker-feedback-wave-9.md. Swap analysis: research-swap-causes-1202.md. Git slowness: research-git-staging-slow-1202.md.
- After H441 lands: stop cache-rss-guard (pid file), run `T/🧰️scripts/cache-rss-guard/observe.sh` (log only, 6 h); flat < 3 GB → delete the guard directory.
- Follow-ups not yet laned: wire H447's grow-or-wait table into memoryUnreachable / ancestorHolds / unbounded attaches wait (after H445); migrate the 367 untyped loops under H445's ceilings; land overlays onto the unindexed scratch volume (needs link-farm redesign, EXDEV); replica daemon 1.4 GB heap diagnosis; injectable memory sampler for hermetic tests; delete T/🧰️scripts/cache-rss-guard once H441 lands with a flat footprint.
- 12/02 08:40: H452 READY (front of queue) — land overlays retained + updated in place (fseventsd growth source). Follow-ups: same for remote-worker request overlays and agent staging overlays (mk-ov.py); verify retired-lane overlays are swept.

## Update 12/02 13:15 (weekly 94 %, final coordinator update of this session's budget)
- Landed since 04:30: H441b (cache server bounds, no restart), H452b (land overlays retained → fseventsd growth source removed; fseventsd left the top memory list), H430 (tools stage), and earlier H420/H422. cache-rss-guard kill loop is STOPPED; observe-only log T/🗑️generated/cache-observe.txt.
- Cache server still grows after H441 (1.2 → 5.3 GB, governor at "hard", 4.1 GB heap after GC, 503 storms). H454 staged (bounded interner −26 %/sidecar, shed() drops verdicts, v1/memory-facts.json every 60 s). NEXT: stream the staleness judgement per shard (it builds entries/owners ~6 M/byKey for all 418k rows at once) or defer it while governor level ≥ 1; pack digests as raw bytes (−40 %). Read v1/memory-facts.json after H454 lands to name the remaining retainer.
- H453 is lander + repair partner in one (runner pid 732). H384 still blocked by a live-red runner rule test (Rust helper files without manifest) → H453 fixing.
- H440 watch test: Nx now lives in the tools image (.cache/b/t/m/nx/…); `.cache/nx/installation` path in setup-sdk/test is stale → test fix (H453).
- slots.sh cap=1 until H384 lands, then cap=2.
- 12/02 15:30: Landed since 13:15: H453comb3 (H384), H454b, H394f, H453hub. Cache leak root identified: unit-cache retirement at the high watermark runs every ~60 s, retires 0 entries, store grows to its cap (30 → 52.6 GiB in 23 min), each pass rebuilds arrays → H456 (lander + repair + this fix). H455 made direct live edits (memory governor heapStats → jsc.heapSize) — fold into a stage.
- 12/02 15:50: worker feedback wave 10 → worker-feedback-wave-10.md; lanes H457–H462 for themes 1–6; themes 7–14 queued for the next usage window (listed in that file).
- Follow-ups: wire H459 (lanes/reservations) into the broker after H445; wire H460 receipts into trusted-catalog-bootstrap + engine jobs; H456 next: heap marks around pinLive/planBlobBound/collectNow, fresh bound in writePins.
- TOP follow-up next window: owner-scoped admission — foreign file reads become sealed inputs, not owner admissions (H458 finding: 607/611 owners via file edges).
- Follow-up: make the remaining storage-law markers snapshot-aware, then flip run/run-many to frozen-root reads; apply H457's publish gate to unit, descriptor, wasm-component and run-output caches.
- 12/02 16:30 FINAL STATE OF THIS SESSION'S BUDGET: no lander/repair agent alive; runner pid 732 works through queue.txt (23 entries incl. H456 running, H457, H458–H462, H444–H448). First thing next session: start a lander+repair lane from W/result-H456.md + this file, read train.log END lines since 15:40, re-queue infra refusals, restage stage-caused ones. Then the TOP follow-up (owner-scoped admission: foreign file reads as sealed inputs) and wave-10 themes 7–14.
- Follow-up H462 Rust part: drop bulky installedKinds details first (keep the message) in 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🗿️artifact/🦀️.rs.
- 12/02 16:45: final-budget lanes H463–H469 started (see coordination.md); if usage runs out, resume each from its W/result-H46x.md.
- Follow-up H464: wire the 'seal' port at loadBuildGraphUnpinnedV1 (digest = file content hash, produced = H458 producerIndexV1 lookup) to realise the 605→5 owner closure reduction on live.
- Follow-up H468: wire cargo-closure (closed per-plugin workspace) into repo run/test cargo operations for plugin builds; measure warm FEM iteration; follow [patch]/package.workspace; decide shared cache for closed builds.
- After H456+H465 land: read 'phases' in .cache/b/p/m/fleet/cache-server/v1/memory-facts.json + T/🗑️generated/cache-observe.txt; if the cache child stays flat < 3 GB for 6 h, delete T/🧰️scripts/cache-rss-guard/ (restart-based stopgap; run.sh already stopped, observe.sh logging).
- Follow-up H467: declare phases for the five heavy engine jobs + release stages; verify a real trusted-catalog-bootstrap resume (cargo/jco) after H460b+H467 land.

## FINAL 12/02 20:15 (weekly usage 96 %, resets 12/05 23:00) — start here next session
Landed today (12/02) after 13:00: H453comb3 (H384), H454b, H394f, H453hub, H382s4, H456, H457, H442c, H460b, H459c, H417d, H417e (+ earlier H441b, H452b, H430, H420, H422, H418e, H428c, H387d).
Queue (runner pid 732, no agent alive): H465, H467 at the front; then dependency-blocked entries (see below).
Blocked / needs a lane first thing:
1. H445A0 has 5 real three-way conflicts → restage it; H445A1, H445B, H447, H461 wait on it (queue says H445A0b).
2. H458 tests gate red (worker-memory slice test after a typecheck fix) → fix; H464 waits on H458d.
3. H440c: setup-sdk still uses stale `.cache/nx/installation` (Nx now lives in the tools image .cache/b/t/m/nx/…) → resolve via tool registry; H444 (git object maintenance) waits on it and has a true conflict in replica.ts.
4. H448a refused (16:01) → restage; H469 (catalog) needs it (2 bases on H448a output).
5. H468f tests gate red (Nx graph backing + live-inference inputs test) — check live-red vs stage.
6. H419p, H413b true conflicts → restage. H388e: Rust blast radius 3,597 → split.
7. H466 (run/run-many frozen root) NOT queued: land only with an immediate `repo run` + `repo run-many` smoke test and rollback on failure.
8. Wiring follow-ups: H464 seal port at loadBuildGraphUnpinnedV1; H468 cargo-closure into repo run/test; H459 lanes/reservations into the broker; H467 phases for the five engine jobs.
9. Cache server: verify with memory-facts 'phases' after H465 lands; delete T/🧰️scripts/cache-rss-guard when flat.
10. Wave-10 themes 8–14 (rebuild fan-out/linking, guest-protocol harnesses, narrow e2e entry points, replica intent leases, scratch storage).
- 12/02 21:30: queued H440d (Nx via tool registry, watch test green) → H444b (git object maintenance, unchecked); H445A0b landing, then A1b/B/H447/H461. H440d's own check saw 3 warden-test failures (untraced; H440 changes foreign-baseline admission) — if the train refuses H440d on them, fix in the stage. H464 blocked until H458 is fixed.
- Open (H473): live slice-memory first-owner test uses 590 MB vs its 360 MB limit (red on live, real memory issue in the first-owner probe path); memo-row byte-ratio test flaky under load (638 vs 618).
- Open (H475): land Rust-gate classifier treats removing a [TRACE] print (+ an unused import) as an interface change (5 and 84 'changed public names' for plugin-runtime-ops / plugin-reactor-lifecycle) → blast radius 3,619 → refusal. Fix the classifier to detect body-only changes (compare public item signatures, not file diffs). H388f3/f4 depend on it.
- Open (H479): wire jobPhases.begin into the release driver's options (call site that runs runNativeBuildDriverV1 for play build --configuration=release) with H467's disk store, per-job output members + input hashes, generation id from H457's manifest; then release stages after the 14 jobs.
- Open (H480): repo bench preview needs H349 (repo land proof) to land; add preview/fanout to operations catalogue + help fixtures + Rust parity; calibrate phase prefixes from real ledgers; run the first real edit-to-preview baseline (editor-only vs shared schema change).
- 12/02 22:00: H477 and H466 HELD (smoke test + rollback required, re-append next session). H467 refused (hub provenance tests helper without runner). H448a3 refused (land test + taxonomy-lanes typecheck) → H469 blocked.
- Open (H471): H445A0c likely refused on the component-pass streaming test: live stub workspace (changed 12/01 19:42) is not a registered Cargo profile owner ('Registered actual Cargo profile workspace owner required') — register the stub owner (live fix) so the stage's wording edits can land; H445A1b/B/H447/H461/H478 chain waits on it.
- 12/02 21:55 END OF BUDGET (98 %): no agent alive. Runner pid 732 lands queue.txt unattended: H445A0c H464b H444b H445A1b H445B H447 H461 H478 H476 H469 H388f3 H388f4 H388f5 H479 H480 H468g H419q H413c .
  Held (need an attending agent with smoke test + rollback): H477 (repo cargo closed workspace), H466 (run/run-many frozen root).
  First actions next session: (1) live fix: register the stub workspace as a Cargo profile owner (unblocks H445A0c → A1b → B → H447 → H461 → H478); (2) H448a3 red (land test + taxonomy-lanes typecheck) → H469; (3) H467 red (hub provenance tests helper without runner); (4) Rust-gate classifier body-only detection (H388f3/f4); (5) H468g Bazel test flake; (6) slice-memory first-owner test 590 MB vs 360 MB on live; (7) wire H479/H480 follow-ups.
- 12/02 22:03: H481a (unregistered Cargo profile owners keyed as isolated; unblocks streaming tests) queued FIRST, H445A0c after it (shares component-pass/🟦️.ts — if --rebase conflicts, restage H445A0c on H481a). H448a3 reasons: typecheck fallback after fleet content store unreachable + caching suite-law 'route-table-processes' unrouted file. H467 not repaired. Budget exhausted.
- 12/02 22:15: H467b (provenance test helper moved to 🧫️harness) and H448a4 (fixture registry + overlay.links '🧪️tests') queued after H481a; untested (load 55-60) — the train's gates are the first proof. Session budget exhausted; resume from this file.
- 12/02 22:18 A30 census: Ready 8/16 (m01 m03 m06 m07 m10 m13 m14 m16; was 5 at A29, 7 at session start). m05 tools backoff (161 attempts). New anomaly: m01 logs 2,986 'cache.skip.upload-entry-gone' per hour → investigate next session. See W/audit-A30-final-census.md.
- Open (H485): first-owner probe retains ~553 MB (2.98 M objects; 835k strings, 40 % duplicated: per-row kind strings 'f package-identity' 23.7k, 'directoryExists' 18.5k, 168k absolute paths) → intern kind strings + path prefixes at the row boundary; find the map holding 444k distinct strings (roundAnswerV1 keys first); make the probe's release step call the host's full release set. Details W/result-H485.md.
NEEDS LANE: H388f1/H388f2 land >75 min stuck in Rust gate (load avg ~50, no cargo/rustc alive, 'no-idle-machine' repeated); is the gate waiting on a cargo lock/lease? needs inspection (H484 classifier)
- NEEDS LANE: Rust land gate hangs when no fleet worker takes the job (no local fallback, no deadline) — seen H388f1/f2 12/02 21:43-23:13.
- Open (H487): first-owner retention is PER OWNER (+83 MB/owner, baseline 55 MB); no observation-module map is the holder; candidates: script-inputs/🟨️.mjs:715-721 closure-graph records in a WeakMap keyed by walk nodes (nodes kept alive?), a non-arena string table (59.7k strings). Next: preload wrapping Map/Set/WeakMap constructors to record creation sites, clear the largest live ones one by one. Details W/result-H487.md.
- Follow-ups (12/03): wire L6 storage classes into the CAS collector + scheduler admission and classify existing cache areas; L4 serve-changed script/runtime never ran (typecheck + real run needed).
- Follow-up (L5): after L5 lands, compare the replica daemon's post-boot phys_footprint (was ~1.27 GB flat) — if still high, next suspects loadCheckpoint JSON/memo parsing and the 325k-object 'ordered' array in the clash scan. NOTE: lanes R6, L1, L5 each briefly edited live files and restored them byte-exact (rule breach, no residue).
- 12/03 03:47 USAGE 100 %: no new agents possible until 12/05 23:00. Queue has repaired stages (H413d first, H484b, H481b, H448a5, H464c, H440e→H444c, H388g, H467c, H479b, H480b, H468h, H419r, L4, L5, L6, H488 …); lanes R1, L2, L7, L8, L9 may still finish. Train log idle since 00:29 — check runner pid 732 / running lands first next session.
- 12/03 03:47: runner pid 732 had died (queue idle 00:29–03:48); restarted runq.sh, pid in T/🗑️generated/H403/runq.pid.

## 03:55 (12/03) coordinator
- Runner pid 9717 alive (restarted 03:47); cap 1 because swap free <1 GB; waits on L8's attended H466 (START 03:38).
- Swap root: pid 85614 (`repo show projects` under 🌐️remote-execution sidecar graph runner 85424, since 12/02 18:59) 14 GB footprint, 270 CPU-min, unbounded (policy max 0, deadline null). Lane L10: evidence, kill that pid, stage root-cause fix (deadline + memory budget per graph job, single-flight, sealed-graph reuse, enforced child limits).
- Done: R1 (H484b empty stage, H481b restaged), R4 (H480b, H468h queued after H413d), L7 (queued after H413d), L9 (guarded writes + intent leases queued).
- Running: H489 (lander), L2 (first-owner), L8 (H466/H477 attended), L10, L11 (wire H459/H464/H479).
- R4 final: H468h check rc=1 with two unexplained reds besides queries suite-law: source-closure 'Short test sandbox root required' (overlay artifact?) and late-closures staleness test; compare vs live after H413d lands. H480b not re-checked after last 2 edits — the lander's land is the check.
- L11: L11c queued (release-jobs phase receipts, after H479b,H467c; engine outputs path dist/wasm/release unverified). (a) skipped: open gap = native-build link admission + request step field, stage after H445/H478 land. (b) skipped: covered by H464c/H476b; producer-seal = H102/H103 work.
- L10: runaway pid 85614 killed (full inference 2090/5170 after 9 h, 14 GB); stage queued (parent heap budget 9216 MB ×3 decisions → typed refusal, read max 12h→4h, runner hard max). Retainer unfound. L10 edited 10 live files ~25 min then restored byte-exact (sha256) — rule breach recorded. Next: L12 finds heap retainer + 9 h slowness.
- L2: stage queued (observation-round table release): first owner 365→321 MB (<360 goal met; 553 MB no longer reproduces). Per-owner growth persists ~10–50 MB/owner in non-collection objects → handed to L12 (same pipeline, stacks on L2/L10).
- L12: root cause of 9 h/14 GB read = optional graph-cache quota (1 GiB) fills minutes in, farm declines (retained-quota) → ~4000 owners inferred serially in parent, heap 1.9→5 GB, never completes. Stage queued: in-writer LRU relieve + farm retry once. Live read pid 26709 (04:01, unfixed) watched by T/🗑️generated/L12/footprint.txt. L12 ALSO edited 4 live files ~10 min (restored = HEAD). Pattern: lanes edit live because tests need the live tree → need an overlay test runner (future lane).
- 04:28 L8: H466 refused only on suite-law (peer unrouted 🩹️patches + 🗂️queries tests); restaged land dir /Users/ueli/semio-wave-sp/1201/L8/H466. H477 blocked: H468 closure not live. H413d landing since 04:27; when H413d+L7 have landed → resume L8 (SendMessage) to re-land H466 attended. H388g refused 04:11 (2 gates) → H489.
- L13: repo stage test/typecheck staged+queued (self-test 8/8, typecheck clean; real mirrored dirs, no symlinked siblings); warm 100–137 s → L14 makes sync incremental (stacked on L13).
- L14: stage test warm 123 s → 12–16 s via change journal (queued after L13); remaining ~7 s = land overlay rebuilds manifest-only top folders each run (follow-up in shared land overlay module).
- 04:57 coordinator: slots.sh cap now by memory_pressure free% (≥25 → 2 slots) instead of swap free (dynamic swap made cap stick at 1). H413d refused with 0 gates failed → H489 restaged as H413e.
