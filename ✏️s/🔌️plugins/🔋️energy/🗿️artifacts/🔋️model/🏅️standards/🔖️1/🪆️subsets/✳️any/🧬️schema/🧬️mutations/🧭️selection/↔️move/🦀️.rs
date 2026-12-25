//! ↔️ Energy model mutation — `MoveSelection`: the selected zones, surfaces and windows moved by one offset, stored as
//! their ids and that offset; every vertex, boundary and volume it touches is derived from the model it is applied to.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// ↔️ `move-selection` payload: zone, surface and window ids, and the offset in metres.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "move-selection")]
pub struct MoveSelection {
    pub ids: Vec<crate::model::EntityId>,
    pub offset_m: [f64; 3],
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn move_selection<Op: From<MoveSelection>>(ids: Vec<crate::model::EntityId>, offset_m: [f64; 3]) -> Op {
    MoveSelection { ids, offset_m }.into()
}
//#endregion 🔖️Mutation
