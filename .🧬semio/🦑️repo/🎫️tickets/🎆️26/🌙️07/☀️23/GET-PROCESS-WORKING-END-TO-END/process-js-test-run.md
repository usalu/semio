# process-js:test run, cargo profile refusal, typecheck path regression

Base `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## 1. Cargo profile environment refusal (fixed)

- Cause: `$T/acceptance.sh` exported `CARGO_PROFILE_DEV_DEBUG`, `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO` (and `CARGO_BUILD_RUSTC`, `CARGO_TARGET_DIR`, ...) at script level, meant for its plain `cargo test` steps. `repo run @semio-tech/process-js:test` inherits the shell, so the nx dependencies `framework-rs:generate`, `framework-actor-rs:typegen`, `ui-contract-rs:generate` (all `framework:cargo`, `📦️packages/🦀️rust/📜️script.ts` `captureCargo`) passed `process.env` into the repo-owned compiler store; `withRepositoryCargoConfigurationV1` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts`) refuses any defined `CARGO_PROFILE_*` because the profile belongs to the issued consumption. The refusal is by design; the caller was wrong, and the message did not name the variable.
- Fix: `acceptance.sh` scopes all Cargo variables to `cargo_step` (no export). The refusal moved into `requireNoCargoProfileEnvironmentV1`, and the message now names the variables: `Cargo profile environment belongs to issued consumption: unset CARGO_PROFILE_DEV_DEBUG, ...`.
- Test: `...⚙️configuration/🧪️tests/🚫️profile-environment/🟦️.ts` (bun test, passes): sorted names in the message, undefined values and other `CARGO_*` pass.

## 2. `repo typecheck -- <absolute checkout paths>` "Path is outside the checkout" (fixed)

- Cause: typecheck now runs against a frozen source snapshot (`📸️snapshot`), so `root` is the snapshot root; `resolveTypecheckPathsV1` (`B/🔬️typecheck/🟦️.ts`) refused every absolute path of the live checkout as outside.
- Fix: `mapLiveTypecheckPathV1` maps an absolute path inside the live checkout (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, raw and realpath) to the same file of the snapshot; `resolveTypecheckPathsV1` takes it as `liveRoot`, `⌨️command/🟦️.ts` passes it from the environment. Truly outside paths are still refused.
- Test: `B/🔬️typecheck/🧪️tests/🟦️.ts` "path resolution" extended (live file and folder map, no live root refuses, a temp dir outside both refuses); bun test passes.
- Rerun of the acceptance typecheck command (5 files): `typecheck: passed, 5 files (0 importers)`, exit 0 (`🗑️generated/tc-fix-r1.txt`).

## 3. Graph slice read "restarting" (diagnosis)

What the 3.5 MB log (`acc-t3-ts-process-js.txt`) shows is not 35 restarts of one read:

- The service prints the progress lines of every slice read in flight (other agents' `repo` calls included) into every waiting client, each with its own clock. The "(2 s)" resets are other reads.
- Restarts that are real: (a) `host-slice-owners-cut`: the slice worker grew to 4.0 to 4.7 GB against the 3510 MB a plan may take, so it was cut and restarted; the inventory scan holds 100k to 200k source observations and 250k to 500k memo rows, which the cut (fewer projects at once, smaller waves) does not reduce, so the restart repeats the inventory from attempt 1. (b) `host capacity granted 0 MB` / warden guard: starts wait for memory while other workers hold it. (c) `a new pass over the owners starts (round N): 63 path(s) changed under the read` and the `handover` at heap above 2048 MB.
- Inventory "attempt 2" right after "reading the owners (round 1)" is the designed verification pass, not a restart.
- This run (after the pinning landed, restarted service): one read, no cut and no capacity starvation, about 45 minutes (inventory 7 min, owners round 1 about 17 min, round 2 about 17 min, one pass boundary with 63 moved paths and 12 forgotten owners although the run reads a frozen snapshot). Open item: which 63 paths move inside a snapshot-bound read is not logged; the `[graph-reuse]` line (`B/🕸️graph/📥️load/♻️pass-reuse/🟦️.ts`) carries only the count. Not changed here.

## 4. process-js:test run

- Run 1 (`🗑️generated/pjt-r1.txt`, about 2 h 10 min: graph read 45 min, then 76 min in the scheduler queue behind other workers): `exit=1`, not a process-js failure. After the queue the build refused with `Internal error: The lock file of dependency scope 🎓️teaching is out of date ... 🏐️volleyball/... is a member the lock does not list` (another worker's new volleyball packages). `🎓️teaching/bun.lock` lists them now (someone regenerated it); I did not touch it.
- Run 2 started afterwards (`🗑️generated/pjt-r2.txt`, ends with `exit=<n>`); its result is not known at the time of writing.
