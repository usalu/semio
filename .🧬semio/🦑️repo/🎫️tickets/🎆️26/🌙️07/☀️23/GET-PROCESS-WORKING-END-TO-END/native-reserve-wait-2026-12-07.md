# Native build reserve: wait and reclaim instead of aborting (2026-12-07)

## Root cause

Two builds died after about 1 h with `NativeBuildReserveShortfallV1` (2042 vs 2048 MiB, 1885 vs 2048 MiB) while the fat-LTO unit `semio_hub_process_component` was compiling. The throw site is the compiler watchdog of `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` (`storageCheck`, every second): after one confirmation read it called `stop(new NativeBuildReserveShortfallV1(...))`, which kills the child tree and the pass. The reserve (2 GiB) is a soft margin, not real exhaustion: the image had 1.9 GiB free and minutes later 14 to 27 GiB (the collector and other lanes reclaim). Nothing triggered reclamation or waited.

Second cause: admission predicts a batch from the recorded `outputBytes` of its units, which never include the temporary bitcode/object output of a fat or thin LTO link. The final unit therefore grew beyond what admission had reserved, driving the free bytes down to the reserve.

## Design

1. Reserve wait (`waitStorageReserveV1` in `💾️storage-gate/🟦️.ts`). On a confirmed shortfall the watchdog starts one wait and the compiler keeps running. Loop each second: `reserveStepV1` (pure, policy-driven) decides
   - `ok`: reserve held again, logs "recovered", build continues;
   - `reclaim`: asks the existing `options.reclaimStorage` (collector that protects active and queued lanes), at most every 20 s; a reclaim that raised nothing counts as empty;
   - `wait`: bilingual progress line every 30 s with free, reserve, hard floor, remaining seconds, reclaims and empty reclaims;
   - `fail`: only for `hard-floor` (free below 25 % of the reserve, the compiler could really hit ENOSPC), `timeout` (30 min) or `futile` (3 empty reclaims and free never rose above its level at wait start).
   Cancellation: `check()` throws as soon as the pass is stopped, aborted or the child exited. The failure is the same `NativeBuildReserveShortfallV1` (now with a `detail` reason and the attributed lane device), so the existing lane retry and warden retry keep working.
2. LTO prediction (`ltoTemporaryBytesV1`, used by `predict` in `componentBatchesV1`). Units with `profile.lto` fat/true (8 GiB) or thin (2 GiB) and a non-library crate type add the largest such bound to the batch prediction (policy `ltoTemporaryBoundsBytes`, passed as `footprints.lto`). This enters batch grouping, admission and the upfront admission.
3. Schema first: all numbers and the en/de messages (`reserveWaiting`, `reserveReclaiming`, `reserveRecovered`, `reserveRefused`, `reserveReasons`) live in `💾️storage-gate/🧬️schema/🔣️.json`.

## Files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts`, `🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` (watchdog, `profile.lto` type, `footprints.lto`)
- Tests: `💾️storage-gate/🧪️tests/🟦️.ts` (+ `🐍️oracle/🐍️.py` laws `reserve`, `lto`), `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json` (`footprints.lto`, `ltoBatches`)

## Tests

- Storage gate: 32 pass (grid of 864+ reserve cases and 48 LTO cases against the independent Python oracle; the 1885 MiB case recovers via reclaim; recovery without a collector; timeout, hard floor, futile reclaims, cancellation; bilingual lines).
- Component pass: 19 pass (new LTO batch vectors: fat adds 1000, thin 300, library none, split batches).
- Typecheck: `repo typecheck --local` of the 4 touched TS files was still running (source inventory phase) when this was written; log `🗑️generated/reserve-wait-typecheck.log`.

## Follow-up Typecheck (2026-12-08)

The second caller of `componentBatchesV1` (the replacement batch) now also passes `lto` bounds. The pre-existing `🧪️tests/🎚️history` test now types its sqlite row as the profile LTO type. Typecheck passed: 24 files, 21 importers.
