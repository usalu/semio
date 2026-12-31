use crate::schema::snapshot::{Nest2dStoredLinearResult};
use semio_framework_value_derive::{FromValue, ToValue};

/// ↩️ Restores the preceding accepted result and the sealed stage.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnsealLinearResult { pub run_id: String, pub source: String, pub previous: Option<Nest2dStoredLinearResult>, pub expected_result: String }
