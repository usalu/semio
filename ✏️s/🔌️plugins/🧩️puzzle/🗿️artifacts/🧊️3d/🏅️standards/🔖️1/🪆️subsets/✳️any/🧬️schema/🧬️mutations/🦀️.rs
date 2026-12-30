//! ☝️ single-field tuple wrapping a handcrafted `protocol::MutationKind` payload (see the
//! 🧬️ Puzzle 3d artifact — semantic document mutation dispatch enum. Every variant is a
//! `🧬️mutations/<slug>/` triad leaves); `#[derive(dsl::Mutations)]` generates
//! `impl protocol::Mutation<Puzzle3dSnapshot>` and `impl protocol::SemanticMutation<Puzzle3dSnapshot>`
//! from those payloads — no hand-written apply/diff/inverse dispatch here. `dsl::DslEnum` supplies
//! `DslVariants`, consumed by `OpText`/`OpBinary` in the sibling `📝️text`/`💾️binary` modules.
//!
//! The native editor owns its immutable play root; semantic mutation authority remains the
//! canonical typed snapshot and its typed diff algebra.

extern crate semio_os_kernel as vcs;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as dsl;
extern crate semio_framework_value_derive as value_derive;
use semio_s_artifact_puzzle_3d_diff::Puzzle3dDiff;
pub use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use protocol::ColdMutation;
use protocol::ColdDiffAlgebra;
use protocol::{DiffAlgebra};
use protocol::{Mutation};

#[path = "📥️catalog-import/🦀️.rs"]
mod catalog_import;
pub use catalog_import::catalog_import_operations;

//#region 🔖️Mutations
/// 🧮️ Semantic puzzle-3d document mutation vocabulary: id-keyed object/target-volume/reference
/// create-delete plus per-field edits, vortex membership, a vortex-to-vortex attraction connect/
/// disconnect relationship, and document-level edits (domain change, kind-compatibility connect/
/// disconnect, kind-catalog replace), and the three parametric selection transforms (`drag-`,
/// `rotate-`, `scale-selection`) that record a gesture's own inputs. There is deliberately no camera
/// mutation: camera pose is session-only app runtime state (`ActionKind::View`), never a document
/// operation. There is deliberately no whole-document mutation: import/reset/example-load goes
/// through `store::ArtifactStore::reset` (non-history), never through this enum.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testing"), derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "mutation", rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testing"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = Puzzle3dSnapshot, diff = Puzzle3dDiff, schema = "puzzle.puzzle3d", reference = Puzzle3dSnapshot, reference_diff = Puzzle3dDiff)]
pub enum Puzzle3dMutation {
    CreateObject(CreateObject),
    DeleteObject(DeleteObject),
    MoveObject(MoveObject),
    RotateObject(RotateObject),
    ScaleObject(ScaleObject),
    ChangeObjectMesh(ChangeObjectMesh),
    EditObjectLabel(EditObjectLabel),
    ChangeObjectKind(ChangeObjectKind),
    ChangeObjectAnchor(ChangeObjectAnchor),
    ChangeObjectHidden(ChangeObjectHidden),
    ChangeObjectLocked(ChangeObjectLocked),
    AddObjectVortex(AddObjectVortex),
    RemoveObjectVortex(RemoveObjectVortex),
    ReplaceObjectVortex(ReplaceObjectVortex),
    ConnectVortices(ConnectVortices),
    DisconnectVortices(DisconnectVortices),
    ReplaceAttractionGeometry(ReplaceAttractionGeometry),
    CreateTargetVolume(CreateTargetVolume),
    DeleteTargetVolume(DeleteTargetVolume),
    MoveTargetVolume(MoveTargetVolume),
    RotateTargetVolume(RotateTargetVolume),
    ScaleTargetVolume(ScaleTargetVolume),
    ChangeTargetVolumeHidden(ChangeTargetVolumeHidden),
    ChangeTargetVolumeLocked(ChangeTargetVolumeLocked),
    CreateReference(CreateReference),
    DeleteReference(DeleteReference),
    MoveReference(MoveReference),
    ResizeReference(ResizeReference),
    ReplaceReferenceSource(ReplaceReferenceSource),
    ChangeReferenceHidden(ChangeReferenceHidden),
    ChangeReferenceLocked(ChangeReferenceLocked),
    ChangeDomain(ChangeDomain),
    ConnectKindCompatibility(ConnectKindCompatibility),
    DisconnectKindCompatibility(DisconnectKindCompatibility),
    ReplaceKindCatalogs(ReplaceKindCatalogs),
    DragSelection(DragSelection),
    RotateSelection(RotateSelection),
    ScaleSelection(ScaleSelection),
}


use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::os_store::ArtifactOperationTargets;

enum ConflictPath<'a> {
    Document,
    Entity(&'a str),
    Nested(&'a str, &'a str),
    Selection(&'a [String]),
}

impl<'a> ConflictPath<'a> {
    fn segment(self, index: usize) -> Result<&'a str, ValueError> {
        match (self, index) {
            (Self::Entity(id) | Self::Nested(id, _), 0) => Some(id),
            (Self::Nested(_, id), 1) => Some(id),
            (Self::Selection(ids), index) => ids.get(index).map(String::as_str),
            _ => None,
        }
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "Puzzle3d conflict path segment is absent"))
    }
}

impl Puzzle3dMutation {
    fn conflict_path(&self) -> ConflictPath<'_> {
        match self {
            Self::CreateObject(payload) => ConflictPath::Entity(payload.object.id.as_str()),
            Self::DeleteObject(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::MoveObject(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::RotateObject(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ScaleObject(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeObjectMesh(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::EditObjectLabel(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeObjectKind(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeObjectAnchor(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeObjectHidden(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeObjectLocked(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::AddObjectVortex(payload) => ConflictPath::Nested(payload.object_id.as_str(), payload.vortex.id.as_str()),
            Self::RemoveObjectVortex(payload) => ConflictPath::Nested(payload.object_id.as_str(), payload.vortex_id.as_str()),
            Self::ReplaceObjectVortex(payload) => ConflictPath::Nested(payload.object_id.as_str(), payload.vortex_id.as_str()),
            Self::ConnectVortices(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::DisconnectVortices(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ReplaceAttractionGeometry(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::CreateTargetVolume(payload) => ConflictPath::Entity(payload.target_volume.id.as_str()),
            Self::DeleteTargetVolume(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::MoveTargetVolume(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::RotateTargetVolume(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ScaleTargetVolume(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeTargetVolumeHidden(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeTargetVolumeLocked(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::CreateReference(payload) => ConflictPath::Entity(payload.reference.id.as_str()),
            Self::DeleteReference(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::MoveReference(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ResizeReference(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ReplaceReferenceSource(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeReferenceHidden(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeReferenceLocked(payload) => ConflictPath::Entity(payload.id.as_str()),
            Self::ChangeDomain(_) => ConflictPath::Document,
            Self::ConnectKindCompatibility(payload) => ConflictPath::Nested(payload.source.as_str(), payload.target.as_str()),
            Self::DisconnectKindCompatibility(payload) => ConflictPath::Nested(payload.source.as_str(), payload.target.as_str()),
            Self::ReplaceKindCatalogs(_) => ConflictPath::Document,
            Self::DragSelection(payload) => ConflictPath::Selection(&payload.targets),
            Self::RotateSelection(payload) => ConflictPath::Selection(&payload.targets),
            Self::ScaleSelection(payload) => ConflictPath::Selection(&payload.targets),
        }
    }

    /// 🎯️ Borrows the original document conflict path from the mutation's authored fields.
    pub fn original_conflict_target(&self) -> Option<&dyn ArtifactOperationTargets> {
        match self.conflict_path() {
            ConflictPath::Document => None,
            _ => Some(self),
        }
    }
}

impl ArtifactOperationTargets for Puzzle3dMutation {
    fn len(&self) -> usize {
        match self.conflict_path() {
            ConflictPath::Document => 0,
            ConflictPath::Entity(_) => 1,
            ConflictPath::Nested(..) => 2,
            ConflictPath::Selection(ids) => ids.len(),
        }
    }

    fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
        Ok(self.conflict_path().segment(index)?.len())
    }

    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
        let text = self.conflict_path().segment(index)?;
        let bytes = text.as_bytes().get(offset..)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "Puzzle3d conflict path offset exceeds its segment"))?;
        let count = bytes.len().min(output.len());
        output[..count].copy_from_slice(&bytes[..count]);
        Ok(count)
    }
}

//#region 🏷️Kinds
/// 🏷️ The kebab-case spelling of every [`Puzzle3dMutation`] variant, in declaration order — the exact
/// vocabulary the `puzzle-3d-1-any` mutation catalog (`../../🔣️oracle.json`) declares and
/// the `🧊️mutate-puzzle-3d-1` exhaustive case measures itself against. The framework never parses Rust, so
/// `kinds_match_the_enum_and_the_catalog` below is what keeps this list honest against both.
pub const KINDS: &[&str] = &[
    "create-object",
    "delete-object",
    "move-object",
    "rotate-object",
    "scale-object",
    "change-object-mesh",
    "edit-object-label",
    "change-object-kind",
    "change-object-anchor",
    "change-object-hidden",
    "change-object-locked",
    "add-object-vortex",
    "remove-object-vortex",
    "replace-object-vortex",
    "connect-vortices",
    "disconnect-vortices",
    "replace-attraction-geometry",
    "create-target-volume",
    "delete-target-volume",
    "move-target-volume",
    "rotate-target-volume",
    "scale-target-volume",
    "change-target-volume-hidden",
    "change-target-volume-locked",
    "create-reference",
    "delete-reference",
    "move-reference",
    "resize-reference",
    "replace-reference-source",
    "change-reference-hidden",
    "change-reference-locked",
    "change-domain",
    "connect-kind-compatibility",
    "disconnect-kind-compatibility",
    "replace-kind-catalogs",
    "drag-selection",
    "rotate-selection",
    "scale-selection",
];
//#endregion 🏷️Kinds
//#endregion 🔖️Mutations

use semio_s_artifact_puzzle_3d_mutations_vortex::add_object_vortex::mutation::AddObjectVortex;
use semio_s_artifact_puzzle_3d_mutations_catalog::change_domain::mutation::ChangeDomain;
use semio_s_artifact_puzzle_3d_mutations_object::change_object_anchor::mutation::ChangeObjectAnchor;
use semio_s_artifact_puzzle_3d_mutations_object::change_object_hidden::mutation::ChangeObjectHidden;
use semio_s_artifact_puzzle_3d_mutations_object::change_object_kind::mutation::ChangeObjectKind;
use semio_s_artifact_puzzle_3d_mutations_object::change_object_locked::mutation::ChangeObjectLocked;
use semio_s_artifact_puzzle_3d_mutations_object::change_object_mesh::mutation::ChangeObjectMesh;
use semio_s_artifact_puzzle_3d_mutations_reference::change_reference_hidden::mutation::ChangeReferenceHidden;
use semio_s_artifact_puzzle_3d_mutations_reference::change_reference_locked::mutation::ChangeReferenceLocked;
use semio_s_artifact_puzzle_3d_mutations_volume::change_target_volume_hidden::mutation::ChangeTargetVolumeHidden;
use semio_s_artifact_puzzle_3d_mutations_volume::change_target_volume_locked::mutation::ChangeTargetVolumeLocked;
use semio_s_artifact_puzzle_3d_mutations_catalog::connect_kind_compatibility::mutation::ConnectKindCompatibility;
pub use semio_s_artifact_puzzle_3d_mutations_vortex::connect_vortices::mutation::{connect_vortices, ConnectVortices};
use semio_s_artifact_puzzle_3d_mutations_object::create_object::mutation::CreateObject;
use semio_s_artifact_puzzle_3d_mutations_reference::create_reference::mutation::CreateReference;
use semio_s_artifact_puzzle_3d_mutations_volume::create_target_volume::mutation::CreateTargetVolume;
use semio_s_artifact_puzzle_3d_mutations_object::delete_object::mutation::DeleteObject;
use semio_s_artifact_puzzle_3d_mutations_reference::delete_reference::mutation::DeleteReference;
use semio_s_artifact_puzzle_3d_mutations_volume::delete_target_volume::mutation::DeleteTargetVolume;
use semio_s_artifact_puzzle_3d_mutations_catalog::disconnect_kind_compatibility::mutation::DisconnectKindCompatibility;
use semio_s_artifact_puzzle_3d_mutations_vortex::disconnect_vortices::mutation::DisconnectVortices;
use semio_s_artifact_puzzle_3d_mutations_selection::drag_selection::mutation::DragSelection;
use semio_s_artifact_puzzle_3d_mutations_object::edit_object_label::mutation::EditObjectLabel;
use semio_s_artifact_puzzle_3d_mutations_pose::move_object::mutation::MoveObject;
use semio_s_artifact_puzzle_3d_mutations_reference::move_reference::mutation::MoveReference;
use semio_s_artifact_puzzle_3d_mutations_volume::move_target_volume::mutation::MoveTargetVolume;
use semio_s_artifact_puzzle_3d_mutations_vortex::remove_object_vortex::mutation::RemoveObjectVortex;
use semio_s_artifact_puzzle_3d_mutations_vortex::replace_attraction_geometry::mutation::ReplaceAttractionGeometry;
use semio_s_artifact_puzzle_3d_mutations_catalog::replace_kind_catalogs::mutation::ReplaceKindCatalogs;
use semio_s_artifact_puzzle_3d_mutations_vortex::replace_object_vortex::mutation::ReplaceObjectVortex;
use semio_s_artifact_puzzle_3d_mutations_reference::replace_reference_source::mutation::ReplaceReferenceSource;
use semio_s_artifact_puzzle_3d_mutations_reference::resize_reference::mutation::ResizeReference;
use semio_s_artifact_puzzle_3d_mutations_pose::rotate_object::mutation::RotateObject;
use semio_s_artifact_puzzle_3d_mutations_selection::rotate_selection::mutation::RotateSelection;
use semio_s_artifact_puzzle_3d_mutations_volume::rotate_target_volume::mutation::RotateTargetVolume;
use semio_s_artifact_puzzle_3d_mutations_pose::scale_object::mutation::ScaleObject;
use semio_s_artifact_puzzle_3d_mutations_selection::scale_selection::mutation::ScaleSelection;
use semio_s_artifact_puzzle_3d_mutations_volume::scale_target_volume::mutation::ScaleTargetVolume;

pub fn inverse_puzzle3d_mutation(projection: &Puzzle3dSnapshot, mutation: &Puzzle3dMutation) -> Result<Vec<Puzzle3dMutation>, semio_framework_value::ValueError> {
    Ok({
    mutation.inverse(projection)?

    })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️committed-fixtures/🦀️.rs"]
mod committed_fixtures;
//#endregion 🧪️Tests

/// ▶️ Applies one mutation to a projection through the central applier (`vcs::apply_mutation`): the step of the editor tools' charts and of the mutation tests.
pub fn apply_puzzle3d_mutation(projection: &mut Puzzle3dSnapshot, mutation: &Puzzle3dMutation) -> protocol::MutationApplyResult<()> {
    let (next, _) = vcs::apply_mutation(projection, mutation)?;
    *projection = next;
    Ok(())
}

//#region 🔖️SchemaLeaves
/// 🧬️ The mutations facet's five handcrafted schema leaves.
pub const SCHEMA_LEAVES: ::semio_framework_schema_registry::FacetLeaves = ::semio_framework_schema_registry::FacetLeaves {
    rust: include_str!("🦀️.rs"),
    typescript: include_str!("🟦️.ts"),
    graphql: include_str!("🔗️.graphql"),
    json_schema: include_str!("🔣️.json"),
    proto: include_str!("🛰️.proto"),
};
//#endregion 🔖️SchemaLeaves

//#region 🌳️Modules
#[path = "🧳️retained/🦀️.rs"]
mod retained;
pub use retained::Puzzle3dMutationPreparation;

#[path = "."]
pub mod io {
    #[path = "."]
    pub mod binary {
        #[path = "../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
        pub mod mutations;
    }
    #[path = "."]
    pub mod text {
        #[path = "../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
        pub mod mutations;
    }
}
//#endregion 🌳️Modules
