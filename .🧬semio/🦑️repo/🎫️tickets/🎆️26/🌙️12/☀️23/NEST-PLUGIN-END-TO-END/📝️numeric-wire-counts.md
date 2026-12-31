# Numeric count wire values

Both Nest editors now accept exact integral decimal or scientific representations from numeric inputs using string normalization and the target integer parser. Fractions, non-finite values and overflow are rejected. Extracted source tests passed for both parsers; full app builds are coordinated separately.

The shared `numeric-wire-counts.json` fixture includes the browser spelling, rejected fractions, both integer widths, u32/u64 overflow and a value above the IEEE 754 safe-integer boundary. Decimal.js passed all sixteen cases independently. The larger extracted-source rerun was held by the repository’s 3,584 MB Rust reservation, so that extra reservation was released for the end-to-end rebuild. The two original extracted source tests had completed.

The standalone fixture now resolves the repository-selected rustc through rustup and uses a separate 512 MB repo capacity grant with a cross-platform executable name. The 06:20 run passed the Decimal.js oracle again and reached native capacity admission. The disk guard refused the Rust run with 12.66 GiB available against its 13.5 GiB floor. This attempt adds no Rust assertions to the previously successful parser-unit evidence.

The 06:27 UTC managed run completed successfully after the idle compiler cache cleanup. One rustc invocation exercised the extracted 2D and 3D parser functions and the original 3D diagnostic wrapper in separate Rust modules. Both passed all 16 shared cases. Decimal.js independently matched all 16 expected results. This checks exact count parsing separately from the native Pages artifacts and the mounted live edit.
