# Descriptor emitter lease observation

The observed out-of-order acquisition of `tools:descriptor-emitter:prototype:darwin` while a `native-storage-mapping` shared lease is held is diagnostic under the authored lease policy: `🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json` sets `outOfOrder` to `observe`. The reaction in `🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts` throws only under `enforce`; otherwise it prints the observed message. Separate hold-and-wait and cycle checks remain enforced if acquisition actually contends. This observation alone does not establish a stalled or failed build.

The shared mapping is retained around its operation by `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts` (`withNativeStorageMappingReadV1`), with release after the body and pending work finish. Blocker report: `g1-m17-444`.

## Browser table cell parser

The missing browser parser now implements the shared `table-cell-pick` contract, preserving UTF-8 byte lengths and rejecting malformed identifiers. The fixture-driven Bun test and Ajv schema/expected-value checks pass, including Unicode, boundary integers, malformed input, and a field beginning with a UTF-8 BOM (19 assertions). The active descriptor build used an immutable earlier source cut and needs a fresh cut to include this browser source.

## Native boundary and final browser ABI

The frozen descriptor cut encountered the source byte limit while reading the twelfth store engine file. Five live engine files have since decreased by 5,476 bytes, so the former refusal point is estimated at 260,585 bytes, below the 262,144-byte limit. Admission reports at the first refused read, so this estimate does not establish that the full remaining source closure fits. No source-boundary limits or production behavior were changed.

A concurrent incoming Rust contract established the `table-cell:` wire ABI after the first browser implementation; the browser parser was updated to match it. All current shared fixture cases and invalid vectors, plus independent Ajv checks and Unicode edge cases, pass (18 assertions).

The native owner `readRustSourceClosureV1` and `rustSourceCountsV1` were then run to completion with `feature=replay-census`. They reproduce the frozen 12-file closure at 266,061 bytes and 3,589 active lines, and measure live at 260,585 bytes and 3,556 lines (1,559 bytes below the limit). This result is for that explicitly selected cfg and current live files; other features or later edits can change it. The retained `store-source-closure.ts` reproduces both readings without Cargo.
