//! 🗣️ Published Rust, TypeScript, GraphQL, JSON Schema and Protobuf artifact source.

/// 🧬️ The artifact facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const ARTIFACT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("../🦀️.rs"), typescript: include_str!("../🟦️.ts"), graphql: include_str!("../🔗️.graphql"), json_schema: process3d_artifact_json::JSON_SCHEMA, proto: include_str!("../🛰️.proto") };

/// 📸️ Canonical snapshot record and catalogue definitions.
pub const SNAPSHOT_RUST: &str = concat!(include_str!("../📸️snapshot/🦀️.rs"), include_str!("../📸️snapshot/🪚️machines-and-catalogs/🦀️.rs"), include_str!("../📸️snapshot/📐️document-records/🦀️.rs"));
