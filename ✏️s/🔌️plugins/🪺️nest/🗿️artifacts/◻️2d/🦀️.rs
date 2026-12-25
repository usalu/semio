//! 🪺️ `semio-s-artifact-nest-2d`: irregular two-dimensional nesting as an event-sourced artifact.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_2d_v1::*;
pub use any::subset;

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs"]
mod any;

/// 🏅️ Standard `1` of `s.nest.nest2d` with its one subset.
pub fn standard<PA: ArtifactApps>() -> semio_plugin::app::declarations::StandardDeclaration<PA> {
    use semio_framework_artifact_reference::StandardId;
    use semio_plugin::app::declarations::{MediaDeclaration, StandardDeclaration};
    StandardDeclaration { id: StandardId("1"), media: MediaDeclaration { mimes: NEST_2D_MIMES, extensions: NEST_2D_EXTENSIONS }, subsets: vec![any::subset::<PA>()] }
}

/// 🌳️ The declaration tree root: the only registration channel of schema, io, viewer and editor.
pub fn artifact<PA: ArtifactApps>() -> semio_plugin::app::declarations::ArtifactDeclaration<PA> {
    use semio_framework_artifact_reference::ArtifactKindId;
    semio_plugin::app::declarations::ArtifactDeclaration { kind: ArtifactKindId::parse("s.nest.nest2d").expect("canonical nest2d kind"), localization: &[], standards: vec![standard::<PA>()] }
}

/// 🧾️ The app bounds of the declaration functions: one editor app and one viewer app.
pub trait ArtifactApps:
    semio_plugin::PluginApp
    + From<semio_plugin::app::VcsArtifactApp<semio_plugin::app::EditorApp<editor::nest2d::Nest2dEditor>>>
    + From<semio_plugin::app::VcsArtifactApp<semio_plugin::app::ViewerApp<viewer::nest2d::Nest2dViewer>>>
{
}

impl<PA> ArtifactApps for PA where
    PA: semio_plugin::PluginApp
        + From<semio_plugin::app::VcsArtifactApp<semio_plugin::app::EditorApp<editor::nest2d::Nest2dEditor>>>
        + From<semio_plugin::app::VcsArtifactApp<semio_plugin::app::ViewerApp<viewer::nest2d::Nest2dViewer>>>
{
}

/// 🧾️ The immutable runtime capability leaves of `s.nest.nest2d`.
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    use semio_plugin::{ArtifactCapability, ArtifactCapabilityKind, ArtifactDefinition, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactLocale, ArtifactLocalization};

    let rows: &[semio_plugin::ArtifactCapabilityRow<'_>] = &[
        ("s.nest.nest2d.standard.v1", "standard", "1", &[], None),
        ("s.nest.nest2d.standard.v1.profile.any", "profile", "any", &[], None),
        ("s.nest.nest2d.schema.artifact", "schema", "s.nest.nest2d", &[("schema", "s.nest.nest2d")], None),
        ("s.nest.nest2d.inference.artifact", "inference", "s.nest.nest2d.solve", &[("schema", "s.nest.nest2d.solve")], None),
        ("s.nest.nest2d.composer.native", "composer", "s.nest.nest2d@1/*", &[("dialect", "s.nest.nest2d@1/*")], None),
        ("s.nest.nest2d.grammar.1", "grammar", "nest.nest2d", &[("grammar", "nest.nest2d")], None),
        ("s.nest.nest2d.grammar.2", "grammar", "nest.nest2d.op", &[("grammar", "nest.nest2d.op")], None),
        ("s.nest.nest2d.grammar.3", "grammar", "nest.nest2d.diff", &[("grammar", "nest.nest2d.diff")], None),
        ("s.nest.nest2d.grammar.4", "grammar", "nest.nest2d.pack", &[("grammar", "nest.nest2d.pack")], None),
        ("s.nest.nest2d.grammar.5", "grammar", "nest.nest2d.spr", &[("grammar", "nest.nest2d.spr")], None),
        ("s.nest.nest2d.codec.document-1", "codec", "s.nest.nest2d:nest2d", &[("codec", "s.nest.nest2d"), ("codec-extension", "13:s.nest.nest2d:nest2d")], None),
        ("s.nest.nest2d.localization.en", "localization", "2D nesting", &[], Some(("en", "2D nesting"))),
        ("s.nest.nest2d.localization.de", "localization", "2D-Verschachtelung", &[], Some(("de", "2D-Verschachtelung"))),
    ];
    let mut definition = ArtifactDefinition::new(ArtifactIdentity::parse("s.nest.nest2d")?);
    for (identity, kind, descriptor, claims, localization) in rows {
        let mut capability = ArtifactCapability::new(ArtifactIdentity::parse(*identity)?, ArtifactCapabilityKind::parse(*kind)?).descriptor(descriptor.as_bytes())?;
        for (namespace, value) in *claims {
            capability = capability.claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::parse(*namespace)?, *value)?)?;
        }
        if let Some((locale, text)) = localization {
            capability = capability.localization(ArtifactLocalization::new(ArtifactLocale::parse(*locale)?, *text)?)?;
        }
        definition = definition.capability(capability)?;
    }
    Ok(definition)
}

#[path = "."]
pub mod editor {
    #[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs"]
    pub mod nest2d;
}
pub use semio_s_artifact_nest_2d_viewer as viewer;

#[cfg(test)]
#[path = "./🧪️tests/🔬️unit/🦀️.rs"]
mod unit;
#[cfg(test)]
#[path = "./🧪️tests/🔬️store-fixture/🦀️.rs"]
mod store_fixture;
