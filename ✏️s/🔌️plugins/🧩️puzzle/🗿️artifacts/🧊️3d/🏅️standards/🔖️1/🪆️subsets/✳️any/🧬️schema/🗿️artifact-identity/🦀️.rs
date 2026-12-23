//! 🗿️ Artifact identity: the artifact state record and its conversions, the schema id, the dialect coordinate and the two artifact kinds.

use super::*;

//#region 🔖️Artifact
/// 🧬️ puzzle3d document artifact state.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.puzzle.puzzle3d")]
pub struct Puzzle3dArtifact {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub domain: String,
    #[state(artifact)]
    pub meta: Puzzle3dMeta,
    #[state(artifact)]
    pub objects: Vec<Puzzle3dObject>,
    #[state(artifact)]
    pub attractions: Vec<Puzzle3dAttraction>,
    #[state(artifact)]
    pub target_volumes: Vec<Puzzle3dTargetVolume>,
    #[state(artifact)]
    pub references: Vec<Puzzle3dReference>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Default for Puzzle3dArtifact {
    fn default() -> Self {
        Self::from_snapshot(Puzzle3dSnapshot::default())
    }
}

impl Puzzle3dArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> Puzzle3dSnapshot {
        Puzzle3dSnapshot {
            schema: self.schema.clone(),
            domain: self.domain.clone(),
            meta: self.meta.clone(),
            objects: self.objects.clone(),
            attractions: self.attractions.clone(),
            target_volumes: self.target_volumes.clone(),
            references: self.references.clone(),
        }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: Puzzle3dSnapshot) -> Self {
        Self {
            schema: snapshot.schema,
            domain: snapshot.domain,
            meta: snapshot.meta,
            objects: snapshot.objects,
            attractions: snapshot.attractions,
            target_volumes: snapshot.target_volumes,
            references: snapshot.references,
        }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: Puzzle3dSnapshot) {
        self.schema = snapshot.schema;
        self.domain = snapshot.domain;
        self.meta = snapshot.meta;
        self.objects = snapshot.objects;
        self.attractions = snapshot.attractions;
        self.target_volumes = snapshot.target_volumes;
        self.references = snapshot.references;
    }
}
//#endregion 🔖️Conversions

pub const PUZZLE_3D_SCHEMA: &str = "puzzle.3d";

/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: the one `Dialect` coordinate every
/// surface (`✏️editor`, `👁️viewer`) of the `✳️any` subset binds `ArtifactEditor::DIALECT`/
/// `ArtifactViewer::DIALECT` to — `"s.puzzle.puzzle3d"` matches the artifact-kind id this subset's
/// own mutation/inference descriptors already key off (see `definition()`'s own
/// `"s.puzzle3d.schema.artifact"` row), standard `"1"` and subset `"*"` match this file's own
/// `🏅️standards/🔖️1/🪆️subsets/✳️any` location. Lives at the artifact level (not under the two
/// surfaces) so a viewer file can read it without ever importing through the sibling editor module.
pub const PUZZLE3D_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.puzzle.puzzle3d", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };

/// 📥️ Every stdio format a 3d puzzle reads: a glTF file becomes one object.
pub const PUZZLE3D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.gltf", "stdio.json", "stdio.txt", "stdio.zip"];
/// 📤️ Every stdio format a 3d puzzle writes.
pub const PUZZLE3D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt", "stdio.zip"];

/// 🗿️ The `3d.puzzle` artifact kind — lifted out of the pre-consolidation manifest builder chain so
/// the artifact, not the app, owns its own identity.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: "3d.puzzle".into(),
        label: semio_ui_locale::LocalizedLabel::native("3D Puzzle", "3D-Puzzle"),
        source_format: "puzzle.3d".into(),
        component_kind: "puzzle3d".into(),
        dimension: "3d".into(),
        media_capability: semio_plugin::OsMediaCapability::MeshOnly,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::ThreeD, form: semio_plugin::MediaForm::Design },
        schema: PUZZLE_3D_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: PUZZLE3D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: PUZZLE3D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}
