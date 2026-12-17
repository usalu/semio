# Biscuit Joiner Archive Stage

`compose-biscuit-archive.mjs` now reads the mounted Grinder baseline directly and composes only 19 Biscuit wire, record, semantic and archive paths; no prospective Grinder edits remain. SQL ordinals 103/104 have 50/15 columns: 13 tool fields and three datum coordinates. The new recipe writer and reader are in the split live projection owner, and no pose row is admitted. The shared fixture `tableWidths` is the expected census.

`repo tools exec --light bun -- test <ticket>/staged-biscuit-archive.test.ts` passed one independent TypeScript round trip with real in-memory SQLite and 110 assertions: original and translated negative datum, all tool settings, no pose, foreign keys, and every physical table width against `tableWidths`. Composed Rust files pass pinned rustfmt parsing. The staged native both-encoding exact-word law has not been compiled or run.

The separate Biscuit replay candidate is outside this archive composer: it still anchors on `pub mod circular;`, whereas the current cut-planning split reexports `process3d_cut_plans::circular`; that candidate needs an independent rebase before any full composition. No live sources were changed.
