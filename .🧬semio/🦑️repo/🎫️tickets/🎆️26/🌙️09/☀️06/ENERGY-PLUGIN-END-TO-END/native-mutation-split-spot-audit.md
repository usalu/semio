# Native mutation split spot audit

Compared the relocated plane and adjacency Rust production modules against cut `012ab7476870`. Their substantive changes are imports and use of the native crate's exported cursor macro. The lifecycle root publicly exports plane and adjacency, imports the native modules, and declares the direct framework dependencies used by the moved code. Sampled native row, scalar, custody and owned items imported by the moved code are public. Sampled trait implementations have lifecycle-local target types. A scan of the Energy subtree found no remaining references to the old `native_mutations::adjacency` or `owned::plane` paths.

No guaranteed cross-crate type, visibility, import or stale-path defect was found in this partial static audit. It does not establish that the complete selected graph compiles; no compilation was run.
