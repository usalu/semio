//! 🧬️ The mutation vocabulary of `s.nest.nest2d`: every variant wraps one handcrafted `protocol::MutationKind`
//! payload of its `🧬️mutations/<slug>/` leaf; `#[derive(dsl::Mutations)]` generates the dispatch.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::Nest2dSnapshot;
use protocol::{ColdMutation, Mutation};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Mutations
/// 🧬️ Every durable change of a 2D nesting document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Nest2dSnapshot, diff = Nest2dDiff, schema = "nest2d", reference = Nest2dSnapshot, reference_diff = Nest2dDiff, sync_bounded(ReplaceContent, CreatePart, CreateStock, DeletePart, DeleteStock, SetStockQuantity, SetPartQuantity, SetLinearGroupQuantity, SetLinearPins, SetLinearCurve, SetLinearSettings, SetLinearGroupGeometry, ChangePlacements, ChangeCopyStates))]
pub enum Nest2dMutation {
    CreatePart(crate::standards::v1::subsets::any::schema::mutations::create_part::CreatePart),
    DeletePart(crate::standards::v1::subsets::any::schema::mutations::delete_part::DeletePart),
    ChangePart(crate::standards::v1::subsets::any::schema::mutations::change_part::ChangePart),
    SetPartQuantity(crate::schema::mutations::set_part_quantity::SetPartQuantity),
    CreateStock(crate::standards::v1::subsets::any::schema::mutations::create_stock::CreateStock),
    DeleteStock(crate::standards::v1::subsets::any::schema::mutations::delete_stock::DeleteStock),
    ChangeStock(crate::standards::v1::subsets::any::schema::mutations::change_stock::ChangeStock),
    SetStockQuantity(crate::schema::mutations::set_stock_quantity::SetStockQuantity),
    ChangeRules(crate::standards::v1::subsets::any::schema::mutations::change_rules::ChangeRules),
    ChangeLinear(crate::standards::v1::subsets::any::schema::mutations::change_linear::ChangeLinear),
    SetLinearGroupQuantity(crate::schema::mutations::set_linear_group_quantity::SetLinearGroupQuantity),
    SetLinearPins(crate::schema::mutations::change_linear::SetLinearPins),
    SetLinearCurve(crate::schema::mutations::change_linear::SetLinearCurve),
    SetLinearSettings(crate::schema::mutations::change_linear::SetLinearSettings),
    SetLinearGroupGeometry(crate::schema::mutations::change_linear::SetLinearGroupGeometry),
    BeginLinearResult(crate::schema::mutations::begin_linear_result::BeginLinearResult),
    AppendLinearResult(crate::schema::mutations::append_linear_result::AppendLinearResult),
    SealLinearResult(crate::schema::mutations::seal_linear_result::SealLinearResult),
    ClearLinearStage(crate::schema::mutations::linear_result::ClearLinearStage),
    TruncateLinearStage(crate::schema::mutations::linear_result::TruncateLinearStage),
    UnsealLinearResult(crate::schema::mutations::linear_result::UnsealLinearResult),
    ResizeStock(crate::standards::v1::subsets::any::schema::mutations::resize_stock::ResizeStock),
    MoveStockAnchor(crate::schema::mutations::move_stock_anchor::MoveStockAnchor),
    ChangePlacement(crate::standards::v1::subsets::any::schema::mutations::change_placement::ChangePlacement),
    ChangePlacements(crate::schema::mutations::change_placements::ChangePlacements),
    ChangeCopyStates(crate::schema::mutations::change_copy_states::ChangeCopyStates),
    MovePlacements(crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements),
    SetPlacements(crate::standards::v1::subsets::any::schema::mutations::set_placements::SetPlacements),
    PinPlacements(crate::standards::v1::subsets::any::schema::mutations::pin_placements::PinPlacements),
    UnpinPlacements(crate::standards::v1::subsets::any::schema::mutations::unpin_placements::UnpinPlacements),
    UnplacePlacements(crate::standards::v1::subsets::any::schema::mutations::unplace_placements::UnplacePlacements),
    ReplaceContent(crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent),
}

/// 🏷️ The kebab-case spelling of every variant in declaration order.
pub const KINDS: &[&str] = &[
    "create-part",
    "delete-part",
    "change-part",
    "set-part-quantity",
    "create-stock",
    "delete-stock",
    "change-stock",
    "set-stock-quantity",
    "change-rules",
    "change-linear",
    "set-linear-group-quantity",
    "set-linear-pins",
    "set-linear-curve",
    "set-linear-settings",
    "set-linear-group-geometry",
    "begin-linear-result",
    "append-linear-result",
    "seal-linear-result",
    "clear-linear-stage",
    "truncate-linear-stage",
    "unseal-linear-result",
    "resize-stock",
    "move-stock-anchor",
    "change-placement",
    "change-placements",
    "change-copy-states",
    "move-placements",
    "set-placements",
    "pin-placements",
    "unpin-placements",
    "unplace-placements",
    "replace-content",
];
//#endregion 🔖️Mutations

/// ✉️ The persisted event envelope of the artifact.
pub type Nest2dEnvelope = store::os_store::store_schema::ArtifactEnvelope<Nest2dSnapshot, Nest2dMutation>;
/// 🏪️ The event-sourced store of the artifact.
pub type Nest2dStore = store::ArtifactStore<Nest2dSnapshot, Nest2dMutation>;

/// ↩️ The exact inverse of `mutation` over `projection`.
pub fn inverse_nest2d_mutation(projection: &Nest2dSnapshot, mutation: &Nest2dMutation) -> Result<Vec<Nest2dMutation>, semio_framework_value::ValueError> {
    mutation.inverse(projection)
}

#[path = "🎯️history-target/🦀️.rs"]
mod history_target;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
