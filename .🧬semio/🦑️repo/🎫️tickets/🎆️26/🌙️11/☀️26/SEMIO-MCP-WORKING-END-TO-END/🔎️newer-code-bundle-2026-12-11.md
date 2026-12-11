# Newer-code bundle 2026-12-11 (02:02:59)

Bundle: `.cache/f/lost/newer-code-20261211020259784/`, 15 files. Backups of every disk file I overwrote are under `T/🗑️generated/lost-backup/<path>.pre-newer`.

## Per-file decision

| File (below `🧰️framework/`) | Decision |
|---|---|
| `…/♻️reclaim/🟦️.ts` | Identical to disk after the busy-hunk re-apply. No action. |
| `🔨️modules/🏃️process/🏗️build/🧰️toolchains/🔣️.json`, `🟦️.ts`, `🧬️schema/🔣️.json`, `📦️packages/🟦️typescript/…/🧰️toolchains/🟦️.ts` | Bundle is older. Disk adds `pythonOracleEnvironmentV1`, `oracles` and `pip` layout. Kept disk. |
| `…/🧷️sidecars/🟦️.ts` | Bundle is older. Disk adds `root:"worktree"\|"code"` and `sidecarCodeRootV1`. Kept disk. |
| `…/🌱️birth/🧬️schema/🔣️.json` | Disk adds `sourceCutScopes`, `defaultSourceCutOperands` and the enum `gis\|norm`. Disk importers (`📸️cut-flag`, `📨️playground-request`) still read `sourceCutGisFlag` and `sourceCutGisDigestPrefix`. Merged: both keys added back next to the disk fields. |
| `…/🗓️scheduler/🟦️.ts` and `🧬️schema/🔣️.json` | Bundle has `schedulerLaneLimitV1` and `serialLanePrefix`. 🔎️run-dedupe.md describes both as landed 12/10. The Rust tick and the tests use them. Took the bundle. |
| `…/🧭️invocation/🗓️schedule/🟦️.ts` | Bundle has `scheduledSerialLaneV1`, which sets the serial lane on every request. Took the bundle. |
| `…/🧹️cache-gc/🚀️launch/🟦️.ts` | Bundle has `relieveFullGraphImageV1`, `GRAPH_RELIEF_BACKOFF_MS_V1` and `GraphReliefPortsV1`. 🔎️cache-pressure-2026-12-10.md describes them as landed. Took the bundle. |
| `…/🧹️cache-gc/🏃️runner/🟦️.ts` | Bundle has `elasticImageSizeAdmittedV1` and the recreate flag it feeds. Took the bundle. |
| `…/🏡️resident/…/🌐️host/🟨️.mjs` | Bundle has the graph-image relief on `ENOSPC` at attach. Took the bundle. |
| `…/⌨️command/🛂️admission/🧬️schema/🤝️compatibility.json` | Bundle has `additiveRequiredUnder` and the longer description. The Rust compatibility code reads it. Took the bundle. |
| `…/🔬️test-file/🧪️vitest/🟦️.ts` | Bundle is the refactored version. It imports the declaration scan from `📍️declarations/🟦️.ts`, adds `foreignProjects` unloadable handling and a better `error:` line pick. Disk had the old inline duplicate. Took the bundle. I also re-export the four declaration symbols from it, because the fleet's `📸️snapshot/🧊️frozen/📋️used/🟦️.ts` imports them from the vitest module while other files import them from `declarations`. |

JSON files parse with no duplicate keys.

## Extra fixes (found while verifying)
- `🧹️cache-gc/🏃️runner/🟦️.ts`: a delegated owner failure (the `ENOSPC` test) is now collected into `failed` and does not abort the collection. `failed` is declared before the delegate loop.
- `🧹️cache-gc/🚀️launch/🟦️.ts`: removed `await null` before the relief run and moved the in-flight cleanup to `.finally`. A cancellation right after the call reaches the collector. This fixes the test "emergency relief cancellation …".
- `🔬️test-file/🧪️tests/🟦️.ts`: the "texts are used" scan now includes `🧪️vitest/📍️declarations/🟦️.ts`, and its import of `testFileVitestDeclarationsV1` points at `declarations`.
- `📸️snapshot/🧊️frozen/📋️used/🟦️.ts`: pointed at `declarations`. The fleet or another agent rewrote it back to the vitest module at 04:43, which my re-export now satisfies.

## Task 2: the three reclaim tests
The tests were the stale side. Since the Dec 9 attach changes, `attachNativeImageV1` first probes StorageKit through the work runner (`image attach --help`). It then writes the volume markers into the scratch mount. That adds a runner call and leaves files in the scratch directory, so `rmdir` fails with ENOTEMPTY. The tests' exact call lists and cancel behaviour predate both.
- Implementation: `createNativeImageDarwinReclaimPortV1` takes an optional `attachPorts` (a `Partial<NativeImageAttachPortsV1>`). `attachNativeImageV1` now accepts a partial ports object merged over the system ports. The default behaviour is unchanged.
- Tests: the three tests pass `attachPorts:{storageKit:async()=>"healthy",markers:()=>{}}`. No assertion was changed.

## Test results
`repo` could not start for most of the session. The `repo` lane (`~/.lv/o/3f08/s/repo`, stuck at generation 473) holds the vitest module I copied from the bundle without the exports that the fleet's `used` module imports. Every `repo` command and the `mcp__repo__test_file` call then died with `SyntaxError: Export named 'testFileVitestDeclarationsV1' not found`. The lane syncs only through a working run, so the worktree fix (the re-export) is not picked up, and the retries still failed after about 25 minutes. I also copied the fixed vitest file into the lane, which did not help. The `main` and `compile-health` lanes are healthy. This needs a lane resync.

I ran the tests directly with the pinned bun (`.cache/b/t/m/bun/…/bun test <file>` from the worktree):
- reclaim: 46 pass, 0 fail (before the fix 43 pass, 3 fail).
- 🔗️attach: 14 pass. 🧩️shard: 32 pass.
- cache-gc: 32 pass. cache-gc launch: 18 pass (before the fix 17 pass, 1 fail).
- scheduler: 43 pass.
- test-file: 56 pass.
- single-flight: 21 pass. The one failure needs the ticket artifact directory environment that only `repo` sets. It passed under `repo` earlier: 22 pass.
- compatibility `🐍️.py`: not run (needs `repo`).
- 🏡️resident host test: fails on `sliceUnmeasuredBookingV1` missing from `slice-pool/🧱️limit/🟨️.mjs`. Another agent has `slice-pool/🟨️.mjs` in flight (03:18). It is unrelated to this bundle.
- The "public build door" launch test failed once under `repo` with a live-store guard. It passes under direct bun.
