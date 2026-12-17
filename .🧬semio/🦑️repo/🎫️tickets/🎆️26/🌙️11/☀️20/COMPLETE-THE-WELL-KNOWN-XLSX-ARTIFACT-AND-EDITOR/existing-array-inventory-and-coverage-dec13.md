# Existing Worksheet Array Inventory and Coverage

The existing-array path now has a source-bound worksheet inventory. It validates every original array rectangle before delivering any group. A malformed later group blocks an earlier valid-looking group from reaching the count or authoring path. The validator releases its first-pass scratch before opening the bounded group-delivery pass. This uses the same two-pass strategy as workbook formula inventory and avoids an extra retained copy of all physical group records.

A delivered group remains held through rectangle count, query close, outcome settlement and exact acknowledgement. The count actor checks the same inventory owner, physical path, coordinates, bounds, original Source, packet and worksheet lease before each transition. It can classify full or partial scalar coverage without counting cells covered by incoming arrays. Those incoming arrays still require their own ordering and overlap rules.

The packet coordinator now lazily admits coverage indexes for the first group that needs a query. Further groups reuse the ready indexes. A query cannot start against partially built indexes, and coverage preparation refuses a live or closing query. The original packet keeps ownership of the shared indexes for its normal paid close.

## Evidence

- `20261213T062442406Z-65956-7hzarf` passed seven direct Rust tests. They compile the staged inventory and coverage-aware actor together with the actual overlap sweep and scratch allocation code. The worksheet enumerator, packet effects and Store scheduler are modeled. The joined cases count two different groups through one coverage build, check full and partial outcomes, refuse a changed acknowledgement, and verify a later overlapping group produces no visible inventory.
- The same run independently verified five inventory cases with OpenPyXL rectangle membership, including a shared corner, singleton, disjoint rows and a late overlap.
- The original count actor's separate fixture passed five tests, including wrong original group, interrupted receipt recovery, typed query failure, and cancellation before query admission. [Count actor evidence](bound-array-count-actor-dec13.md)
- The ready-or-build coverage operation and its registered native allocator-backed test are installed in the isolated FE overlay. Their exact preimages and hashes are in `🗑️generated/paste-existing-array-inventory/overlay-sources.json`. The Store-bound group inventory and joined count actor remain staged and await a managed build. No live shared product files were changed.

## Remaining integration

Connect the guarded worksheet group branch to the staged inventory and counting lifecycle in the reserved dispatcher. A full-group decision must mint a private source-bound receipt before it can move row-major values into `ReplaceArrayCells`. Partial and singleton decisions must retain canonical semantics. Native dispatch, atomic Store publication, save, independent reopen and history remain unverified.
