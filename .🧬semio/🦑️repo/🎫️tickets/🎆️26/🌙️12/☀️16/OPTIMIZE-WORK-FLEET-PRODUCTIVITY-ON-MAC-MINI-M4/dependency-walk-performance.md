# Dependency sync: ownership walk speed and Source fence fragility

## What the walk really reads

- The "Ownership walk" is not a walk over installed packages. It is the Source ownership walk of the workspace (`🗂️workspaces/🟦️bun/🟨️.cjs`): 112 908 authored directories, 327 `package.json` manifests, 6 installation scopes. No installed package manifest is read, so a per-package-hash cache would cache nothing here.
- 36 000 of those directories are authored `🗿️artifacts` trees that carry real members, so they cannot be skipped.
- The "1 023 168 steps" are one initial walk (state + list per directory, about 340 000 steps) plus about six full-fence replays (one `frontier` step per directory, 113 000 each). Fences run `custody.recheck()` which replays the whole frontier (profile: all time is lstat/readdir; JS work is under 10 %).
- Listings are already persisted keyed by directory stamp (`writeJavascriptDependencyOwnershipIndexV1`, seeded with `seedBunWorkspaceOwnershipIndexV1`) and trusted only under the exact live stamp: that is the stamp-keyed skip of unchanged subtrees the task asked for.
- The slow-down from 10 000 to 544 steps per second only appears while installers run: every 64 steps the producer callback did custody check, progress publication and a yield to a busy event loop, and every replay lstat was a blocking sequential call on a saturated disk.

## Changes

| Where | Change |
|---|---|
| `🗂️workspaces/🟦️bun/🟨️.cjs` | `replayCurrentMembershipV1` observes the frontier in batches of `statBatch` (512) with `statConcurrency` (32) async lstat calls in flight (`lstatMany`), then judges every row sequentially exactly as before. `warmSeededListings` warms the metadata cache for all seeded listings in parallel before the walk. |
| `🗂️workspaces/🟦️bun/🧬️schema/🔣️.json` | `PhysicalLimits.statBatch`, `statConcurrency`. |
| `⚡️caching/🚀️bootstrap/📦️dependencies/🕓️walk` | New pure rule `ownershipWalkAdvanceDueV1` and policy `advanceMilliseconds` (200): the producer callback pays custody check, publication and yield once per 200 ms instead of once per 64 steps. Vectors in `🧪️tests/🔣️.json` (`advances`), independent Python oracle `🐍️.py advance`. |
| `💾️storage/🟦️.ts` | The producer `advance` callback uses the rule. |
| `🗂️workspaces/🟦️bun/🧪️tests/⏩️frontier/🟦️.ts` | Extracted-function bindings gained `lstatMany` and `statBatch`. |

## Measurements (this machine, load average 30 to 35 on 10 cores, same tree, `dependency-walk-bench.ts`)

| Scenario | Before | After |
|---|---|---|
| Cold initial walk | 29.7 s | 22.7 s |
| Fence replay (recheck), cold | 15.9 s, 2.5 s | 1.07 s, 0.71 s |
| Fence replay, seeded and warm | 3.9 s, 1.6 s | 0.61 s, 0.52 s |
| Initial walk + 2 rechecks + final validate, cold | 55.2 s | 25.0 s |
| Same, seeded and warm | 19.8 s | 14.4 s |

A replay is 4 to 15 times faster; under the contention that made the real sync crawl (blocking lstat latency) the batching matters most. The end-to-end "incremental sync with no changes under 30 s" could not be measured: a second `repo dependencies sync` was forbidden while one ran. The walk part of it is now about 14 s warm and the gate `verifyJavascriptDependencySyncCurrentV1` skips it when nothing changed.

## Fence fragility

- Cause: the endpoint row of an ordinary `node_modules` directory carried the full stamp (size, link count, mtime, ctime). Any agent or installer adding an entry to the root `node_modules` moved `mtimeNs` and failed the sync with a plain `Error`, reported as "Internal error".
- Fix 1: `sameJavascriptDependencyEndpointStampV1` / `sameJavascriptDependencyEndpointRowV1`: an ordinary directory endpoint is its identity (device, inode, mode); links and files keep the exact stamp, and a replaced or retargeted entry still refuses. Used by the unchanged fence, both mismatch diagnostics, the movement judge, the re-observation in `readJavascriptDependencyPreservationSourceV1` and the preservation expectation.
- Fix 2: `refuseJavascriptDependencySourceFenceV1` turns any remaining Source fence refusal (however deep it is wrapped) into the typed `stale` refusal `process.dependencies.source-fence-changed` with section, path and fields, English and German, stating that a rerun resumes from the installed generations. Applied at the producer call site, so the extracted producer text and its tests are unchanged.
- Vectors: `endpointStamp` in `💾️storage/🧪️tests/🚧️fence/🔣️.json` with a Python oracle.

## Tests

- Walk suite 8/8, fence suite new tests and mismatch tests 6/6, bun workspaces main suite 99/100 and frontier 2/2, churn, closure, scope-capacity, incremental (20), concurrent (21), adopt (8), diagnostics all pass.
- Failing, unrelated to this change: `process/📖️texts` ("wait.stage-stalled" key used but not in the catalog, a peer's edit), bun workspaces "current authored installation scope" text (peer refactor), three fence tests that need the `repo test-file` invocation environment, and producer suites that fail only at scratch cleanup with `ENOTEMPTY` under `.cache/scratch` while the sync runs.
- `mcp__repo__test_file` could not load while the dependency tree and a peer's `repositoryCacheControlDirectoryV1` export were in flux; tests ran with the cached bun directly.
