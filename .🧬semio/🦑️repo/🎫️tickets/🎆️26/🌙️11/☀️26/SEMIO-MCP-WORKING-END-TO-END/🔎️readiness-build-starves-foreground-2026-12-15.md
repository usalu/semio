# Readiness build starves foreground builds (2026-12-15)

## Launcher
The ready sidecar (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready`) runs its last stage `workspace` (`repo run-many --projects=@semio-tech/norm-din4108,@semio-tech/norm-din4108-rs,repo-mcp --targets=build`, 1 h timeout) under `🏃️wrapper` after every promotion or install. The stage list is `Stages` in `🚦️ready/🧬️schema/🔣️.json`.

## Why those three projects
Not stale: `Probes` declares one project per language (typescript, rust, go) so readiness proves each toolchain builds and reads only their closure, never the whole workspace. Kept as is (`🎯️probes` test).

## Root cause
1. The stage environment carries `SEMIO_HOST_CAPACITY_PRIORITY=batch`, but `batch` is no override: the Rust and TypeScript sizing only honour `interactive` and `speculative`. The `run-many` grant therefore was `interactive` (lease standing of the session client `human`, `hostRequestPriorityV1`), 6 jobs, 6433 MB, ranked above the waiting foreground builds.
2. The TypeScript admission path (`withBuildCapacityV1`) did not read the environment class at all.
3. The memory warden sheltered every subject within its grant (tier 2), so under swap-ceiling pressure the foreground driver above its 1221 MB grant (tier 1) was cancelled before the 6433 MB readiness tree.

## Fix (the existing class `speculative`: work nobody waits for)
- `🚦️ready/🧬️schema/🔣️.json`: stage `workspace` declares `capacityPriority: speculative`; `🚦️ready/🟦️.ts` sets it in the stage environment (other stages keep `Policy.capacityPriority`).
- `🌡️host-capacity/🟦️.ts` (`admitBuildCapacityV1`): a request whose environment names `speculative` is admitted as speculative. The class already means: queued behind every local waiter, never head of line, and cancelled by the class ladder (`planHostClassPreemptionV1`) when a foreground request waited `wait.classPreempt.afterMilliseconds` and does not fit.
- Warden (`🛡️warden`): schema `Subject.speculative`; the grant reader marks grants whose ladder sidecar says speculative; `grantedWardenSubjectsV1` propagates the mark to every process below the holder; a speculative subject is never sheltered by its grant (`sheltered`, `tier`, `inside`), leads `dearer` (danger cancel) and the sort of the memory safety law.

## Tests
- `🛡️warden/🧪️tests/🌫️speculative-grant` (5): first victim in the ladder and in the law, propagation, grant reader.
- `🚦️ready/🧪️tests/🌫️background-priority` (2): only `workspace` is speculative.
- `🌡️host-capacity/🧪️tests/🌫️background-yield` (2): 6-job 6433 MB speculative grant yields to a waited foreground request, young or fitting requests do not preempt.
