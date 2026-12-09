# rustc-wrapper idle time, 2026-12-07

## Measured root cause
The idle is not memory, not the fleet, not the broker. It is process launches that the host holds for seconds (macOS syspolicyd exec assessment is backed up: log shows "Error checking with notarization daemon", "Unable to initialize qtn_proc"), multiplied by the number of launches each unit makes before it compiles.
- Fleet/remote: `remote-skip` events cost 0.06 ms avg (breaker down); no fleet wait on the per-unit path.
- Direct `exec` of the old `rustc-wrapper-d95b...` script: 22-32 s per call (`/bin/sh <script>` of the same file: 0.12 s; a fresh copy: 0.1 s). The old wrapper inodes stay slow; a newly created file is fast (0.5 s first, 0.1 s after).
- Unit event logs (`.cache/b/r/m/u/x/g.jsonl`, lane g, last hour): `lock-wait` is a constant 5.95 s (min 5.65, max 5.98) for every unit with no holder. It is the one `ps -p <pid> -o lstart=` that `ownProcessIdentityV1` spawns when the claim is written; the same `ps` takes 2 ms in a quiet shell. `publish` is a constant 10.7 s (two more spawns: `rustc -Z ls=root`), `hit` 8.4 s avg.
- Before the first event a wrapper sat 25-45 s at 0 % CPU in kevent: `rustc -vV` and `rustc --print sysroot` through semio-build-scheduler (memo TTL was 60 s, units take about 85 s, so every unit re-probed), plus `vm_stat`, 3x `sysctl`, `hdiutil info`, `ps -A` spawns.
- Result: about 85 s per unit with 2 jobs, 0.64 CPU-h in 22055 s.

## Files changed
- `unit-cache/🔏️key/🟦️.ts`: compiler probes (`-vV`, `--print sysroot`) are memoised per Cargo process (`readProbeMemoV1`, `writeProbeMemoV1`, owner = parent pid, 1 h) instead of 60 s. Saves 2 probes (4 launches through the scheduler) per unit.
- `🔖️identity/🟦️.ts` and twin `🟨️.mjs`: `readProcessStartV1` reads macOS start time through `proc_pidinfo` (bun:ffi, `libproc`) in 0.06 ms, same whole second as `ps lstart` (verified for own pid, parent, others); falls back to `ps` when not Bun/macOS or the kernel does not name the pid. Removes the 5.9 s `ps` per unit and every stale-claim `ps`.
- Tests: new `unit-cache/🔏️key/🧪️tests/🧠️memo/🟦️.ts` (memo contract, 20 units -> 2 compiler launches); new test in `🔖️identity/🧪️tests/🟦️.ts` (kernel read equals `ps` second, under 5 ms). Both passed via `repo test-file`, twin test passed.
- A first attempt (derive own start from `process.uptime()`) was rejected and removed: `ps` start time is the fork time, which on this host precedes Bun's clock by the 22 s exec stall, exceeding the 3 s tolerance and wrongly freeing locks.

## Promotion and re-read
Promoted with `SEMIO_REPO_SEAL=promote repo graph`; new wrapper `bin/rustc-wrapper-87376f2c712a282f` (fresh inode, exec 0.5 s). The wrapper path is fixed in `RUSTC_WRAPPER` when cargo starts, so running cargo processes keep the old wrapper and sealed script; only cargo processes started after promotion get the fix. Not re-read per unit. The running `...pixels` test was not touched. The dev launcher was already gone.

## Second issue: units not reused between attempts
Controlled check, `repo cargo --store=shared --configuration=prototype -- build -p semio-framework-pack-json`:
- run 1 (after killing a first slow attempt): "48 in total, 42 local hits, 6 compiled", cargo Finished in 11.3 s.
- run 2: cargo `Finished ... in 0.58 s`, no rustc started, same lane reused. Total wall 254 s, nearly all of it repo orchestration before cargo (source snapshot capture 17-40 s per command, `source.served` phase), not units.
So lane and unit reuse works for host-target units. Not reproduced: the raster wasm32-wasip2 recompile. Evidence from `g.jsonl`: same crate, same source hash, but `args` and `externs` components differ between attempts (and lookups show wasm units with `-C opt-level=s codegen-units=16` versus 256 for host passes), so keys differ per pass/attempt, and `args` differs for 758 of 777 recompiled crates. The exact differing argument was not isolated (lookup rows keep trace only with `SEMIO_UNIT_CACHE_TRACE_KEYS`). Next step: run the raster wasm build twice with `SEMIO_UNIT_CACHE_TRACE_KEYS=1` and diff `trace.args`. "0 stored" is the fleet counter (fleet unreachable), not the local store (publish events: 483 in lane p05c8d1).

## Expected speedup
Removing the `ps` (5.9 s), 2 probes (about 10-20 s), and the stalled wrapper script (22-28 s, new inode): estimated per unit from about 85 s to about 25-40 s on this host while spawn latency persists (about 2-3x). The root OS stall (syspolicyd) remains and should be cleared by answering the network-volume consent prompt.
