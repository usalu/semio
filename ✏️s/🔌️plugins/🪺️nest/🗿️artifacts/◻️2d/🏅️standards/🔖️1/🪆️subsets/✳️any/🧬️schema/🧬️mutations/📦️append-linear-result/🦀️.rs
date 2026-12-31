use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearPlacement};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ Adds an ordered bounded batch to a publication.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppendLinearResult { pub run_id: String, pub source: String, pub placement_offset: u32, pub unplaced_offset: u32, pub placements: Vec<Nest2dLinearPlacement>, pub unplaced: Vec<Nest2dInstanceKey> }
