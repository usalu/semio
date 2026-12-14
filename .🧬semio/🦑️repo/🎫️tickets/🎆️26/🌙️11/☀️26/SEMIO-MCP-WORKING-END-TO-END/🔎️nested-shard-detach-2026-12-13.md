# Nested shard mount blocked parent image detach

Cause: `hdiutil detach` of `.cache/b/r/m` refused with "busy" because shard image `.cache/b/r/s/q42e571/fixed.dmg` was still attached at `.cache/b/r/m/u/l/q42e571`. No process held files, so the report said "none visible".

## Fix (module `🍎️image/🔁️detach`)
- Port gained `nested(mountPoint)`: reads `/sbin/mount` (existing `readNativeImageMountTableV1` and `parseNativeImageMountTableV1` of `🧩️shard/🔎️inventory`), keeps mounts strictly below the mount point, deepest first.
- `detachNativeImageWithRetryV1` detaches nested mounts first on every attempt (never forced), then the parent. A busy nested mount goes through the same back-off and exhaustion semantics.
- Busy report: holders are collected for the mount and each nested mount; nested mounts are listed as `nested mount <path>` / `verschachtelter Mount <path>` (new schema text `Texts.nested`, bilingual) instead of "none visible". `both` now renders holders per language.

## Files
- `🔁️detach/🟦️.ts`, `🔁️detach/🧬️schema/🔣️.json`, `🔁️detach/🧪️tests/🟦️.ts` (4 new tests, fake port extended).
- Backups: `🗑️generated/flight67-backup/nested-shard/`.

## Tests
- detach tests: 16 pass, 0 fail.
- shard, reclaim and shard inventory tests: 81 pass, 0 fail.
