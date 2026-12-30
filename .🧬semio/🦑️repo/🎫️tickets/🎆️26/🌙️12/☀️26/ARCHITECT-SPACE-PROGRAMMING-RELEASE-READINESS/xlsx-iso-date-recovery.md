# XLSX ISO date owner and draft-tree test mount

The live vocabulary mounts the 6,800-byte ISO date owner at schema/🗣️vocabulary/📅️iso-date/🦀️.rs. Capture /Users/ueli/.l/3f08/c/202ae2720ab6 contains identical bytes. Earlier inspected retained cuts did not contain the owner. Its source is a bounded Gregorian date/time parser with 1900 and 1904 serial conversion. The active release capture must establish compilation; source presence alone does not.

The fixture's nine valid cases were independently evaluated for both epochs with Luxon: 18 projections passed using repo tools exec --light bun and iso-date-oracle.mjs. This checks the neutral fixture against Luxon, not execution of the Rust owner or invalid-case behavior. The optional openpyxl oracle could not run because openpyxl is unavailable.

The isolated Rust owner law was submitted through the governed native tool, but admission requested 3,584 MB while the release was active. It was cancelled instead of competing for resources: receipt 20261228T054317132Z-24484-cl9siw, exit 130. Therefore native owner execution remains unverified.

A scoped repository limits inventory reported no missing production paths for vocabulary, model, and physical codec. Vocabulary production was 245,523 / 262,144 bytes and 30 / 32 files; its test unit exceeds the line limit at 5,051 / 4,000. Model production was 231,284 bytes, with test unit 3,982 / 4,000 lines. These are source-boundary results, not native compilation.

The draft-tree test mount pointed three parent directories up, resolving to the base root instead of editor. It now points to ../../draft-tree-tests.rs, the existing authored editor fixture. This test-only correction occurred after the active immutable release capture.

After the correction, the targeted repo limits command exited 0 with zero over-limit findings: base test source lines peak at 3,972 / 4,000; mounted-store source bytes peak at 242,389 / 262,144. The corrected relative path independently resolves to the existing file. This check is not a native test.
