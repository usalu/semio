# 🧬️ Proposal: one unit-cache module for local and remote

Not to be applied before the build pause.

## Today

Folder `⚡️caching/🦀️cargo/🗃️unit-cache/`.

| Local mode | Fleet mode | Difference |
| --- | --- | --- |
| `📜️core.ts` (546 lines) | `📜️script.ts` (546 lines) | 52 diff lines. `core.ts` lags: no 128+signal table from the OS, no `compileOutcome` in events, no abortable recheck. It differs on purpose only in four imports (no uploader, no launch module) and the upload port. |
| `🛰️fleet/⚙️core.ts` | `🛰️fleet/🟦️.ts` | 45 diff lines: upload port instead of direct uploader calls, read through the limits inventory, trace calls, `endFleetHitV1` signature. |
| `🏁️local.ts`, `📜️local.ts` | `🏁️entry.ts`, `📜️script.ts` | only the entry |

A change to one copy silently misses the other mode: the queued second ask of 12-23 went into the local copy only.

## Target

1. One module `📜️script.ts` and one `🛰️fleet/🟦️.ts`. `📜️core.ts`, `🛰️fleet/⚙️core.ts`, `📜️local.ts`, `🏁️local.ts` are deleted.
2. One switch: `unitCacheModeV1(environment)` (`SEMIO_UNIT_CACHE_REMOTE=off` means local), already in `🚪️launch/🟦️.ts`. No second switch.
3. The only mode-specific part is the upload side. It goes behind the existing `🔌️upload-port`: fleet mode loads the uploader with a dynamic import, local mode gets a port that does nothing and is never asked.
4. Where the two copies differ in behaviour, the fleet copy wins (it is newer); the traces and the limits-inventory read move into it.
5. The local seal stays small because the uploader is only imported dynamically. The list of files that each mode may load is stated once as data and tested.

## Unit key

The key is computed in `🔏️key`, which both copies import; the merge does not touch it. Proof: in one scratch cache, publish with today's wrapper and hit with the merged wrapper, once per mode, and show that each sealed wrapper loads a changed file.

## Tests (first)

- Neutral vectors: mode, environment, expected loaded files, expected upload-port calls, exit status for signals.
- Python oracle for the mode switch and the exit status; bun test against the module.
- A test that fails when a second module exports `runUnitCacheMainV1`.

## No compatibility layer

Sealed wrappers of running sessions keep their own copies; new sessions seal the merged files. Nothing else to migrate.
