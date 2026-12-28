# Block 2D compatibility rule identity

Block's live catalog output, portable catalog file, and direct Puzzle bridge now carry authored compatibility rule IDs. Puzzle persists an optional ID in JSON, GraphQL, Protobuf, and SQLite. A sparse patch distinguishes unchanged, set, and clear, and an unnamed rule remains distinct from an explicitly empty ID. The reverse bridge preserves authored IDs and allocates deterministic, collision-free IDs for unnamed rules in the selected catalog.

An earlier catalog import planned a connect for an existing pair that Puzzle's connect operation skipped. A revised pair now produces an ordered disconnect and indexed reconnect within the same artifact edit. Reimporting an unchanged catalog publishes no mutation. The retained disconnect inverse recovers the original ID, flags, and index. The artifact edit reserves enough capacity for two operations for every admitted relation, plus the single catalog change.

The rule pair still serves as Puzzle 2D's identity for matching and editing compatibility. Two separate authored rules with the same ordered pair still collapse into one Puzzle rule, and multiple imported Block catalogs do not retain independent ownership of shared handle kinds. These cases require per-catalog ownership in addition to the effective compatibility relation.

## Evidence

- Red storage regression before implementation, repo run `20261228T112256004Z-17889-1k5xu8`.
- Bun schema and SQLite verification, 82 tests and 2,984 assertions, repo run `20261228T113440070Z-98748-gaxiai`. SQLite's independent reader verifies stored Unicode and SQL NULL. Ajv, GraphQL, protobufjs, and fast-json-patch verify public schema presence and sparse identity semantics. The Protobuf diff imports the artifact proto against the schema directory so shared types resolve.
- Isolated native source probe, repo run `20261228T113400463Z-94387-mp79nx`. It compiles Block's actual catalog serializer, Puzzle's actual rule decoder and planner, and checks exact string identity, unchanged reimport, and indexed replacement alongside the geometry and file-boundary cases. Its planner adapter records emitted operations.
- Strict TypeScript passed in `20261228T113440112Z-98750-ru7eb7`. Scoped diff whitespace checks and parsing for 72 affected Rust files passed in `20261228T113440085Z-98749-z9lhv6`.
- The mounted editor regression exercises import, no-op repeat, update, undo, redo, and placement. It remains queued in `20261228T110810418Z-18820-mnjsee`. The funded native diff cases remain queued in `20261228T113326266Z-90503-nk05b5`. The replacement Pages build is still in managed compilation. This report covers source changes. The existing runnable Pages receipt remains `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`.
