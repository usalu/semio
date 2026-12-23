# Staged: unit-cache failure reason and test fsmonitor daemons (2026-12-22)

Nothing is landed. The live checkout is unchanged apart from this file.

## 1. Fleet collect `unit-cache` (blocker g1-server-1324)

Stage: `/Users/ueli/.local/share/semio/disk-stage/unit-cache`

### Why the reason was invisible (two cuts, both fixed)

- `🧹️gc/🦀️native/🟦️.ts`: both collectors kept the last 6 lines, where standard error (progress rows, heartbeats) comes after standard output, and then cut to the FIRST 800 characters. New `nativeFailureTailV1` drops progress rows (failed rows stay), heartbeats and stack frames and keeps the END (400 characters).
- `🏗️build/🧺️fleet-collect/🟦️.ts`: the worker cut the message to its first 200 characters. It now keeps the head (collector name) and the end, at most 500 characters.

The failing path of the recorded collections was a dry run, so it was `estimateUnitStorageV1` -> `collectNativeCargoV1`, not `reclaimUnitStorageNativeV1`.

### Why it fails on m02, m07, m13, m14: NOT established

- Records: the four `collect-result-*` with a failed `unit-cache` class (a46ab72e6001, a3bc328d6e80, e2b11d4be25f, 1605bb8bcaa0, all dry runs, 2026-12-22 about 21:21 UTC) hold only progress (`native-journal:recheck`).
- `fleet run cache gc --area=cargo-unit-hashes` (read-only) was refused: m14 "not serving until promoted", m13 "stage-held".
- `fleet mesh call g1-m14 log` and `read` hold nothing about it (`.cache/f/...` is protected).
- Hypothesis, unproven, no fix staged: the unit-cache collector starts the bare `repo` of the PATH (`SEMIO_REPO_BINARY||"repo"`), while the cache-image collector, which exits 0 on the same workers, picks `readyRepoBinaryV1` (a current launcher). A stale `repo` that tries to reinstall itself would fit; `ready-log-native-failed.txt` of m14 (2026-12-22 10:12) shows such a failed self-install (compile error in `semio-framework-repo-cache-custody`).
- Next step: land this stage, let the workers adopt it, then run `repo fleet collect g1-m02 --what=unit-cache --dry-run`; the answer then names the reason.
- Space on m02: its latest `repository-partitions` answer freed 0 B (all four partitions `partition-held`, rust 3.1 GB).

### Tests

| Test file | Red | Green |
|---|---|---|
| `🦀️native/🧪️tests/🟦️.ts` (new cases `failure-tail.json`, Ajv as oracle for progress rows) | 8 pass, 4 fail (mirror with live source) | 12 pass, 0 fail |
| `🧺️fleet-collect/🧪️tests/🟦️.ts` | 35 pass, 1 fail | 36 pass, 0 fail |
| `🧺️fleet-collect/🧪️tests/class-set.test.ts` (unchanged) | not run | 5 pass, 0 fail |

`repo stage typecheck` of this stage: FAILED with 13 errors in 42 files, none in a staged file. They are in importers: `🧵️lane/🏊️pool/🆘️host-free/🟦️.ts`, `🧹️gc/🔮️growth/♻️derived/🟦️.ts`, `🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons/🟦️.ts`, `🧺️fleet-collect/🧪️tests/🔁️pressure-repeat/🟦️.ts`. Whether the live tree has the same errors was not checked.

## 2. Test repositories leave `git fsmonitor--daemon` (blocker g1-server-1325)

Stage: `/Users/ueli/.local/share/semio/disk-stage/fsmonitor-tests`

- Cause: `normaliseGitConfigV1` writes `core.fsmonitor=true` into temporary repositories; a later plain `git` command of a test (the replica's own git pins it off) starts a daemon that outlives the repository.
- Fix: the test preload `🧪️testing/🟨️bun/🧹️scratch/📜️script.ts` appends `core.fsmonitor=false` in command scope (`GIT_CONFIG_COUNT`). Product behaviour is unchanged; `git config --local` still reads the file value, so the heal tests stay valid; `-c core.fsmonitor=true` still starts a daemon on purpose.
- Limit: a test child that gets an environment built from nothing does not inherit it.

| Run | Result |
|---|---|
| `🧹️scratch/🧪️tests/🟦️.ts`, red | 14 pass, 1 fail |
| same, green | 15 pass, 0 fail |
| `🌿️git/🧪️tests/🟦️.ts` with the preload | 85 pass, 0 fail |
| `🌿️git/🧯️daemons/🧪️tests/🟦️.ts` with the preload | 19 pass, 0 fail |
| `repo stage typecheck` | passed |

Not run: the replica and chaos suites, so the absence of daemons after them is not measured. After my runs the only daemon alive serves the live checkout.

## content-store: why `repo fleet collect` answered 0 bytes (2026-12-23)

Stage: `/Users/ueli/.local/share/semio/disk-stage/content-store` (8 paths, nothing landed, no live file changed).

### Staged change

- `content-store` answers `kept` rows: first `store-idle` or `store-collected` (count 1, bytes of all store objects), then objects and bytes per class `pinned`, `held`, `leased`, `linked`, `expired`, `young`, `unreferenced`. The one `keptItems` row is the store root. en and de `reason.*` texts added.
- A locked store fails the class with `casLock` (pid, beat) as on the cache host, no longer a silent 0. The busy message is now `CAS collector is busy / CAS-Sammler ist belegt`.
- The collector returns `classes`; the disk recovery exports `casRecoveryCollectionV1`, used by its `cas-lru` writer and by fleet collect.
- The cache host's `content-store` class answers the same rows; one assertion in the existing test changed to `toMatchObject`.
- The result record schema is unchanged.

Test: `🧺️fleet-collect/🧪️tests/🗄️content-store` (JSON vector, SQLite as the oracle). Red 0/3 on the live sources, green 3/3 staged. `held` and `expired` have texts but no object in the vector.

Mirror (`/private/tmp/claude-501/s/257732205772/scratchpad/cs`, system bun without the runtime-pin preload, whose handoff refuses a mirror): fleet-collect tests 36/36, disk-recovery 34/34, CAS 76/78 (the 2 hosted-remote-cache failures also fail with the live sources). No typecheck was run.

Merge: `overlays` and `unit-cache` stage some of the same files (fleet-collect real, main, schema, tests; disk-recovery real). `diff3 -m` against live is conflict-free for every shared file, and both fleet-collect test files passed on the merged mirror. This stage is based on live, so after either of those lands it needs a rebase (`--rebase` or a fresh three-way merge), not a plain copy.

### Why it can free nothing on a disk over 90% used (read-only, not fixed)

The code shows a real gap:

1. `needBytes` passed by fleet collect is dropped by the `cas-lru` writer. `collectCasV1` derives its own need from the cap and the partition.
2. The partition need is 0 above "90% used": `casPartitionPolicyForV1` replaces the declared 0.9 with a derived share, `1 - 12 GiB / size`, which is 94.7% on 245 GB. g1-m20 with 15 GB (14 GiB) free is below it.
3. The writer calls `casPartitionPolicyForV1(CAS_POLICY_V1, partition)` without the store size (the cache host passes it). `casEffectiveCapBytesV1` then returns only the proportional cap and never applies `store + free - reserve`. Computed with the pure functions for 245 GB total, 15 GB free, 10 GiB store: builder cap 20 GiB without the size, 1 GiB with it; worker 6.75 GiB against 1 GiB.
4. A machine with no `SEMIO_CAS_ROLE` and no live role record counts as `builder` (20 GiB cap, collects only above 18 GiB). `role:"recovery"` is only the label in the lock and eviction log, not the sizing role.

So a store of up to 18 GiB on a builder-sized machine frees nothing in this state. Proposed fix: pass the store size (usage hint, else `casUsageV1`) in `casRecoveryCollectionV1`. It deletes more, so it was left for a decision.

Also seen:

- The writer's root is the registry's `{home}/.cache/semio/cas` and ignores `SEMIO_CAS_ROOT` and the Windows default `%LOCALAPPDATA%\semio\cas` of `casRootV1`, so it can collect a store that nobody uses.
- The writer takes the lock with `waitMs` 0, so any running collection gives `locked`.

The cause on g1-m20, m07 and m16 is not yet known: their stores were not inspected. After landing, one dry run shows it.
