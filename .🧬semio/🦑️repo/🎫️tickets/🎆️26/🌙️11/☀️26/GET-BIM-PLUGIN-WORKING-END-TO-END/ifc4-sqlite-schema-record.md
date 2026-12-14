# IFC4 SQLite FILE_SCHEMA record

The private handoff checks the issued IFC4 inner schema aggregate, funds its outer record, closes the proof and nested source owners, acknowledges the source cursor, then publishes header ordinal 2 and checks the receiver advanced to 3.

Manifest SHA-256: 0e398dc90d8317d7fc8ea2573b4a8bd2591aa3278f79cf0e0049b1a447591550. Fixture successor: e5853e3d1ca4e9a195b8dcabd907cfb22f79da5d963ca7de71c844f58067ed35. Both are private. Rustfmt passed; no Rust compilation was run. The fixture uses placeholder earlier records, not a fully integrated header.

The independent verify-ifc4-sqlite-name-record.py oracle passes IfcOpenShell validation of all three sections and schema nesting. The real combined-header orchestration and paged snapshot/registration handoff remain open.
