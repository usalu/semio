# Graph plan stall: slice worker restarts on edited data files

## Diagnosis
- `.cache/f/ready/workspace.log` shows 23+ times `the slice worker ended with exit code 75 ... Stale source facts that a repeated inference cannot refresh; restart required: file:.../build/🔣️policy.json`, each with `restarted in 0 s, replica has not settled for 0 of 900 s`.
- Each worker first completes the whole owner pass (about 200k source observations, 618 owners, memo publish, membership hash), then fails the final facts-hold check, exits 75, and the pool restarts it. The pass starts again (modules load, host capacity queue for 2.8-6.3 GB, "2 of 2 workers busy"), so every `repo run` queues behind a plan that never seals: the 30-45 min stalls and the long-held 5.9 GB `graph-plan` grant.
- Cause: `finishOnLoadedImplementationV1` (slice workers) records, for data files read while modules loaded (policy, schemas, registry), the LOADED fact (`loadedImplementationRecordedFactV1`). The hold side (`loadedImplementationAnswerV1` in `👁️observation/🟨️.mjs`) only answered implementation digests by the loaded digest; a data file fact fell through to the disk comparison, so the recorded old fact never matched the edited file. Same stale signature in two rounds -> `unrefreshed-facts` -> `staleSourceFactsErrorV1` -> exit 75. Any peer edit of `build/🔣️policy.json` (edited 12:54 today by another effort, replicated live) therefore killed every in-flight plan. Replica churn made it repeat.
- Ruled out: inventory invalidation by ticket/generated folders (the inventory rounds converge, attempt 4 completes), memo reuse (memo rows are reused, 18-300k verified), caller serialization (one shared plan per root is by design).
- Contributing, not changed: host memory pressure (swap 2.4 GB, guard suspended/resumed processes 61 times) slows every plan.

## Fix
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs`: new `loadedDataAnswerV1`, used first by `loadedImplementationAnswerV1`. In a process that finishes on its loaded code, a `file`/`analysis` fact equal to the pinned loaded data fact holds without a disk read; any other fact is still judged on disk. The result still names the old digest, so the next load (new code) finds it stale and observes again.

## Test
`👁️observation/🧪️tests/🔒️loaded-implementation/🟦️.ts`: new test (child process, edits a loaded data file and an unloaded file after load): loaded fact holds, altered fact fails, unloaded file judged on disk. Passes (9 of 10 in the file). The older test "a worker that finishes on its loaded code is not restarted by a peer's edit" fails at `pinnedEdited` (expected BUILD_AUTHORITY_CHANGED, got ok): it exercises `requirePinnedImplementationFactsV1`, which this change does not touch, so it is a concurrent-edit or pre-existing issue to look at separately.

## Changed files
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/🔒️loaded-implementation/🟦️.ts

## Follow-ups
- The running resident (pid 68399) and workers load the old code: restart the graph service (`repo` resident reload) to take the fix.
- Consider a bound on pool restarts that made no progress when the cause stays stale facts of one path (the pool already has `sameCauseMaximum`).

## Second root cause: parallel generations each ran a plan (follow-up from coordinator)
- The service identity (`hostEndpointsV1`) hashes the implementation digest, so every edit of the build library starts a new service generation beside the old one. Job coalescing (`jobs` map in the service host) is per process, so two generations never share a plan; each had its own slice pool, its own `graph-plan` grant (pid 83307 at 5 GB, pid 31634 at 3.2 GB) and its own worker.
- A mechanism for this already exists: the pool waits while an older generation of the same checkout reports `busy` (`olderBusyServiceV1`, `predecessor` in `👷️slice-pool/🟨️.mjs`), "one generation reads the graph at a time". But `HOST_POLICY_V1.predecessorWaitMilliseconds` was 60000, so after 60 s the younger generation gave up waiting and started a second worker beside a plan that ran for 50+ minutes.
- Queued vs allocated: the pool reserves host capacity before it spawns a worker, so a first-grant wait never has a worker. The "queued, worker already holds 3.2 GB" state is a GROWTH request (`grow`): the worker already runs (SIGSTOPped while it waits for more), so its memory stays resident. This is correct accounting, but it is what made the second generation look like it allocated before its grant; the real defect is that it started at all.

### Fix
- `🏡️resident/🧬️schema/🔣️.json`: `predecessorWaitMilliseconds` 60000 -> 7200000 (2 h). The younger generation now waits (heartbeat "waiting for the previous service generation ... one generation reads the graph at a time") until the older one has no running slice or dies (liveness is pid plus start time, so a dead or reused pid never blocks). The bound remains only as a safety net against a hung predecessor.
- Test: `🏡️resident/🧪️tests/🥇️generation-handover/🟦️.ts` new test: the declared wait is at least 1 h, and with the declared bound a younger generation starts no worker and keeps announcing the predecessor wait (fails before the change with 60000, passes after; 6 of 6).
- The younger generation's client is not abandoned: once the older generation's plan seals, the worker of the younger one starts from the stored memo ("this read then continues from what that one stored").

### Why 6.3 GB and 50+ minutes, and can the slice be bounded
- 6304 MB is a booking, not use: the learned slice peak of this root times 1.15 (or the host ceiling when unlearned); observed trees were 3.3-4.8 GB. A 16 GiB host with other agents leaves 2-4 GB free, hence grants of 2.8 GB (below the booking, with growth requests) and queueing.
- Duration is not one pass: a sealed owner pass took 33 s in the phase ledger (`plan:graph 33.4 s`, 4 plans). The 30-50 minutes came from (1) exit-75 restarts that threw the whole pass away (first root cause), (2) parallel generations competing for the same grant and memory (this one), (3) the pool queue ("2 of 2 workers busy") and swap-driven suspension by the memory warden. The slice is already bounded by the plan limit, the cut levels and recycle policy; no further bound was added since the pass is about 30 s once it can seal.
- Not done: a cross-process job table for identical plans of two live generations. With the wait fixed, only one generation reads at a time, so a second one starts its worker only after the first sealed and then reads from the memo.

### Changed files (this follow-up)
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🥇️generation-handover/🟦️.ts
