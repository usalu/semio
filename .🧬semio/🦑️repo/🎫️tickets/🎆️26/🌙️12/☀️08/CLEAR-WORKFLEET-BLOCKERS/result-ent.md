# ENT result (entry suite flakes), read-only: FLIGHT 80 FREEZE active (05:54, no VIEW READY), no product file edited, no test run

## Done (analysis only)
### 1. "healthy daemon installs the boot program" -> refused-same-version (root cause found, by reading)
- The test (🥾️entry/🧪️tests/🟦️.ts:891) runs the daemon with `entryMilliseconds:400` (re-install every 400 ms), waits for the first install, then rewrites the module copy's `🟨️.mjs` (bootVersionV1=99 + broken SIGTERM) and expects the first error event to contain `refused-selftest`.
- `maintainEntryV1` spawns `bun <module>/🥾️entry/🟨️.mjs install`. If that process starts just BEFORE the rewrite (slow startup under load), it holds the OLD program in memory (`bootVersionV1`=41) but `installV1` then reads the NEW bytes from disk. The guard "the program that installs is not the one of the source directory" compares disk with disk (`sources["boot.mjs"]` and `readFileSync(import.meta.url)` are both read at call time), so it can never fire. Result: manifest 41 === in-memory 41, hashes differ -> `refused-same-version`, and the test takes the first error event. The check order (selftest after version equality) is correct: a same-version differing source must be refused before the self-test.
- Not a fixture bug (the candidate is version 99); it is a real product race that also hits production, where replication rewrites files under a running installer.
- Planned fix (not applied, freeze): (a) 🟨️.mjs captures `const programBytesV1=readFileSync(fileURLToPath(import.meta.url))` at module load and `installV1` compares `sha(sources["boot.mjs"])` with the sha of those load-time bytes, so a changed source returns `refused-incomplete` ("the source changed while it installed"); (b) `maintainEntryV1` (🥾️entry/🟦️.ts) repeats the spawn up to 3 times while the result is `refused-incomplete`, so the next attempt runs the new program and yields `refused-selftest`. bootVersionV1 41 -> 42 (🟨️.mjs changes). Add a scenario test: rewrite the source between process start and install (env seam `SEMIO_FLEET_ENTRY_INSTALL_HOLD` or an `installV1` option `afterLoad` callback) and expect `refused-incomplete` from the process and a settled `refused-selftest` through `maintainEntryV1`.

### 2. "installed boot program of a higher version" -> shim did not stop in 15 s (NOT root-caused)
Read boot.sh, the boot program signal path and the test. Candidates, by likelihood:
- boot.sh `run_one`/`opener_run`: SIGTERM arriving between `"$@" &` and `child=$!` (or `sleep ... &` and `child=$!`) sets `stopping` but kills nothing; then `wait "$child"` waits for the whole daemon (`wait` with an empty argument waits for all children) until the watchdog (90 s). A fix without polling: block the window by checking `stopping` right after `child=$!` (`[ -n "$stopping" ] && kill -TERM "$child"`), for all five spawn sites (run_one, held-wait sleep, restart sleep, opener_run, final sleep).
- boot program (🟨️.mjs:1273): `process.once("SIGTERM")` plus a 3 s hard-exit timer that is `unref()`ed (line 1286), so it cannot force an exit when anything keeps the loop alive; `confirmDirected` and the channel install can be that. Fix: after `main` returns, drain stdout and call `process.exit(code)` directly.
- Event-loop block: `spawnSync` gate check (line 360, up to `gateCheckMs`) delays the SIGTERM handler under load.
No evidence in the earlier run logs (no "did not stop" lines were kept). Needs a run with timestamps of shim.txt around the kill.

## Verified by
Nothing run (freeze; flight 80 starting; load avg 38).

## Not done
Both fixes, the bootVersion bump, 3x `test_file` runs of 🥾️entry/🧪️tests/🟦️.ts. Resume after VIEW READY.

## INSTALL REQUEST (ENT)
None yet (nothing changed). Planned: 🥾️entry/🟨️.mjs (+ 🟨️.d.mts if the option is exported), 🥾️entry/🟦️.ts, 🥾️entry/🐚️.sh, entry tests 🟦️.ts.

# Update after VIEW READY (06:07), implemented
## Done
- Root cause of refused-same-version refined by a failed run (after my first guard): `🟨️.mjs` starts with a top-level `await import(statfs)`; under load that await takes seconds, so a capture placed after it read the already rewritten file. The capture `loadedProgramV1=readFileSync(import.meta.url)` is now the first statement, before any await; `installV1` compares the source `boot.mjs` with it (option `program`, default the capture) and returns `refused-incomplete` ("changed after this program was loaded"). `maintainEntryV1` repeats the install up to 3 times on `refused-incomplete`, so the settled answer is `refused-selftest`. `refused-same-version` now names the differing files. bootVersionV1 42. New test "an installer whose program was replaced after it loaded refuses with refused-incomplete ...". `🟨️.d.mts` has `program?: Buffer`.
- Shim stop: 🐚️.sh checks `stopping` right after every `child=$!` (5 sites) and kills the fresh child, so a SIGTERM in the window before `child` is set can no longer leave `wait` waiting for the whole daemon. Boot program: the unref'd 3 s exit timer is replaced by draining stdout/stderr (max 500 ms) and `process.exit(code)` right after `main`.
## Verified by
Entry suite via `repo test-file`, load ~40: before the last edit 63/63, 63/63, 1 failure (same-version, which found the await-order cause); after the last edit 3 runs 63/63 (05:38, 05:45, 05:53; 352 s, 328 s, 294 s). `sh -n` boot.sh ok.
## Not done
- The shim-stop cause stayed unobserved (never failed in 6 runs since the shim fix); the three fixes are reasoned, not confirmed by a timestamped failing run. The blocking `spawnSync` gate check (🟨️.mjs ~363) is untouched (only runs when the mesh gate changes); making it async needs its sync callers changed.
- Rust twin: none (boot program is mjs only).
## INSTALL REQUEST (ENT)
🥾️entry/🟨️.mjs (bootVersionV1 42), 🥾️entry/🟨️.d.mts, 🥾️entry/🟦️.ts (maintainEntryV1 retry), 🥾️entry/🐚️.sh, 🥾️entry/🧪️tests/🟦️.ts.
