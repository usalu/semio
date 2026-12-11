# Guest Original Paging

The schema describes four typed effects: Open includes document id, link and expected BLAKE3; Poll, Read and Close name the retained owner. Each request receives one little-endian typed receipt; page payloads are capped at 16384 bytes before allocation and malformed or trailing data is rejected. Receipt variants cover pending progress, opened metadata, page, missing, closed and typed failures. Guest Host wrappers register each effect through the existing per-instance SharedRequestReceiver.

WIT schema and guest/native conversion, WIT retained-allocation accounting, TypeScript Effect shape, and exhaustive effect classifications were extended. The neutral corpus has valid and refused byte records. The independent Node Buffer decoder plus third-party Ajv fixture validation passed; Rust fixture and full WIT/native checks remain unexecuted behind host-capacity constraints.

The shell scheduling and ProgramBridge completion work is owned by a separate agent; the retained guest work's Send submission port is owned by the root. This note does not claim either integration is complete.
