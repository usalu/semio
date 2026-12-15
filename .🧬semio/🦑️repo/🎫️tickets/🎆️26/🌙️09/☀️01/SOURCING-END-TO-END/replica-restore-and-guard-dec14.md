# Replica restore and receive-only guard, Dec 14

## Restored
96 files restored from `.cache/f/lost/`, list in `restored-displaced-files-dec14.md` (also lists the 179 skipped with reasons). Script `restore-displaced.py` (dry-run default, `--apply`), log `🗑️generated/restore-displaced.log`.
`repo replica restore` covers deleted files only and `replica conflicts --show` is one conflict at a time, so neither fits; the script was used.
Rule per path (newest lost dir of today wins): restore only if (a) the lost copy mtime is after the head's hlc time, (b) the live file mtime is not after the displacement (lost dir birth + 120 s), (c) sha256 differs. sha256 of live before/after and of the lost copy is in the log; copy via temp file plus rename, lost mtime kept, lost/ left in place.

## Skipped
- 160: lost copy not newer than the head (genuinely stale copies; the daemon was right to replace them).
- 19: live file edited after the displacement (kept): `cut/🚪️entry`, `emitter`, `cut/🔗️dependencies`, registry, registry/provision, stamp, incremental, `cache-gc lanes`, ledger/policy, reactor/app, typed-operations, `command/📦️dependencies`, `dependency-bootstrap` and related tests/schemas.

## Daemon
The boot supervisor respawned the daemon after SIGTERM (pids 35513, 37903). The coordinator unloaded launchd job `tech.semio.fleet.replica`; no replica daemon runs now.

## Guard fix (source only)
- `⚙️engine/🦀️.rs`: `edited_after_rebaseline` falls back to the daemon start (`started_ms`) without a marker; new `written_after_head(target, hlc)` (no marker and mtime after the head's hlc time).
- `⚙️engine/🛬️follow/🦀️.rs` `put`: `older` for receive-only now also requires `!written_after_head`; such a file goes through merge/hold_back/keep_local instead of `lost/`.
- Fixture `🧪️tests/🧫️fixtures/🛡️retired-newer-local.json`, Rust test `a_retired_origin_keeps_a_disk_file_written_after_the_head_and_replaces_only_older_ones` in `⚙️engine/🧪️tests/🦀️.rs`.
- TS twin: `rebasedCopyV1` already returns false without a marker, so it never displaces in that state; no change needed.
- Not covered: the `rebasing` restore branch of `publish_paths`; compare_step/reapply_kept_rows are covered through the epoch fallback.

## Tests
See the end of this file.

## Owner decision
Lift the g1-m06 retirement (`bun sw-retire.ts g1-m06 undo`) or rejoin the machine. Neither was done and nothing was published to the mesh.

## Re-enable the agent (only after the guarded binary is installed)
`launchctl bootstrap gui/501 ~/Library/LaunchAgents/tech.semio.fleet.replica.plist`

## Test result
NOT RUN. `repo cargo --store=shared --configuration=prototype -- test -j 1 retired_origin` (run 20261214T020115298Z-37204-sxx7ws, log `🗑️generated/replica-guard-cargo-test.log`) waited about 8 minutes for capacity and then exited 2: cargo needs 2112 MB free and the machine could offer only 887 MB above its floor (the sourcing launch holds the memory). The guard code and the new test are unverified and uncompiled; rerun that exact command from `⚙️engine/📦️packages/🦀️rust` once memory allows. If the existing test `a_retired_origin_applies_the_head_over_old_bytes_with_a_copy_in_lost...` fails, the `started_ms` fallback in `edited_after_rebaseline` is the likely cause, because simulated mtimes are close to the daemon start.
