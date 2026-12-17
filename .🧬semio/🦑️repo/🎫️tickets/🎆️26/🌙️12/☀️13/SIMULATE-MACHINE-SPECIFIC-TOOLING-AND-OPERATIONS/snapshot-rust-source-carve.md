# Process3D Snapshot Rust Source Ownership

The root artifact now publishes the ordered canonical snapshot root, machines and catalogues, and document records through the existing artifact-sources owner. Converter implementation bodies are excluded from this schema leaf; their native APIs remain untouched. TypeScript, GraphQL, JSON Schema and Protobuf facets retain their existing references.

The exact ordered 135,991-byte canonical concatenation was independently read from the owner include paths and matched byte for byte (SHA-256 990dbcc3157f3cdf35c1626db97e472760322e4e9505240e66cd61db6cb5919b). Existing 248,197-byte concatenation included three additional implementation files. Pinned rustfmt parsed both mounted sources.

The repository native and WebAssembly source analyzers report root 253,992 → 5,073 bytes, and artifact-sources 82,321 → 218,613 bytes. The separately composed Screw contract and CNC records add 5,981 bytes to the latter, projecting 224,594 bytes against the 262,144-byte limit. This projection does not include unrelated future changes. Native compilation was not run for this ownership-only change.
