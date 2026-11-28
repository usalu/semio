# Lane `z` objects and superseded unit directories: cause and bounded growth

## 1. What wrote `<lane>/z`, and the fix

- Writer: `compilerTemporaryArgumentsV1` (`unit-cache/🧵️lane/🟦️.ts`) hands every compilation that carries an unstable flag `-Z temps-dir=<lane>/z` (schema `layout.compilerTemporaries`), so codegen objects (`*.rcgu.o`, 256 codegen units per crate in the prototype profile) land there instead of below the unit directory (256 character path bound).
- Why they stay: the prototype profile (`debug: 1`, authored in `🎚️mode/🦀️profile/🧬️schema`) never set `split-debuginfo`, so Cargo/rustc used the macOS default `unpacked`. In rustc's `preserve_objects_for_their_debuginfo`, `unpacked` on a target that cannot use split DWARF keeps the object files of every linked unit (bin, test, cdylib); `off` and `packed` delete them after the link. Rlibs archive and delete their objects anyway, so only linked units (the hundreds of bim-model test binaries) fill `z`: 65 000 files / 9.6 GiB in two builds.
- The existing temporaries collector (`gc/🗑️temporaries`) only ran under free-space need ("kept while space is plentiful, debuggers read them"). Nobody reads them: the repository debugs by console log only (ticket OPTIMIZE-TOOLCHAINS-FOR-MAXIMUM-COMPILE-SPEED), and `unpacked` objects only serve a debugger's debug map and line numbers in a native backtrace.
- First attempt (reverted): `split-debuginfo=off` for `prototype-native`. It kept `z` empty (objects deleted after link) but tripled peak memory of every bim test unit (about 6 GB against about 2 GB, `model-test-cycle.log` against `model-test52.log`). Reason: on macOS `unpacked` and `packed` let ld64 write only a debug map (stabs pointing at the `.o` files) so DWARF stays in the objects and the link stays small; `off` makes the debug info part of what the compiler and linker must carry and process for the whole test binary (binaries with 4 M symbols and 250 codegen units each), moving the DWARF into the link instead of removing it. `packed` would add a `dsymutil` pass over the same DWARF, equally heavy.
- Final decision: remove the DWARF, not move it. `prototype-native` is now `debug: 0` (the only authored role that had `debug: 1`; every authored role now has `debug: 0`). With no debuginfo rustc keeps no objects whatever `split-debuginfo` says (`preserve_objects_for_their_debuginfo` returns false for `DebugInfo::None`), the linker has no debug map to write, and rustc/LLVM carry less than at `debug: 1`. Panic locations come from `#[track_caller]` constants and symbol names from the symbol table, so neither needs DWARF; a native backtrace loses file:line only. `splitDebuginfo` was removed again from schema, types and renderer (no dead option). Unit keys of native prototype units change once. The temporaries collector stays as the safety net for older lanes.

## 2. Bounded growth of superseded units

Existing gc (`gc/🧱️units`) never touches a lane a build holds and needs 24 h idleness plus pressure, so a lane that is the lane of every build accumulates variants (same crate, same target kind, different hash: feature sets, dependency hashes). Measured on `p7c9473` after the cleanup: 2622 units, 733 of them non-newest variants of an identity (crate + fingerprint `dep-*` kind), 2.4 GiB, all younger than 12 h; later 3272 units at 93 % fill.

Design (all policy in `unit-cache/🧬️schema/🔣️.json`, `laneUnits`: `recordedBuilds 8`, `referenceBuilds 4`, `fillPercent 60`, `graceMilliseconds 900000`; `layout.builds = lane.builds`):

- Evidence: every `enterLaneV1` (each command that holds a lane) appends its start to `lane.builds` (schema `LaneBuilds`, newest first, last 8 starts, survives crashes because the start is written on entry). A unit is referenced when something used it since the start of the 4th most recent build (`unitUsedMsV1`: newest of unit dir, fingerprint files that Cargo touches for every unit it plans via the already asserted `CARGO_UNSTABLE_MTIME_ON_USE`, `out`, `.lock`) or within the 15 min grace. Not mtime alone: the window is anchored on recorded builds, and a unit is only superseded when a referenced unit of the same crate and kind exists that replaced it. A unit nothing replaced (single variant, other focus, dropped crate) is never pruned here; noisy no-op entries cannot cause loss (they produce no referenced replacement).
- Rule (`gc/🪦️lane-units`, pure `planLaneUnitsV1`): below `fillPercent` of the lane volume, or fewer than `referenceBuilds` recorded builds: nothing. Otherwise the superseded units, oldest first.
- Apply (`pruneLaneUnitsV1`): run in `acquirePooledLaneV1` and `acquireProductLaneV1` after the image is ensured and before the build registers in the lane, under the lane claim. A lane with a live holder answers `held` and nothing is touched (so a running build's units are never removed). Each removal takes the unit's own `.lock` (skipped when held) and is skipped when a build touched it since measuring. Progress and cancellation are served (abort propagates, any other failure never fails the acquisition). `dryRun` reports only. Typed result `LaneUnitsPrune` (`below|no-evidence|held|clean|planned|pruned`, counts, `freedBytes`); message `laneUnitsPruned` (en, de) is printed through the pool report when units were removed.
- The ledger starts empty for existing lanes, so `p7c9473` gets `no-evidence` for its first four builds, then pruning is active. Not removed from the live lane by me.

What-if on the live lane (read only, ticket `lane-stale-units-report.ts`, builds derived from the lane's `x/p7c9473.jsonl` with a 1 min gap clustering, 8 starts): fill 93 %, 3272 units, plan 839 superseded units = 7.1 GiB (with a 3 min clustering, 4 builds: 68 units, 0.03 GiB). The real path in dry-run answered `held` (a build was running), as designed.

## Files

Created
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🟦️.ts`
- `…/🧹️gc/🪦️lane-units/🧪️tests/🟦️.ts`, `…/🐍️.py` (oracle), `…/🧫️fixtures/🔣️.json` (7 vectors)
- ticket: `lane-stale-units-report.ts`, `lane-stale-units.md`

Updated
- `…/🗃️unit-cache/🧬️schema/🔣️.json` (`layout.builds`, policy `laneUnits`, message `laneUnitsPruned`, definitions `LaneBuilds`, `LaneUnitsPrune`)
- `…/🗃️unit-cache/🧵️lane/🟦️.ts` (`paths.builds`, `readLaneBuildsV1`, `recordLaneBuildV1`, recorded in `enterLaneV1`)
- `…/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` (`pruneLaneUnitsBeforeBuildV1`, call before entering, report kind)
- `…/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts` (same call, product lanes)
- `…/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts` (exports `unitUsedMsV1`, `unitKindV1`, extracted from `measureUnitsV1`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts`, `…/🧬️schema/🔣️.json` (`prototype-native` `debug: 0`), `…/🧪️tests/🟦️.ts` (new test: every authored role has no debuginfo), `…/🧪️tests/🔣️.json`, `…/🧪️tests/📥️consumption/🔣️.json` (expected native prototype row)

Removed: none.

## Tests (`SEMIO_LANGUAGE=en repo test-file`)

- New `gc/🪦️lane-units/🧪️tests/🟦️.ts`: 6 pass (vectors against code and the independent Python oracle; 500 seeded random lanes equal to the oracle; folder run: dry-run, below threshold, per-unit lock, touched unit, held lane via `enterLaneV1`, too few builds, schema validation by Ajv; ledger bound and corrupt file; both acquisitions prune before `enterLaneV1`).
- Profile `🧪️tests/🟦️.ts` 14 pass (new: every authored role has `debug: 0` and no `split-debuginfo` selector is rendered); `📥️consumption/🟦️.ts` 27 pass.
- Regression, 13 files, all pass: lane 4, pool-model 6, admission 9, product 9, product-retention 4, sessions 1, restart-hold 5, pool-claims 8, retention-model 5, image 18, gc 17, live-holder 2, units 20.
- `repo typecheck` on the touched files and 61 importers: no error in my files. Remaining: `🧩️image/🟦️.ts` (79, 81: `string|null`, a peer's edit in progress), `🚦️admission/🟦️.ts` (27) and three `toEqual` literal-type errors in `🦀️profile/🧪️tests/🟦️.ts` lines 75 to 77 (existing lines, untouched).

## Unverified

- No Rust build was run: that `debug: 0` leaves `z` empty and lowers peak memory rests on rustc's source and the earlier observation that `z` stayed empty when objects were not preserved; the first build must confirm `z` and `peaked at` (expected at or below the run 52 values).
- The `-Z mtime-on-use` touch of fresh units is the existing, source-asserted evidence; its effect on a real fresh unit was not re-measured here.
- Host/target variants of one crate share an identity (the build directory does not distinguish them); a narrow build that plans only one of them can mark the other unreferenced for four builds, at worst costing one recompile above 60 % fill.
- Environmental failures not caused by this change: `🦀️profile-precedence` and `⚙️arguments` ("test reached the live repository store"), `🪢️trim-paths` (declared fallback count 0); they stop before reaching profile rendering and were not re-run on the unchanged tree.
