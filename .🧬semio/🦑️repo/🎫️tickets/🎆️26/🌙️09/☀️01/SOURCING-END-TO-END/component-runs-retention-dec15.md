# Component run directories: retention (2026-12-15)

## Cause
`nativeBuildGenerationV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`) `mkdtemp`s `<store>/components/runs/w<6 chars>` for every warm native build driver run (stage work `w`, logs `l`, report `r`, jobserver `j`, source copies `cs`; ~1 GiB). Nothing ever removed it: `warmRunRetentionMs` was declared in the component-pass schema and read by nobody. The only collector was the native Rust one (`unit-hashes/🧩️runs`), which runs on image pressure only, keeps the newest run per component and judges "held" by a 30 min write-recency guess, never by an owner.

## Change
- Owner record (schema-first): `component-pass/🏃️run-owner/` (`🧬️schema`, `🟦️.ts`). `nativeBuildGenerationV1` writes `owner.json` (pid, process creation time via `🔖️identity`, host) the moment a warm run directory exists.
- Self-removal: `runNativeBuildDriverV1` ends its run in a `.finally` of the whole operation (success, failure, cancellation): marks the owner record ended and removes everything except the report folder `r` (outcome and every failure message name it, tests read it) and `owner.json`.
- Collector: `🧹️cache-gc/🏃️component-runs/` (`retiredComponentRunsV1` pure verdict, `retireComponentRunsV1` IO). Live owner (same host, pid + creation time match, not ended) is never touched. Dead/ended run: trimmed to its report after 10 min of silence, removed whole after 24 h; ownerless/other-host run: removed after 24 h of silence. Max 256 per run, state and last write re-checked right before each removal, cancellable between runs.
- Wiring: `collectMountedCargoImageV1` in `🧹️cache-gc/⌨️command/🟦️.ts` runs it first on `<rust image>/m` (whole `repo cache gc` and the cargo area), before the unit/session collectors.
- `bytesBelow` of the sibling `🪦️source-cut-products` is now exported and reused.

## Tests
- `run-owner/🧪️tests/🟦️.ts`: generation records owner and a warm-run name, fresh records none, ending keeps only report + ended record, state table, real process table.
- `component-runs/🧪️tests/`: 15 JSON vectors, Python oracle (`🐍️.py`), disk test (live run = the test process untouched, dead/ended/ownerless/remote/young cases, dry run, German message, cancel).

## Verification
New tests pass (run-owner 6, driver 2, driver-failure 1, component-runs 4, source-cut-products unchanged). Existing component-pass suites: the staged-bytes readers (retry, streaming, snapshot) now pass `retainRun:true` (new driver option: keep the whole warm run, for callers that read staged bytes after the run). Remaining red in this loaded session, shown independent of this change: `seal` after-seal scenario fails identically with owner record and self-removal disabled; `streaming` fails on lane-overlap timing assertions; the `generations` test in `component-pass/🧪️tests/🟦️.ts` fails on the `stores.snapshots` entry (not part of the layout; another change). Closure/snapshot/jobs/retry residuals were not re-run in isolation (host saturated, 400+ s queues).

## Known gaps
- The admission gate ("waiting N s for compiler image space") reclaims through the native Rust path, not the TS gc; it does not yet consult owner records (its `held` is still the 30 min recency guess, so a live run silent for >30 min is theoretically collectable there). With self-removal the leak itself is gone; unifying the Rust `census` on `owner.json` is the follow-up.
- A crashed run keeps its heavy content until the next `repo cache gc` (10 min age floor).
