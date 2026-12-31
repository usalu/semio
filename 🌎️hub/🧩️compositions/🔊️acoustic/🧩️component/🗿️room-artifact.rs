//! 🗿️ Registers the Acoustic room's authored snapshot and mutation codec.

use super::room_codec::{AcousticMutation, AcousticSnapshot};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_schema_registry::{ArtifactSchemaDescriptor, FacetLeaves, SchemaExport, ScopeSchemaExports};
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

const ROOM_SCENE: &str = include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.schema.json");
const ROOM_JOURNAL: &str = include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.schema.json");
const ROOM_ANALYSIS: &str = include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/simulation.schema.json");
const ROOM_CONTRACTS: &[SchemaExport] = &[
    SchemaExport { id: "scene", leaves: facet("", "", ROOM_SCENE) },
    SchemaExport { id: "journal", leaves: facet("", "", ROOM_JOURNAL) },
    SchemaExport { id: "analysis", leaves: facet("", "", ROOM_ANALYSIS) },
];

const fn facet(rust: &'static str, typescript: &'static str, json_schema: &'static str) -> FacetLeaves {
    FacetLeaves { rust, typescript, json_schema, graphql: "", proto: "" }
}

/// 📘️ Describes the persisted room state and codec to Semio's artifact registry.
pub(super) fn declaration() -> Result<ArtifactDeclaration, ArtifactDefinitionError> {
    let mut schema = ArtifactCapability::new(
        ArtifactIdentity::parse("s.acoustic.room.schema")?,
        ArtifactCapabilityKind::schema(),
    )
    .descriptor(SNAPSHOT.as_bytes())?
    .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), KIND)?)?;
    for contract in ROOM_CONTRACTS {
        schema = schema.claim(ArtifactIdentityClaim::schema_export(KIND, contract.id)?)?;
    }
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
        .io_entries(super::room_exchange::entries())
        .schema_documents(ScopeSchemaExports { scope: KIND, exports: ROOM_CONTRACTS })
        .document_codec_bare::<AcousticSnapshot, AcousticMutation>(
            DOCUMENT_SCHEMA,
            Dialect { artifact_kind: KIND, standard: StandardId("1"), subset: SubsetId("*") },
        )
        .try_build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_pack::snapshot::ArtifactPack;
    use semio_framework_value::{NativeDecodeControl, NativeEncodeControl};
    use semio_os_kernel::io::io_mechanism::{io_register, io_route, IoEntry, IoRunControl};
    use semio_os_kernel::io::io_schema::{IoFidelity, IoPayload};
    use semio_s_artifact_stdio_contract::carrier::identify::JSON;

    fn transfer(entry: &IoEntry, payload: &IoPayload) -> IoPayload {
        let mut accept = |_| true;
        let mut publish = |_| true;
        let mut decode = NativeDecodeControl::new(1024 * 1024, &mut accept);
        let mut encode = NativeEncodeControl::new(1024 * 1024, &mut publish);
        let mut control = IoRunControl::new(&mut decode, &mut encode, Default::default());
        (entry.run)(payload, &mut control).unwrap().value
    }

    #[test]
    fn acoustic_room_and_stdio_json_exchange_via_the_registered_carrier() {
        let room = super::super::room_exchange::entries();
        let json = semio_s_artifact_stdio_json::carrier_entries();
        io_register(room).unwrap();
        io_register(json).unwrap();
        let native = Dialect { artifact_kind: KIND, standard: StandardId("1"), subset: SubsetId("*") };
        for (from, into) in [(native, JSON), (JSON, native)] {
            let route = resolve_ready(io_route(&from.into(), &into.into(), 2)).unwrap().value;
            assert_eq!(route.hops.len(), 2);
            assert_eq!(route.fidelity, IoFidelity::Semantic);
        }

        let initial = AcousticSnapshot::default();
        let bytes = initial.encode_pack_with(&Default::default()).unwrap();
        let text = transfer(&room[1], &IoPayload::Binary(bytes));
        let document = transfer(&json[0], &text);
        let returned_text = transfer(&json[1], &document);
        let IoPayload::Binary(pack) = transfer(&room[0], &returned_text) else {
            panic!("expected an acoustic room snapshot pack");
        };
        assert_eq!(AcousticSnapshot::decode_pack(&pack).unwrap(), initial);
    }
}
