# Block 2D handle-kind ownership in Puzzle

Two Block catalogs can supply the same logical handle-kind ID with different names, labels, colors, and default wires. The live manifest, portable catalog, direct hub, and Puzzle snapshot preserve the owning catalog. Reimport reconciles one owner's ordered definitions. Empty owned collections remove that owner's definitions. An unchanged catalog produces no edit.

Puzzle projects each owned handle definition into the board engine under its node kind. Existing and previewed handles, link inference, brush candidates, and fill resolve owner-specific style using an indexed lookup. A missing scoped wire falls back to the ambient wire for the same logical handle, then to the board default. The inspector and entity labels resolve names in the same scope. Snapshot replacement explicitly resets the board's catalog slices and compatibility state so stale definitions disappear after undo or a document switch. The board releases owned style records in bounded close steps.

## Verified

- Puzzle 2D schema and SQLite suite passed 85 tests and 3,007 assertions in `20261228T115610193Z-44577-2enaln`, including duplicate logical IDs under distinct owners and an invalid owner. Strict TypeScript passed in `20261228T115610179Z-44580-61mg8f`. An independent SQLite reader verified physical owner values and catalog order.
- Native source probe `20261228T120136131Z-9470-gv2m0c` compiled the live Block manifest producer, importer reconciliation with the actual paged handle list, owner-aware names and catalog projection, and explicit empty host updates. The neutral fixture checks overlapping IDs, non-overwriting reimports, reorder, stale and empty-owner removal, and ambient fallback.
- The [direct hub source probe](handle-owner-probe.md) verified owner selection, original ordering, unused owned definitions, and ambient fallback for referenced handles. It extracted the actual selection logic with typed stand-ins.
- The [board source probe](scoped-handle-render-report.md) passed in `20261228T120050519Z-190-dh9wkc`. It compiled scoped style ingestion and looked up color, scale, wire defaults, and brush connection rules using typed stand-ins. It did not exercise the WASM renderer or the real CSS parser.

## Remaining release checks

The mounted catalog import and undo/redo regression is queued in `20261228T114453736Z-12280-tzwtsl`. Native text round trip and the Block serializer regression are queued in `20261228T115917386Z-81941-179plw`. The native board retirement and direct-route tests require compiler capacity. The current runnable Pages package is still the previously verified receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`. The replacement Pages build is still in the local admission queue. The fleet reports its expected worker unavailable.
