# Block2D presentation in Puzzle2D

Block2D now publishes the authored shape, radius, width, height, color and icon kind in the catalog fragment. It also publishes authored handle template IDs, the node label, description and unit. Puzzle2D validates the geometry on receipt and stores it on the catalog kind, so a catalog-only board can return it through the Block2D hub without placing a node first. Template IDs are kept in the catalog. Each placed node receives its own handle instance IDs so that multiple copies remain independently connectable. The palette uses the merged catalog and includes geometry in the drag payload. Add Node, brush previews, drop previews and fill consume the catalog dimensions.

The snapshot and mutation schema surfaces carry the optional presentation record. SQLite uses native text plus IEEE 754 bit and class columns, with a presence flag distinguishing an absent presentation from a present empty one. The reader rejects geometry hidden behind a false presence flag. The artifact Protobuf schema also had duplicate declarations for two existing enums. Keeping the same enum definitions as the snapshot and mutation schemas made the artifact schema independently parseable.

## Verification

- The neutral test first failed at the JSON schema boundary in run `20261228T104516459Z-61582-begha1`.
- The production Rust Block serializer, Puzzle import functions and board catalog projection matched the fixture and independent Python expectations in run `20261228T105458467Z-82302-jjka9z`. The harness uses the compiled Semio JSON library and stand-in artifact records for the isolated import path. It checks Unicode handle identity, exact dimensions, icon, color, identity fields and rejection of malformed dimensions.
- The SQLite and schema suite passed 79 tests and 2,949 assertions in run `20261228T105704366Z-87213-lfmzsi`. It includes Ajv validation, SQLite queries and round trips, and GraphQL and Protobuf checks on all three public schemas. Rust parse checks, strict TypeScript and scoped whitespace validation passed in `20261228T105727355Z-88802-8q4zux`.
- The managed native lane `20261228T105509476Z-82693-xuas76` waits for the earlier Puzzle2D catalog test. The browser build is waiting for host memory admission. The current Pages artifact predates this work.

## Remaining integration

The browser release still needs a mounted 2D test that imports this authored block over the actual media route, places it through the palette and brush, and exercises undo and redo. Full metadata parity still needs variant, attributes, authors and compatibility-rule identity. Standalone Puzzle2D catalog file import and export remain separate work.
