# Block2D catalog metadata round trips

Block2D includes the kind variant, ordered attributes and author credits in the live catalog and portable JSON catalog. Puzzle2D stores the same fields and returns them through the Block2D hub. Attribute order and repeated keys survive. An absent author email, icon or unit is distinct from an explicitly empty one. Handle kind names and labels are stored independently. A standalone block's spare handle kinds are retained even when its geometry uses none of them.

The hub takes presentation from the authored catalog kind. It derives presentation from a placed node only when there is no catalog kind to export. Rules for other kinds on a larger board are left out of the selected block. The incoming catalog merge reads the typed Puzzle2D snapshot directly and avoids projecting and decoding the existing document JSON.

## Verification

- The storage regression failed against the earlier schema in run `20261228T111332077Z-51751-73ar0k`.
- SQLite round trips preserved the literal variant, duplicate attributes, distinct handle name, absent icon and author email, and empty unit and author email. The Protobuf model independently encoded and decoded the same metadata on all three public schemas. The storage and schema suite passed 80 tests and 2,960 assertions. Strict TypeScript, Rust parse checks and scoped whitespace validation passed in `20261228T112020839Z-98795-oqs62d`.
- The isolated live and portable Rust transfer checks matched the neutral fixture and Python expectations for the emitted metadata and the decoded author, attribute and handle rows in `20261228T112020856Z-98794-1tpedx`. The harness uses the production serializer, import functions and Semio JSON implementation with stand-in artifact records.
- Managed native routes and mounted tests remain queued. Local browser build sessions were still live under memory admission. A new fleet query failed with a sealed `bun.lock` partition mismatch. The current Pages publication remains the verified runnable build.

## Remaining catalog ownership

Puzzle2D still needs to retain each compatibility rule's authored ID and distinguish the unused handle kinds belonging to one block after several catalogs are merged into one board. The rule ID requires snapshot, wire, SQLite, replace and inverse coverage so undo and redo preserve the authored identity.
