# Degraded readiness: a worker with a working `repo` stays useful while a stage keeps failing

## Problem

Every Mac worker sits in `native` (1/5) or `repo-mcp` (2/5) because the self-reinstall cannot compile Rust there yet. Each of them has a verified installed `repo`, still publishes `ready: false`, and the scheduler gives it nothing, including TypeScript work that never needs a fresh binary.

## Behavior

A worker publishes `ready: true` with a typed `degraded` record when all hold:

- the failure is a real stage failure (`stage-failed`, `source-transient`, `stage-timeout`, `stage-stall-exhausted`, `spawn-failed`); never disk, memory, consent, `stale-launcher`, `tooling-compiler`;
- the stage failed at least `attemptsBeforeDegraded` (3) times;
- the installed `repo` is verified: present on disk, the machine was ready once (`readyMs`) and the binary stage has a completed record;
- every stage that does not wait for the failed one is current (until then it runs them first: `dependencies` still runs while `native` fails).

The failed stage and the stages that wait for it are blocked for the decision: no back-off wait, no marker write. When the stored retry time of the failed stage is due, the loop runs the failed stage again while the record stays ready (`refreshing`, refusal dropped). Back-off, jitter and the "source tree changed" retry stay those of the stage machine. When the stage succeeds the record returns to plain ready (`degraded: null`) and the blocked stages run.

| failed stage   | stages that wait for it    | capabilities withheld       |
|----------------|----------------------------|-----------------------------|
| `native`       | repo-mcp, tools, workspace | tools, cargo                |
| `repo-mcp`     | tools, workspace           | tools, cargo                |
| `dependencies` | workspace                  | graph, typecheck, test      |
| `tools`        | workspace                  | tools                       |
| `workspace`    | none                       | cargo                       |

`doctor`, `leases`, `cache` and `clean` are never withheld; they run on the installed `repo`.

## Schema (schema first)

`sidecar/🚦️ready/🧬️schema/🔣️.json`: new definitions `DegradedPolicy` (thresholds, codes, stage table, EN/DE texts) and `Degraded` (`stage`, `fault`, `attempts`, `capabilitiesWithheld`, `skippedStages`, `nextAttemptMs`, `en`, `de`); `Status.degraded` is `null` or `Degraded`.
`🚢️fleet-status/🧬️schema/🔣️.json` (and the regenerated `🗜️runtime/🔣️.json`): optional `degraded {stage, capabilitiesWithheld}` on both worker row definitions, message `workers.state.readyDegraded`.

## Code

- `sidecar/🚦️ready/🩹️degraded/🟦️.ts`: pure `readyDegradedV1`, `readyPublicationV1`, `readyCapabilityAdmittedV1`, `readyWithheldOfV1`.
- `sidecar/🚦️ready/🟦️.ts`: loop computes the verdict each turn, `readyDegradedPatchV1` wraps every status patch, `readyWithheldOfStoreV1` reads a worker's own record.
- Admission: `🧭️replica/🟦️.ts` `peers` and `refused` take the capability and drop a worker that withholds it (checkout test asks for `test`, remote operations for the operation capability); `🩺️workers/🟦️.ts` rows carry `degraded`; `📐️observation/🦀️.rs` projects it natively.
- Worker side: `createRemoteOperationsV1` takes `withheld()`, read live from the worker's own `ready.json`, and refuses with `no-capability`, which the client already retries on the next worker.
- Display: `repo fleet why-not-ready` kind `degraded` (TS, Rust, Python oracle, EN+DE); `repo fleet status` state `readyDegraded` (TS, Rust render, worker report) with the withheld list; the placement "why" lists a degraded worker with what it withholds.

## Tests

- `🩹️degraded/🧪️tests/🟦️.ts` with the language-agnostic `🩹️degraded/🧪️vectors.json` (stage outcomes to published readiness and next stage; withheld capabilities to admission) equal to the independent `🩹️degraded/🐍️.py`.
- `🩹️degraded/🧪️tests/loop.test.ts`: whole loop, native failing three times, ready with degraded, dependencies still runs, native retried in the background, plain ready after it heals; and no degradation without a verified repo.
- `🧭️replica/🧪️tests/🟦️.ts`, `🛰️remote-operation/🧪️tests/🟦️.ts`, `🪪️eligibility` vector `🧪️why.json` (+ `🐍️why.py`), `🩺️why-not-ready/🧪️cases.json` (+ `🐍️.py`, store directory test), `🧪️tests/🏷️retired-state/🟦️.ts`.

## Rollout

The TypeScript (loop, schema, TS readers, admission filter, worker-side refusal) travels with the replica and takes effect when the readiness sidecar restarts on the new code; no binary is needed to publish degraded readiness or to refuse withheld capabilities (an old native reader shows no `degraded` on rows, so the scheduler may still pick a degraded worker once, which refuses with `no-capability` and is skipped). The Rust parts (native worker row projection, `repo fleet status`, `repo fleet why-not-ready`) show degraded workers distinctly only after the next binary install.

## Known unrelated failures seen while testing (not touched)

`green-disk.test.ts`, `💽️disk-recovery`, the `leasesOmitted` and `worker-cache-refused-retired` cases of fleet-status, the graph headroom case of remote-operation and some checkout-test cases fail from others' half-done edits.

## Case-capability fault never degraded (2026-12-17)

Root cause: `DegradedPolicy.codes` did not list `case-capability`, so the fault never qualified; it also needed 3 attempts, and the degraded gate required `failure.digest===digest`, which any source churn on the replicated tree breaks (retry at once). The classifier ran `source-transient` before `case-capability`, so g1-m20 recorded the same fault as `source-transient`.

Fix (sidecar `🚦️ready`): schema `DegradedPolicy.codes += case-capability`, `immediateCodes: [case-capability]` (degrade at the first failure), `capabilityRetryMilliseconds: 1800000` (the failure's `nextAttemptMs` is `at+30 min`), `resourceBackoffCodes += case-capability` (the failure survives source churn on the same stage), degraded gate uses `readyFailureAppliesV1`, classification checks `case-capability` before `source-transient`; `readyCapabilityAdmittedV1` refuses unknown capabilities; the SQLite oracle of the case fixture is fixed (aliases, offset 45). Vectors and Python model extended (`🩹️degraded/🧪️vectors.json`, `🐍️.py`, `🧪️tests/🔣️.json`).

## Why m03/m20 stayed out (follow-up)

Gate: `repoVerified` required `state.readyMs!==null` and a `stages[binaryName]` record in the local state file. Crashes and the generation-stale reset (`readyBinaryStaleV1`) drop that record, and a worker that never completed (m20, `readyMs` null) never had it, so degraded readiness stayed off although the installed `repo` was fine. `ports.repoPresent()` already proves more: the binary exists, answers `--version` and is the current launcher for this checkout. `repoVerified` is now exactly that probe (ready `🟦️.ts`, `degradedNow`); the failure-applies digest check was not the cause (`case-capability` is in `resourceBackoffCodes`). A never-completed worker with a running installed repo therefore degrades at its first capability fault. Test: `🩹️degraded/🧪️tests/loop.test.ts` (fresh state, no marker, no stage record, case fault: degraded at attempt 1, native retried at most once per 30 min, never `source-transient`).
