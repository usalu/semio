//! 🧬️ `nest3d` artifact schema: the persisted packing problem is the artifact; solving is an inference over it.

use crate::schema::snapshot::Nest3dSnapshot;
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧬️ The persisted facet of `s.nest.nest3d`.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.nest.nest3d")]
pub struct Nest3dArtifact {
    #[state(artifact)]
    pub snapshot: Nest3dSnapshot,
}

/// 🧬️ Descriptor for `s.nest.nest3d`; the JSON Schema leaf of each facet is normative.
pub fn nest3d_artifact_schema_descriptor() -> ::semio_framework_schema_registry::ArtifactSchemaDescriptor {
    ::semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.nest.nest3d",
        artifact: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
        snapshot: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("📸️snapshot/🦀️.rs"), typescript: include_str!("📸️snapshot/🟦️.ts"), graphql: include_str!("📸️snapshot/🔗️.graphql"), json_schema: include_str!("📸️snapshot/🔣️.json"), proto: include_str!("📸️snapshot/🛰️.proto") },
        diff: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("🔺️diff/🦀️.rs"), typescript: include_str!("🔺️diff/🟦️.ts"), graphql: include_str!("🔺️diff/🔗️.graphql"), json_schema: include_str!("🔺️diff/🔣️.json"), proto: include_str!("🔺️diff/🛰️.proto") },
        mutations: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("🧬️mutations/🦀️.rs"), typescript: include_str!("🧬️mutations/🟦️.ts"), graphql: include_str!("🧬️mutations/🔗️.graphql"), json_schema: include_str!("🧬️mutations/🔣️.json"), proto: include_str!("🧬️mutations/🛰️.proto") },
    }
}
