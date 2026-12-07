# Audit A42: Remote Cache and Remote Execution, Live State (Wave 1206)

Read-only audit, 2026-12-06 about 02:46 local (01:46 UTC). Host: semio-g1-server.fritz.box (this machine runs the cache server, the remote-execution server and the scheduler). Nothing in the repository was edited. Raw command outputs were kept in the scratchpad `/private/tmp/claude-501/s/066090304875/scratchpad/` (a42-*.txt, a42-*.json).

## Answer in one paragraph

Remote execution and remote caching both work, but far below their design. Sixteen workers are registered and reachable (heartbeats 0 to 5 s), and the cache server answers. Two hard blockers dominate: (1) the host content store is below its hard reserve, so the cache server refuses writes with HTTP 507 continuously (about 156 thousand refused writes between 16:00 UTC on 12-05 and 01:00 UTC on 12-06, still ongoing), and (2) the cache server saturates its concurrency ceiling and answers HTTP 503 "busy" at a rate of millions per day. In the last 24 h about 56 thousand offload attempts fell back to local execution because of "infrastructure" declines, against about 5.8 thousand offloads sent out. The remote-execution server has completed only 55 actions since its restart at 01:17 UTC. The "skipped counted as passed" defect is still present in the aggregator for non-remote-only runs. The cache server process uses 5.9 GB of dirty memory (peak 15 GB).

## 1. Workers (origin ids, heartbeat, protocol, qualification, placement)

Source: `repo remote-execution workers` (the subcommand needs `--join` or `SEMIO_REMOTE_EXECUTION_SCHEDULER`; the status was read instead, `repo remote-execution status`, JSON saved to a42-rexec.json), `repo fleet status --detail`.

Registered with the remote-execution server (16):

| origin | platform | toolchain (semio-toolchain) | last seen | headroom | draining | accepts placement |
|---|---|---|---|---|---|---|
| g1-m06 | darwin-arm64 | 312cc5b2932fbb31 | 0 s | yes | no | yes |
| g1-m17 | darwin-arm64 | 312cc5b2932fbb31 | 2 s | yes | no | yes |
| g1-m15 | darwin-arm64 | 312cc5b2932fbb31 | 2 s | yes | no | yes |
| g1-m18 | darwin-arm64 | 312cc5b2932fbb31 | 4 s | yes | no | yes |
| g1-m07 | darwin-arm64 | 312cc5b2932fbb31 | 0 s | yes | no | yes in table, fleet says "refusing, cooling-down" |
| g1-m12 | darwin-arm64 | 312cc5b2932fbb31 | 1 s | yes | no | yes |
| g1-m11 | darwin-arm64 | 312cc5b2932fbb31 | 5 s | yes | no | yes in table, fleet says "idle, pressure warn", 0 of 5 stage |
| g1-m05 | win32-x64 | 20b3468084db2170 | 3 s | yes | no | yes, confinement "none" |
| g1-m04 | linux-x64 | e77b488815717bdf | 4 s | yes | no | yes, stage tools 4/5 |
| g1-m01 | darwin-arm64 | 312cc5b2932fbb31 | 2 s | no | no | no (no headroom) |
| g1-m03 | darwin-arm64 | 312cc5b2932fbb31 | 1 s | no | no | no (no headroom, disk 4.85 GiB free) |
| g1-m08 | darwin-arm64 | 312cc5b2932fbb31 | 1 s | no | no | no (memory guard) |
| g1-m10 | darwin-arm64 | 312cc5b2932fbb31 | 2 s | no | no | no (no headroom, memory guard) |
| g1-m14 | darwin-arm64 | 312cc5b2932fbb31 | 1 s | no | no | no (memory danger 3.3 GB) |
| g1-m16 | darwin-arm64 | 312cc5b2932fbb31 | 3 s | no | no | no (memory guard) |
| g1-server | darwin-arm64 | 312cc5b2932fbb31 | 1 s | no | no | no (no headroom) |

Missing: g1-m02 (readiness beat stale, 2.4 h), g1-m13 (offline, last record 7.0 h, memory danger, replica 15,683 events behind), g1-m09 (no record). Fleet reports "expects 17 workers but only 15 are present".

Qualification: all 14 darwin workers and g1-server advertise the same toolchain 312cc5b2932fbb31, SDK macosx27.2, and the rustc targets aarch64-apple-darwin, wasm32-unknown-unknown and wasm32-wasip2. The linux and windows workers carry their own toolchain ids and wasm32-wasip2 targets. Qualification is therefore present, but the Rust toolchain qualification is per id and not compared with the host pin in this audit.

Protocol epoch: not exposed. The status JSON has no epoch field. Each worker advertises `semio-offload-format` = argv-1 and command-1. gRPC API versions 2.1 and 2.3, digest SHA256. Treat "epoch" as not observable today.

Confinement: g1-m05 (Windows) runs with confinement "none", network "unenforced", sandbox "isolated-root". All others are "full" with network "denied". A remote action placed on g1-m05 is not sandboxed.

Heartbeat: lastSeenSeconds 0 to 5 for all 16 registered workers. Fleet "record" ages are longer for m02 (2.4 h) and m13 (7.0 h).

Host-name collision: fleet reports g1-m01 host "uelis-mac-mini-5" also carried by g1-m03, g1-m06, g1-m15, g1-m17; the tool suggests `repo fleet hostname apply` on each machine.

## 2. Remote cache (CAS, size vs cap, HTTP 413/503/507, hit rate, pins)

Source: `repo remote-cache status` (JSON a42-rcache.json), `repo cache status` (a42-cache-status.txt), `repo fleet status` (a42-fleet.txt), server log `/Users/ueli/Documents/semio/.cache/f/sidecars/build-cache.log` (the log file descriptor of the live cache process 19613).

Reachability: cache endpoint http://192.168.178.70:6094 answers (listener is pid 19613). Probes nx-self-hosted and bazel-http both reachable and authorized, status 404 (expected for a probe key). Token env SEMIO_REMOTE_CACHE_TOKEN is not set in this shell (present: false). Effective upload: true.

CAS capacity (sampled 01:41 UTC):
- CAS partition free 9.61 GiB, hard reserve 9.91 GiB. Free is BELOW reserve, so writes are refused.
- Volume free 123.8 GiB on host, backing reserve 75 GiB, so the refusal is driven by the partition reserve.
- Cache-host store: 65.2 to 67.0 GiB used of a 60 GiB cap in force (fleet status, 02:40 and 02:43). Watermarks high 54, low 45.
- Loose store (`repo cache status`): 236.59 GiB against quota 167.15 GiB, 69.45 GiB to evict, "0 B kept by holders or owners". Eviction is possible; it is not happening fast enough.
- `~/.l/source-snapshots`: 232.54 GiB recorded against an 8 GiB budget (2907 %).
- Graph partition image 27 GiB declared 6 GiB, "recreate pending".
- Largest pin at 02:40: remote-cache-live-97622 with 26.7 GiB. That pin is gone now; the only live pin is remote-cache-live-19613.json (18,728 digests, expires at the next 1-hour mark). Input leases: 18,886 live (3.8 GiB), 4,358 expired (0.8 GiB).

HTTP refusals (cache server log, one line per 60 s window, `with 507` / `with 503 busy`):
- 507 "refused N write(s)": 453 windows. Sum of window counts from 2026-12-05 16:00 UTC to 2026-12-06 01:00 UTC is about 156,372 (per hour: 17.2k, 22.1k, 26.2k, 16.8k, 16.6k, 7.7k, 3.1k, 16.4k, 15.4k, 16.0k). Last 507 line 2026-12-06 01:44:52 UTC. Message: "partition has 9.72 GiB free with a hard reserve of 9.91 GiB; store holds 47.54 GiB of its 47.25 GiB cap".
- 503 "busy": 442 windows. Sum is about 9.9 million between 16:00 UTC on 12-05 and 01:00 UTC on 12-06; peak about 2.87 million in the 20:00 UTC hour on 12-05. The current process (started 01:22 UTC) has refused 282,469 requests with 503 since start (log, 01:44:48 UTC).
- 413: no 413 line in the log. The server returns 413 (entry, claim and action-result size limits, server file lines 220, 265, 267, 323) without logging it. The cumulative `rejected` counters (ac 806, cas 3,426,513) combine 413 and 507, so the 413 count is not separable. Reported as: not observed in logs, not measurable from counters.
- Fleet-side counters disagree with the server log: fleet status shows "Remote cache requests refused: 0 / 138 / 200" (15 min / 60 min / 24 h). The fleet counter is far below the server's own 503 count, so the fleet counter undercounts.

Hit rate (fleet status, last 24 h):
- Local cache: 14.86 M hits, 3.36 M misses (81.6 % hit).
- Remote cache blobs: 14.69 M hits, 3.51 M misses (80.7 %).
- Remote cache actions: 760,375 hits, 542,281 misses (58.4 %).
- Fleet-cache restored units: 14,313 of 291,711 compiled (about 4.9 %). Units skipped: 125,570.
- Unit-cache divergence: 2,810 divergences recorded; same unit key with different outputs from different origins (example: key dbe3fa8c… kept g1-m16, refused g1-m12, differing `.rlib` and `.rmeta`).

Process memory (cache server child, pid 19613, parent 42105, started 02:22 local):
- `footprint -p 19613`: footprint 5,891 MB, dirty 5,868 MB in 193 regions "App-Specific Tag 1", reclaimable 252 MB, phys_footprint_peak 15 GB. RSS (ps) 4.68 GB.
- The server logs "cache memory 3.84 GiB is above its hard bound" repeatedly between 01:35 and 01:45 UTC, with "dropping the caches and admitting one sealed exchange at a time". The bound (3.84 GiB) is below the measured footprint (5.9 GB), so the bound and the footprint disagree.
- Ledger: 457 restarts recorded.

## 3. Remote execution and offload (executed remotely, skipped, refused, fallbacks)

Server counters since its restart (remote-execution server started 01:17:55 UTC): completed 55, failed 212, cancelled 531 (518 while executing), refused 90, offloadRejected 2, retried 173, restored 15, resumed 14, executing now 7. Queue wait p90 20 ms, max 13.5 s.

Last 24 h (fleet status, "Counters in the last 15 min / 60 min / 24.0 h"):
- Tasks offloaded out: 5,816.
- Offloads fallen back to local: 56,307 (about 91 % of the 5,816 out count; the counters are not a strict subset, so treat the ratio as indicative).
- Offload declined, 24 h: infrastructure fault 56,248; too cheap 72,341; local slot free 64,119; not portable 5,880; any other 4,511; not measured 277; path not mapped 187; queue timeout 122; no idle machine 35; incomplete inputs 7.
- Processes cancelled by the warden: 2,091 in 24 h (examples in warden.log: tsc and cargo check killed for "runs without a capacity grant and the host cannot carry it").
- Refused by remote-execution server: 90 (since restart). Declines in fleet status and server counters both rise in the same windows.
- Per-worker decline counters: g1-m08 exec.decline.infrastructure 12,721 (24 h), g1-m14 5,941, g1-m16 12,872, g1-m10 4,540, g1-m01 767.

So in the last 24 h, actions were actually executed remotely (5,816 out, at most 55 completions observed server-side since 01:17 UTC). Most attempted offloads fell back to local for an infrastructure reason.

"Skipped counted as passed": STILL PRESENT for the non-remote-only path.
- `🔬️test-file/🟦️.ts:267-269`: `testFileResultV1` sets status "failed" if any file failed, "incomplete" only if a row is waiting for capacity, otherwise "passed". A run whose rows are all "skipped" (or "not-run" without a capacity reason) therefore reports "passed".
- `🔬️test-file/🏃️run/🟦️.ts:183`: a route that does not run on this host is pushed as "skipped" when `--remote-only` is not given. `:223`: a row with unmet declared needs is pushed as "skipped". Both feed the aggregator above.
- With `--remote-only`, `:183` and `:196` turn that into "failed". The test at `🔬️test-file/🧪️tests/🌐️remote/🟦️.ts:248` covers only the remote-only CLI exit.
- I did not find a test asserting that an all-skipped non-remote-only run is not "passed". The recent test-file outputs under the ticket generated folder (last 24 h, first 400 files) contained no file with `"skipped":N>0`, so no live instance was observed. The defect is by construction.

## 4. Cache server process memory

See section 2. `footprint -p 19613`: 5,891 MB footprint, 5,868 MB dirty, phys_footprint_peak 15 GB; RSS 4.68 GB. The parent 42105 (remote-execution serve, bun) has RSS 18 MB and its own child workers (pid 19613 is the cache listener on 192.168.178.70:6094).

## 5. Things that idle a worker or push a remote action back to local

1. Cache store below hard reserve: every write to the cache server is refused with 507, so uploads stop; the unit then compiles locally and is not shared (fleet: "Units not shared: any other reason 92,190; cache read-only 18,510; upload entry gone 14,317, 24 h").
2. Cache server busy: 503 "busy" from the concurrency ceiling; clients retry, adding latency (fleet: "upload spool 23 units waiting for the fleet cache, a compile waits beyond 38132").
3. Memory guards and warden cancellations: workers m08, m10, m11, m14, m16 in "guard" or "danger"; g1-m11 swap 25 GB, g1-m14 danger 3.3 GB, g1-m13 offline with memory danger. The warden cancels heavy commands that run without a capacity grant (2,091 in 24 h).
4. No headroom: 7 of 16 workers have headroom false (m01, m03, m08, m10, m14, m16, g1-server), so the scheduler does not place work on them.
5. Disk: g1-m03 4.85 GiB free (alert below 8 GiB, cache images 137.55 GiB); g1-m01 11.18 GiB free (cache images 171.56 GiB).
6. Read-only cache: g1-m07 "may only read the fleet cache" (cache.skip.read-only 18,546 in 24 h), so its compiles never seed the others.
7. Unit-key drift: semio_os_plugin_registry_schema has different unit keys on g1-m01 and g1-m11 for the same source (args.remap, args.source, env, extern). Causes misses and divergences.
8. Idle worker: g1-m11 reports "worker idle, pressure warn", 0 of 5 stage, memory guard, 3.1 GB free, swap 25 GB.
9. Replica lag: g1-m13 15,683 events behind (bound 2,000), 65 % from vcs. Its tree attestation is old, so placements against it are unverified.
10. Doctor (`repo doctor --json`, 16 findings): host.load-high (load 46.1 on 10 cores), caches.sidecar-code-stale (health sidecar running old code 159 min), typecheck.product-errors (1 error in `build/🌐️remote-execution`), tools.missing (repo-watch not installed), caches.undeclared (7 entries).

## Ranked blockers (with suggested owning module path, under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/)

1. Host content store below the hard reserve, so the cache refuses writes with 507 (about 156 k per 9 h), and the store is 65 GiB over its 60 GiB cap. Largest consumer is source-snapshots at 232 GiB against an 8 GiB budget. Owners: `🏗️build/🌐️remote-cache/💾️store/` (store fill and pins), `🏗️build/🌐️remote-cache/⚖️pin-budget/` (pin ceiling), and the cache ledger and collector under `⚡️caching/` (budget and gc). Source-snapshot retirement belongs with the snapshot lane owner under `🏗️build/`. Fix: retire snapshots past their lease and let gc reclaim the 69 GiB eviction target before the store is used again.
2. Cache server concurrency saturated: about 9.9 M 503 "busy" refusals in 9 h, client counters undercount (200 in 24 h). Owners: `🏗️build/🌐️remote-cache/🖥️server/🟦️.ts` (maximumConcurrentRequests, refusal log in `🚨️refusals/`), and the fleet client `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts` (retry and backoff, line 171 maps 503 to "full").
3. Offload falls back to local: 56 k infrastructure declines in 24 h against 5.8 k offloads out; 2,091 warden cancellations. Owners: `🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts` (decline classification and the fallback path at line 142 and line 168 for the fleet store refusal), `🏗️build/🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts` (store-refusal notice), and the warden under `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`.
4. "Skipped counted as passed" still present: `🏗️build/🔬️test-file/🟦️.ts:267-269` (aggregate), `🏗️build/🔬️test-file/🏃️run/🟦️.ts:183, :223`. Fix: an all-skipped or unverified run must not report "passed"; add a test in `🏗️build/🔬️test-file/🧪️tests/🟦️.ts` asserting it.
5. Cache server memory: 5.9 GB dirty, 15 GB peak, while the internal hard bound is 3.84 GiB and ledger has 457 restarts. Owners: `🏗️build/🌐️remote-cache/🖥️server/🟦️.ts` (memory bound checks, "cache memory" log), `🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts` (sidecar cache memory; not verified line by line in this audit).
6. Worker capacity and placement: 7 of 16 workers without headroom; host-name collision on 5 workers; m02, m13, m09 missing; g1-m03 4.85 GiB disk. Owners: `🏗️build/🌐️remote-execution/🚢️status/🟦️.ts` (fleet status), fleet host-name and capacity under `🏗️build/🪪️graph-state/` and `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`.
7. Windows worker g1-m05 runs with confinement "none" and network "unenforced". Owner: `🏗️build/🌐️remote-execution/🔒️sandbox/🟦️.ts`. Placement should refuse non-confined workers for hermetic actions.
8. Unit-key determinism: same source, different unit keys (m01 vs m11) and 2,810 divergences. Owner: `⚡️caching/🦀️cargo/🗃️unit-cache/` (unit key composition, args.remap / args.source / env).
9. Protocol epoch not exposed in the status JSON; only offload formats argv-1 and command-1 are advertised. Owner: `🏗️build/🌐️remote-execution/🚢️status/🟦️.ts` and `🏗️build/🌐️remote-execution/📡️wire/`.
10. Cache skip-read-only on g1-m07 (18,546 in 24 h). Owner: `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/` (write-permission of the fleet cache per worker).

## Notes and limits

- `repo remote-execution workers` needs a scheduler URL; I read the status JSON instead.
- `repo fleet status` and `repo doctor` ran with a 120 s bound; both completed. A recursive grep over ~/Library/Caches/semio and ~/.cache/semio was started by me and moved to background (task bgjv3hpjd); it is read-only and writes only to the scratchpad. I did not kill it.
- Server log is 18,063 lines (UTC timestamps). Per-hour refusal sums are summed window counts, so they are approximate.
- No repository file was edited. No process was killed.

## Addendum: background grep result (bgjv3hpjd, completed)

The recursive grep for HTTP 413/503/507 over ~/Library/Caches/semio and ~/.cache/semio matched only two warden files (warden.log, alarms.jsonl). It found no 413, 503 or 507 evidence there, so the cache-server log in section 2 remains the only source for refusal counts. The same output shows the warden cannot read `footprint` for process trees on darwin ("Command failed: footprint -f bytes --noCategories -p 28195") and falls back to resident set size, which can overstate what a process holds. This is a capacity-model caveat for blocker 6 and 5 above.
