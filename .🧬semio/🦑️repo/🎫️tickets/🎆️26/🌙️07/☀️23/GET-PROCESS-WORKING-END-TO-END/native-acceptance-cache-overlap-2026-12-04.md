# Native Acceptance Cache Overlap

Observed in the active macOS lanes at 2026-12-04 00:21 CET. The compiler process arguments identify the three distinct target directories and their lane IDs. The source closures differ. The following counts are partial through the current sample.

| Gate | Lane | Earliest process start used, CET | Local hits | Fleet hits | Misses |
| --- | --- | --- | ---: | ---: | ---: |
| History | `p354d9f` | 20:59:10 | 25 | 19 | 707 |
| Centered Mesh | `pbe3b9f` | 21:08:05 | 345 | 6 | 415 |
| Metal | `p25f961` | 21:31:04 | 47 | 57 | 625 |

Cargo prints `Compiling` for wrapper cache hits as well as native compilation. The retained lookup records show real reuse, so compiling-line overlap is an upper bound on candidate reuse. A separate Cargo progress snapshot showed 491 common crate name and version combinations across all three runs, including 482 workspace crates.

| Gate pair | Common crate identifiers | Identical key present | Multi-key cases excluded | Different single-key cases | Root digest differs | Source digest differs | Extern set or digest differs | Feature arguments differ | Codegen arguments differ | Roots-only diagnostic difference |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| History / Centered Mesh | 544 | 306 | 18 | 220 | 218 | 0 | 216 | 0 | 0 | 3 |
| History / Metal | 507 | 25 | 155 | 327 | 316 | 26 | 323 | 22 | 0 | 0 |
| Centered Mesh / Metal | 543 | 38 | 156 | 349 | 329 | 36 | 330 | 22 | 0 | 0 |

The lookup producer hashes raw arguments whose portable rendering changes as `roots`. The actual portable key hashes the resulting normalized arguments and adds real paths only when output sensitivity requires it. Consequently the raw `roots` diagnostic is not evidence that relocation itself invalidated a key. The diagnostic can differ even when an output’s portable arguments are equivalent. The dependency columns include downstream effects and cannot identify the original invalidating unit on their own.

A clean experiment should run representative stable and changed packages twice across relocated sealed views with identical compiler and profile, record exact keys and output-sensitivity decisions, and calculate the first divergent dependency edge. Then coalesce tests with verified identical unit graphs and provenance. Distinct feature, compiler, source or output-sensitivity identities must retain separate evidence.

## Lookup diagnostic correction at 00:25 CET

The compiler and build-script lookup producers now use the same normalized input function as the portable cache key. The local `roots` component reflects the exact real-path scope supplied to the key, including output scope where selected. A relocation with the same portable inputs therefore changes neither the local key nor the diagnostics. A scope that is part of the key changes the `roots` component. Existing logs were produced by the previous code and retain its diagnostic interpretation. The cache key and artifact selection algorithms are unchanged.

The language-neutral fixture compares two relocated views with the same portable inputs, a real-path scope, and an additional output scope. Python hashlib verifies the scope component, and the existing Python key recomputation verifies build-script key parity. Both complete suites passed, with 9 tests and 81 assertions. Both production TypeScript entry modules also loaded through the repository tool runner. The live release and prototype jobs remain on their held source.
