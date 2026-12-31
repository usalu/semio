//! 🧬️ `nest3d` semantic mutation vocabulary. Each leaf under this folder owns its payload, sparse delta and exact inverse.
//! Leaves that carry meshes or whole lists are `sync_bounded`, so an operation that would not fit one sync message is refused before it is recorded.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::Nest3dSnapshot;
use protocol::ColdMutation;
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧬️ One edit of a nest3d document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "mutation", rename_all = "camelCase")]
#[mutations(snapshot = Nest3dSnapshot, diff = Nest3dDiff, schema = "nest.nest3d", reference = Nest3dSnapshot, reference_diff = Nest3dDiff, sync_bounded(ChangeObstacle, ChangeCopyStates, SetContainerMetadata, SetPartMetadata, ChangePlacements, DeletePart, DeleteContainer, SetPartQuantity, SetContainerQuantity, CreatePart, ChangePart, CreateContainer, ChangeContainer, ResizeContainer, MovePlacements, SetPlacements, PinPlacements, UnpinPlacements, UnplacePlacements, ReplaceContent))]
pub enum Nest3dMutation {
    CreatePart(crate::schema::mutations::create_part::CreatePart),
    DeletePart(crate::schema::mutations::delete_part::DeletePart),
    ChangePart(crate::schema::mutations::change_part::ChangePart),
    CreateContainer(crate::schema::mutations::create_container::CreateContainer),
    DeleteContainer(crate::schema::mutations::delete_container::DeleteContainer),
    ChangeContainer(crate::schema::mutations::change_container::ChangeContainer),
    ChangeRules(crate::schema::mutations::change_rules::ChangeRules),
    MovePlacements(crate::schema::mutations::move_placements::MovePlacements),
    SetPlacements(crate::schema::mutations::set_placements::SetPlacements),
    PinPlacements(crate::schema::mutations::pin_placements::PinPlacements),
    UnpinPlacements(crate::schema::mutations::unpin_placements::UnpinPlacements),
    UnplacePlacements(crate::schema::mutations::unplace_placements::UnplacePlacements),
    ReplaceContent(crate::schema::mutations::replace_content::ReplaceContent),
    ResizeContainer(crate::schema::mutations::resize_container::ResizeContainer),
    ChangePlacement(crate::schema::mutations::change_placement::ChangePlacement),
    ChangePlacements(crate::schema::mutations::change_placements::ChangePlacements),
    ScaleMeshContainer(crate::schema::mutations::scale_mesh_container::ScaleMeshContainer),
    SetPartQuantity(crate::schema::mutations::set_part_quantity::SetPartQuantity),
    SetPartMetadata(crate::schema::mutations::set_part_metadata::SetPartMetadata),
    SetContainerQuantity(crate::schema::mutations::set_container_quantity::SetContainerQuantity),
    SetContainerMetadata(crate::schema::mutations::set_container_metadata::SetContainerMetadata),
    ChangeCopyStates(crate::schema::mutations::change_copy_states::ChangeCopyStates),
    ChangeObstacle(crate::schema::mutations::change_obstacle::ChangeObstacle),
}

semio_os_kernel::artifact_persisted_pack_value_operation!(Nest3dMutation);

#[path = "🎯️history-target/🦀️.rs"]
mod history_target;

/// 🏷️ Every kind, in declaration order.
pub const KINDS: &[&str] = &[
    "create-part",
    "delete-part",
    "change-part",
    "create-container",
    "delete-container",
    "change-container",
    "change-rules",
    "move-placements",
    "set-placements",
    "pin-placements",
    "unpin-placements",
    "unplace-placements",
    "replace-content",
    "resize-container",
    "change-placement",
    "change-placements",
    "scale-mesh-container",
    "set-part-quantity",
    "set-part-metadata",
    "set-container-quantity",
    "set-container-metadata",
    "change-copy-states",
    "change-obstacle",
];

/// ↩️ A mutation's inverse against `base`; apply the returned operations from last to first.
pub fn inverse_nest3d_mutation(base: &Nest3dSnapshot, mutation: &Nest3dMutation) -> Result<Vec<Nest3dMutation>, semio_framework_value::ValueError> {
    mutation.inverse(base)
}
