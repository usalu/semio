not ready: stage written and the path fix measured on a real overlay unit, but no stage test or typecheck has passed (stage overlay build starved at load 65-116); not queued. Stage: /Users/ueli/semio-wave-sp/1203/N6/stage

# N6: remote fallback by cause

## Numbers (repo fleet status, cumulative on this machine)
declined: local-slot 31549, cheap 19675, unmapped-path 3566, infrastructure 1974, not-portable 1758, unmeasured 1435, pin-failed 676. Offload: 9775 offloaded, 1012 refused, 3413 fell back. Details from x/offload.jsonl (6510 events).

## Top causes
- unmapped-path: "no --remap-path-prefix covers the module directory" for units in land overlays: wrapper workspace is the live checkout, moduleRemapV1 returns outside-workspace, no remap is added. Reproduced on overlay unit geometry-mesh-harness.
- infrastructure (last 2 days): deadline 37 (N5), Content store / cache endpoint unreachable ~50 (never memoized, every unit uploaded and waited), store full 507 (U2).

## Stage (12 files, 8 new)
- paths: moduleBaseV1, module directory named below the unit's own checkout root (deriveWorkspaceRootV1) when the given workspace does not hold it.
- 🏷️cause: schema-first cause table, noteOffloadCauseV1 (counts cause-<name>, fleet-scope memo), readOffloadCauseMemoV1; wired in offload settle, declineOffloadV1 and openOffloadSessionV1 (decline before plan/upload/queue).
- fleet-status: "declined and fallen back by cause" line (en/de), fleetReasonListsV1.
- tests: 🧭️module-base and 🏷️cause, each with table JSON + Python oracle (cause oracle passes alone).

## Measured (measure.ts, overlay unit, real checkout)
Before (live code): remap declined outside-workspace / no-workspace, plan unmapped-path.
After (stage code): remap added (name checkout-relative), plan PLANNED, 3 files, 46 ms; same with no workspace.

## Open
- selfhost.ts test of the new test files: not finished (log T/🗑️generated/N6/test1.log).
- repo cargo check before/after: failed twice (runner lost; base lock busy), not measured.
- Not fixed: authority-file dependency declines, deadline (N5), 507 (U2).
- Merge risk: N5 edits the same offload 🟦️.ts (three small insertions here).
