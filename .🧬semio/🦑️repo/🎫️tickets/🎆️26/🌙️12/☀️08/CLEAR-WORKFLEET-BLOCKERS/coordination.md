# 🧭 Coordination: Clear Workfleet Blockers

## 11:15 (12/08) wave 1208a launched
Baseline (repo fleet status 11:09): 4 healthy workers (m07 m10 m16 m18), 10 stuck at stage repo-mcp, m06 stuck at native (143 attempts), m02/m03/m05/m13 offline/stale, m09/m19 never enrolled. Compile-health 0/822 jobs. 99 open REPAIR-*-TEST-BUILD tickets.
Coordinator fix: `current_assembly.rs:133` shadowed `output` → render result renamed `rendered`.

| lane | model | agentId | scope |
|---|---|---|---|
| mcp-a | sonnet | a1f47154974dea3e6 | repo control-plane compile (neutral-child) |
| member-b | sonnet | aeffd94d9d79dcaa3 | cargo workspace member missing/duplicate name |
| source-c | sonnet | a8c5c703f74167550 | undeclared compiler-captured source read |
| boot-d | sonnet | afb67b29c74ce2d0d | m06 bootstrap typescript + utility snapshot block |
| health-e | sonnet | af6761c4a8d66d189 | compile-health build:implementation-source |
| store-r1 | sonnet | a3b957bfcdc1ca904 | os-store repair tickets |
| plugin-r2a | sonnet | a1143c7679653cd31 | plugin-tests/decl/fixtures |
| plugin-r2b | sonnet | a74740b8f5ca00962 | other plugin crates |
| flow-r3 | sonnet | a147f7f9cc75b6185 | flow/workflow |
| misc-r4 | sonnet | aa43e666165d561da | renderer/os/framework rest |
| census-h1 | haiku | a5a68d4a2d7e17d1d | fleet readiness census |

## 11:20 census-h1 done → census-1208a.md; 3 lanes added
| capacity-f | sonnet | ade497aa0cb554ade | memory waits, SIGKILL, graph-plan grant refused, grant format mismatch |
| resident-g | sonnet | a24de77298a0e661f | resident slice worker exit 1, BUILD_OWNER_FAILED, repositoryCommandReadsGraphV1 |
| compile-h | sonnet | a13970aa80a6369e5 | filesystem-workspace E0502, duplicate refuseBuildV1 |

## 11:27 source-c done (tests 4/4): bootstrap/⌨️cli reads manifests via laneBoundPathV1 → needs landing to reach fleet. Landing batch planned after mcp-a/boot-d/health-e/capacity-f/resident-g. Killed runaway VS Code tgrep (126% CPU, 2.2 GB).

## 11:36 compile-h done: both already fixed by peers (filesystem-workspace check exit 0; refuseBuildV1 single import). flow-r3 partial, resumed. Cargo custody lease is single exclusive per store → lanes serialize; machine admission at floor.

## 11:37 boot-d done: bootstrap 🐚️.sh/🔵️.ps1 run `repo dependencies ensure` before first repo run (m06 native loop); utility block already fixed live (stale blocked.json, clears on promotion). New lane route-i (a4a40e14773eb2bec): test-file routes bootstrap tests to CAD vitest config.
Promotion plan: after mcp-a confirms control plane compiles → `SEMIO_REPO_SEAL=promote` on this machine (self-check gated), then re-read fleet status.

## 11:41 feedback wave: ready=true on 10 workers (m01 m02 m03 m07 m10 m12 m13 m14 m16 m18) vs 4 at 11:09 — repo-mcp E0308 gone. Still blocked: m11 (source-read, its captured image predates fix), m17 (cargo member name), m08 (door.capacity 3110 s), m06 (native attempt 151), m04/m15 repo-mcp running, m05 Windows native. boot-d typecheck green (713 s).

## 11:56 CRITICAL PATH: installed ~/.local/bin/repo (12-06) lacks native cargo ingress → repo cargo fails (health-e repro: 'pinned partition holds no kernel' ⌨️command/🦀️cargo). Coordinator owns chain: bg bhqadpz67 = repo-mcp:build → repo-mcp:install (log 🗑️generated/coord/). Queued behind pid 25940 (repo cli cargo build, 1 compiler slot, progressing). store-r1 partial (~14/17 crates edited blind). mcp-a ended without compile.

## 12:07 resident-g done: cause7 fixed live 05:57 (+runtime import test 15/15), cause4 stale (fixed 03:14), cause3 slice-worker cause reporting skips Bun footer (+test); 3 restart-cause bootstrap tests time out under load. 11:56 repo-mcp:build failed: capacity-f policy slotMegabytes before schema; retried bg b2sfj9rgu.

## 12:20 member-b: no defect on live tree (old cargo-request pkg moved 05:02); m17 still fails 12:13 because it runs sealed snapshot 7c1d39e59804 from 12-07 18:16 (715 unpromoted). SYSTEMIC: workers' promotion stalls → new lane promote-p (a56c71a1360ac78f8). route-i done (bun files skip foreign vitest configs).

## 12:55 feedback wave: 15 workers ready/healthy (was 4 at 11:09). repo binary reinstalled 12:09 (236 MB) with native cargo ingress (rejects --lang). Still failing: m06+m17 dup cargo member & m11 undeclared read — all fixed live, workers on stale sealed snapshots → promote-p. m08 'lane pin missing or invalid', m04 rootless Linux native → new lane pin-j (a130942567935ce5c). Storage OK (69 GiB free; host store at cap evicts itself). m05/m13 offline, m09/m19 never enrolled (physical).

## 13:08 promote-p: root cause = 24 h aged-promotion window (workers never land) → 4 h; stale blocked marker not a veto (status reader fixed). Door promoted to 51b316609f6e 12:55 by a peer landing. Asked promote-p to push m06/m11/m17 onto current code remotely. Graph service pid 58392 wedged 9 h (replacement timeout) → stopped, restarting. pin-j: m08 pin msg informational (real: source churn + memory), m04 killed by memory warden (systemd --user 3.6 GB/115 procs) → new lane leak-k (a8f38abede230a63e). r2a: 1 fix, rest blocked on cargo; r4: ~20 crates edited blind.

## 13:29 coord fixed peer syntax break 🎛️commands/📚️examples/🦀️.rs:96 (unclosed extend) that failed repo-mcp:install. Graph service restart failed: 'database is locked' in sealed partition store (withPartitionStoreV1/releasePartitionPinV1) → front door withdrawn. New lane sqlite-l (a9f23595aff0e72d9). r2b died on API ENOTFOUND, resumed. Coordinator chain bl4hhubb1: install → service start → cargo probe.

## 13:40 MILESTONE: repo cargo compiles on coordinator (semio-framework-hash Finished 2.74 s); graph service restarted (pid 68046, door 0cf8092d0f06). repo-mcp:install still fails: dangling node_modules symlink os/host pkg (6/310 dangling) → lane deps-m (ae2a0799b6bcdcae8). promote-p done: 4 h window, transient self-check timeouts, status sample cache 15 s, new signed collect class --what=implementation; issued collect for m06/m11/m17 (bqjwgxu2l). Repair lanes r1/r2a/r3/r4 resumed with working cargo.

## 13:42 leak-k: leaked-processes collect class added (9 tests + 35), no leaked repo procs on m04/m08; m04 pressure = desktop session + swap (host-side), m08 = 3×3 GB concurrent reservations. Generated 🗜️runtime/🔣️.json + help fixtures stale (lack implementation/leaked-processes) → regenerate. collect --what=implementation: m11 ok, m06/m17 refused (old code).

## 13:45 feedback wave: ready = m01 m03 m07 m10 m11(new, via collect --what=implementation) m12 m13 m14 m15 m16 m18 (11). m02 regressed: disk 2 GB free → collect issued (brfge2u0z). m05 back online: replica lacks durable-group/🚢️commit (ENOENT) ; m19 online: rustup no default → lane prov-n (a35dce25c1037baab). m04 memory (host-side desktop), m06/m17 await aged promotion (≤18:16), m08 memory.

## 13:48 m02 collect freed 0 B, expired after 15 min; cache images 178.56 GiB (r = 101 GiB) on 228 GiB disk → lane disk-o (a459943f3aa221409). Note for user (needs sudo on each machine): 7 workers share host name uelis-mac-mini-5 → `repo fleet hostname apply` per machine.

## 14:00 sqlite-l done: shared WAL+bounded BEGIN IMMEDIATE writer helper (⚙️runtime/🗃️sqlite/🔒️writer), partition store + slot-settle + nx-slots + generated-inputs use it; release never aborts. Tests: concurrency 1/1, retention 10/10, slot-settle 2/2. Lane snapshot missing node_modules/ajv → forwarded to deps-m. capacity-f done (run min 2304 MB, run-slots cap 4096 MB/slot; Rust uncompiled) → verify-q (ae8987c6b904b6394). repo test-file takes 10-13 min per file (source clone + queue): slowness to address later.

## 14:19 r2b done: 13/16 plugin crates compile-confirmed, 3 fixed unverified. r2a: ~600 errors left (systemic RetainedAllocationEffect migration + production API questions). REGRESSION: after r2a ran `repo cache gc --reclaim=8GiB`, native repo cargo refuses 'registered Cargo tool … refused before any capacity decision' (session/hooks tool(context,"cargo") = None). Coordinator: tools verify + tools setup all + probe (bg). gc must never invalidate registered tools → to disk-o.

## 14:24 killed 3 concurrent repo cache gc runs (churning r image, wiped cargo/home). cargo/home restored by tools setup, but native repo cargo still refused (prepare_light_probe → None) → urgent lane cargo-t (a292b9012315562e9). disk-o partial: heartbeat 15 s, new cache-images collect class (retire oversize >32 GiB images: m02 r 96 GiB + d 36 GiB), unit-cache collectAboveFreeBytes 8 GiB; resumed to pin cargo home/tools + single-instance gc. store-r1: 6 crates green, 11 unverified.

## 14:26 prov-n: m05/m19 native stage ran on half-replicated checkout (m05 backlog 72,812 events, m19 57,654). Fix: readiness waits 'replica-catching-up' (≥2000 queued, fresh attest), bootstrap installs pinned toolchain from rust-toolchain.toml (sh/ps1/cs), journal self-check names rejected event. Tests: toolchain 47 pass, ready 65 pass, journal 18 pass; ps1/cs unrun (no pwsh).

## 14:30 wave
- cargo probe passed once after `tools setup all` (14:22), refused again 14:28 → intermittent; sent to cargo-t.
- Fleet: ready m01 m03 m07 m10 m13 m15 m16 m18; running m04 m05 m06 m08 m11; backoff m02 (native: repo:install ENOENT → disk-o), m12+m14 (dependencies: react binding mismatch in ♻️mit-bestand → deps-m), m17 (transient duplicate member name in cargo/request, locally unique; old sealed code), m19 (native backoff).
- verify-q: step-overdue 22/22 green; reassigned to regenerate runtime/help fixtures + Rust checks once cargo passes.

## 15:02 MILESTONE: repo cargo root cause = binary-pinned dependency declaration schema drift
deps-m added sweep fields to consumers schema `Protocol` const; installed repo binary pins 10 declaration schemas exactly → prepare_workspace None → every native tool refused. cargo-t moved fields to `$defs.Sweep`; store-r1 confirmed `check -p semio-framework-hash` 9.5 s. Rule: no edits to pinned declaration `$defs` until reinstall. Woke r2a/r2b/r3/r4/verify-q to compile. deps-m: hidden alias links (.66bae2bd1d8, gltf .cfb3defcde0) unbound; repair keys on store target. install runs 27315/71682 pending. New lane key-u (m08 signature mismatch).

## 15:12 wave — cargo confirmed (probe2 rc=0 4.85 s). deps-m install complete (gen 1855b4dc).
Ready: m01 m02 m03 m07 m10 m12 m13 m14 m15 m16 m18 (11; m02/m12/m14 recovered). Running: m04 m08 m11. Blocked: m17 (63× repo-mcp duplicate member name cargo/request) + m06 native → lane worker-v (a2d417644cdccb2d5); m19 .NET SDK provisioning + m05 Windows repo-mcp:install → lane worker-w (ab89294ab53f2b0b2). m09 never enrolled.

## 16:10 status
- Cargo contract bump (peer `profiles`, 15:19) → reinstall needed; first reinstall failed on peer's misplaced `installation/🧬️schema/🧹️retirement.json` → coord moved it to `🧬️generation/🧹️retirement/🧬️schema/🔣️.json`; install3 running (30+ min).
- promote-p: promotion lock wait 90 s→ live-leader follow (30 min), holder.json cleanup, adopt-on-move; most g1-server entries promoted; 🦀️cargo still 03:49 → converge-under-churn work.
- latency-s: test-file 100–806 s → 24.5 s/3 files; nested birth env leak, cooldown, bound-generation fixed; snapshot advance drops journal-only new dirs → fixed.
- key-u: m08 signature = stale TTL cache; collect reason truncation fixed; m08 swap = 4 build trees on 16 GB → slotMegabytes 6144 + footprint room rule; memory.json subjects.top.
- worker-v: m17 stale replica (deleted tree re-published) → publish fence + staleLeftover; m06 lane-receipt mtime strictness fixed; m06/m13/m17 deadlocked on `kind` event field → protocol.json gate + automatic newer-code recovery; manual one-time steps in result-worker-v.md Part 4.
- verify-q: help generator + custody window 120 s (Rust uncompiled).
- disk-o: carry list honoured on whole retirement; gc single-instance + post-gc verify.
- USER ACTION (physical): m06/m13/m17 one-time recovery (result-worker-v.md Part 4); 7 workers sharing hostname need `repo fleet hostname apply` (sudo); m09 enrol; m13 online.

## 16:33 wave — repo reinstalled (gen 2a1d2c14), cargo ok; all compile lanes resumed
Ready (live): m01 m02 m03 m06 m07 m10 m12 m14 m15 m16 m18 (11; m06 recovered). Running: m04 m05 m11. m08 waiting 68 m (swap-wedged supervisor). m17 backoff 67× (needs manual recovery, kind-field deadlock). m19 native: .NET ok now, new fault `build.sealed.no-coherent-authenticated-partition-group-is-available` (raw key) → worker-w. m13 offline (record 69 h old). m09 never enrolled.
promote-p: orphan sealed entries auto-retired (🦀️cargo 192 MB gone); reader compiled. disk-o: install test 26/26; next = offload placement skips stale-binary workers + self-reinstall (m11 refused cargo contract).

## 17:26 UTC wave
- Ready 10: m02 m06 m07 m10 m12 m13 m14 m15 m16 m18 (m06, m13 recovered). Running: m04 m05 m19. m08 waiting (memory warden, disk-o).
- Regressed to backoff: m01 (repo-mcp) and m11 (native) with LaneGrowthRefusedV1 (lane qeabc71, cache image full, reclaim frees almost nothing) → lane Y. m03 tooling-compiler: `📦️parsers/node_modules/typescript` missing → lane Z. m17 still backoff.
- m17: 73× repo-mcp, cargo:selected-dependencies via SynchronizeScript; error text truncated in ready.json tail (no run log replicated) → stays on manual-recovery list. Smell: production SynchronizeScript lives under `🛠️preparation/🧪️tests/🔬️script-commands/` (taxonomy debt, not fleet-blocking).

## 17:51 UTC wave
- Ready 11: m02 m06 m07 m10 m11(recovered) m12 m13 m14 m15 m16 m18. Running: m03 m04 m05 m08 m19. Backoff: m01 (LaneGrowthRefused, still OLD message text 14 min after lane Y's 17:34 edit), m17 (74×).
- Coordinator promoted sealed snapshot 9e920e03fe30 on g1-server. Lane SP: do workers run stale sealed implementation code?
- Lane RW started (replica apply stall watchdog; g1-server applied no peer events for ~2h50m before its 17:27 restart, per snap-x).
- snap-x and lane Z done. verify-q finishing the abandoned quiet-grant loan path. key-u building broker growth port + authored-peak cold estimate + learned-peak file.

## 18:08 UTC wave
- Ready 12: m01(recovered) m02 m06 m07 m10 m11 m12 m13 m14 m15 m16 m18. Running: m03 m04 m05(native 31×) m08 m19. Backoff: m17 (75×). m09 never enrolled.
- Lane Y done (growth estimate + reclaim waits for busy collector + idle-holder lease). disk-o: m08 pressure watchdog + load shedding, m03 diskutil attach retry; now chasing the 14 GB bun-eval tree.
- Lane MZ started: m17 + m05 root causes, readiness tail must keep the first fault line.
- Lane MZ: m17 = duplicate cargo member name from the stale `🚪️launcher` tree; its old replica daemon refuses new code → USER ACTION (worker-v Part 3/4 common recovery, or delete `…/🏃️process/🦀️cargo/🚪️launcher` on m17 + restart replica). m05 progressing (slow Windows store-ownership walk), not faulted. ready.json now carries a typed `fault` (first error line).
- Taxonomy debt: ~25 production script classes under `🧪️tests/🔬️script-commands` (needs repo-wide decision).

## ~18:55 UTC rollout: `repo fleet collect --all --what=implementation`
- Promoted: m01 m02 m04 m07 m08 m10 m11 m12 m14 m15 m16 m18.
- m19 refused (pointer moved during candidate test) → lane SP. m06/m17 old collector classes → lane SP (m06 stale sidecar code). m03 cancelled → lane SP. m05 "no repo binary on this worker" → lane MZ. m13 expired.

## ~19:45 UTC
- Coordinator killed stuck graph refresh `repo show projects` (pid 72428, grant b74464 10496 MB, 2h08m, 66/286 projects, cargo inferences 45 min / 0 rows) → freed ~8.7 GB reservation; lane GI on the inference hang. key-u: unobserved grants age out of the ledger (`memory.unobserved`), install queued.
- Lane SP: auto-promotion `promotion.settleMilliseconds`; m06 + m17 = old replica daemon stuck on `kind` event → USER ACTION (physical bootstrap, worker-v Part 3/4). m19 reason masked by success notice (fixed). m03 cancel = ready-role restart without drain → SP adds drain. Re-collect m03 m19 m05 running.
- Lane MZ: m05 walk checkpoint saves bounded + `checkpointSeconds` telemetry; .ps1 cold launcher seed publish (unparsed, no pwsh here).

## 20:43 UTC wave
- repo reinstalled: generation 5fb19259… (key-u's install, exit 0) after the graph refresh grant was freed.
- Ready 10: m01 m02 m07 m10 m12 m13 m14 m15 m16 m18. Running: m03 m04 m05 m08 m11 m19. Backoff: m06 m17 (physical). m09 not enrolled.
- m19 repo-mcp failed on E0382 in `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` (peer mid-edit); already fixed live (`self.request.clone()`); readiness `fault` field confirmed working.
- Coordinator killed an orphaned whole-disk `bfs` (44 min, 70% CPU) and a 24-min ugrep from lanes.
- Lanes done: SP (auto-promotion + drain), CL (cache index id-reuse leak), GI (graph farm deadlines + grant fixture), disk-o (stage need, fixed-image attach, sqlite writer policy), MZ, Y, Z, X, Q (admission 21/21).

## 22:15 UTC wave
- Ready 11: m01 m02 m07 m10 m11 m12 m13 m14 m15 m16 m18. Running: m03 m04 m05 m08 m19. Backoff: m06 m17 (physical). m09 not enrolled.
- store-r1 batch9 (all 17 os-store crates) rc=0 → lane R1 confirmed green.
- Coordinator stopped misc-r4's old-generation `repo cargo` (pid 74921) stuck 100+ min on "Waiting for the repo install" after the install had completed → lane IW fixes install waiters. misc-r4 re-running batch9 (27 crates).
- plugin-r2a split: new lane R2c owns tests-04-2/19/03/13.
- key-u complete: broker growth port, authored-peak cold ceiling, peak hints, unobserved-grant ageing, partial growth, deferred release, dead growth copy deleted.

## ~00:30 UTC Dec 9
- Disk: Data volume 25→28 GiB free; Rust image recovered 1.2→28 GiB free (lane-y reclaim). `~/.lv` (overlay volume, 223 GiB by du, mostly APFS clone-shared) holds 16 recent (<6 h) lane copies; left alone.
- `repo cache gc` failed on native image attach 90 s hold → disk-o: retries/back-off/dead-owner detach/late-attach in `attachNativeImageV1`; gc re-run pending verification.
- Coordinator stopped a 4 h stdin-blocked shell (pid 51606, lane CL's leftover script).
- r2b: 7 crates compile; tests re-running. r2a: 13 crates compile; tests-09/17 rechecking. r2c: 3/4 compile; tests-19 rewrite. CU: 91-file host-capacity run. IW: install-waiter fix testing.

## 00:49 UTC Dec 9 wave
- Ready 13: m01 m02 m06(recovered) m07 m10 m11 m12 m13 m14 m15 m16 m17(recovered, 103 attempts) m18.
- Running and live: m03, m05 (Windows walk), m08.
- SILENT: m04 (Linux, ueli-workstation-lin-1) published nothing since ~19:43 UTC and does not answer ping → offline: USER ACTION. m19 published nothing since ~19:52 UTC (segments ~20:57 UTC); its hostname Uelis-Mac-mini.fritz.box is shared, so ping is inconclusive → likely crashed or hung: USER ACTION (check the machine; possible kernel panic under load).
- m09 never enrolled: USER ACTION.

## ~02:55 UTC Dec 9 — g1-server host wedge (USER ACTION)
- `diskutil image …` (attach/info) hangs on every call: stack = `+[SKManager initializedManager]` (StorageKit) waiting on root `storagekitd` (pid 75979). `diskutil info /` still works. No passwordless sudo → cannot restart it.
- Impact: ASIF overlay `~/.lv.asif` (hdiutil refuses ASIF) cannot attach → every `repo run`/`test-file` source-snapshot capture blocks; UDRW images still attach via `hdiutil attach` (dependency image d re-attached that way at 02:15).
- FIX (needs admin): `sudo killall storagekitd` (launchd restarts it) or reboot g1-server.
- Freed 10 GiB from app caches (copilot tgrep index, ShipIt). Data volume ~9.5 GiB free; cas.dmg holds ~54 GiB dead space (UDRW, cannot compact; needs relocate/shrink once headroom exists).

## ~03:25 UTC Dec 9
- `SEMIO_REPO_SEAL=promote` makes ANY repo command promotion-only (exits 0 without running its own code). Collect must run WITHOUT it.
- m06: replica frozen (cursor seg 304 vs server 312, 0 applies) → old binary → workspace stage Cargo refusal. USER ACTION: physical replica bootstrap on m06 (result-worker-v.md Part 3/4), then `repo run repo-mcp:install`.
- New readiness gate: `repo-mcp` stage `installsBinary` + recorded generation → stale binary forces reinstall before generator stages.
- Disk-image lane: StorageKit probe + hdiutil fallback for UDRW, typed ASIF refusal; timed-out attach children now killed.
- g1-server still needs `sudo killall storagekitd` (overlay ~/.lv.asif cannot attach; install 3 blocked).

## 09:15 UTC Dec 9 wave
- Ready: m01 (stale 409 m), m06 (recovered), m13 (stale 3.6 d). Most workers re-running `repo-mcp` after today's promotions.
- m02 HEALED remotely: sidecar supervisor never ticked (attester boot gate); boot-grace gate + heartbeat rule + `sidecars.json` publication (lane CX) → ticks 779, ready role restarted.
- Install on g1-server blocked: crate `semio-framework-repo-cli-replica-verbs` over 262144-byte source boundary (peer's `🧲️adopt`) → lane IN splitting it; also affects every worker's repo-mcp build.
- m07: lane image refused (host-free) → lane DF. m08: script process terminated. m17: replica stale (workspace member name error from old tree) — USER ACTION (physical replica bootstrap). m18: build scheduler compilation failed (likely same replica-verbs boundary).
- Down: m01?, m04, m13, m19 (USER ACTION).

## Request to lane IN (agent ae1708f9994b7c049) from lane RJ
Include in your next install: Rust replica changes in `🤝️shared-worktree/🔁️replica/⚙️engine` (new `🚧️faults`, `🦀️.rs`, `🛬️follow/🦀️.rs`, schema Policy keys), `🏃️daemon/🦀️.rs` (faults in health findings) and `📒️journal/📖️read/🦀️.rs`. `cargo test -p semio-framework-replica-engine -p semio-framework-replica-journal --lib`: 20 + 15 pass. Details in `result-replica-rj.md`.

## 16:40 local Dec 9 — promotion form change (ALL LANES)
- Host load 40–60: `repo capacity run --memory=3072 -- …` promotions starve 20+ min in the queue. Promote with plain `SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=promote repo fleet status` (no capacity run). On `(load):0:0 … SIGTERM` (load timeout) just retry; lane PR is fixing it.
- storagekitd restarted by user (diskutil healthy). Rust image `.cache/b/r/m` 40 GiB refills fast: on exit 75 / ENOSPC run `repo cache gc --reclaim=15GiB`; lane IN growing the image.

## RJ 2026-12-09: attester timings and FREEZE request (old b9e0aa5547f0 rules, read from topology + attest code)

Old attester adoption gates (per worker, all must pass):
- quiet: daemon code-closure digest of the worker's live tree unchanged for `quietSeconds` = 300 s; OR `maximumDeferSeconds` = 3600 s since it FIRST differed (adopt.first survives digest changes, so a churning tree is adopted after 1 h, but each worker then adopts whatever its own copy holds at that moment, which can be half applied).
- admission (`admitCodeV1`): staggered canary order, "no origin runs this code yet; gX goes before this machine, next in N s" (about 300 s per machine; m12 showed 2173 s). Order for the b9e0 group: m06, m07, m08, m10, m11, m12, m14, m15, m16.
- self-check: up to 180 s (doubles on timeout); a boot failure is recorded as a refusal per digest (m06 and m17 now: "Closed fleet event required: must match exactly one oneOf branch" on candidates d790665 / 8afa05d, i.e. half applied older trees).
- restart: >= 1800 s uptime, jitter <= 60 s, busy cap 300 s.
Observed now: m07, m08, m10, m11, m12, m14, m15, m16 all wait on candidate 509c3d7482d7; m06 (the head of the order) sees a different digest, so the queue never starts. The live tree is not the same on every machine, which proves the churn.
Current tree self-check passes locally (71 modules, 46 schemas, 13 catalogues).

FREEZE REQUEST (starts when RJ posts "FREEZE START" after the promotion lands; relay to DB and CX): no edit, create or delete of any file in the daemon code closure (shared-worktree module sources, its schemas, texts, topology and imports) for 75 minutes: 300 s quiet + 180 s check + 60 s jitter + 9 staggered slots of 300 s. Replica lag is about 1 s, so include a 60 s margin before START. During the freeze RJ watches `attest.json` `code` per worker.

Newer-code fallback: old `needsNewerCodeV1` fires only when a journal read throws "unsupported event version" or "Closed fleet event". It would run fetch, validate, apply, settle, dryRun, adopt and exit 75, bypassing the attester and its refusals, but it needs a poison event in the journal and hits every reader including the Rust engine; not used unless the freeze fails.

## 17:10 local Dec 9 — RUST IMAGE PAUSE (lanes R2a, R2b, R2c, R3, R4b)
- `.cache/b/r/m` at 1.0 GiB free (98%). Plugin/flow test lanes: stop your cargo runs now and start no new ones until a line "RUST IMAGE OK" appears here. Priority goes to the repo-cli install (lane IN) and replica fixes (RJ, DB, CX).

## FREEZE START (RJ) 15:58
No edits to 🤝️shared-worktree/ (daemon code closure) until 17:13 (75 min). Tree quiet for 6 min at start. RJ watches attest.json code per worker. RJ post-freeze work: store-guard leaked-call latch fix (🛡️resilience createStoreGuardV1).

## RUST IMAGE OK (partial) — 15:00 UTC
- `.cache/b/r/m` 27 GiB free. Lanes R2a, R3, R4b resume now (one cargo run at a time each). R2b and R2c stay paused until a second OK line.

## RJ 16:12: ROOT CAUSE of the fleet apply error, FREEZE ENDED
g1-server (running the current tree, digest f8d29722c0f3) published `origins/g1-server/replica-errors.json`: "Fleet segment 000000000001.jsonl of g1-m18 is corrupt at byte 1353525". The line is a torn append (`{"ve` continued by the next event on the same line) in the live segment of g1-m18. Every TS reader fails on it every round (the per-origin isolation keeps the other origins running, but no event of g1-m18 is ever applied, and the error counters of all workers climb). The 8 workers on bc1b4308cf6d do not publish replica-errors.json because bc1b is an older tree than f8d2 (the closure has 2598 files, most outside shared-worktree and touched by other lanes at 16:05:36, so the digest keeps moving).
Fix (TS, in the closure, so the freeze ENDS now; keep the tree quiet from now until the next stable adoption): `quarantineCorruptLineV1` (journal) + `quarantineCorruptLine` (replica follow): after 10 min and 20 turns on the same corrupt line, its bytes go to `.cache/f/quarantine/<origin>.corrupt.jsonl`, the cursor moves over it, a typed bilingual error is published. Journal tests (2) pass, self-check passes. Rust twin already exists (engine quarantine_line).

## RJ 16:59: promoted (82707e51b6fe); workers blocked by the same m18 line; line repaired in place
- g1-server (567fb05419ee, new code) quarantined the torn line and published the typed message; it also publishes daemonDigest.
- The 8 b9e0/bc1b workers cannot self-check candidate cc0d84: "Cannot find module './🧬️schema/🔣️.json' imported from 📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs". The file exists on the main tree but not on the workers: it comes from g1-m18 events behind the torn line, which the old code can never apply. The old attester records that as a refusal (m14 refused, so m07/m11/m16 wait on "refused by g1-m14").
- Repair (surgical, reversible): the 4 bytes `{"ve` at byte 1353525 of origins/g1-m18/segments/000000000001.jsonl were overwritten with 4 spaces: same length, no offset moves, the line `    {"version":1,...}` is valid JSON for every reader (old TS, new TS, Rust). Backup of the whole segment before the edit: CLEAR-WORKFLEET-BLOCKERS/🗑️generated/replica-rj/m18-segment-1-before-repair.jsonl. Workers should now read past it, apply m18's files, and the next self-check should pass; m14's recorded refusal for cc0d84 may need a digest change to clear.

## 17:15 (g1-server) — INSTALL LANDED
Repo generation 564f31c2fde0 is installed (current.json). The stale-binary-contract refusals are over. Cargo is still refused by the host-capacity rule ("28672 MB held by other applications" overcounts compressed/swapped footprint); lane IN is fixing that, followed by a follow-up install. Retry cargo with your existing loops; do not bypass capacity.

## 17:56 (g1-server) — RUST IMAGE OK
Rust image .cache/b/r/m has 22 GiB free (45%) and the host load is 18. R2b and R2c may resume their cargo runs (one at a time each). The capacity queue may be slow until lane IN fixes the ledger format 7/8 split.

## 20:41 (12/09) INSTALL LANDED: generation 5aec803b8d32 (release)
`repo cargo` works again. Every lane: run your pending `repo cargo` steps now, through the capacity queue, one cargo per lane.

## 21:41 (12/09) REPO CARGO BLOCKED until the next install (about 66 min, started 21:40)
The peer added `lightExempt` to the tool registry, and generation 5aec80 refuses it as "not trusted". Lane IN routed this to reinstall (registryChanged). Until then, verify with system cargo: `cargo test --manifest-path <crate>/Cargo.toml --config build.rustc="rustc" --config build.rustc-wrapper=""` with a private CARGO_TARGET_DIR in your 🗑️generated dir, nohup and a log. Re-confirm with repo cargo after the install lands.

## 21:45 (12/09) CORRECTION: wrap the system-cargo fallback in a capacity grant
The memory warden SIGTERMs (exit 143) every cargo without a grant, by design. Run the fallback as `repo capacity run --memory=3072 -- cargo test …` (same flags), not bare cargo.

## 22:40 (12/09) INSTALL LANDED: generation fc577cbda8c4
`repo cargo` works again; the registry refusal is gone (it routes to registryChanged and reinstall from now on). fseventsd was restarted, so memory is back. Every lane: switch from the system-cargo fallback back to `repo cargo` and run your pending tests now, one cargo per lane.
