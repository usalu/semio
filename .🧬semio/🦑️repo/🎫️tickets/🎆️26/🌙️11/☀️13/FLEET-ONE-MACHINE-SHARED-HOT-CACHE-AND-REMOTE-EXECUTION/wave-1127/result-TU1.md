ready to land: TU1a (3 files, after SA1i) and TU1b (10 files, after TU1a, SA1i, FX21, CL4c), stages in /Users/ueli/semio-wave-sp/1205/TU1/, queued last (lines 190-191), precheck OK for both (12/05 ~22:30)

# TU1: test units sized from their library

## Dedupe (first)
- FX21 (landed or queued line 3): raised the cli `test` row to 256 files, 5 MiB, 20k lines as a stopgap. TU1b removes that row (stacks on its policy tree).
- CL4a/b/c (queued, lines 182-184): move cfg(test) modules into the companion crate `semio-framework-repo-cli-tests`; measured after 184 files, 2.38 MB, 18171 lines against the lib row 192 / 3 MiB / 18.5k. It adds a companion row of kind `test`. TU1b converts that row to `library` (the policy file base is CL4c's tree), so TU1b must land after CL4c.
- SA1i (queued line 58, HOLD-RS69): its preflight and the limits check use the same resolver `effectiveCargoSourceBoundaryV1`, so the rule reaches both. TU1a and TU1b take SA1i's tree for the admission and limits files (same files, different hunks) and list it in `after`.
- RM1j (policy, removes the repo-mcp row), N2f/H445Bd (limits json): other hunks, merge by 3-way; no overlap.
- No other module checks size at edit time: `repo limits` (and `--watch`, which publishes the same report) is the existing edit-time check; extended, not duplicated.

## Findings
1. The build gate resolves a unit's ceiling from `unitLimits` rows (manifest, package, target, compiler kind). The edit-time check never did: `limitsBoundaryV1` called the resolver without the unit identity, so it measured every crate against the repository default (32 files, 256 KiB, 4000 lines) tightened by the crate's own table. For a crate with an authored ceiling (the cli crate, 192 files) its findings disagreed with the gate in both directions.
2. For crates whose closure holds a compiler-generated include (the cli entrypoint), `readRustSourceClosureV1` refused the read, the check swallowed it and skipped the entry: the very crate that triggered FX20 was invisible to the lint.
3. `test` rows were a second, independent ceiling for the same crate: three exist (cli, os-history, host-capacity-tests), each a separately raised number. FX20 was exactly this: lib row 192 files, test row too small for its cfg(test) closure of 245-252.
4. The wasm-build fixture and the history envelope test pinned `kind: test` as a valid row.

## TU1a: the limits check measures per unit (3 files)
- `🦀️crates/🟦️.ts`: entries carry their Cargo target name (lib name with `-` as `_`, bin name, test/example/bench name, `build-script-build`); `limitsUnitOfV1` names the compiler unit exactly as the admission does (library, binary, test, build-script); `limitsBoundaryV1(own, unit, authored)` resolves through `effectiveCargoSourceBoundaryV1`; `limitsMeasureCrateV1` keeps the peak of lines, files and bytes per unit (`closure.units`) with that unit's own boundary; `limitsWorstUnitV1` picks the unit closest to its limit per axis. `compilerGenerated` is passed, so a generated include no longer hides a crate. New seam `ports.policy` (authored boundary, default the caching policy). `LimitsCrateV1.boundary` became `own` (the raw table); `limitsExcessV1` and `closure.physical` are gone.
- `🟦️.ts`: `limitsRunV1` builds the files, bytes and lines rows from the worst unit of each axis, against that unit's limit and the gate's own comparison. Row shapes, texts and schema are unchanged; a crate near 80 percent of its unit's limit is `near` (exit 1 with `--strict`), above it `over` (exit 1).
- Tests (`🧪️tests/🦀️crates`): units named as Cargo names its targets (oracle: `cargo metadata --no-deps`, pinned nightly; skipped when Cargo is not usable); per-unit boundaries with an injected policy (library 200 lines near at 171, binary 50 lines over at 61, test unit default); a crate with `include!(concat!(env!("OUT_DIR"),..))` is measured (red without the fix).

## TU1b: the rule (10 files)
- `🎟️admission/🟦️.ts`: `effectiveCargoSourceBoundaryV1` resolves a `test` unit to the row of the unit it tests: library of the same target, else binary of the same target, else the library of its crate; duplicates of one kind still throw.
- Both schemas (admission, caching): `unitLimits[].kind` is `library` or `binary`; a `test` row is refused.
- Policy (base CL4c's tree): cli `test` row deleted (the lib row 192 / 3 MiB / 18.5k now bounds its test unit too), `semio-os-history`, `semio-framework-host-capacity-tests` and CL4's companion row converted to `library` with their numbers unchanged. Test rows: 3 (4 with CL4) to 0.
- Tests: language-agnostic corpus `selection` in `🎟️admission/🧪️tests/🔣️.json` (authored rows, 11 cases, expected limits) checked against SQLite (a SQL query encodes the rule independently of the TS) and the real resolver; Ajv refuses a `test` row; real-policy invariant (no test rows, every library row sizes its test unit alike); history envelope test and wasm-build fixture moved to `library`/refused `test`; limits test for the FX20 case (cfg(test) closure over the library row at 213 of 200 lines, near at 163, silent without the row).

## Measurements
- Before (live, lint on the cli crate): no finding at all (generated include refused, entry skipped); with the default boundary the findings would have been wrong anyway.
- After TU1a+TU1b on the pre-CL4 cli (overlay): `OVER crate semio-framework-repo-cli: 252 of 192 source files, 4617981 of 3145728 bytes, 20063 of 18500 active lines`, read from `cli/🦀️.rs (test)`. This is the FX20 refusal reported at edit time, against the library row, without a test row. With CL4 (184 files, 2.38 MB, 18171 lines) the same check reports it `near` (96 percent of files, 98 percent of lines).
- Tests, overlay with SA1h's files, direct bun (nice 15, `--timeout 120000`, pinned Python): admission, history envelope, wasm-build source-boundary, limits crates and limits suites: 40 of 41 pass; the one failure ("neutral source admission fills every actual compiler unit...", needs a real process invocation environment: `Original parent Script process invocation required`) is red on live too and is the same one SA1 reported. Stage-restricted tsc over the 7 `.ts` files and their imports: 8 errors, all in files the stage does not touch (storybook engines, cargo custody replay, telemetry); none in a staged file or its limits, admission, envelope or wasm-build neighbours.
- Precheck on a queue copy with both lines appended: OK for TU1a and TU1b.

## Not done (numbered follow-ups)
1. Rust twin of `repo limits` (`🦀️crates/🦀️.rs`, native handler): still measures active lines against the repository boundary only, no per-unit rows and no files/bytes. Needs the same unit identity and row lookup in Rust plus the shared corpus; the Python oracle `🐍️rust.py` can take the `selection` cases.
2. Gate: the land gate runs `repo limits` as warning only (test "never failing the landing"). Failing the landing for crates near their unit limit that the stage touches needs the near crates (cli 96 percent, history, xlsx mutations) to be carved first; otherwise every touch of them would be refused. Proposal: enable `--strict` for touched crates once each is below 80 percent or has a declared carving budget.
3. Ceilings stay ratchets: after CL4 lowers the cli unit further, lower the lib row (192 / 3 MiB / 18.5k) to the measured values plus the warning margin.
4. Not run: `repo stage chain` over the whole chain (SA1i alone is 25 files; precheck simulated the chain merges), the land gates, and the Windows/Linux cfg sets of the measurement (the cfg tests use the host platform; the wasm32 set is covered by the existing `rustc --print cfg` test).
