//! 🧬️ presentation artifact — document mutation dispatch.

use crate::diff::PresentationDiff;
use crate::PresentationSnapshot;
use protocol::{ColdMutation, Mutation};

//#region 🔖️MutationLeaves
// 🧵️ Each `🧬️mutations/<kind>/` triad leaf (🦠️mutation/🔺️diff/↩️inverse) is `#[path]`-mounted as a
// sibling module of this dispatch file directly in the plugin's `🦀️.rs` (this facet's fan-out
// ticket, SEMANTIC-MUTATIONS-OVERHAUL wave-C, owns `🦀️.rs` for this plugin), matching the shape
// sibling plugins (`gis`, `cad`, `fem`) use. `use super::<kind>;` below just brings each sibling
// into this file's scope so the enum body can reference `<kind>::mutation::<Type>`.
use crate::standards::v1::subsets::any::schema::mutations::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::delete_tile;
use crate::standards::v1::subsets::any::schema::mutations::delete_tiles;
use crate::standards::v1::subsets::any::schema::mutations::rename_tile;
use crate::standards::v1::subsets::any::schema::mutations::reorder_tiles;
use crate::standards::v1::subsets::any::schema::mutations::replace_source;
use crate::standards::v1::subsets::any::schema::mutations::resize_source_frame;
use crate::standards::v1::subsets::any::schema::mutations::resize_tile_crop;
//#endregion 🔖️MutationLeaves

//#region 🔖️Mutations
/// 🎬️ Typed, invertible, semantic presentation-deck mutation vocabulary — every variant wraps exactly
/// one `protocol::MutationKind` payload struct declared in its own `🧬️mutations/<kind>/🦠️mutation`
/// triad leaf; `#[derive(dsl::Mutations)]` wires `Mutation`/`SemanticMutation` from those leaves.
/// `source` (a singleton facet) gets `replace-source`/`resize-source-frame`; `tiles` (an id-keyed
/// ordered collection) gets `create`/`delete`/`delete-tiles`/`rename`/`resize-tile-crop`/`reorder`/
/// the concrete tile kinds per `derivation-rules.md`'s per-id-keyed-collection recipe. Replaces the former
/// generic whole-collection `Tiles(...)`/`SetSource`/`SetTiles`/whole-document-replacement
/// vocabulary — whole-document replacement is not expressible as an in-history mutation at all
/// (goes through `ArtifactStore::reset`, an app-level concern outside this enum).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = PresentationSnapshot, diff = PresentationDiff, schema = "animate.presentation", reference = PresentationSnapshot, reference_diff = PresentationDiff)]
pub enum PresentationMutation {
    ResizeSourceFrame(resize_source_frame::ResizeSourceFrame),
    ReplaceSource(replace_source::ReplaceSource),
    CreateTile(create_tile::CreateTile),
    DeleteTile(delete_tile::DeleteTile),
    DeleteTiles(delete_tiles::DeleteTiles),
    RenameTile(rename_tile::RenameTile),
    ResizeTileCrop(resize_tile_crop::ResizeTileCrop),
    ReorderTiles(reorder_tiles::ReorderTiles),
}
dsl::original_ordinal_operation_receiving!(PresentationMutation);
impl protocol::os_store::ArtifactPersistedOperation for PresentationMutation {
    fn install_persisted_receiving(wire: protocol::os_store::ArtifactOperationWire<Self>) -> protocol::os_store::ArtifactOperationWire<Self> {
        wire.with_original_ordinal_binary_receiving()
    }
}

/// 🏷️ The kebab spelling of every [`PresentationMutation`] variant, in DECLARATION ORDER — the one list
/// the language-neutral test platform is measured against. It is duplicated in exactly two other
/// places on purpose: this subset's own oracle manifest catalog `presentation-1-any`
/// (`../../🔣️oracle.json`), which the completeness gate counts, and the
/// `🧭️mutate-presentation-1` case adapter, which must not link this crate in the oracle role.
/// [`tests::kinds_match_the_enum_and_the_catalog`] is what keeps all three honest.
pub const KINDS: &[&str] = &["resize-source-frame", "replace-source", "create-tile", "delete-tile", "delete-tiles", "rename-tile", "resize-tile-crop", "reorder-tiles"];
//#endregion 🔖️Mutations

//#region 🧪️Tests
#[cfg(test)]
#[allow(clippy::items_after_test_module)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔖️Apply
/// 📦️ Applies `mutation` onto `snapshot`, returning the resulting snapshot.
pub fn apply_presentation_mutation(snapshot: &PresentationSnapshot, mutation: &PresentationMutation) -> protocol::MutationApplyResult<PresentationSnapshot> {
    vcs::apply_mutation(snapshot, mutation).map(|(next, _messages)| next)
}

/// ↩️ Computes `mutation`'s inverse mutations against `snapshot` (pre-state).
pub fn inverse_presentation_mutation(snapshot: &PresentationSnapshot, mutation: &PresentationMutation) -> Result<Vec<PresentationMutation>, semio_framework_value::ValueError> {
    Ok({
    mutation.inverse(snapshot)?

    })
}




//#endregion 🔖️Apply
