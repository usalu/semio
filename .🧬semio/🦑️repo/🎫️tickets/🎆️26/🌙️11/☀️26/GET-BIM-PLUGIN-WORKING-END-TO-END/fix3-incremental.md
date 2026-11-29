# Fix 3: incremental update after `delete curtain_wall_types/cwt-1`

## Root cause
Not an inference or dirty-set gap. The test helper `between` (dirty `🧪️tests/🔬️unit/🦀️.rs`) built the diff by iterating only the collections present in the AFTER snapshot's JSON. `ModelSnapshot` skips empty collections when serialising (`skip_serializing_if = "RetainedOrderedMap::is_empty"`), and `cwt-1` is the only row of `curtain_wall_types` in the house. After the delete the collection is absent from the JSON, so the `Deleted` entry was never emitted: the session got an empty diff for a changed snapshot (violating the DiffRegions law), was gated/carried everything, and kept the old layout, solid, quantity, linework and the missing dangling-type diagnostic. That matches the observed symptoms exactly (everything downstream of cw-1 stale, everything else equal).

Verified by reading: `dirty::touched` (`CurtainLayout` -> `element` -> `type_of` -> `curtain_wall_types/cwt-1`), `curtain_layout::dependency` (type grids/panel), solid/host/quantity/diagnostics dependencies (`dep_types` of the storey diagnostics, `RefCurtainWallType`) all read the type and are in the dirty closure for a real `curtain_wall_types/cwt-1` region. The same single-row gap hit every sibling type collection with one row.

## Change
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🎯️dirty/🧪️tests/🔬️unit/🦀️.rs`: `between` iterates the union of the collections of both snapshots; the temporary `session.report()` in the assertion message is removed.

No implementation change was needed; the harness was wrong (the diff the test fed the session was incomplete), so the production code is untouched.

## Unverified / bless
Not built or run (no cargo allowed). The soundness test also uses `between`, so it now also sees deletions of sole rows; if it reports a new gap it is a real dirty gap to fix in `🎯️dirty/🦀️.rs`. No committed export needs blessing.
