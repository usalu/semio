# result-brk3 (lane BRK3)

## Done
1. Generate plan breaks
   - Duplicate key `CargoAdmissionTempfailEvidenceV1`: one schema file (`native-build/🎟️admission/🧬️schema/🔣️.json`) defined it twice in `definitions` (a short early copy and the fuller copy later, left by two ADM edits). Removed the short copy; the fuller one (covers both refusals, `Bounds.tempfailMilliseconds`) stays; JSON has no duplicate keys now. The only reader (`🔁️tempfail/🟦️.ts`) uses `.properties`, identical in both.
   - Missing export `sceneOverlayLaneWire`: now exported by `ui/🎬️scene/🚚️lane-contract/🟦️.ts` and re-exported by `📦️packages/🟦️typescript/🟦️.ts`; `bun build` of the package entry (293 modules) and of `native-build/🟦️.ts` succeeds. Nothing left to fix there (another lane had landed it).
2. GRF Rust twin: compiled and tested through repo MCP cargo (no flight running; FLIGHT 83 LANDED 14:29). It compiled unchanged. Refactored the outcome into two pure functions (`status`, `collect_unrefreshed`) in `🏃️local/🦀️.rs` (execute now collects the `Refreshed` answers), added Rust test `a_refresh_outcome_is_judged_by_the_shared_vectors`.
   - Vector fixture `🔬️typecheck/🏃️local/🧪️tests/refresh-outcomes.json` (6 rows: nothing stale, answered, bound expired, two asks gathered, errors, drift). TS twin: new exported `typecheckStatusV1` in `🔬️typecheck/🟦️.ts` (used by `runTypecheckV1`) and a test in `🏃️local/🧪️tests/🟦️.ts` reading the same file.
3. Typecheck-tool failures
   - `DECLARATION DRIFT LAW` fixed: added `ownerRecordDirectory` to `📍️coordinates/🟨️.d.mts` and `backgroundGrantWorkersV1` to `🏊️pool/🟨️.d.mts`.
   - `one real run`: not a code fault; host-capacity gate refuses the 4 GB compiler ("need 4096 MB, short by 5258 MB", behind a 15 GB tsc and cargo) and the 5 s test timeout fires. Memory pressure only; passes only on an idle host.

## Verified by
- Rust `local::` tests 2/0 (2 runs: 20261214T164224057Z-8292-18ta9c, ...164401898Z-10929-eopt2n); the first via test_rust failed only with "Cargo runs only through the native repo binary" (pinned old tool), the MCP cargo path works.
- bun (typecheck folder, all but `one real run`): run 1 46/0; DECLARATION DRIFT 1/0 x3; refresh vector test passes.
- A run 2 failure `STALENESS: the real manifest generator reads the window-engagement source` and the same on rerun: `export 'NativeImageGrowBusyV1' not found in native-build/💾️storage/🍎️image/📈️grow/🟦️.ts`, another lane's in-flight edit, not mine. A third full run was still going when I wrote this.

## Not done
- Third Rust run not made (2 runs, identical); third full bun run unconfirmed (see above).
- Generate plan not run end to end (repo run-many graph read takes up to an hour); verified by schema parse and bundling only.

## INSTALL REQUEST (BRK3)
`native-build/🎟️admission/🧬️schema/🔣️.json`, `🔬️typecheck/🟦️.ts`, `🔬️typecheck/🏃️local/🦀️.rs`, `🔬️typecheck/🏃️local/🧪️tests/{🟦️.ts,refresh-outcomes.json}`, `🕸️graph/📥️inference/📍️coordinates/🟨️.d.mts`, `🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🏊️pool/🟨️.d.mts` (all under 🧰️framework/...; the Rust file is in the repo binary, needs a flight).
