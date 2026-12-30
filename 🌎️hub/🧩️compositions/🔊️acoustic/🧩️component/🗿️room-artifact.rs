//! 🗿️ Registers the Acoustic room's authored snapshot and mutation codec.

use super::room_codec::{AcousticMutation, AcousticSnapshot};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_schema_registry::{ArtifactSchemaDescriptor, FacetLeaves};
use semio_plugin::app::{
    ArtifactCapability, ArtifactCapabilityKind, ArtifactDeclaration, ArtifactDefinition,
    ArtifactDefinitionError, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace,
    ArtifactLocale, ArtifactLocalization,
};

const KIND: &str = "s.acoustic.room";
const DOCUMENT_SCHEMA: &str = "acoustic.room";
const SNAPSHOT: &str = include_str!("🧬️schema/📸️snapshot/🔣️.json");
const MUTATION: &str = include_str!("🧬️schema/🎮️mutation/🔣️.json");
const DIFF: &str = include_str!("🧬️schema/🔀️diff/🔣️.json");
const CODEC: &str = include_str!("📦️room-codec.rs");
const DOMAIN: &str = include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/room-domain.mjs");

fn facet(rust: &'static str, typescript: &'static str, json_schema: &'static str) -> FacetLeaves {
    FacetLeaves { rust, typescript, json_schema, graphql: "", proto: "" }
}

/// 📘️ Describes the persisted room state and codec to Semio's artifact registry.
pub(super) fn declaration() -> Result<ArtifactDeclaration, ArtifactDefinitionError> {
    let schema = ArtifactCapability::new(
        ArtifactIdentity::parse("s.acoustic.room.schema")?,
        ArtifactCapabilityKind::schema(),
    )
    .descriptor(SNAPSHOT.as_bytes())?
    .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), KIND)?)?;
    let codec = ArtifactCapability::new(
        ArtifactIdentity::parse("s.acoustic.room.codec")?,
        ArtifactCapabilityKind::codec(),
    )
    .descriptor(SNAPSHOT.as_bytes())?
    .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::codec(), DOCUMENT_SCHEMA)?)?
    .claim(ArtifactIdentityClaim::codec_extension(DOCUMENT_SCHEMA, "acoustic")?)?;
    let mut definition = ArtifactDefinition::new(ArtifactIdentity::parse(KIND)?)
        .capability(schema)?
        .capability(codec)?;
    for (id, locale, text) in [
        ("s.acoustic.room.localization.en", "en", "Acoustic Room"),
        ("s.acoustic.room.localization.de", "de", "Akustikraum"),
    ] {
        definition = definition.capability(
            ArtifactCapability::new(ArtifactIdentity::parse(id)?, ArtifactCapabilityKind::localization())
                .descriptor(text.as_bytes())?
                .localization(ArtifactLocalization::new(ArtifactLocale::parse(locale)?, text)?)?,
        )?;
    }
    let snapshot = facet(CODEC, DOMAIN, SNAPSHOT);
    ArtifactDeclaration::builder(definition)
        .schema(ArtifactSchemaDescriptor {
            id: KIND,
            artifact: facet(include_str!("🗿️room-artifact.rs"), DOMAIN, SNAPSHOT),
            snapshot,
            diff: facet(CODEC, DOMAIN, DIFF),
            mutations: facet(CODEC, DOMAIN, MUTATION),
        })
        .document_codec_bare::<AcousticSnapshot, AcousticMutation>(
            DOCUMENT_SCHEMA,
            Dialect { artifact_kind: KIND, standard: StandardId("1"), subset: SubsetId("*") },
        )
        .try_build()
}
