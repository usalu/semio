# IFC4 SQLite Entity Page Custody

Private delta ccd7906d2a403a777d3c648ee1f83543a28d07dc847537e45566396aa2fdc245 and lookup guard 5f0096633d750ef9cdde98c4f5bde524fccc85f2a88f1ae677840bf874ef3633 depend on entity extent receipt 980b1e240a36ae6f9885b754e652d5682143909493246e4dc2e3ee6b7d3d293b and row issued receipt 8f2be1c7841993289e16867b16f8f8de00f8cc859d730e5de25a282e92d02ee7. The private owner accepts source-ordered simple row receipts in paid pages, checks duplicates incrementally, requires the row owner to close and source cursor to acknowledge before settlement, and provides paid ID lookup. Its transferred output must remain in the same slot during replay.

Duplicate detection scans prior rows, making construction quadratic; lookup is linear. A funded keyed index remains necessary for the final performance target. Header, complex and nested entities, actual IfcSnapshot representation, normal decoding and registration remain outside this prerequisite.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-entity-pages.py passed for ordered IDs, found and absent lookups and duplicate data. The Rust fixture connects one staged simple row under denied turns and was syntax-checked only.
