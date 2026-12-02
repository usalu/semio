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
