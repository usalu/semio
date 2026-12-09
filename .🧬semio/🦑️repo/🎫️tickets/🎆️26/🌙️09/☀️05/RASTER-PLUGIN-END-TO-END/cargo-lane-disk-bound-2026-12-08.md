# Cargo Lane Disk Bound

The raster workspace lane held 26 GB in a 30 GiB image because Cargo's default debug profile keeps incremental sessions (19 GB), and nothing compared a lane's expected growth with the image's free space before the compile started. Three changes close this; all rules live in `unit-cache/🧬️schema/🔣️.json`.

## (a) Incremental compilation is a lane policy

- Schema `Policy.const.incremental`: `default: off`, `purposes: {verify: off, dev: on}`, `subcommands: {run: dev}`, `defaultPurpose: verify`, variable `CARGO_INCREMENTAL`, values `on=1`, `off=0`.
- `compilerLaneEnvironmentV1` now always sets `CARGO_INCREMENTAL` from the lane purpose, overriding the caller's environment and the profile (Cargo gives the variable precedence over both). `CompilerLaneRequestV1` gained `purpose`; `repo cargo` (native-orchestration relay) passes `lanePurposeOfCargoV1(args[0])`, so `test`, `check`, `build`, `clippy`, `bench`, `doc`, `rustc` and every unknown subcommand verify (off) and only `run` is the interactive dev loop (on). The exact-test and testing-executable callers keep the default `verify`.
- No ad hoc environment setting is needed any more.

## (b) Growth admission before the compile

- `lane.size` writes now also raise a new per-affinity evidence file `lane.settled` (lane bytes without incremental sessions); `lane.peaks` (with sessions) was already there. Both outlive lane removal.
- `planLaneGrowthV1` (pure): expected size = settled (incremental off) or peak (on), plus a 25 % margin (`growth.marginBasisPoints`); growth = expected minus what the lane holds (its incremental state counts as dropped when the mode is off); short when growth + the headroom floor exceeds free bytes + dropped bytes. No evidence admits.
- `admitLaneGrowthV1` runs right after the lane is acquired in `withCompilerWorkspaceViewV1`: drops the lane's own incremental dirs when the mode is off, then, if short, asks the existing single-flight collector for the shortfall (`demandBytes`; it removes incremental sets first, then idle lanes least recently used, never live lanes), re-measures with the honest image measure, and otherwise throws `LaneGrowthRefusedV1` naming lane, image, sizes and the shortfall in the selected language. The lane size is recorded again when the compile ends, also after failures.

## (c) ENOSPC diagnosis

`noteLaneOutOfSpaceV1` is called by the rustc wrapper for every failed compiler call. When the output matches `gc.outOfSpacePatterns` it prints, in English and German, the crate, lane, image path, free/total GiB and the lane size, stating that it is a full image and not a compiler fault. The raw rustc error stays above it.

## Tests (written first)

`unit-cache/🧪️tests/📈️lane-growth/`: `🔣️.json` (10 growth vectors, 10 incremental-mode vectors, validated with Ajv against the new `LaneGrowthVector` and `IncrementalModeVector` schema definitions), `🐍️.py` (independent exact-integer oracle), `🟦️.ts` (TypeScript rule equals fixture equals Python equals SQLite; policy variable per subcommand; admission drops incremental, refuses with lane and image in both languages, reclaims before refusing; size evidence recording; ENOSPC diagnosis).

## Results

See the final message of the run; logs are in `🗑️generated/cargo-lane-agent/`.

## Limits

- A crate set with no `lane.settled` evidence is admitted unpredicted; the raster workspace is protected after its first run records evidence. The settled value is a maximum, so one outlier run keeps projecting high until the evidence file is reset.
- The admission and the final recording walk the lane tree once each (same 2 M file bound as the collector).
- The wrapper-level diagnosis covers rustc calls; a Cargo-level write failure outside rustc (link step output by Cargo itself) is not diagnosed.
- Promotion: the tools are read from the live tree per run (sealed snapshot); no install is needed. Running `repo cargo` sessions started before the edit keep the old pinned tooling.
