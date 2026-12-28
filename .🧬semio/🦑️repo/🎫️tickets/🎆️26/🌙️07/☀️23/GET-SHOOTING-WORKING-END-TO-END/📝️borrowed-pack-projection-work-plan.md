# Borrowed Pack funded projection plan

## Turn schema

Each source-dependent turn declares an ordered list of selections, each comprising a view path or a key path plus index. Its work quote is the checked sum of the intrinsic cursor work, child work, and the source-provided demand for every selected projection. A selection does not read the source. The projection uses the funded view/key port and may settle below its quote; a denied selection settles zero. A short aggregate grant leaves source calls, output, and cursor unchanged. Source identity remains bound to the issued original.

When later selections depend on an earlier source value, split the operation into cursor turns carrying only owned bounded metadata; never retain a borrowed view across turns. Quote each stage from its selected paths. Comparison and chunk bytes stay subject to their existing byte and depth grants.

## Coverage matrix

The schema covers current-frame views in Discover and Body; child selections and record/table rows; key selections; symbol locators in Hash, Probe, Find, Merge, Select, symbol emission and expression lookup; multiple wire members; expression-source and chunk emission. Empty, equal, missing, unsorted and repeated paths are distinct ordered selections.

## Regression vectors

For a source demand of 3 that settles 2, single-view quote is intrinsic work plus 3. A grant one below the quote makes zero calls and no progress; the exact grant allows the funded call and returns the unused unit. For two projections the quote includes both ordered demands even if their paths coincide. Exercise source failures, wire member absence, and unchanged canonical output across ordinary and priced sources. Existing store export test supplies the nonzero-price end-to-end vector; an independent neutral roster must compare ordered selections and checked sums.

The shared value cursor was concurrently modified after the initial audit. Identify that writer and integrate their in-progress funded cases before editing.

## Implemented in shared work-in-progress

Probe and Find now preflight both known symbol selections and use their funded text views; candidate-before-note in Probe and note-before-candidate in Find preserve authored read order. Merge comparisons and Select/Symbols/SymbolBytes use the same funded symbol selection helpers. An early source-aware work preflight denies short grants before the cursor or output is changed. The shared global gate stays until the remaining owners complete Discover, Expression, Body and chunk replay. All edits to the common cursor used read-before-write SHA checks.

The strict priced-source regression consumes the existing portable record, table, map, statements and Wire byte corpora and a new work-law JSON fixture. Its source refuses unfunded view and key access and charges 2 against a quote of 3; it tests insufficient and exact work at every event, and requires a two-projection quote 7 settling 5. Rust regression is not yet run: the shared owner still refers to a not-yet-defined trait method, and full phased funding is in progress. Independent Bun evaluation of both work-law vectors passed, run `20261228T120240268Z-43890-6lmzgc`.

## Body and expression integration

Body has a four-selection fixed-stack plan covering views, keys, symbol locators and Wire members. It quotes each source selection, prepares them under funded ports, validates record/table identities before dependent reads, and feeds the original Body via an ordered prepared-view adapter. Table fallback now reuses the already validated row IDs. The strict priced test additionally consumes all nine portable expression AST cases. The root coordinator integrated the shared phase dispatch; chunk replay and source-turn work are peer-owned.

Read-only integration scan found no actual direct source access outside the prepared Body adapter; the document and chunk paths remain subject to the focused compiler and byte-oracle tests. A discovery depth boundary and direct document short-grant concern were reported to the coordinator. The first targeted Cargo test was launched by the coordinator, session 64957; no Rust pass is asserted yet.

The existing independent byte-oracle suite passed for the expression corpus (including mathjs evaluation) and Map/Statements/Wire (2 tests, 18 assertions; `20261228T121332695Z-71193-5m7kt2`), and the neutral canonical record/table symbol order and binary64 corpus (1 test, 34 assertions; `20261228T121347871Z-71906-b1k0a7`). The first oracle command was rejected before execution for a missing `./` path prefix (`20261228T121326154Z-70781-tl5dfi`); the corrected scoped command passed. These checks verify the neutral oracles, not the unrun Rust implementation.

The later integrated source supersedes the earlier gate note: the coordinator replaced the cursor-wide rejection with funded Discover, Expression and Body dispatch; chunk replay also uses its funded source port. A static scan found Body's direct-looking calls only behind the ordered prepared-source adapter. Discovery logical-depth handling and the direct document short-work preflight were corrected by their respective owners. These statements describe the current code, not a passed Rust build.
