//! 📏️ Generation2d artifact — its runtime definition and declaration over the layer crates.

#![allow(clippy::result_large_err)]

//#region 🔖️Declaration
/// 🧾️ Defines s.generation2d's immutable runtime capability leaves.
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    use semio_plugin::{ArtifactCapability, ArtifactCapabilityKind, ArtifactDefinition, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactLocale, ArtifactLocalization};
    ArtifactDefinition::new(ArtifactIdentity::parse("s.procedural.generation2d")?)
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.schema.artifact")?, ArtifactCapabilityKind::schema())
                .descriptor(b"s.procedural.generation2d")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), "s.procedural.generation2d")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.inference.evaluation")?, ArtifactCapabilityKind::inference())
                .descriptor(b"s.procedural.generation2d.evaluation")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), "s.procedural.generation2d.evaluation")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.inference.artifact")?, ArtifactCapabilityKind::inference())
                .descriptor(b"s.procedural.generation2d.inference")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), "s.procedural.generation2d.inference")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.native")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.procedural.generation2d@1/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::dialect(), "s.procedural.generation2d@1/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.svg")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.svg@1.1/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*17:s.stdio.svg@1.1/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.png")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.png@1.2/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*17:s.stdio.png@1.2/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.json")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.json@rfc8259/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*22:s.stdio.json@rfc8259/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.dxf")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.dxf@r12/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*17:s.stdio.dxf@r12/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.dwg")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.dwg@ac1018/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*20:s.stdio.dwg@ac1018/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.pdf")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.pdf@1.4/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*17:s.stdio.pdf@1.4/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.composer.txt")?, ArtifactCapabilityKind::composer())
                .descriptor(b"s.stdio.txt@utf-8/*")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::composition_route(), "29:s.procedural.generation2d@1/*19:s.stdio.txt@utf-8/*")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.codec.document")?, ArtifactCapabilityKind::codec())
                .descriptor(b"generation.2d:generation2d")?
                .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::codec(), "generation.2d")?)?
                .claim(ArtifactIdentityClaim::codec_extension("generation.2d", "generation2d")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.localization.en")?, ArtifactCapabilityKind::localization())
                .descriptor(b"2D Generation")?
                .localization(ArtifactLocalization::new(ArtifactLocale::parse("en")?, "2D Generation")?)?,
        )?
        .capability(
            ArtifactCapability::new(ArtifactIdentity::parse("s.procedural.generation2d.localization.de")?, ArtifactCapabilityKind::localization())
                .descriptor(b"2D Generierung")?
                .localization(ArtifactLocalization::new(ArtifactLocale::parse("de")?, "2D Generierung")?)?,
        )
}

/// 🔖️ Assembles s.generation2d's typed runtime declaration from its own leaves.
pub fn declaration() -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    declaration_from(definition()?, &[])
}

/// 🧩️ Assembles the declaration from `definition` and the composer rows a composition root adds on top of this
/// artifact's own leaves (each row's capability must be in `definition`).
pub fn declaration_from(definition: semio_plugin::ArtifactDefinition, composers: &[&'static [semio_plugin::io::ComposerEntry]]) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let builder = semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(semio_s_artifact_procedural_2d_model::generation2d_artifact_schema_descriptor())
        .snapshot_inference::<semio_s_artifact_procedural_2d_model::inferences::Generation2dInference, _>(semio_s_artifact_procedural_2d_model::inferences::generation2d_artifact_inference_descriptor())
        .snapshot_inference::<evaluation_inference::Generation2dEvaluationInference, _>(evaluation_inference::generation2d_evaluation_inference_descriptor())
        .composers(semio_s_artifact_procedural_2d_io::io_registry::entries());
    composers.iter().fold(builder, |builder, rows| builder.composers(rows)).document_codec::<semio_plugin::EditorApp<semio_s_artifact_procedural_2d_editor::Generation2dPlayApp>>().try_build()
}
//#endregion 🔖️Declaration

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/👁️evaluation/🦀️.rs"]
pub mod evaluation_inference;
