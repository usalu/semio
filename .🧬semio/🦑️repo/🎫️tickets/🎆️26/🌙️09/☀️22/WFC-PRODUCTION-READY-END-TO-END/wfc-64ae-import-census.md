# 64ae WFC selected source dependency census

For held cut `64ae56732c15`, the `wEnj03e` release unit graph selects 90 unique WFC artifact, plugin and Hub library package roots. The native source-closure reader returned 861 non-mirror source files. A lexical scan compared external `semio_*::` references against each package’s normal Cargo dependency keys.

The production candidates were the compiler-confirmed Grid2D v1 missing direct crate references `semio_s_artifact_stdio_png` and `semio_s_artifact_wfc_grid2d_raster`. The PNG import is in `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖼️tile-image/🦀️.rs:9`. Remaining lexical candidates were test-only references to the async test macro, allocator or engine oracle.

At 23:23 UTC the guest Cargo JSONL had exactly two error groups, both Grid2D v1 E0433: one PNG and 14 raster diagnostics. This is a bounded lexical and source-closure audit, not a compiler pass; inline conditional code and macro expansion limit what it proves. Command receipts: `20261229T232248867Z-9739-y7by76` and `20261229T232303259Z-10115-qpj1eh`.
