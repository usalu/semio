# Repo orchestrator spin and stuck hosts, 2026-12-05

## Evidence for the 93310 spin (run of `repo run @semio-tech/process-js:test`, started 23:39)
- One thread (main) used all CPU for 5.4 h (82 min kernel, 152 min user); other threads idle. `sample` (kept in `/private/tmp/claude-501/ev`) shows the main thread in event-loop polls (`kevent64`, `clock_gettime`) with little JS per turn: an event loop that never sleeps. Bun frames are stripped, so no JS stack.
- The process held the five `native-fixed-image` shared leases and the build-graph lease; it was not waiting on a lease. It answered SIGTERM at once.
- `[units] 72 compiled` is printed by the `finally` of `NxScript` (`⚡️caching/🚀️bootstrap/📜️script.ts`) about 38 min after the start; nothing but heartbeats follows. The tail after it: phase ledger, `hold.stopFlight`, `hold.release`, unwinding of the nested storage scopes.
- The heartbeat line `last phase started: source.inventory.imports` is only the last profiled phase, not the stuck place.
- A dependency-generation receipt of the process plugin `package.json` was stale just before (live edits).

## Stuck hosts (reproduced and fixed)
1. Host generation 38444: alive, 0 % CPU, descriptor `busy:1`, defunct child, silent `graph-plan` capacity wait for 2.6 h. Every newer generation waited for it (`predecessorWaitMilliseconds` = 2 h).
   - Fix: descriptors now carry `progressAt` (stamped by the busy host while it makes any progress, refreshed by the sweep). `olderBusyServiceV1` declares a busy predecessor whose stamp is older than `predecessorStaleMilliseconds` (60 s; a missing stamp counts from `startedAt`) dead, and `reapStalePredecessorV1` kills it by pid and start time and removes its descriptor. Wired through `⌨️command/🌐️host/🟦️.ts`.
   - Files: `🏡️resident/🏛️service/🌐️host/🟨️.mjs` (+`.d.mts`), `🏡️resident/🟨️.mjs` (+`.d.mts`), `🏡️resident/🧬️schema/🔣️.json`, `⌨️command/🌐️host/🟦️.ts`.
   - Test: `🏡️resident/🧪️tests/🥇️generation-handover/🟦️.ts` (new case, 8 pass).
2. Launcher blocked in `open()` on a macOS consent prompt (pids 21943 and 32079; callers waited up to `startCeilingMilliseconds` = 1 h).
   - Fix: `launchdBootGuardV1` (in `🍎️launchd/🟨️.mjs`) wraps the job handle: a job that writes no log line and publishes no descriptor within `launchdBootMilliseconds` (90 s) is booted out and the service starts directly, with a bilingual en/de line; `SEMIO_SERVICE_ROUTE_REQUIRED=launchd` never falls back. Wired in `🏗️composition/🌐️host/🟨️.mjs`. No OS dialog is touched.
   - Test: `🏡️resident/🧪️tests/🍎️launchd/🟦️.ts` (15 pass).

3. Cache image that cannot grow because of the host disk reserve (`elastic-headroom-refused`, `host-free`).
   - Fix: `growElasticImageForHeadroomV1` collects the reclaimable repo cache once (the collection `repo cache gc` runs, `runCasCommandV1(["gc"])`) and plans a second time before it refuses; other refusal reasons never collect, and a failing collection does not hide the refusal.
   - File: `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📈️headroom/🟦️.ts`; test `📈️headroom/🧪️tests/🟦️.ts` (3 pass).

## Not finished
- The spin did not reproduce: every rerun stayed in graph-slice reads waiting for host memory, and the host then wedged at kernel level (detached `t` toolchain image, `diskarbitrationd` spinning, load about 50, processes in U state). Both runs (`process-js:test`, typecheck) were killed. No `.cpuprofile` of the spin exists; the `NxScript` finally-tail is unchanged.
- Open hypothesis: the 93310 tail was awaiting the stuck 38444 predecessor through a polled wait; the liveness fix removes that wait. Unconfirmed.
- Verdicts for `process-js:test` and the typecheck gate: none.

## Verification after the reboot (run in this order, one at a time, from the repo root)
```
df -h /System/Volumes/Data            # at least 15 GB free, else: repo cache gc
repo capacity status                   # nothing else heavy running
# 1. the profiled spin repro and test, alone
mkdir -p "$T/🗑️generated/spin-prof"
SEMIO_LANGUAGE=en BUN_OPTIONS="--cpu-prof --cpu-prof-dir=$T/🗑️generated/spin-prof" repo run @semio-tech/process-js:test --parallel=1 > "$T/🗑️generated/post-reboot-test.txt" 2>&1; echo $?
# if the run ends in [units] and then burns CPU: sample its pid, SIGTERM it, read the .cpuprofile, fix the NxScript finally-tail
# 2. the typecheck gate, only after 1 ended
P=$PWD/✏️s/🔌️plugins/🏭️process
repo typecheck -- "$P/🧪️tests/🔬️typescript-package-commands/🟦️.ts" "$P/🧪️tests/🧭️dev-route/🟦️.ts" "$P/🧪️tests/🔬️bridge-hub-fixtures/🟦️.ts" "$P/🏭️bridge/📜️script.ts" "$P/📦️packages/🟦️typescript/📜️script.ts" > "$T/🗑️generated/post-reboot-typecheck.txt" 2>&1; echo $?
# 3. the new tests
bun test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🥇️generation-handover/🟦️.ts ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🍎️launchd/🟦️.ts ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📈️headroom/🧪️tests/🟦️.ts
```
`T` is this ticket folder. Do not start the typecheck while `process-js:test` still runs: both wait on the same graph slice read. The probe `spin-probe.ts` (preload via `BUN_OPTIONS`) is available for timer and filesystem call counts.
