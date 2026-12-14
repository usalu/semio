# IFC4 indexed model handoff

The private model receiver takes the paged row collection and ID index together, verifies every row ID maps to its source ordinal in bounded turns, and exposes a shared row view and paid indexed lookup. Manifest: 11542bdf3dae586a1977211f65a6213a1a47bfdbfe649cfa38b4e3514cc7a1a8; empty-index test successor: 4cc9d3067012192817d6f416320964d15c8a9e51234d3298a7952525c77dc032.

The SQLite collection receipt/split successor is dedbdd614b5e9c075711298903810fb99097e962a62c2c07ced2e027dc96f4bb. Scoped no-copy handoff: 686d66ce8881acfb47898e82c40c351e8fb5ab4bd1bf25f49a46b21ea7cc5518. The complex-row-to-model replay successor aaa703e2b5604b4feb2eebf3e6f9d005f3298595577443dccc3927455d507df4 exercises its intended paid owner flow.

All Rust candidates are rustfmt checked only, with no compilation or native execution. The independent verify-ifc4-sqlite-complex-order.py SQLite oracle confirms that count equality alone does not certify swapped ID mappings. The installed IfcSnapshot, schema, serializers, native registration and complete row values remain unmigrated.
