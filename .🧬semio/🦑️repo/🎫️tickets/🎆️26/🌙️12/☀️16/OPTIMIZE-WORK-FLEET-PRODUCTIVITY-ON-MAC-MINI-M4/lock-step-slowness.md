# Why `repo dependencies lock --all` ran 1,801 s (Bun dependency part)

Read-only investigation. Paths are relative to
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/` (called `DEP/`).
The g1-server run record is not in this tree; the only local record with the same progress counter is
`.cache/f/runs/20261220T123129033Z-31110-9v79tc/output.log` (a `repo show projects` on the Mac, 430 `store-input-replay` lines, counter up to 6174).
The numbers below are therefore derived from code, not measured on g1. Treat the estimates as ranges.

## 1. Where it lives, and the 1,800 s bound

- Lock entry: `DEP/💾️storage/🟦️.ts:893` calls `boundConcurrentLockV1(() => runJavascriptDependencyStoreLockV1(...))` for mode `lock`.
- Lock body: `runJavascriptDependencyStoreLockV1`, `DEP/💾️storage/🟦️.ts:1334-1361` (one 1,000+ char-per-line function).
- Bound: `DEP/🚦️concurrent/🟦️.ts:185-211` (`concurrentLockBreachV1`, `boundConcurrentLockV1`).
  Values come from the schema constant `DEP/🚦️concurrent/🧬️schema/🔣️.json:68-73`:
  `lock.maximumMilliseconds 1800000`, `noProgressMilliseconds 600000`, `pollMilliseconds 5000`, `abortGraceMilliseconds 15000`.
  It is a schema constant (not a runtime policy setting); `🧪️tests/lock-bound.test.ts:18` pins fixture and schema together, and line 52 pins the text "ran for 1800 s".
- Why it fired: progress lines kept moving, so the 600 s no-progress bound never tripped. Only the wall-time bound did. Progress is not the same as convergence.

## 2. What the "store input replay" is, and why it is slow

`verifyJavascriptDependencyDescriptorGroupV1`, `DEP/💾️storage/🟦️.ts:685-689`, publishes `dependencies:store-input-replay:<n>`.
`n` is `work.completed` of a fresh work counter (`javascriptDependencyStoreWorkV1`, line 669-674). It counts "semantic entries or chunks"
(`workUnit` in `💾️storage/🧬️schema/📥️install.json:5617+`), not inputs: every directory, every file, every 64 KiB chunk and one final end-of-file check each add 1.
So a small file costs about 3. The counter has no total because the group is walked lazily, and it restarts at 0 on every call.

Per file the replay does, serially, on one thread: `parent.entry` (stat), `withFile` (open), `fstat`, read in 64 KiB chunks, SHA-256, a second read for EOF, `fstat`, then `parent.entry` again.
Each file is also `await advance()`d several times; `advance` yields to the event loop and throttles by `turnOverheadRatio 10` (`install.json:5617-5640`), i.e. the replay deliberately waits up to 10x the time of each publish turn.
The group is the staged copy of every selected scope's lock inputs (`package.json`, `bun.lock`, every `w/<i>/package.json` workspace member, every patch, `DEP/💾️storage/🟦️.ts:326`).
Total inputs F = sum over selected scopes of (2 + members + patches). The repo has 135 workspaces in `bun.lock`, so F is plausibly in the low thousands to tens of thousands. The exact F is not logged anywhere.

The real cost multiplier is how often the whole group is replayed. `fence()` (`DEP/💾️storage/🟦️.ts:1345`) does, each time:
store and custody recheck, `recheckJavascriptDependencyInputsV1` (line 205, which re-reads the full bytes of every Source input, line 206), a complete re-walk of the Source endpoints
`readJavascriptDependencyPreservationSourceV1` (about lines 420-462, two lstat passes), `records()` and, once staged, the full descriptor replay above.
`fence()` is called at lines 1347, 1351 (per present root), 1352, 1355 (per selected scope, before AND after each installer run), 1357 (per output) and 1359.
With N selected scopes that is about 3N+3 fences, each O(F): quadratic, roughly N x F file opens, hashes and stats.
At N=135 and F in the thousands this is about 400 replays x thousands of files, on a replicated/NFS-like tree where each open/stat is milliseconds. That is enough to fill 1,800 s.
Each fence also guards a single, serial installer process per scope (line 1355, `captureOwnedCommandResultV1(process.execPath, ...)`, one at a time), which adds N process starts that no replay speed-up removes.

Other answers: one process per input - no (one per scope, only for the installer). Large files - no (inputs are small manifests, `maximumBytes 8 MiB`). Serial where it could be parallel - yes, everything above is one serial loop.
I/O over NFS - not provable from code; the structure (many small opens and stats repeated N times, plus the 250 ms+ yield turns) is exactly what NFS makes expensive.

## 3. Does a second run reuse the settled work?

Partly.
- Reused: the ownership listing/index. `lockIncremental.readJavascriptDependencyOwnershipIndexV1` is seeded at line 1338 and written inside the ownership phase (line 1339); the "ownership listings it settled are kept" message refers to it. That saves the ownership walk, not the replay or installer phase.
- Not reused: the lock phase itself. A scope is skipped only if a convergence receipt exists (`javascriptDependencyLockConvergedV1`, `DEP/🧾️incremental/💾️storage/🟦️.ts:195`, checked in the `selected` filter at line 1340). Receipts are sealed (`...:200`) only at line 1358, after ALL installers and ALL source publications finished (`allOutputsBeforeFirstPublication: true`, `install.json:5848`).
  A run aborted at the bound seals nothing. Unready generation roots from the first run are retained (line 1351) and the next run re-stages, re-fences and re-installs every scope. Expect the second run to take about as long again, and to hit the same 1,800 s bound.

## 4. Fix options (clean, not just a bigger timeout)

1. Make the fence incremental (largest effect). Immutable staged inputs are verified by identity (dev, ino, mode, nlink, size, mtime, ctime) and only need a byte re-hash once, right after staging (`captureJavascriptDependencyDescriptorInputsV1`, line 1092 already hashes and then calls verify again). In `fence` (line 1345) replace the full `verifyJavascriptDependencyDescriptorGroupV1` with a stat-only identity pass (skip the open/read/hash loop at line 688), and keep the byte-level replay for the final fence (1359) only. Same for the byte re-read in `recheckJavascriptDependencyInputsV1` (line 206): compare the cached stamp first, hash only if the stamp changed. Cost goes from about 3N x F hashes to about 2 x F hashes plus 3N x F stats. Expected: 5-20x faster for this phase, probably below 5 min.
2. Fence only what the step touched. Per-scope fences at 1355 need the group of that scope (and the Source ancestors), not all selected scopes. Per-scope verify turns O(N x F) into O(F). Expected: another factor of about N/2 on the replay part.
3. Settle per scope, not per run. Seal the convergence receipt (line 1358) and publish each scope's lock right after its own installer succeeds, so an aborted run keeps finished scopes and a rerun walks only the rest. This conflicts with `allOutputsBeforeFirstPublication` (`install.json:5848`), which is a schema decision, so the schema and its tests (`🧪️tests`) change together; it is the right long-term shape for a 1,800 s-bounded, resumable command. Effect: a rerun after a timeout becomes cheap and monotone.
4. Run installers with bounded parallelism (for example 4-8 scopes at once; they are independent processes in distinct generation directories, line 1355). Needs per-scope fence state and a shared byte budget (`maximumAggregateBytes`). Effect: about min(N, workers) on the installer part.
5. Make the progress honest: publish a total (F is known after `readNativeProtectedArtifactInputGroupV1`) and a fence index "fence k of 3N+3". Today the counter resets per replay and no total exists, which is why it "rises with no end". Also add a convergence signal to the bound: the no-progress check should look at distinct work completed (settled scopes), not at repeated replay lines, so a looping run fails at 600 s with a message instead of at 1,800 s. File: `DEP/🚦️concurrent/🟦️.ts:185-211`.
6. Only as a stopgap: raise `lock.maximumMilliseconds` in `DEP/🚦️concurrent/🧬️schema/🔣️.json:69` (and `🧪️tests/lock-bound.json`). It does not change the quadratic growth.

Suggested order: 1 and 2 together (small, local to `fence`), then 5, then 3, then 4.

## 5. Open checks I could not do read-only

- Measure F and N on g1: count `files` per selected scope in `projection.plans` (line 1340) and log it once.
- Measure per-fence time on g1 (a `performance.now()` pair around `fence()` and around `verifyJavascriptDependencyDescriptorGroupV1`) to confirm the replay, not the installer processes, dominates.
- The current second run on g1 will show the same pattern; its `output.log` under `.cache/f/runs/` on that machine will confirm it (watch for the counter resetting to a small number: that is a new fence).
