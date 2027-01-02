# Pattern opacity in Draw SQLite

`draw_fill_pattern` now has a nullable `opacity` reference to the existing exact `draw_scalar` representation. Rust and TypeScript writers and readers preserve the value independently for fill and stroke; absence remains SQL NULL and reconstructs absence. The strict Rust table shape includes the extra column. The shared fixture covers both absent, distinct values, zero and one; native test coverage is authored but unrun.

The independent Bun SQLite regression was red before the change with missing `p.opacity` (run `20270101T064434590Z-99470-i14nfy`), then passed four cases (run `20270101T064506357Z-39656-ro583t`). The schema table-column census passed (run `20270101T064512046Z-47241-zbg0hu`). Both pattern slots preserved all eight existing Binary64 words, including signed zero and NaN payloads, through independent SQLite (run `20270101T064543153Z-85819-gknbth`). No native build was started.
