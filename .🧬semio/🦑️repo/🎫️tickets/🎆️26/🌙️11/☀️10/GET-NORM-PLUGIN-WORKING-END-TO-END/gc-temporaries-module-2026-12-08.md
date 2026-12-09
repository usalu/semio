# gc temporaries module (2026-12-08)

Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗑️temporaries/`
- `🟦️.ts`: `collectTemporariesV1(root,{dryRun,pressure,needBytes?,satisfied?,nowMs?,compilerActive?,signal?,progress?,remove?,report?})` -> `{dryRun,total,removedFiles,freedBytes,held,kept}`; pure `planTemporariesV1`; `TEMPORARIES_POLICY_V1`; `temporariesTextV1`.
- `🧬️schema/🔣️.json`: Policy (stale 24 h, minimum age 60 s, entry bound), en/de Messages, Vector.
- `🧪️tests/🟦️.ts`, `🐍️.py` (Python/SQLite oracle), `🧫️fixtures/🔣️.json` (3 vectors).

Contract derived from callers: gc/🟦️.ts (old line 171), ♻️auto-reclaim/🟦️.ts line 73 (`compilerActive:laneActive`, `...control("temporaries")`), docstrings, 🛡️compilers test (idle lane file collected under pressure, active lane kept, reclaimed after build). Scans `<root>/l/<lane>/z` (`lanePathsV1(...).temporaries`). Pressure: every file older than the minimum age, oldest first, stops at `satisfied()`; no pressure: only stale-age files (`satisfied` ignored); dry run reports the whole plan. Lock-aware: lanes with `laneLiveV1` or `compilerActive` are skipped; a file whose mtime changed since the scan stays; empty directories are pruned.

Results: `bun test ./🧪️tests/🟦️.ts` 5 pass. `repo test-file` fails before reaching tests (see below).

Other blockers seen (not mine, concurrent edits by other agents):
1. gc/🟦️.ts and gc/♻️auto-reclaim/🟦️.ts now import `./🦀️native/🟦️.ts` (`collectNativeCargoV1`, `NativeCargoRunV1`), which does not exist. Note the rewritten gc/🟦️.ts no longer calls `collectTemporariesV1`; only auto-reclaim does.
2. `🏗️build/📥️inputs/🔏️revision/🟨️.mjs` imports missing `./📦️metadata/🟨️.mjs`; this breaks every `repo ...` command (test-file, cargo), so step 5 could not be run.
