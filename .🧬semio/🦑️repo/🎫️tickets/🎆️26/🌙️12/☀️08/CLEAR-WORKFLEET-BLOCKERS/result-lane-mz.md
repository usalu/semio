# result-lane-mz: g1-m17 and g1-m05, and the readiness tail defect

## The real error text (found without physical access)
`ready-log-repo-mcp-failed.txt` in the origin folder keeps the whole failed run (the supervisor mirrors it); only `ready.json` truncates to 20 lines. Line 16 of it, 2026-12-08T18:04Z:

    Internal error: Native Cargo owner preparation failed status=1: error: Cargo workspace member has a missing or duplicate name: ...🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/Cargo.toml
        at membersPlan (🗂️workspaces/🦀️cargo/🟦️.ts:200:64)

No run log is replicated and `collect` cannot fetch one: `collect-result-*` of m17 only holds the refusal `implementation is not a class this worker collects` (closed set: unit-cache, content-store, ticket-output, overlays, leaked-images). The mirror file was enough.

### g1-m17 root cause (unchanged since lane worker-v, now confirmed at 19:04 local)
- The line number and message belong to the OLD `membersPlan` (the current code splits it into `cargo.member-name-missing` and `cargo.member-name-duplicate`), so m17 still runs the old code.
- The package name `semio-framework-repo-cargo-request` exists twice in m17's tree: the new `🏗️build/...` path and the stale old `🏃️process/🦀️cargo/🚪️launcher/📥️request/...` tree. m17's `view.txt` has no line for the old `🚪️launcher` tree, so it is on disk unmodified, while HEAD here has it deleted.
- m17 has no `protocol.json` and no `newer-code.json`: its replica daemon is the old one. It cannot read `kind` events, cannot apply the deletes, and the new-code self-check refuses to boot it (`refused.json`: "Closed fleet event required"). No remote class can reach it.
- Software cannot remove that directory remotely. A cargo workspace tolerant of an undeleted stale duplicate would hide a real defect, so I did not add one.

**One-time physical action for m17** (the only one): follow result-worker-v.md Part 3/4, "common recovery". Stop the replica service, refresh `🤝️shared-worktree` plus its journal schema from a good tree or the server's bootstrap archive, run `bootstrap-settle`, `join --adopt --dry-run` then `--adopt`, start the service. Quicker equivalent if that is too heavy: delete `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher` on m17 by hand and restart the replica service on the new code. The next stage run then passes; the next failure of any kind names its cause in `fault`.

### g1-m05 (Windows, native, attempt 31, running)
- Not failing now. Its last failed run (15:13) died on `SyntaxError: Export named 'isSqliteBusyV1' not found in .../🗃️sqlite/🟦️.ts` at `repo.exe dependencies ensure`: the same mixed/stale-tree class as m17. The export exists on the live tree (`📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts` re-exports it), and attempts 24..31 were each 43..151 s, so it moved on.
- The current run (adopted, `reason.code=adopted`) sits in `dependencies ensure`, in the Bun store-ownership walk: 537,728 steps in 8,923 s (about 60 steps per second; one Windows C:\semio tree with 380 foreign processes, 33 GB of 64 GB RAM free, disk 147 GB free). The walk is progressing (the log says `recentPerSecond 61`), only slow, plus one "ownership changed during verification" retry over the delta. No error, no software fix without a profile of the Windows FS cost; Defender exclusions for `C:\semio` and the store would be a physical, one-time action on m05. Left as observation: `ownership-walk-progress` is already reported, so a stall would show.

## Defect that hid the error: fixed
`ready.json.tail` is the last 20 lines of the failure window (`failureLinesV1` without `errors`), so the stack frames after `Internal error:` pushed it out; only the mirror variant (`errors=true`) kept the first error rows.

Change (schema-first):
- `🚦️ready/🧬️schema/🔣️.json`: new policy `faultPatterns` (ranked: `Internal error`, `[DATA] Fault detail`, `Error:`, installer failure, errno names, failed/refused/panicked) and a typed optional `fault` (string or null) in the ready status.
- `🚦️ready/🟦️.ts`: new `faultOfV1(log)` and pure `readyFaultLineV1(lines)` (first line of the highest-ranked pattern, whole, up to `refusalLineCharacters`); the stage ending (`ending()` and the vanished-process path) returns `fault`; it flows into `ReadyFailureV1.fault`, into `ready.json` via `base`, and `update()` clears `fault` whenever a new `tail` is written without one (a running or ready record never shows an old fault).
- Test (language-agnostic): `🚦️ready/🧪️tests/🎯️fault/🔣️.json` (cases, incl. the m17 shape), `🟦️.ts` (Bun; also validates the status schema), `🐍️.py` (independent Python ranking with the schema's own patterns).

## Verification
- `repo test-file` on `🎯️fault/🟦️.ts`: 4 pass, 0 fail. Python oracle: OK.
- `🧷️failure-log/🟦️.ts` (which exercises the changed stage runner): 2 pass, 8 fail, all with "no repo binary below .../failure-home-*" or `exit null` (fake-home `repo` not found by the runner, an environment fault of the sandboxed run, none mention `fault`). Not re-run against the base tree; treat as unconfirmed.
- Not verified: effect on the live workers (they run the sealed old code until they adopt the new digest).

## SynchronizeScript location: not moved, on purpose
`🛠️preparation/🧪️tests/🔬️script-commands/🟦️.ts` is not part of m17's problem (the failure is a duplicate crate on the worker's disk). The `🧪️tests/🔬️script-commands/🟦️.ts` home for script command classes is a repo-wide convention: about 25 `📜️script.ts` files import theirs that way, and normalization fixtures and a literal-deadlines table name the paths. Moving one class would break that taxonomy, so it needs a separate repo-wide taxonomy decision (new `🔬️script-commands` non-test folder everywhere), not a lane-local change. Recorded as taxonomy debt.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`
- `.../🚦️ready/🧬️schema/🔣️.json`
- `.../🚦️ready/🧪️tests/🎯️fault/{🟦️.ts,🔣️.json,🐍️.py}` (new)
- scratch input: `🗑️generated/lane-mz/edit.py`

---

# Follow-up 1: the `🧷️failure-log` test (8 of 10 failing), now 10 of 10

- **Not caused by my change.** My edits only add `fault` plumbing (`faultOfV1`, `readyFaultLineV1`, a `fault` field); they do not touch binary resolution or env passing (`git diff -U0` shows no hit on `readyRepoBinaryV1`, `currentLauncherBinaryV1` or `probeLauncherBinaryV1` from me).
- **Real cause:** a peer's in-flight change to the same runner (uncommitted; `HEAD` has no `currentLauncherBinaryV1`). `readyRepoBinaryV1` now accepts a `repo` only when `repo --version` prints `repo launcher >= minimumLauncher` (1.1.0, from `🚀️launcher/🔖️current/🔣️.json`). The test's `fakeHome` plants a shell script that never answers `--version`, so the runner says "no repo binary below ...". The test was last changed 12-04, before that rule.
- **Fix (test only):** `fakeHome` now makes the planted script answer `--version` with `repo launcher <minimumLauncher>`, read from the launcher policy JSON (no duplicated constant). Verified: `repo test-file` on `🧷️failure-log/🟦️.ts`: 10 pass, 0 fail.
- No claim by another agent covered the test file; the runner file is mixed with the peer's in-flight edits (not in the claim list).

# Follow-up 2: why m05 has no repo binary ("no repo binary on this worker")

(a) Where it is raised and how a worker finds its binary
- Raised in `🧺️fleet-collect/🚀️implementation/🟦️.ts` (`collectImplementationV1`) when `ports.repo()` is `undefined`; the port is `readyRepoBinaryV1(home, environment)` (`🔌️real/🟦️.ts`).
- Windows lookup (policy `repoDirectories.windows`, `repoNames.windows = repo.exe`): `~/AppData/Local/semio/launcher/bin/repo.exe`, then `~/.local/bin/repo.exe`, then `%LOCALAPPDATA%\semio\launcher\bin\repo.exe`. A file must exist AND its `--version` must name a launcher >= 1.1.0 (the current-launcher rule above). There is no `g/<hash>` generation dir in this lookup. The `.exe` suffix and the paths are right; there is no win32 lookup bug.

(b) Why m05 has none
- On Windows the public/installed `repo.exe` is only written by the end of the native bootstrap: `🔵️.ps1` builds a cold seed into a Temp directory, runs `repo.exe dependencies ensure` and `run repo-mcp:install` from that seed, and only `repo-mcp:install` publishes the installed command. Every m05 attempt shows `Running: ...\Temp\semio-<id>\repo.exe dependencies ensure`.
- m05's `dependencies ensure` has not finished since the worker was set up: first the stale-tree fault (`isSqliteBusyV1` missing, 12-08 15:13), now the hours-long ownership walk (60 steps/s, 537k steps, 8,923 s and counting). So the install step is never reached, the worker has no (current) installed `repo`, and collect/`fleet run` cannot use it. A chicken-and-egg: the readiness stage that would install the binary is the one waiting on a tool the binary would serve. m05's disk is not readable from here, so I cannot rule out an older installed launcher that fails the version rule (same outcome).
- Not removed by gc and not looked up in the wrong place on win32.

Fix (zero-touch, in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1`):
- New `Publish-ColdLauncherSeed`: on the cold path, right after the seed is built, the seed `repo.exe` is copied to `%LOCALAPPDATA%\semio\launcher\bin\repo.exe` through a temporary name and `Move-Item -Force`, non-fatal on failure (it warns). From the next readiness round on `readyRepoBinaryV1` finds a current launcher, so `fleet collect --what=implementation`, `fleet run` and the sealed promotion reach m05 without waiting for the dependency stage.
- Same seed that `bootstrap launcher` already installs into that directory, so no new install shape.
- **Not verified:** no PowerShell on this machine (no parse check, no run); the change is 16 lines next to peers' in-flight edits to the same file in other regions. m05 picks it up only after its replica applies it and its next native attempt runs; it is a one-time wait, no physical action. If the 60 steps/s ownership walk still prevents `dependencies ensure` from ever ending, the install stays blocked, but the fleet can then at least promote code to m05 and see its logs.
- Remaining m05 item (not a code change here): the ownership-walk speed on that NTFS tree (Defender exclusions for `C:\semio` and the dependency store would be a physical one-time step); owner lane is deps-m/disk-o.

## Files changed in the follow-ups
- `🛰️sidecar/🚦️ready/🧪️tests/🧷️failure-log/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1`

---

# Follow-up 3: the store-ownership walk on m05 (537k steps, about 60 per second)

## .ps1 re-read (the change I could not parse-check)
Re-read `Publish-ColdLauncherSeed` and its call: braces, quotes and `$()` balance; `$script:LauncherBin` is set at line 827, before the call at the cold path; `$ErrorActionPreference = "Stop"` makes a failing `Copy-Item`/`Move-Item` throw into the `catch` as intended. One real defect found and fixed: if `Ensure-Directory` threw, `$staged` was unset and `Remove-Item -LiteralPath $null` in the `catch` would itself have thrown under `Stop`, taking the bootstrap down. Now `$staged = $null` before the `try` and `if ($staged) { Remove-Item ... }`. Still no PowerShell here to execute it.

## What the walk is (from the code, not the store)
- It is not a walk of the content store or `node_modules`. It is the Bun workspace membership walk (`🗂️workspaces/🟦️bun/🟨️.cjs`: `walkPlan`/`candidatesPlan`, driven through `runJavascriptDependencyStoreProducerV1` in `📦️dependencies/💾️storage/🟦️.ts`): per source directory one `state` (lstat) and one `list` (readdir), plus `readText` of each `package.json`, `frontier` replays and fences. It already skips dot names, output directories and testing collections, and it already has an incremental, stamp-keyed listing cache (`listingCache`, `seedOwnershipIndexV1`) that persists as a digest-keyed index receipt. So (a) "walks everything each time instead of using a receipt" is already handled; the stamps stay trusted only while a directory's dev/ino/mode/mtime/ctime match and the directory is "settled".
- Reading m05's log, the per-entry cost is not the bottleneck. Frontier replay ran at about 30,000 steps per second (frontier 233,920 at 5418 s, 323,392 at 5421 s). The stall is in a handful of steps: `readText:537664` at 5442 s and the very next report `readText:537728` at 8923 s, that is 64 steps in 3,481 s. Steps are reported every 64 operations, and the only awaited work at that point is `advance`: `control.publish`, the checkpoint, and `control.yieldContinuation`. So the time goes into a save or a yield, not into stat/readdir/ACL calls.

## Root cause candidate that I fixed: the checkpoint writes the whole index at a fixed pace
Every 120 s (once 20,000 steps were new) the walk saved the entire listing cache (`exportBunWorkspaceOwnershipIndexV1` -> encode -> hash -> write -> retire the old index) while the walk waits. That cost grows with the walk (quadratic overall) and on a slow Windows disk it can take over the walk. Fix, schema-first in `🕓️walk/🧬️schema/🔣️.json` + `🟦️.ts`:
- `checkpointGrowthRatio` 0.25: a save also needs 25 percent of all steps so far to be new, so saves form a geometric series (about 7 saves for a 9 million step walk instead of 30 per hour).
- `checkpointCostFactor` 10: never sooner than ten times the last save took; the caller (`💾️storage/🟦️.ts`) now measures each save and records it with the new `ownershipWalkCheckpointedV1`. The walk spends at most about one eleventh of its time saving.
- The progress report now carries `checkpointSeconds` (total time spent saving), so the next stall names itself in the `[DATA] Store ownership walk` line.
- Progress and cancellation are unchanged: `checkpoint()` (signal check) still runs before the save and at every progress unit, and `yieldContinuation` stays inside the save.
- Semantics unchanged: only when and how often the cache is persisted changes; the walk, its stamps and fences stay as they were.

## Tests
- `🕓️walk/🧪️tests/🟦️.ts`: 7 pass, 0 fail (`repo test-file`), including the Python oracle replaying the shared fixture (`🔣️.json`, now with growth-ratio and cost-factor steps and a `costMs` field), an hour-long walk (7 saves, not 30), and a large synthetic walk of 600,000 steps at 60 per second whose saves cost as much as the listings written so far: saving stays under 20 percent of wall time (simulated 14.7 percent, 7 saves) and `checkpointTotalMs` equals the measured saving.
- No separate Rust corpus consumes this policy (grep found none).

## What is not proven or not done
- I cannot read m05's disk or profile it, so I did not prove the 3,481 s stall was the save. The other awaited candidate is `control.yieldContinuation()` waiting behind other exclusive holders on that box (380 foreign processes, `fem-wasm-pipeline`, two 2.5 GB bun processes). The new `checkpointSeconds` will separate the two on the next m05 run; if it stays near zero, the yield is the culprit and the next change belongs in the lease/yield policy (owner lane: disk-o/key-u).
- No walk-step speedup (stat/list batching) was made: the evidence says steps themselves are fast; I did not invent a micro-optimisation without a profile. macOS/Linux behave the same (the change is platform-neutral and only reduces save frequency).

## Files changed
- `📦️dependencies/🕓️walk/🟦️.ts`, `🕓️walk/🧬️schema/🔣️.json`, `🕓️walk/🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}`
- `📦️dependencies/💾️storage/🟦️.ts` (import and one save measurement)
- `🥾️bootstrap/🔵️.ps1` (the `$staged` guard)
