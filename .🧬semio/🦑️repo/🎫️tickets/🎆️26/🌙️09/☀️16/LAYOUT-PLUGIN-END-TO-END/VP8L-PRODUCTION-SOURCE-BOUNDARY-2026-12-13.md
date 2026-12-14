# VP8L production source boundary

The normal signed React run exited with status 1 during source admission after its descriptor emitter build. The owning VP8L crate declared at most 262,144 source bytes, 32 files and 4,000 active lines. The boundary rejected the 21st file at 268,459 accumulated bytes. The last file was an 8,630-byte entropy prefix source and the reader had 2,315 bytes of the crate grant left. The held cut and live file matched exactly.

A full unbounded diagnostic walk of the held WASM release inputs used the same first-party Rust source closure walker and independently parsed the crate's manifest boundary. It found 26 files, 339,844 physical source bytes and 1,977 active source lines. The walk correctly reported that the held cut exceeds the crate's authored byte limit in run `20261213T004042127Z-93649-60bzcl`.

The crate keeps 114,992 bytes of test-only code in the tails of production Rust files. Moving those test modules behind external `#[cfg(test)]` declarations can keep production reads within the existing boundary while preserving the original test logic and neutral fixtures. The production extraction is in progress. A managed unit-test compilation includes separate test sources and needs to be evaluated against its own admitted source ownership.

- [Source-boundary diagnostic](vp8l-production-source-boundary.mjs)
- [Signed source preparation and failure](SIGNED-SOURCE-PREPARATION-AUDIT-2026-12-13.md)

## Production correction — 01:42 CET

Sixteen inline test modules now live in adjacent test-only files. The first-party Source walker confirmed 26 files, 225,684 bytes and 1,977 active lines under both WASM release and macOS prototype production configurations. Runs `20261213T004135525Z-94472-7lcw3f` and `20261213T004135525Z-94471-4hqaza` passed. The declaration, functional decoder code and existing crate limits were preserved. All 29 literal paths to the pre-existing neutral fixture inputs resolve from the extracted modules. The managed test closure still needs its separate test-owner budget addressed. The Rust suite has not been rerun.

A fresh normal signed React source cut started in session 79467 after these checks. Native session 46370 remains active independently. [Extraction and fixture evidence](VP8L-SOURCE-BOUNDARY.md)

## Relocated test verification — 01:45 CET

An independent comparison against the first signed cut checked all 16 extracted test bodies and their corresponding production source prefixes. All 43 test declarations remain present, the compared source contents match, and the longest new absolute test path is 131 UTF-16 code units in this checkout. Run `20261213T004416145Z-97210-23bgl0` passed. A separate normal managed Cargo invocation now compiles the VP8L library test target with one job in session 24070. No Rust test verdict yet.

The normal managed Cargo library test completed successfully in run `20261213T004438694Z-97525-htu13o`: **43 passed, 0 failed**. This covered the relocated test modules, independent Sharp fixture comparisons, one-item grants and decoder retirement from its live phases. The separate artifact Source admission accounting still distinguishes its production and test closures.

The common image decoder entry point also passed the real retained-owner cleanup test for lossless WebP in run `20261213T004855492Z-5076-z7mkt8`. The current signed run admitted VP8L through its real WASM component source gate and started that build. Native still holds its earlier source capture, so the real Native session must be evaluated against that capture before assigning it the new source-boundary result.
