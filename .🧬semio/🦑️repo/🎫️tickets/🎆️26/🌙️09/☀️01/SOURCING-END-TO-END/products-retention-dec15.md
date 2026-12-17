# Products retention for dead source cuts (Dec 15)

## Where it happens
- Cut creation: `captureOwnedPlaygroundSourceCutV1` in `🛍️products/🦑️repo/.../🎛️commands/🛠️dev/📸️cut/🟦️.ts` (every `withOwnedPlaygroundSourceCutV1`, prepared and retained path). The snapshot exists from then on, so the live set already carries the current cut.
- Browser stage writes: `withBrowserLeaseTask` -> `withCompilerWorkspaceStageWriteV1` in `🛍️products/💻️os/.../🏗️build/🧩️driver-stages/🟦️.ts`, below `c/<sourceDigest>` of the products image.
- Admission refusal: `storageGateV1` throws `NativeBuildStorageShortfallV1`; `retryComponentBuildStorageV1` hands it to `recoverBacking` (driver-stages) before it gives up.

## Fix
- Schema-first: `🪦️source-cut-products/🧬️schema/🔣️.json` gains the bilingual messages `reclaimedLaunch`, `reclaimedAdmission`, `failed` and a `Notice` shape.
- `🪦️source-cut-products/🟦️.ts`: the collector body became `retireSourceCutProductsInDirectoryV1` (pure verdict + removal below one directory), `reclaimDeadSourceCutProductsV1` (whole-image maintenance scope, `protect` digests added to the live set) and `reclaimDeadSourceCutProductsForWriterV1` (notice in en+de, failures become a notice, abort rethrown). `reclaimSourceCutProductsV1` (repo cache gc) now wraps the same core with unchanged texts. Verdict `retiredSourceCutProductsV1` and `liveSourceCutIdsV1` unchanged: live, young (<10 min) and foreign names are never touched.
- Launch hook: after the cut is validated and before `cuts.set`, the cut calls the reclaim with its own digest protected.
- Admission fallback: `recoverBacking` reclaims dead cuts first and retries the pass when bytes came free, else falls through to the rust-image grow.
- Not touched: `native-build/🎟️admission/`, `cargo/🛤️native/`, the pinned store file, storage-gate.

## Tests
`repo test-file .../🪦️source-cut-products/🧪️tests/🟦️.ts`: fixture verdicts, Python oracle (verdicts and notices from the schema texts), live-set listing, notice vectors (`notices` in `🧪️tests/🔣️.json`), directory reclaim on a temp tree (dead removed with byte count, protected/live/young/foreign kept, dry run counts only, absent directory is none).

## Limits
- A raw `ENOSPC` inside an already admitted browser stage write is not an admission refusal and is not retried; the launch-time reclaim is what prevents it.
- The cut hook uses the cut's issued control for the nonwaiting maintenance scope; if the products image is held it reports `busy` and the launch continues. Not exercised in a real launch (launch 77 runs).
