# Temporaries module (2026-12-12)

Wrote `unit-cache/gc/🗑️temporaries/🟦️.ts`: `TEMPORARIES_POLICY_V1` (from schema Policy), `TemporaryFileV1`, `temporariesTextV1` (en/de from schema Messages), pure `planTemporariesV1` (oldest first; minimum age always, stale age only without pressure), `temporariesHoldersV1(directory, alive?)` (live markers of running processes or unreadable markers), `collectTemporariesV1` (per-lane scan, held lanes via `compilerActive`, default `compilerActiveInLaneV1` plus lane markers; liveness and mtime re-checked before each removal; `satisfied`, cancellation, progress, dry run, empty parent directories pruned).

Tests: temporaries tests 4/4 green. Relayout-leftovers: 1 of 2 green; the other fails because the gc root `🧹️gc/🟦️.ts` does not export `reclaimUnitStorageV1` (imported by that test and by lane pool placement real port), unrelated to this module.
