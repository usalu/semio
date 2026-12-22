# Compiler image storage gate: warm final pass charged as cold, and "no lane image"

Run: `SEMIO_OFFLOAD=never repo dev playground bitmap react prototype`, log `🗑️generated/d21/bitmap-5.log` (line 13578 ff.), report `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wj1Eq6y/r/report.md`.

## Verified causes

1. The prediction charges warm units as cold. `componentBatchesV1` (component-pass, around line 300) sums the footprint of every unit of the pass closure. The only dedup is `batchAdditionsV1`, which skips units an earlier batch of the same driver call already counted. It never looks at the lane. The driver then admits the pass with `predictedBytes = predicted.bytes` against `headroomBytes()`, and that free space already shows every byte earlier attempts wrote. The log shows the effect: the same pass `prototype-00-lean` was refused for 923, 768 and finally 111 MiB although 874 to 995 units were reused in the lane, and the 2995 MiB prediction is the cold sum. The machinery meant to fix exactly this existed but was wired nowhere: `retainedCreditBytesV1`, `mergeRetainedAttemptV1`, `retainedUnitOfV1` (storage-gate, tested by `retained-credit.test.ts`), and `RetainedLedgerV1` ("lives only as long as the invocation"). A test even pinned "unverified old output never reduces a batch prediction", so the credit had to be a verified witness, not a guess.
2. "no lane image" is not a missing feature on this host. The `p-16c1dec9` image is the funded `darwin-rust-compiler-substrate` child of `/Users/ueli/.l/3f08/x/p` (allocation kind `compiler-state` with a `child`, `image.json` `filesystemBytes` 12348030976). `growLaneImageV1` calls `laneImagePortsV1(root)`, and `laneImageDirectoryV1` only accepts a `<partition>/m/u` whose parent holds a lane-shard home image. This root's parent has `image.json`/`fixed.dmg` instead, so the ports are `undefined` and the gate got the bare detail "no lane image". The lane shard grower (`ensureLaneImageV1`) cannot apply to it by design.
3. There is no supported regrow for that child, so the gate must not call one. `regrowNativeStorageAllocationV1` appends a `regrown` journal event, and the reducer (`📜️journal/🟦️.ts`, `event.type==="regrown"`) requires `allocation.kind==="artifact-publication"`; `rebudget`/`regrown` also refuse any allocation with `child` or `funding` ("Only the native replacement issuer creates funding associations"). Growing this image needs a crash-safe owner (parent delta reservation, child declaration and receipt, no live holders, physical resize). The earlier audits `GET-BIM-PLUGIN-WORKING-END-TO-END/p92-funded-substrate-growth-1951.md` and `f23-postprocess-growth-route-0421.md` reach the same conclusion. Wiring the low-level primitives into the gate would corrupt custody, so the gate was not changed to use it.

## Changes

- `🎟️admission/🟦️.ts`: `unitOutputNamesV1` (the file filter of `unitOutputBytesV1`, now shared).
- `💾️storage-gate/🟦️.ts`: `retainedBatchBytesV1` charges a batch only for what is not proven present (prediction less the verified credit, never negative).
- `🧩️component-pass/🟦️.ts`: `ComponentBatchV1.charges` (per keyed unit footprint, same key as the history); option `retained` (`ledger`, `toolchain`); after planning, each batch is credited against the invocation's witness before upfront and per-pass admission (bilingual log line when credit applies); at the end of every driver run the finished units (reused ones included) are recorded with their file sizes and mtimes into the ledger. Context is lane build path, SHA-256 of the sorted unit-graph identities, and the toolchain root.
- `🧩️driver-stages/🟦️.ts`: one `RetainedLedgerV1` per `buildComponentClosureV1` call, so it survives the storage retries that re-enter the driver.
- `🔌️real/🟦️.ts`: `noLaneImageDetailV1` replaces the bare "no lane image" by "fixed funded child of N MiB that cannot be regrown in place ... has to be funded anew while idle" in English and German.

## Tests

- `💾️storage-gate/🧪️tests/warm-batch-credit.test.ts` with `🧫️fixtures/warm-batch-credit.json` and a new `batch` law in `🐍️oracle/🐍️.py`: the 2995 MiB, 4934 MiB headroom, 2048 MiB reserve case is refused cold (5043 MiB) and admitted warm (3043 MiB); changed file, other toolchain, no witness and smaller headroom stay refused or partly charged; `componentBatchesV1` charges against the shared batch fixture; the driver wiring order. These reference symbols that did not exist before (`retainedBatchBytesV1`, `ComponentBatchV1.charges`), so they fail on the old code.
- `🔌️real/🧪️tests/fixed-image.test.ts`: the fixed-image detail for a `p-16c1dec9`-shaped directory, torn and absent `image.json`, and the call site.
- Existing `retained-credit.test.ts`, storage-gate and component-pass suites rerun.

## Not verified

- No real build was run (no cargo, no wasm, no real image touched), so the end-to-end admission of `bitmap react prototype` is unconfirmed.
- The witness source id is the unit graph, not file contents: an edit to a local crate between two retries keeps credit for that crate's old outputs (bounded by its footprint; the runtime reserve watchdog still protects the volume).
- The 12 GiB image still cannot grow. If a cold pass of 5 GiB plus the 2 GiB reserve exceeds what the image holds when no witness exists (first attempt), it is refused as before; a quiet compiler-child regrow owner would be a separate, larger change.
