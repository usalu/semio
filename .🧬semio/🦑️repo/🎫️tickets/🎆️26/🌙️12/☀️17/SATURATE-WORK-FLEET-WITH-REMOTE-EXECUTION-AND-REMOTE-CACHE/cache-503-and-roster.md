# Cache 503 and roster shrink: causes and fixes (2026-12-18, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `BUILD/🌐️remote-execution`, `CAS` = `BUILD/🗄️cas`, `TOPO` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology`.
Raw data: `🗑️generated/cache503/` (`monitor.log`, `probe-before.log`, `restart.log`, `adopt-*.txt`, `promote.log`); load and probe scripts `cache-probe.ts`, `cache-load.ts`, `monitor.sh`, `staggered-restart.sh`.

## 1. Roster 14 to 6: the build agent died with every daemon restart

Evidence
- The scheduler log (`.cache/f/sidecars/build-scheduler.log`) shows `worker-left` for 6 to 14 machines within 30 to 120 s at 15:07Z, 18:00Z, 18:32Z, 19:09Z and 20:33Z; the monitor (`fleet-monitor.jsonl`) shows the roster at 5 to 9 workers at exactly these times.
- Every wave sits behind a stop of the replica daemon (`~/Library/Logs/semio-fleet-replica.log`, 8 `stopped` events on 2026-12-18: 14:59, 15:09, 15:57, 18:00, 18:30, 19:06, 20:32, 20:44). Reasons logged: "A newer boot program is installed", "A newer native binary was published ... the daemon hands over", "graceful reload". They reach all machines at the same second (replica sync), so every machine stops its daemon together.
- `TOPO/🔣️.json` declared `build-agent` with `outlives: false`; `build-scheduler` and `build-cache` had `true`. `createSidecarsV1.stop` ends every child that does not outlive, so the agent (and with it the worker registration) ended with the daemon and came back only after the daemon booted (35 to 60 s) and the agent started, imported and registered (another 20 to 60 s).
- The code-change restart of the agent is not the cause: it already is a zero-gap hand-over (successor registers first, old drains; seen on g1-m01: successor registered 20:54:52.359, old `worker stopped` 20:54:52.481).
- Other contributors seen, not changed: operator `adopt`/`restart-replica` rollouts (15:06Z wave, ticket rollouts) stop daemons the same way and are now covered by the same fix; a scheduler start without hand-over (18:32Z, 19:08Z, 20:33Z, 20:46Z: daemon restarts, scheduler outlives but was started again) refills the roster over about 2 minutes because workers re-register on their next heartbeat.

Fix (schema-first)
- `TOPO/🔣️.json`: `build-agent.outlives = true` (the next daemon adopts the living launcher by pid, start time and record; an agent whose entry script changed is still retired and started again as before).
- Independent oracle `TOPO/🧪️tests/🐍️.py` (committed-topology tuple) updated; `python3 -I 🐍️.py check` exits 0. Schema description of `outlives` in `TOPO/🧬️schema/🔣️.json` names the agent and the evidence (EN and DE).
- Delivered: promoted (`SEMIO_REPO_SEAL=promote repo doctor --only=tools`, sealed snapshot 22c11f962b90), bootstrap code snapshot `a14c8916c91d6e2c001ce983129fd57a3864493f08d75d9e6e8985b385db045c` carries the topology change; `repo fleet mesh call g1-<m> adopt a14c8916...` ok on m01 m03 m05 m06 m07 m08 m10 m11 m12 m13 m14 m15 m16 m17 m18 m20 m21; `restart-replica` in batches of 3 with a wait for the roster (one last wave of 2 workers per batch, roster 13 to 16 throughout; the old topology is in memory until each daemon restarts, so this wave is the last one of its kind). g1-server's own daemon was not restarted (cache and scheduler outlive; its own worker loses one registration on the next daemon restart only).

## 2. Cache 503 and "did not answer": event-loop stalls and a probe that gave up on the first 503

Evidence
- The health route is served by the cache process; it answers 200 steadily when the loop runs (1200 of 1200 sealed health probes 200 over 20 min, `🗑️generated/cache503/probe-before.log`, through three cache restarts and one hand-over).
- The cache log has 474 `event loop stalled` lines today, 30 of 10 to 58 s (worst 58 s at 19:12:11Z, 45 s at 12:37Z). The stalls I matched to the log fall into a collection or retirement pass (19:12:11Z 58 s equals the `worktree-cache-sweep` collector window 19:11:13 to 19:12:11; 18:37:18Z 25 s equals 18:36:52 to 18:37:18); while a stall lasts the cache cannot answer and the agents log "did not answer within 700 ms" (18:26:25Z, 18:32:45Z to 18:33:48Z). Requests that waited meanwhile can only be refused when the loop returns (admission 503 with retry-after); I could not reproduce a 503 on the health route itself (all 1200 probes 200), so the 503 of the build is explained by the stall plus the one-shot probe, not by a measured sequence.
- Disk pressure keeps these passes running: the partition holds 71 to 75 GiB free against a hard reserve of 74.11 GiB, so the cache is permanently "at its high watermark", refuses writes with 507 and starts a retirement and `repo cache gc --reclaim` (25 to 39 GiB wanted) about every 10 minutes (20:21, 20:33, 20:43, 20:54, 21:11, 21:31).
- `sample <pid>` of the cache process during a pass: the main thread spent 1236 of 1538 samples in the `link` system call. The only synchronous hard-link loop in that process is `keepCasObjectsSyncV1` driven by `reconcileCasKeepersV1` (keeper links for all 100 000+ held objects); it linked "256 at a time", which is 12 s when one link takes tens of milliseconds on a contended volume (coordinator load 45 to 61, swap in use).
- The unit-cache wrapper declined the whole offload on one 503 of `GET /healthz` (`probeCacheHealthV1` retried once and only when the answer named a retry-after; 503 of the fleet gate, `Busy` with no retry-after, never retried). A 503 is an answer, so the cache is reachable; compiling 55 units on the coordinator instead was the wrong reaction.
- Measured separately (load test `cache-load.ts`, 120 concurrent signed HEADs): at about 2 700 requests per second the verifier's table of seen nonces (200 000 entries for 121 s) fills and signed requests are answered `503 Busy` without retry-after (1 101 of 107 000 in 40 s); health stayed 200 (it is answered before the gate).

Fixes (schema-first, vectors plus independent oracle)
1. `CAS/🫂️holders/⏱️slice/` (new): authored slice `sliceMilliseconds: 20` (`🧬️schema/🔣️.json`), `runCasSlicedV1` gives the event loop a turn by the clock after every step that reached the slice, never by a count. `reconcileCasKeepersV1` uses it (was 256 links per turn). Vectors `⏱️slice/🧪️tests/🔣️.json` (7 cases), Python oracle `🐍️.py`, test `🟦️.ts` (2 tests); the 16 existing holder tests still pass.
2. `RE/🚀️offload/🟦️.ts` `probeCacheHealthV1`: a 503 is asked again every `limits.cacheHealthRetryMilliseconds` (new, 1000, `🧬️schema/🔣️.json`) or every retry-after the cache names, until the probe's own deadline; only then is it reported. Fixture `🧪️tests/cache-health-retry.json` (6 cases, Ajv schema `cache-health-retry.schema.json` extended: null retry-after, `http-bare`); the abort cases now abort relative to the first request so they do not depend on a loaded machine. 7 of 7 pass.
3. `BUILD/🌐️remote-cache/🛰️fleet/🪪️identity/🛂️gate/🟦️.ts`: the `503 Busy` of a full nonce table now carries `retry-after: 1`, so clients (the offload client honours retry-after up to 2 s) ask again. New test `🛂️gate/🧪️tests/🟦️.ts` passes.

Not changed (follow-ups)
- The nonce table is still a fixed 200 000 entries; at more than about 1 650 signed requests per second the cache refuses (now with retry-after). A tighter encoding or per-origin window would remove the ceiling.
- A retirement pass still runs `store.collect()` and the stat walks inside the server process; moving the whole collection into a child process is the clean long-term fix, the slice only bounds the keeper links.
- `🧷️sidecars/🧪️tests` "real processes: a daemon whose loop is blocked ..." fails in this loaded environment (30 pass, 1 fail); the 8 failures of `TOPO/🧪️tests/🟦️.ts` (watchdog, preflight, sandbox) were failing before and are unrelated.

Remaining stall source (second sample, `🗑️generated/cache503/sample2-*.txt`, taken at 21:38:14Z during a 1.4 s health answer): the main thread of the cache spent 1082 of 1804 samples in `access` and 502 in `stat` (synchronous `existsSync`/`statSync` walks), 73 in `lstat`, 90 in `rename`, 79 in `unlink`; the first sample showed `link`. The JavaScript frames are not symbolised; `SEMIO_STALL_PROFILE=1` for the cache sidecar makes the loop-lag watch name them (off by default). The retirement pass (`createUnitRetirementScheduleV1`, `retireLocalStaleUnitsV1`, `store.collect()`) runs in the serving process; the clean fix is a child process for the whole pass.

## 3. Verification

Watch of 16 minutes (21:34 to 21:50Z), after the last `restart-replica` batch (21:29:46Z), one sample every 20 s from two monitors (`🗑️generated/cache503/monitor.log`, `monitor2.log`: cache `/healthz` status and time, `repo remote-execution status` worker list):
- Roster: 15 to 18 workers in every sample (minimum 15, never below 12); from 21:29:46Z 75 samples, minimum 15. During the rollout itself the roster was 13 to 16 (3 machines per batch).
- Cache health, 21:34 to 21:50Z: 68 samples, 66 answered 200, 2 timed out at 5 s (curl), 11 took more than 1 s, 3 more than 3 s. Between 21:29:46Z and 21:34Z (a cache hand-over at 21:31:21Z for the new cache code plus its first retirement pass) 4 samples timed out. The cache is therefore better but not yet steadily fast under the load of the coordinator (load average 45 to 66, the other agents' builds): the remaining stalls are the synchronous walks above.
- The wrapper side no longer treats such a stall as a dead cache: a 503 is retried until the probe's deadline (15 s scaled by load), a connection timeout still declines (unchanged).
- Tests run: `cache-health-retry.test.ts` 7 pass; `🫂️holders/⏱️slice` 2 pass; `🫂️holders` 16 pass; `🛂️gate` 1 pass; `python3 -I TOPO/🧪️tests/🐍️.py check` exit 0; `🧷️sidecars` 30 pass 1 fail (real-process test, load); `TOPO/🧪️tests/🟦️.ts` 73 pass 8 fail (same 8 as before, unrelated).

## 4. Follow-ups

1. Run the retirement pass (`retireLocalStaleUnitsV1`, `store.collect()`, `remeasureStaleCasUsageV1`) in a child process or slice its synchronous walks by the clock with `runCasSlicedV1`; verify with `SEMIO_STALL_PROFILE=1`.
2. Free disk on the coordinator above the 74.11 GiB reserve (now 71 to 75 GiB) so the cache stops living at its high watermark.
3. The scheduler start without hand-over refills the roster over about 2 minutes (workers re-register on their next heartbeat); a faster re-registration after `known:false` would shorten it.
4. Restart the daemon of g1-server once so its own agent adopts the new topology (not done: it hosts cache and scheduler and the other agents' builds).
