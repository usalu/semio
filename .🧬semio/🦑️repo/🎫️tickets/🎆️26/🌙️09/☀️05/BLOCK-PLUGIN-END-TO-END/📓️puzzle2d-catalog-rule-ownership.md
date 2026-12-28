# Block 2D catalog rule ownership

Block's live and portable catalog outputs mark a complete Block catalog and identify its owner by the authored node-kind ID. Existing broad Puzzle catalog fragments still merge their ambient relations by endpoint pair. An authored rule is addressed by its catalog and rule ID. Puzzle can therefore keep two authored rules with the same endpoints from the same catalog or across different catalogs, including catalogs that reuse a literal rule ID.

Puzzle processes one incoming or stale rule at a time. Reimport brings one owner's ordered rules up to date, including endpoint and direction changes, and removes that owner's stale rules. An empty compatibility collection clears its owner's rules. Other catalog and board rules remain available to the placement solver. Puzzle's direct reverse bridge selects the chosen catalog's rules and applicable ambient rules. Authored identity changes use structural edits to keep list keys valid during undo and replay.

## Evidence

- Live and file catalog Rust source probe passed in `20261228T114839831Z-57688-jqxa6j`. It compiles the actual serializer, JSON decoder, importer planner, and key framing with Semio's cached value libraries. It checks same-pair rules, identical rule IDs across catalogs, unchanged reimport, endpoint revisions, owner-local deletion, and Unicode keys across multiple chunks. The portable and live proof uses the shared neutral case.
- Puzzle 2D schemas and SQLite passed 83 tests and 2,989 assertions in `20261228T114917830Z-64965-x1j0rc`. Strict TypeScript passed in `20261228T114917830Z-64966-9fqm27`. GraphQL and protobufjs resolve the new key fields. Ajv rejects incomplete keys and SQLite retains every owning catalog and rule ID in ordinal order.
- Graphology completed 24 catalog-vector assertions in `20261228T114935142Z-68517-cr6fj4`. Its focused withdrawal vector starts with two catalogs sharing the same pair and rule ID, then removes only the addressed catalog's rule. The independent Python adapters were updated and parsed. The full harness still awaits build capacity.
- The mounted Puzzle editor regression `20261228T114453736Z-12280-tzwtsl` covers two catalogs, repeat import, reorder and revision, clear, undo and redo. Funded native list apply `20261228T113326266Z-90503-nk05b5` and direct hub tests also await compiler capacity. The current runnable Pages package is still the previously verified receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`.

Shared handle-kind definitions still merge globally by handle-kind ID. Two catalogs with overlapping handle-kind IDs can preserve their rule records, while their distinct handle-kind labels and presentation still require their own provenance.
