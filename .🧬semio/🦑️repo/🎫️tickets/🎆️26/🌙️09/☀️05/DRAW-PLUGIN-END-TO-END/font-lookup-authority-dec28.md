# Font substitution lookup authority

The Libertinus run failed on a GSUB chaining contextual lookup with flag 1. This RightToLeft bit pertains to cursive positioning, so it does not change GSUB glyph filtering. Substitution authority checks now accept it independently of IgnoreMarks (bit 8), while continuing to reject unimplemented lookup flags. The change covers top-level and nested application, context, ligature and substitution jobs.

The existing Libertinus regression compares every resulting outline against opentype.js. The registered focused run passed; the full font suite passed 21 tests with 8,932,648 assertions.

Reference: [OpenType lookup flags](https://learn.microsoft.com/typography/opentype/spec/chapter2).

Rust parity: matching guards exist in `🧵️shape/🧵️layout/🦀️.rs`, `🧩️context/🪄️apply/🦀️.rs`, `🧩️context/🦀️.rs`, `🔗️ligature/🦀️.rs`, and `🪄️substitute/🦀️.rs`. Native edits await coordination with the active retained-cut guest build.

Rust parity implemented via `FontLookup::supports_substitution_flags` and five existing guards. An exhaustive Rust unit test checks all 16-bit flag values. The equivalent TypeScript checks share `supportsSubstitutionFlags`; the Libertinus focused test passed again after consolidation. Native tests were not run while the guest build is active. The retained-cut candidate predates these Rust edits and requires a fresh candidate rebuild.
