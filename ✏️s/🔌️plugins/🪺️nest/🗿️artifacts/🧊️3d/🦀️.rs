//! 🪺️ `semio-s-artifact-nest-3d`: three-dimensional nesting as an event-sourced artifact.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_mut_any::{diff, schema, Nest3dMutation, Nest3dSnapshot};
pub use schema::snapshot::NEST3D_DOCUMENT_SCHEMA;
pub use semio_s_artifact_nest_3d_run::{host, problem};
pub use semio_s_artifact_nest_3d_scene::scene;

use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

pub use semio_s_artifact_nest_3d_v1::{examples, io};
#[path = "."]
pub mod editor {
    #[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs"]
    pub mod nest3d;
}
pub mod viewer {
    pub use semio_s_artifact_nest_3d_v1::nest3d;
}

/// 🏷️ The media types of the native codec.
pub const NEST3D_MIMES: &[&str] = &["application/vnd.semio.nest3d+json"];
/// 🏷️ The file extensions of the native codec.
pub const NEST3D_EXTENSIONS: &[&str] = &["nest3d"];

/// 🗿️ The `3d.nest3d` artifact kind.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "3d.nest3d".into(),
        label: semio_ui_locale::LocalizedLabel::native("3D nesting", "3D-Verschachtelung"),
        source_format: NEST3D_DOCUMENT_SCHEMA.into(),
        component_kind: "nest3d".into(),
        dimension: "3d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Design },
        schema: NEST3D_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: io::export_stdio_kinds().iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: io::import_stdio_kinds().iter().map(|kind| (*kind).into()).collect(),
    }
}

/// 🧬️ Descriptor of `s.nest.nest3d`; the JSON Schema leaf of each facet is normative.
pub fn nest3d_artifact_schema_descriptor() -> ::semio_framework_schema_registry::ArtifactSchemaDescriptor {
    use ::semio_framework_schema_registry::{ArtifactSchemaDescriptor, FacetLeaves};
    ArtifactSchemaDescriptor {
        id: "s.nest.nest3d",
        artifact: FacetLeaves {
            rust: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"),
            typescript: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts"),
            graphql: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql"),
            json_schema: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json"),
            proto: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto"),
        },
        snapshot: FacetLeaves {
            rust: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs"),
            typescript: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts"),
            graphql: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql"),
            json_schema: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json"),
            proto: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto"),
        },
        diff: FacetLeaves {
            rust: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs"),
            typescript: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts"),
            graphql: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql"),
            json_schema: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json"),
            proto: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto"),
        },
        mutations: FacetLeaves {
            rust: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs"),
            typescript: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts"),
            graphql: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️.graphql"),
            json_schema: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json"),
            proto: include_str!("🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛰️.proto"),
        },
    }
}

/// 🌳️ The complete declaration of `standard 1 / subset any`.
pub fn subset<PA: ArtifactApps>() -> semio_plugin::app::declarations::SubsetDeclaration<PA> {
    use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};
    SubsetDeclaration {
        dialect: scene::NEST_3D_DIALECT,
        schema: SchemaDeclaration { descriptor: nest3d_artifact_schema_descriptor(), inferences: &[], inference_services: vec![host::nest3d_inference_service()] },
        io: io::io(),
        viewer: viewer_surface::<viewer::nest3d::Nest3dViewer, PA>(viewer::nest3d::create_nest3d_viewer()),
        editor: editor_surface::<editor::nest3d::Nest3dEditor, PA>(editor::nest3d::create_nest3d_editor()),
        examples: examples::example_source_slice(),
    }
}

/// 🏅️ Standard `1` of `s.nest.nest3d` with its one subset.
pub fn standard<PA: ArtifactApps>() -> semio_plugin::app::declarations::StandardDeclaration<PA> {
    use semio_framework_artifact_reference::StandardId;
    use semio_plugin::app::declarations::{MediaDeclaration, StandardDeclaration};
    StandardDeclaration { id: StandardId("1"), media: MediaDeclaration { mimes: NEST3D_MIMES, extensions: NEST3D_EXTENSIONS }, subsets: vec![subset::<PA>()] }
}

/// 🌳️ The declaration tree root: the only registration channel of schema, io, viewer and editor.
pub fn artifact<PA: ArtifactApps>() -> semio_plugin::app::declarations::ArtifactDeclaration<PA> {
    use semio_framework_artifact_reference::ArtifactKindId;
    semio_plugin::app::declarations::ArtifactDeclaration { kind: ArtifactKindId::parse("s.nest.nest3d").expect("canonical nest3d kind"), localization: &[], standards: vec![standard::<PA>()] }
}

/// 🧩️ The 3D editor mounted with its declared child member authority.
pub type Nest3dEditorApp = semio_plugin::app::VcsArtifactApp<
    semio_plugin::app::EditorApp<editor::nest3d::Nest3dEditor>,
    <editor::nest3d::Nest3dEditor as semio_plugin::ArtifactEditor>::Members,
>;

/// 👁️ The 3D viewer mounted with its declared child member authority.
pub type Nest3dViewerApp = semio_plugin::app::VcsArtifactApp<
    semio_plugin::app::ViewerApp<viewer::nest3d::Nest3dViewer>,
    <viewer::nest3d::Nest3dViewer as semio_plugin::ArtifactViewer>::Members,
>;

/// 🧾️ The app bounds of the declaration functions: one editor app and one viewer app.
pub trait ArtifactApps: semio_plugin::PluginApp + From<Nest3dEditorApp> + From<Nest3dViewerApp> {}

impl<PA> ArtifactApps for PA where PA: semio_plugin::PluginApp + From<Nest3dEditorApp> + From<Nest3dViewerApp> {}

/// 🧾️ The immutable runtime capability leaves of `s.nest.nest3d`.
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    use semio_plugin::{ArtifactCapability, ArtifactCapabilityKind, ArtifactDefinition, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactLocale, ArtifactLocalization};

    let rows: &[semio_plugin::ArtifactCapabilityRow<'_>] = &[
        ("s.nest.nest3d.standard.v1", "standard", "1", &[], None),
        ("s.nest.nest3d.standard.v1.profile.any", "profile", "any", &[], None),
        ("s.nest.nest3d.schema.artifact", "schema", "s.nest.nest3d", &[("schema", "s.nest.nest3d")], None),
        ("s.nest.nest3d.inference.artifact", "inference", "s.nest.nest3d.solve", &[("schema", "s.nest.nest3d.solve")], None),
        ("s.nest.nest3d.composer.native", "composer", "s.nest.nest3d@1/*", &[("dialect", "s.nest.nest3d@1/*")], None),
        ("s.nest.nest3d.grammar.1", "grammar", "nest.nest3d", &[("grammar", "nest.nest3d")], None),
        ("s.nest.nest3d.grammar.2", "grammar", "nest.nest3d.op", &[("grammar", "nest.nest3d.op")], None),
        ("s.nest.nest3d.grammar.3", "grammar", "nest.nest3d.pack", &[("grammar", "nest.nest3d.pack")], None),
        ("s.nest.nest3d.grammar.4", "grammar", "nest.nest3d.spr", &[("grammar", "nest.nest3d.spr")], None),
        ("s.nest.nest3d.codec.document-1", "codec", "s.nest.nest3d:nest3d", &[("codec", "s.nest.nest3d"), ("codec-extension", "13:s.nest.nest3d:nest3d")], None),
        ("s.nest.nest3d.localization.en", "localization", "3D nesting", &[], Some(("en", "3D nesting"))),
        ("s.nest.nest3d.localization.de", "localization", "3D-Verschachtelung", &[], Some(("de", "3D-Verschachtelung"))),
    ];
    let mut definition = ArtifactDefinition::new(ArtifactIdentity::parse("s.nest.nest3d")?);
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
