# Warden tests made hermetic (2026-11-29)

File: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts` (run: `bun test ./🧪️tests/🟦️.ts` from the warden folder).

## Root causes
1. **Live warden leak (the real host dependence).** The mounted tests spawned `bun -e ...` children. The running host warden classifies those as kind `bun-eval` and resumed, suspended and cancelled them. That made "nobody recorded stays stopped", "guard stops the cheapest" and the ceiling kill flaky. Fix: `spawnProbe` starts the children with `argv0:"warden-probe"`, so no live kind matches and the test tables (token in the command) still do. Both spawn sites use it (`startChild` and the ceiling test).
2. **Real timing in victim choice.** The suspend order depends on `elapsedSeconds` (integer `etime`) and on RSS, which macOS compresses. Which child was stopped varied between runs. Fix: the shared `realTable` maps probe rows through `probed`, which gives fixed memory (alloc MB + 11) and fixed ages (c 30, b 20, a 1). Only the pids this test spawned are touched.
3. **Broken test code.** `hog(tag)` was called without megabytes (NaN alloc, child died at once). It now defaults to 40.
4. **Stale expectations after the deliberate law change** (test-binary of any target directory; headroom guard 2100 bp):
   - identity facts: pid 34 (`/Users/u/other/target/debug/deps/foo-<hash>`) is a test-binary. Expected list and fixture name updated (the fixture name said "other projects are not").
   - headroom law: `room({})` under `OLD_ROOM` (guard 2500 bp) expects 4096, not 3440. The shipped policy stays pinned at 3440 beside it.
   - headroom bound loop: "calm" now uses available = max(guard, headroomGuard - swapRoom). The shipped law makes headroom below its guard line a guard, so available = guard alone is no longer calm. Assertion still checks calm, now on the right input. Not weakened.
5. **Unadmitted run fake table** never removed signalled rows, so the loop re-ended the same tree on later ticks (`SIGTERM:11,12,11,12`). The fake table now drops rows after SIGTERM or SIGKILL, like a real exit.

## Product
No product change. The pure law and the loop were already driven only by injected ports.

## Runs
Three consecutive runs of the file: 75 pass, 0 fail each. Before: 69 pass, 6 fail (varying, 4 to 6).
Wasm: not needed.

## Open items
`🧪️tests/` siblings (not in scope, no real processes, deterministic failures, peers' in-flight law work): `healthy-paging` (6 s thrash still guard), `grant-shelter` (a subject far above its grant), `containment` (a grant on a process no kind knows). 19 pass, 3 fail across the folder.

## Addendum: after the admission change
- **Cause of the two new warden failures: not the admission table.** A peer overwrote `🛡️warden/🧪️tests/🟦️.ts` (last writer wins) and dropped my `spawnProbe`/`probed` edits, so the children were `bun -e` again and the live warden touched them (and their sizes and ages were real again). No grant of the test runner was involved: the test loops read grants only from the test's own injected directory. Re-applied `spawnProbe` (argv0 `warden-probe`) and `probed` (fixed memory and ages). Warden file: 76 pass, 0 fail, three runs; `🧪️tests/` folder of the warden: 22 pass, 0 fail, twice.
- **Full host-capacity tree** (76 files, one bun process): 558 pass, 5 fail. Individually: `windows` and `phases/gate` pass (order and same-millisecond `arrivedAtMs` flakes in the shared run). Still failing and not mine:
  - `🦀️cargo-grant` (2): the oracle needs Python `tomllib` (3.11+); the host has Python 3.9.6.
  - `🪤️foreign-row` (1): the Grant definition fingerprint in the host-capacity schema differs from the fixture and `grantFormat` is still 1. Raising the format identity is the owner's decision; I did not touch it.
- **`⚙️operations`**: help-text, options and offline-help tests pass. `🛗️requires` failed because the peer's catalog added `land` and `limits` (requires `none`); I added both to the fixture in catalog order. 42 pass, 0 fail.
