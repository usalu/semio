# 🎒️ The chain-waiting group, refitted on live

Check only: `bash ports/live-group/apply.sh`. Apply: `bash ports/live-group/apply.sh --apply` (from the ticket folder). 75 files changed, 19 new, 1 deleted (with its delete header). Back-up in `🗑️generated/live-group-before/`.

Contains minimal-launcher, probe-orphans 1 and 2, warden-launcher, sidecar-closure, process-conformance-module, resilience-roles, held-state, and the refit: seven tests import the launcher from `🎛️runtime`, the fallback test seals `🎛️runtime`, one call without `signal` in tool-setup, two type casts. Left out: incoming-brake (it needs `✋️holds`, which is not on live). Six Rust files (held-state) are not compiled.

## Proof

Type check (tsc, changed files, same copy, unpatched and patched): 325 errors each; the one line that differs is the missing `root` of `sidecarRuntimeFilesV1`, which moved with the launcher from `🛰️sidecar/🟦️.ts` to `🎛️runtime/🟦️.ts`.

33 test files ran on the group. The three reds give identical fail lines, census lines and error text on unpatched live:

1. `🛰️sidecar/🧪️tests/🔒️role-closures`: eager cross-module reads that are not in the census (same 11 lines).
2. `🛰️sidecar/🧪️tests/🟦️.ts`: the scheduler and agent role case (8/1).
3. `🛰️sidecar/🧪️tests/🧮️closure`: `Could not resolve "@semio-tech/process/leases"` in the copied dispatcher (6/1); this one may be the compile copy, not live.
