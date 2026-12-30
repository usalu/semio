# Glyph shelf reservation

The referenced shelf owner was absent. Restored a pure checked reservation using the prior captured packing layout: two-pixel shelf spacing, wrap to x=1 and advance by row height plus two. It checks lengths, arithmetic and atlas bounds before the caller writes pixels or changes shelf state, and exposes the caller-required refusal variants.

Seven language-neutral vectors cover placement, row wrap, full atlas, empty glyph, malformed bitmap, RGBA and short atlas; SQLite independently confirms their expected placements. Rust unit tests read the same vectors and cover coordinate overflow, but were not run: repo test-file routes to the full text crate whose two sibling test modules are currently absent. Production compilation remains unverified.

A pinned rustc harness was prepared against the production module, but capacity admission waited over one minute and it was cancelled just as admitted. Rustc emitted only dead-code warnings before cancellation and did not produce an executable; the real Rust vector run remains unverified. The seven-vector SQLite oracle passed again. The generated harness source was removed.
